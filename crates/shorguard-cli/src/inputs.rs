//! Reading inputs: positional arguments, `--file`, standard input and `--evidence`, turned into
//! one core [`ReportRequest`].
//!
//! Error messages name inputs by position (argument number, file and line), never by content:
//! an input could be a descriptor or, by mistake, private data.

use std::io::{IsTerminal, Read};
use std::path::{Path, PathBuf};

use serde_json::Value;
use shorguard::{
    address_to_script, parse_raw_tx, EvidenceFile, Network, RawTxInput, ReportRequest,
};

/// Options that apply to every input source.
pub struct Options {
    /// `--network`, if given.
    pub network: Option<Network>,
    /// `--range`, if given.
    pub range: Option<u32>,
    /// `--evidence`, if given.
    pub evidence: Option<PathBuf>,
}

const UTXO_UNSUPPORTED: &str = "not supported yet: UTXO set input is planned for a later phase";
const SNAPSHOT_UNSUPPORTED: &str = "not supported yet: UTXO set input (Bitcoin Core dumptxoutset \
snapshots) is planned for a later phase";
const BINARY_UNSUPPORTED: &str = "not supported yet: binary input. UTXO set input (for example \
Bitcoin Core dumptxoutset snapshots) is planned for a later phase; other inputs must be text or JSON";
const OUTPOINT_UNSUPPORTED: &str = "not supported yet: looking up an outpoint (txid:vout) needs \
the UTXO set or chain data, which is planned for a later phase. Supply the raw transaction hex \
instead";
const NETWORK_UNSUPPORTED: &str = "not supported yet: network sources are planned for a later \
phase. shorguard is offline and never fetches data";

/// Keys that mark a JSON document as a UTXO set (e.g. `scantxoutset` output).
const UTXO_KEYS: &[&str] = &["utxos", "utxo_set", "utxoset", "unspents", "txouts", "utxo"];
/// Keys of an evidence file that are not request keys.
const EVIDENCE_KEYS: &[&str] = &[
    "published_keys",
    "revealed_scripts",
    "revealed_leaves",
    "own_spend_counts",
    "bip360_active",
    "complete",
];

/// One JSON request read from a file or stdin, before merging.
struct JsonSource {
    label: String,
    request: ReportRequest,
    network: Option<Network>,
    range: Option<u32>,
    evidence: Option<EvidenceFile>,
}

/// One text item (an argument or a line of a text list).
struct Item {
    label: String,
    text: String,
}

/// Collect every input into one request.
pub fn collect(
    positional: &[String],
    files: &[PathBuf],
    opts: &Options,
) -> Result<ReportRequest, String> {
    let dashes = positional.iter().filter(|a| a.as_str() == "-").count();
    if dashes > 1 {
        return Err("`-` (standard input) was given more than once".into());
    }
    let stdin = std::io::stdin();
    let read_stdin = dashes == 1 || (positional.is_empty() && files.is_empty());
    if read_stdin && dashes == 0 && stdin.is_terminal() {
        return Err(
            "no input given. Pass an address, descriptor, extended public key or raw \
                    transaction, use --file, or pipe a list on standard input. See \
                    `shorguard check --help`"
                .into(),
        );
    }

    let mut items = Vec::new();
    let mut json = Vec::new();
    for (i, a) in positional.iter().enumerate() {
        if a != "-" {
            items.push(Item {
                label: format!("argument {}", i + 1),
                text: a.clone(),
            });
        }
    }
    for path in files {
        let bytes =
            std::fs::read(path).map_err(|e| format!("cannot read file {}: {e}", path.display()))?;
        load(&path.display().to_string(), &bytes, &mut items, &mut json)?;
    }
    if read_stdin {
        let mut bytes = Vec::new();
        stdin
            .lock()
            .read_to_end(&mut bytes)
            .map_err(|e| format!("cannot read standard input: {e}"))?;
        load("standard input", &bytes, &mut items, &mut json)?;
    }

    // Settings: flags and JSON requests must agree.
    let network = agree(
        "network",
        opts.network.map(|n| ("--network".to_string(), n)),
        json.iter()
            .filter_map(|j| j.network.map(|n| (j.label.clone(), n))),
        |n| n.as_str().to_string(),
    )?
    .unwrap_or_default();
    let range = agree(
        "descriptor range",
        opts.range.map(|r| ("--range".to_string(), r)),
        json.iter()
            .filter_map(|j| j.range.map(|r| (j.label.clone(), r))),
        |r| r.to_string(),
    )?;
    let mut evidence: Option<(String, EvidenceFile)> = match &opts.evidence {
        Some(p) => Some(("--evidence".into(), read_evidence(p)?)),
        None => None,
    };
    for j in &mut json {
        if let Some(e) = j.evidence.take() {
            if let Some((first, _)) = &evidence {
                return Err(format!(
                    "evidence given twice ({first} and {}); merge it into one evidence file",
                    j.label
                ));
            }
            evidence = Some((j.label.clone(), e));
        }
    }

    let mut request = ReportRequest {
        network,
        descriptor_range: range,
        evidence: evidence.map(|(_, e)| e),
        ..ReportRequest::default()
    };
    let had_json = !json.is_empty();
    for j in json {
        request.addresses.extend(j.request.addresses);
        request.descriptors.extend(j.request.descriptors);
        request.raw_txs.extend(j.request.raw_txs);
    }
    for item in &items {
        add_item(item, network, &mut request)?;
    }
    if !had_json
        && request.addresses.is_empty()
        && request.descriptors.is_empty()
        && request.raw_txs.is_empty()
    {
        return Err(
            "no inputs found: the input is empty or has only blank lines and comments".into(),
        );
    }
    Ok(request)
}

/// Check that a setting given in several places has one value.
fn agree<T: PartialEq + Copy>(
    what: &str,
    flag: Option<(String, T)>,
    from_json: impl Iterator<Item = (String, T)>,
    show: impl Fn(T) -> String,
) -> Result<Option<T>, String> {
    let mut current = flag;
    for (label, v) in from_json {
        match &current {
            Some((first, w)) if *w != v => {
                return Err(format!(
                    "conflicting {what}: {} from {first}, {} from {label}",
                    show(*w),
                    show(v)
                ))
            }
            Some(_) => {}
            None => current = Some((label, v)),
        }
    }
    Ok(current.map(|(_, v)| v))
}

fn read_evidence(path: &Path) -> Result<EvidenceFile, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("cannot read evidence file {}: {e}", path.display()))?;
    EvidenceFile::from_json(&text).map_err(|e| format!("{}: {e}", path.display()))
}

/// Detect the format of a file or stdin by content and load it.
fn load(
    label: &str,
    bytes: &[u8],
    items: &mut Vec<Item>,
    json: &mut Vec<JsonSource>,
) -> Result<(), String> {
    if bytes.starts_with(b"utxo\xff") {
        return Err(format!("{label}: {SNAPSHOT_UNSUPPORTED}"));
    }
    let text = match std::str::from_utf8(bytes) {
        Ok(t) if !t.contains('\0') => t,
        _ => return Err(format!("{label}: {BINARY_UNSUPPORTED}")),
    };
    let trimmed = text.trim_start_matches('\u{feff}').trim_start();
    if trimmed.starts_with('{') || trimmed.starts_with('[') {
        json.push(load_json(label, trimmed)?);
        return Ok(());
    }
    for (n, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        items.push(Item {
            label: format!("line {} of {label}", n + 1),
            text: line.to_string(),
        });
    }
    Ok(())
}

fn load_json(label: &str, text: &str) -> Result<JsonSource, String> {
    let mut value: Value =
        serde_json::from_str(text).map_err(|e| format!("{label}: invalid JSON: {e}"))?;
    let obj = match &mut value {
        Value::Object(o) => o,
        Value::Array(a) => {
            let utxo_like = a
                .iter()
                .any(|e| e.get("txid").is_some() || e.get("vout").is_some());
            return Err(if utxo_like {
                format!("{label}: {UTXO_UNSUPPORTED}")
            } else {
                format!(
                    "{label}: a JSON array is not a supported input; use a JSON request object \
                     or a text list (see `shorguard check --help`)"
                )
            });
        }
        _ => unreachable!("starts with {{ or ["),
    };
    if UTXO_KEYS.iter().any(|k| obj.contains_key(*k)) {
        return Err(format!("{label}: {UTXO_UNSUPPORTED}"));
    }
    if EVIDENCE_KEYS.iter().any(|k| obj.contains_key(*k)) {
        return Err(format!(
            "{label}: this looks like an evidence file; pass it with --evidence, or put it under \
             \"evidence\" in a request"
        ));
    }
    // Evidence goes through the core's own evidence-file parser (it checks the hex keys).
    let evidence = match obj.remove("evidence") {
        None | Some(Value::Null) => None,
        Some(e) => {
            Some(EvidenceFile::from_json(&e.to_string()).map_err(|e| format!("{label}: {e}"))?)
        }
    };
    let network = obj.contains_key("network");
    let range = obj.get("descriptor_range").is_some_and(|v| !v.is_null());
    let request: ReportRequest =
        serde_json::from_value(value).map_err(|e| format!("{label}: not a valid request: {e}"))?;
    Ok(JsonSource {
        label: label.to_string(),
        network: network.then_some(request.network),
        range: if range {
            request.descriptor_range
        } else {
            None
        },
        evidence,
        request,
    })
}

/// Detect what one item is and add it to the request.
fn add_item(item: &Item, network: Network, request: &mut ReportRequest) -> Result<(), String> {
    let s = item.text.trim();
    let label = &item.label;
    if s.split_whitespace().nth(1).is_some() {
        return Err(format!(
            "{label}: contains spaces. Give one address, descriptor, extended public key or raw \
             transaction per argument or line. Never enter seed words or private keys"
        ));
    }
    if s.contains("://") {
        return Err(format!("{label}: {NETWORK_UNSUPPORTED}"));
    }
    if is_outpoint(s) {
        return Err(format!("{label}: {OUTPOINT_UNSUPPORTED}"));
    }
    if s.contains('(') || is_extended_key(s) {
        // Descriptor or extended key. The core derives it locally, refuses private keys and
        // never echoes it in errors.
        request.descriptors.push(s.to_string());
        return Ok(());
    }
    let address_err = match address_to_script(s, network) {
        Ok(_) => {
            request.addresses.push(s.to_string());
            return Ok(());
        }
        Err(e) => e.to_string(),
    };
    if s.len() >= 120 && s.len() % 2 == 0 && s.bytes().all(|b| b.is_ascii_hexdigit()) {
        return match parse_raw_tx(s) {
            Ok(_) => {
                request.raw_txs.push(RawTxInput::Hex(s.to_string()));
                Ok(())
            }
            Err(e) => Err(format!("{label}: hex is not a valid raw transaction ({e})")),
        };
    }
    let hint = if address_err.contains("not for network") {
        " Use --network to choose another network."
    } else {
        ""
    };
    Err(format!(
        "{label}: not an address, descriptor, extended public key or raw transaction \
         ({address_err}).{hint}"
    ))
}

fn is_outpoint(s: &str) -> bool {
    match s.split_once(':') {
        Some((txid, vout)) => {
            txid.len() == 64
                && txid.bytes().all(|b| b.is_ascii_hexdigit())
                && !vout.is_empty()
                && vout.bytes().all(|b| b.is_ascii_digit())
        }
        None => false,
    }
}

/// SLIP-132 / BIP 32 extended key prefixes, public and private. Private keys are passed to the
/// core so that it refuses them with its own message.
fn is_extended_key(s: &str) -> bool {
    const PREFIXES: &[&str] = &[
        "xpub", "ypub", "zpub", "tpub", "upub", "vpub", "xprv", "yprv", "zprv", "tprv", "uprv",
        "vprv",
    ];
    s.len() > 100 && PREFIXES.iter().any(|p| s.starts_with(p))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outpoints() {
        let txid = "4a5e1e4baab89f3a32518a88c31bc87f618f76673e2cc77ab2127b7afdeda33b";
        assert!(is_outpoint(&format!("{txid}:0")));
        assert!(!is_outpoint(&format!("{txid}:")));
        assert!(!is_outpoint("bc1qhxu7w5hw9qdm6nsjvjkrkdz8ut4qs3ctcvetmq"));
    }

    #[test]
    fn agree_detects_conflicts() {
        let show = |n: u32| n.to_string();
        assert_eq!(
            agree("x", Some(("--x".into(), 1)), std::iter::empty(), show),
            Ok(Some(1))
        );
        assert_eq!(
            agree("x", None, [("a".to_string(), 2)].into_iter(), show),
            Ok(Some(2))
        );
        assert!(agree(
            "x",
            Some(("--x".into(), 1)),
            [("a".to_string(), 2)].into_iter(),
            show
        )
        .is_err());
    }
}
