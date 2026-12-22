//! Report types and builder. The JSON shape is defined in `SPEC.md` section 8 and
//! `schema/report-0.1.0.json`.

use std::collections::{HashMap, HashSet};

use bitcoin::ScriptBuf;
use serde::{Deserialize, Serialize};

use crate::classify::{classify_with, Flag};
use crate::evidence::MatchSet;
use crate::input::{derive_descriptor_outputs, DEFAULT_DESCRIPTOR_RANGE};
use crate::{
    address_to_script, extract_evidence, parse_raw_tx, ActionKey, ChainEvidence, DescriptorInput,
    EvidenceFile, ExposureLevel, Network, OutPoint, OutputType, Reason, ShorguardError,
    BIP362_DRAFT_VERSION, VERSION,
};

/// Report schema version.
pub const REPORT_SCHEMA_VERSION: &str = "0.1.0";

/// Status line for the rules, recorded in every report.
pub const BIP362_STATUS: &str = "draft, not published (bitcoin/bips PR #2294)";

/// Disclaimer recorded in every report.
pub const DISCLAIMER: &str = "Quantum computers cannot break Bitcoin today. Levels describe \
confirmed on-chain public-key exposure only and are not a risk score.";

/// A raw transaction supplied by the caller, either as bare hex or with the scripts of the
/// outputs its inputs spend (`null` for a coinbase or unknown prevout).
///
/// Prevouts that are missing here are looked up among the other transactions in the same
/// request. An input whose prevout stays unknown still publishes the keys it pushes, but no
/// revealed script or leaf can be attributed to it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RawTxInput {
    /// Hex only.
    Hex(String),
    /// Hex with prevout scripts, one per input.
    WithPrevouts {
        /// Transaction hex.
        hex: String,
        /// One `scriptPubKey` hex per input, or `null`.
        #[serde(default)]
        prevout_scripts: Vec<Option<String>>,
    },
}

impl RawTxInput {
    fn hex(&self) -> &str {
        match self {
            RawTxInput::Hex(h) | RawTxInput::WithPrevouts { hex: h, .. } => h,
        }
    }

    fn prevout_scripts(&self) -> &[Option<String>] {
        match self {
            RawTxInput::Hex(_) => &[],
            RawTxInput::WithPrevouts {
                prevout_scripts, ..
            } => prevout_scripts,
        }
    }
}

/// What the caller asks for. Only public data is accepted.
///
/// The `Debug` output redacts descriptors.
#[derive(Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ReportRequest {
    /// Network for address and descriptor decoding.
    pub network: Network,
    /// Addresses to classify.
    pub addresses: Vec<String>,
    /// Descriptors or extended public keys to derive from (public data only). Never written to
    /// the report.
    pub descriptors: Vec<String>,
    /// Indexes derived per chain from ranged descriptors; default 20.
    pub descriptor_range: Option<u32>,
    /// Confirmed raw transactions: their outputs are classified and their contents are used as
    /// evidence.
    pub raw_txs: Vec<RawTxInput>,
    /// User-supplied evidence file.
    pub evidence: Option<EvidenceFile>,
}

impl ReportRequest {
    /// Parse a request from JSON (the shape documented in `SPEC.md` section 7 and the README).
    ///
    /// Every field is optional and unknown fields are rejected. `evidence` is read with
    /// [`EvidenceFile::from_json`], so it is checked and normalized the same way as an evidence
    /// file. This is the entry point of the JSON bindings (`classify_json`).
    pub fn from_json(json: &str) -> Result<Self, ShorguardError> {
        let mut value: serde_json::Value = serde_json::from_str(json)
            .map_err(|e| ShorguardError::InvalidInput(format!("request: invalid JSON: {e}")))?;
        let obj = value.as_object_mut().ok_or_else(|| {
            ShorguardError::InvalidInput("request: expected a JSON object".into())
        })?;
        let evidence = match obj.remove("evidence") {
            None | Some(serde_json::Value::Null) => None,
            Some(e) => Some(EvidenceFile::from_json(&e.to_string())?),
        };
        let mut request: ReportRequest = serde_json::from_value(value)
            .map_err(|e| ShorguardError::InvalidInput(format!("request: {e}")))?;
        request.evidence = evidence;
        Ok(request)
    }
}

impl std::fmt::Debug for ReportRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ReportRequest")
            .field("network", &self.network)
            .field("addresses", &self.addresses)
            .field(
                "descriptors",
                &format_args!("<{} redacted>", self.descriptors.len()),
            )
            .field("descriptor_range", &self.descriptor_range)
            .field("raw_txs", &self.raw_txs.len())
            .field("evidence", &self.evidence.is_some())
            .finish()
    }
}

/// One classified output in a report.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OutputReport {
    /// Outpoint, if known.
    pub outpoint: Option<OutPoint>,
    /// `scriptPubKey` in hex.
    pub script_pubkey: String,
    /// Address of the script on the report's network, if it has one.
    pub address: Option<String>,
    /// Recognized output type.
    pub output_type: OutputType,
    /// Assigned level.
    pub level: ExposureLevel,
    /// Appendix A action key for the level.
    pub action_key: ActionKey,
    /// Reasons that established the level.
    pub reasons: Vec<Reason>,
    /// Separate signals. They never change `level`.
    pub flags: Vec<Flag>,
    /// Value in satoshis, if known.
    pub value_sat: Option<u64>,
}

/// Producer of the report.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolInfo {
    /// Always `"shorguard"`.
    pub name: String,
    /// Crate version.
    pub version: String,
}

/// Which rules were applied.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RulesInfo {
    /// Draft BIP-362 version the rules follow.
    pub bip362_draft_version: String,
    /// Status of the draft.
    pub bip362_status: String,
}

/// Chain context of the evidence.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChainInfo {
    /// Network.
    pub network: Network,
    /// Evaluated block height, if known.
    pub evaluated_height: Option<u32>,
    /// Evaluated block hash, if known.
    pub evaluated_block_hash: Option<String>,
}

/// One evidence source used.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceInfo {
    /// `none`, `raw_transactions` or `evidence_file`.
    pub kind: String,
    /// Human-readable description.
    pub description: String,
}

/// Count and value of the outputs at one level.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LevelTotal {
    /// Number of outputs.
    pub count: u64,
    /// Sum of known values, in satoshis.
    pub value_sat: u64,
}

/// Totals for every level. All four are always present.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ByLevel {
    /// `EXPOSED_AT_REST`.
    #[serde(rename = "EXPOSED_AT_REST")]
    pub exposed_at_rest: LevelTotal,
    /// `EXPOSED_ON_SPEND`.
    #[serde(rename = "EXPOSED_ON_SPEND")]
    pub exposed_on_spend: LevelTotal,
    /// `NOT_EXPOSED`.
    #[serde(rename = "NOT_EXPOSED")]
    pub not_exposed: LevelTotal,
    /// `UNDETERMINED`.
    #[serde(rename = "UNDETERMINED")]
    pub undetermined: LevelTotal,
}

impl ByLevel {
    fn add(&mut self, level: ExposureLevel, value: Option<u64>) {
        let t = match level {
            ExposureLevel::ExposedAtRest => &mut self.exposed_at_rest,
            ExposureLevel::ExposedOnSpend => &mut self.exposed_on_spend,
            ExposureLevel::NotExposed => &mut self.not_exposed,
            ExposureLevel::Undetermined => &mut self.undetermined,
        };
        t.count += 1;
        t.value_sat = t.value_sat.saturating_add(value.unwrap_or(0));
    }
}

/// Report summary.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Summary {
    /// Totals per level.
    pub by_level: ByLevel,
}

/// The full report (SPEC.md section 8).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Report {
    /// Report schema version, `"0.1.0"`.
    pub schema_version: String,
    /// Producer.
    pub tool: ToolInfo,
    /// Rules applied.
    pub rules: RulesInfo,
    /// Chain context.
    pub chain: ChainInfo,
    /// Evidence sources used.
    pub sources: Vec<SourceInfo>,
    /// What was checked.
    pub counted: Vec<String>,
    /// What was not checked.
    pub not_counted: Vec<String>,
    /// Classified outputs.
    pub outputs: Vec<OutputReport>,
    /// Totals.
    pub summary: Summary,
    /// Fixed disclaimer.
    pub disclaimer: String,
}

impl Report {
    /// Pretty JSON.
    pub fn to_json_pretty(&self) -> String {
        serde_json::to_string_pretty(self).expect("report serializes")
    }
}

struct Pending {
    script: Vec<u8>,
    outpoint: Option<OutPoint>,
    value_sat: Option<u64>,
    address: Option<String>,
}

/// Build a report for a request. Offline: uses only what the request contains.
pub fn build_report(request: &ReportRequest) -> Result<Report, ShorguardError> {
    build_report_with_signals(request).map(|(report, _)| report)
}

/// [`build_report`], plus one flag per report output (same order) used only by the optional
/// display mapping: for a P2TR output, true when the supplied data shows it was spent or its
/// key/script reused (a positive `own_spend_counts` entry, a supplied raw transaction input
/// whose prevout script is this `scriptPubKey`, or a revealed leaf whose leaf or branch hash is
/// its witness program). Always false for other types. The report is the one `build_report`
/// returns.
pub(crate) fn build_report_with_signals(
    request: &ReportRequest,
) -> Result<(Report, Vec<bool>), ShorguardError> {
    let network = request.network;
    let file = request.evidence.clone().unwrap_or_default();
    let mut disclosures = ChainEvidence {
        published_keys: file.published_keys.clone(),
        revealed_scripts: file.revealed_scripts.clone(),
        revealed_leaves: file.revealed_leaves.clone(),
        ..ChainEvidence::default()
    };
    let mut pending: Vec<Pending> = Vec::new();

    // Addresses.
    for a in &request.addresses {
        let script = address_to_script(a, network)
            .map_err(|e| ShorguardError::InvalidInput(e.to_string()))?;
        pending.push(Pending {
            script: script.into_bytes(),
            outpoint: None,
            value_sat: None,
            address: Some(a.trim().to_string()),
        });
    }

    // Descriptors, derived locally.
    let range = request.descriptor_range.unwrap_or(DEFAULT_DESCRIPTOR_RANGE);
    for d in &request.descriptors {
        let outs = derive_descriptor_outputs(
            &DescriptorInput {
                descriptor: d.clone(),
                network,
            },
            range,
        )
        .map_err(|e| ShorguardError::InvalidInput(e.to_string()))?;
        for o in outs {
            let address = address_of(&o.script_pubkey, network);
            pending.push(Pending {
                script: o.script_pubkey,
                outpoint: None,
                value_sat: None,
                address,
            });
        }
    }

    // Raw transactions: classify their outputs and extract evidence.
    let mut txs = Vec::new();
    for (i, raw) in request.raw_txs.iter().enumerate() {
        let tx = parse_raw_tx(raw.hex())
            .map_err(|e| ShorguardError::InvalidInput(format!("raw_txs[{i}]: {e}")))?;
        txs.push(tx);
    }
    let mut known_outputs: HashMap<bitcoin::OutPoint, ScriptBuf> = HashMap::new();
    for tx in &txs {
        let txid = tx.compute_txid();
        for (vout, o) in tx.output.iter().enumerate() {
            known_outputs.insert(
                bitcoin::OutPoint::new(txid, vout as u32),
                o.script_pubkey.clone(),
            );
        }
    }
    let (mut inputs_total, mut inputs_known) = (0usize, 0usize);
    // scriptPubKeys spent by an input of a supplied transaction (display mapping only).
    let mut spent_scripts: HashSet<Vec<u8>> = HashSet::new();
    for (i, (raw, tx)) in request.raw_txs.iter().zip(&txs).enumerate() {
        let given = raw.prevout_scripts();
        if !given.is_empty() && given.len() != tx.input.len() {
            return Err(ShorguardError::InvalidInput(format!(
                "raw_txs[{i}]: {} prevout scripts for {} inputs",
                given.len(),
                tx.input.len()
            )));
        }
        let mut prevouts = Vec::with_capacity(tx.input.len());
        for (j, input) in tx.input.iter().enumerate() {
            if input.previous_output.is_null() {
                prevouts.push(None);
                continue;
            }
            inputs_total += 1;
            let explicit = match given.get(j) {
                Some(Some(h)) => Some(ScriptBuf::from_bytes(
                    crate::evidence::decode_hex(h).map_err(|_| {
                        ShorguardError::InvalidInput(format!(
                            "raw_txs[{i}].prevout_scripts[{j}] is not hex"
                        ))
                    })?,
                )),
                _ => None,
            };
            let script = explicit.or_else(|| known_outputs.get(&input.previous_output).cloned());
            if let Some(s) = &script {
                inputs_known += 1;
                spent_scripts.insert(s.to_bytes());
            }
            prevouts.push(script);
        }
        let extracted = extract_evidence(tx, &prevouts, file.bip360_active)?;
        disclosures.extend_disclosures(&extracted);
        let txid = tx.compute_txid().to_string();
        for (vout, o) in tx.output.iter().enumerate() {
            pending.push(Pending {
                script: o.script_pubkey.to_bytes(),
                outpoint: Some(OutPoint {
                    txid: txid.clone(),
                    vout: vout as u32,
                }),
                value_sat: Some(o.value.to_sat()),
                address: address_of(o.script_pubkey.as_bytes(), network),
            });
        }
    }

    // Classify.
    let matches = MatchSet::new(&disclosures);
    let mut outputs = Vec::with_capacity(pending.len());
    let mut by_level = ByLevel::default();
    let mut taproot_signals = Vec::with_capacity(pending.len());
    for p in pending {
        let per_output = file.chain_evidence_for(&p.script);
        let c = classify_with(&p.script, &matches, &per_output);
        taproot_signals.push(
            c.output_type == OutputType::P2tr
                && (per_output.own_spend_count.is_some_and(|n| n > 0)
                    || spent_scripts.contains(&p.script)
                    || <[u8; 32]>::try_from(&p.script[2..])
                        .is_ok_and(|program| matches.p2mr.contains(&program))),
        );
        by_level.add(c.level, p.value_sat);
        outputs.push(OutputReport {
            outpoint: p.outpoint,
            script_pubkey: hex::encode(&p.script),
            address: p.address,
            output_type: c.output_type,
            level: c.level,
            action_key: c.level.action_key(),
            reasons: c.reasons,
            flags: c.flags,
            value_sat: p.value_sat,
        });
    }

    // Sources, counted, not counted.
    let mut sources = Vec::new();
    let mut counted = vec![
        "output type of each scriptPubKey".to_string(),
        "public keys in the scriptPubKey itself (P2PK, bare multisig, P2TR)".to_string(),
    ];
    let mut not_counted = vec![
        "unconfirmed (mempool) transactions".to_string(),
        "stale blocks".to_string(),
        "spends on forks that share Bitcoin's history".to_string(),
        "extended public keys shared with third parties".to_string(),
        "key reuse on sidechains or other protocols".to_string(),
        "compromise or publication of keys by anyone holding them".to_string(),
        "an index of published keys (none consulted): P2PK and bare multisig outputs are often \
         missing from address-indexed history"
            .to_string(),
    ];
    if !txs.is_empty() {
        sources.push(SourceInfo {
            kind: "raw_transactions".into(),
            description: format!(
                "{} raw transaction(s) supplied by the caller, treated as confirmed best-chain \
                 data; prevout scripts known for {inputs_known} of {inputs_total} non-coinbase inputs",
                txs.len()
            ),
        });
        counted.push(
            "public keys, revealed redeem/witness scripts and revealed leaves in the supplied raw \
             transactions"
                .into(),
        );
        if inputs_known < inputs_total {
            not_counted.push(
                "redeem/witness scripts and leaves revealed by inputs whose prevout script was not \
                 supplied"
                    .into(),
            );
        }
    }
    if let Some(f) = &request.evidence {
        sources.push(SourceInfo {
            kind: "evidence_file".into(),
            description: f
                .description
                .clone()
                .unwrap_or_else(|| "user-supplied evidence file".into()),
        });
        counted.push(
            "published keys, revealed scripts and revealed leaves listed in the evidence file \
             (not verified by shorguard)"
                .into(),
        );
        if !f.own_spend_counts.is_empty() {
            counted.push(
                "confirmed spend counts of exact scriptPubKeys listed in the evidence file".into(),
            );
        }
        if f.complete {
            counted.push(
                "the evidence file states that the derived condition was checked against every \
                 confirmed transaction (not verified by shorguard)"
                    .into(),
            );
        }
    }
    if sources.is_empty() {
        sources.push(SourceInfo {
            kind: "none".into(),
            description: "structural classification only".into(),
        });
    }
    if !file.complete {
        not_counted.push(
            "complete confirmed history: hash-committed outputs (P2PKH, P2WPKH, P2SH, P2WSH, P2MR) \
             with no disclosure found are UNDETERMINED, not EXPOSED_ON_SPEND"
                .into(),
        );
    }
    if file.own_spend_counts.is_empty() {
        not_counted.push("spend history, unless a source that provides it was used".into());
    }

    let report = Report {
        schema_version: REPORT_SCHEMA_VERSION.into(),
        tool: ToolInfo {
            name: "shorguard".into(),
            version: VERSION.into(),
        },
        rules: RulesInfo {
            bip362_draft_version: BIP362_DRAFT_VERSION.into(),
            bip362_status: BIP362_STATUS.into(),
        },
        chain: ChainInfo {
            network,
            evaluated_height: file.evaluated_height,
            evaluated_block_hash: file.evaluated_block_hash.clone(),
        },
        sources,
        counted,
        not_counted,
        outputs,
        summary: Summary { by_level },
        disclaimer: DISCLAIMER.into(),
    };
    Ok((report, taproot_signals))
}

fn address_of(script: &[u8], network: Network) -> Option<String> {
    let script = bitcoin::Script::from_bytes(script);
    bitcoin::Address::from_script(script, bitcoin::Network::from(network))
        .ok()
        .map(|a| a.to_string())
}
