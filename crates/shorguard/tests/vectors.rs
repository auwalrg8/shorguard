//! Runs every BIP-362 draft test vector (`vectors/bip362_test_vectors.json`, CC0-1.0) and the
//! real mainnet cases (`vectors/mainnet_cases.json`), and prints pass counts per group.
//!
//! `harness = false` (see Cargo.toml) so the counts are printed by a plain `cargo test`. The
//! process exits non-zero, failing `cargo test`, if any vector fails; each failure is listed with
//! its id and reason.

use std::collections::{BTreeSet, HashMap};
use std::path::PathBuf;
use std::process::ExitCode;

use bitcoin::ScriptBuf;
use serde_json::Value;
use shorguard::{
    address_to_script, classify_output, extract_evidence, parse_raw_tx, ChainEvidence,
    ExposureLevel, Flag, Reason, RevealedLeaf,
};

struct Group {
    name: &'static str,
    passed: usize,
    failed: Vec<(String, String)>,
}

impl Group {
    fn new(name: &'static str) -> Self {
        Group {
            name,
            passed: 0,
            failed: Vec::new(),
        }
    }

    fn record(&mut self, id: &str, errors: Vec<String>) {
        if errors.is_empty() {
            self.passed += 1;
        } else {
            self.failed.push((id.to_string(), errors.join("; ")));
        }
    }
}

fn vectors_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../vectors")
}

fn load(name: &str) -> Value {
    let path = vectors_dir().join(name);
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("bad JSON in {name}: {e}"))
}

fn level_name(l: ExposureLevel) -> String {
    serde_json::to_value(l)
        .unwrap()
        .as_str()
        .unwrap()
        .to_string()
}

fn script(hex_str: &str) -> ScriptBuf {
    ScriptBuf::from_bytes(hex::decode(hex_str).expect("script hex"))
}

fn check_level(
    errors: &mut Vec<String>,
    label: &str,
    script_hex: &str,
    ev: &ChainEvidence,
    want: &str,
) {
    let got = level_name(classify_output(&script(script_hex), ev).level);
    if got != want {
        errors.push(format!("{label}: expected {want}, got {got}"));
    }
}

fn run_classification_group(
    vectors: &Value,
    key: &str,
    name: &'static str,
    doc_ids: &mut BTreeSet<String>,
) -> Group {
    let mut g = Group::new(name);
    for v in vectors[key].as_array().expect("group array") {
        let id = v["id"].as_str().unwrap();
        let mut errors = Vec::new();
        match serde_json::from_value::<ChainEvidence>(v["evidence"].clone()) {
            Err(e) => errors.push(format!("evidence does not parse: {e}")),
            Ok(ev) => {
                let spk = v["script_pubkey"].as_str().unwrap();
                check_level(
                    &mut errors,
                    "level",
                    spk,
                    &ev,
                    v["expected"].as_str().unwrap(),
                );
                if let Some(flag) = v.get("expected_p2mr_pre_activation") {
                    let got = classify_output(&script(spk), &ev)
                        .flags
                        .contains(&Flag::P2mrPreActivation);
                    if Some(got) != flag.as_bool() {
                        errors.push(format!("p2mr_pre_activation: expected {flag}, got {got}"));
                    }
                }
                for (i, t) in v["classifications"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .enumerate()
                {
                    check_level(
                        &mut errors,
                        &format!("classifications[{i}]"),
                        t["script_pubkey"].as_str().unwrap(),
                        &ev,
                        t["expected"].as_str().unwrap(),
                    );
                }
            }
        }
        if let Some(b) = v["bip"].as_str() {
            doc_ids.insert(b.to_string());
        }
        g.record(id, errors);
    }
    g
}

fn sorted_hex(list: &[Vec<u8>]) -> Vec<String> {
    let mut v: Vec<String> = list.iter().map(hex::encode).collect();
    v.sort();
    v
}

fn sorted_json_hex(v: &Value) -> Vec<String> {
    let mut out: Vec<String> = v
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s.as_str().unwrap().to_lowercase())
        .collect();
    out.sort();
    out
}

fn run_extraction_group(vectors: &Value, doc_ids: &mut BTreeSet<String>) -> Group {
    let mut g = Group::new("extraction_vectors");
    for v in vectors["extraction_vectors"].as_array().unwrap() {
        let id = v["id"].as_str().unwrap();
        let mut errors = Vec::new();
        let tx = match parse_raw_tx(v["tx"].as_str().unwrap()) {
            Ok(tx) => tx,
            Err(e) => {
                g.record(id, vec![format!("tx does not parse: {e}")]);
                continue;
            }
        };
        let prevouts: Vec<Option<ScriptBuf>> = v["prevout_scripts"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| p.as_str().map(script))
            .collect();
        let active = v["bip360_active"].as_bool().unwrap();
        let mut ev = match extract_evidence(&tx, &prevouts, active) {
            Ok(ev) => ev,
            Err(e) => {
                g.record(id, vec![format!("extraction failed: {e}")]);
                continue;
            }
        };
        let want = &v["expected_evidence"];
        if sorted_hex(&ev.published_keys) != sorted_json_hex(&want["published_keys"]) {
            errors.push(format!(
                "published_keys: expected {:?}, got {:?}",
                sorted_json_hex(&want["published_keys"]),
                sorted_hex(&ev.published_keys)
            ));
        }
        if sorted_hex(&ev.revealed_scripts) != sorted_json_hex(&want["revealed_scripts"]) {
            errors.push(format!(
                "revealed_scripts: expected {:?}, got {:?}",
                sorted_json_hex(&want["revealed_scripts"]),
                sorted_hex(&ev.revealed_scripts)
            ));
        }
        let got_leaves = serde_json::to_value(&ev.revealed_leaves).unwrap();
        if got_leaves != want["revealed_leaves"] {
            errors.push(format!(
                "revealed_leaves: expected {}, got {got_leaves}",
                want["revealed_leaves"]
            ));
        }
        if want["own_spend_count"] != serde_json::to_value(ev.own_spend_count).unwrap()
            || want["complete"].as_bool() != Some(ev.complete)
            || want["bip360_active"].as_bool() != Some(ev.bip360_active)
        {
            errors.push("own_spend_count/complete/bip360_active differ".into());
        }
        if id == "E-z" {
            let root = &hex::decode(v["prevout_scripts"][0].as_str().unwrap()).unwrap()[2..];
            let ok = ev
                .revealed_leaves
                .first()
                .map(RevealedLeaf::leaf_hashes)
                .is_some_and(|h| h.len() == 1 && h[0] == root);
            if !ok {
                errors.push("253-byte leaf root differs".into());
            }
        }
        if v["classification_complete"].as_bool() == Some(true) {
            ev.complete = true;
        }
        for (i, t) in v["classifications"].as_array().unwrap().iter().enumerate() {
            check_level(
                &mut errors,
                &format!("classifications[{i}]"),
                t["script_pubkey"].as_str().unwrap(),
                &ev,
                t["expected"].as_str().unwrap(),
            );
            if let Some(b) = t["bip"].as_str() {
                doc_ids.insert(b.to_string());
            }
        }
        g.record(id, errors);
    }
    g
}

/// Defensive parsing, mirroring the reference runner: malformed serializations are rejected.
fn run_malformed_group() -> Group {
    let mut g = Group::new("malformed_tx (reference runner checks)");
    // version 2, one non-coinbase input with empty scriptSig, one output paying OP_1, locktime 0.
    let mut tx = vec![2, 0, 0, 0, 1];
    tx.extend([0x11; 32]);
    tx.extend([0, 0, 0, 0, 0, 0xff, 0xff, 0xff, 0xff, 1]);
    tx.extend([0; 8]);
    tx.extend([1, 0x51, 0, 0, 0, 0]);
    let ok = parse_raw_tx(&hex::encode(&tx)).is_ok();
    g.record(
        "well-formed baseline",
        if ok { vec![] } else { vec!["rejected".into()] },
    );
    let mut bad_flag = tx[..4].to_vec();
    bad_flag.extend([0, 2]);
    bad_flag.extend(&tx[4..]);
    let mut trailing = tx.clone();
    trailing.push(0);
    for (id, bytes) in [
        ("drop last byte", tx[..tx.len() - 1].to_vec()),
        ("trailing byte", trailing),
        ("invalid witness flag", bad_flag),
    ] {
        let rejected = parse_raw_tx(&hex::encode(&bytes)).is_err();
        g.record(
            id,
            if rejected {
                vec![]
            } else {
                vec!["accepted".into()]
            },
        );
    }
    let mut accepted = Vec::new();
    for n in 1..tx.len() {
        if parse_raw_tx(&hex::encode(&tx[..n])).is_ok() {
            accepted.push(n);
        }
    }
    g.record(
        "every truncation rejected",
        if accepted.is_empty() {
            vec![]
        } else {
            vec![format!("accepted truncations at {accepted:?}")]
        },
    );
    g
}

fn run_appendix_group(vectors: &Value) -> Group {
    let mut g = Group::new("appendix_a_actions");
    for (level, action) in vectors["appendix_a_actions"].as_object().unwrap() {
        let l: ExposureLevel = serde_json::from_value(Value::String(level.clone())).unwrap();
        let got = serde_json::to_value(l.action_key()).unwrap();
        let errors = if &got == action {
            vec![]
        } else {
            vec![format!("expected {action}, got {got}")]
        };
        g.record(level, errors);
    }
    g
}

fn run_mainnet_group() -> Group {
    let mut g = Group::new("mainnet_cases");
    let cases = load("mainnet_cases.json");
    let raw_files: BTreeSet<String> = std::fs::read_dir(vectors_dir().join("mainnet"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    let mut files_used = BTreeSet::new();
    for case in cases["cases"].as_array().unwrap() {
        let case_id = case["id"].as_str().unwrap();
        let mut errors = Vec::new();
        let mut txs = Vec::new();
        let mut known: HashMap<bitcoin::OutPoint, ScriptBuf> = HashMap::new();
        for t in case["transactions"].as_array().unwrap() {
            let want_txid = t["txid"].as_str().unwrap();
            let hex_str = t["hex"].as_str().unwrap();
            // The raw hex in vectors/mainnet/ must match the JSON copy.
            let prefix = &want_txid[..8];
            match raw_files.iter().find(|f| f.contains(prefix)) {
                Some(f) => {
                    files_used.insert(f.clone());
                    let file_hex =
                        std::fs::read_to_string(vectors_dir().join("mainnet").join(f)).unwrap();
                    if file_hex.trim() != hex_str {
                        errors.push(format!("{f} differs from mainnet_cases.json"));
                    }
                }
                None => errors.push(format!("no raw hex file for {prefix}")),
            }
            let tx = parse_raw_tx(hex_str).expect("mainnet tx parses");
            if tx.compute_txid().to_string() != want_txid {
                errors.push(format!("txid mismatch for {want_txid}"));
            }
            for (vout, o) in tx.output.iter().enumerate() {
                known.insert(
                    bitcoin::OutPoint::new(tx.compute_txid(), vout as u32),
                    o.script_pubkey.clone(),
                );
            }
            txs.push((t, tx));
        }
        // Evidence: everything these transactions alone disclose. History is not complete.
        let mut ev = ChainEvidence::default();
        for (t, tx) in &txs {
            let mut prevouts: Vec<Option<ScriptBuf>> = tx
                .input
                .iter()
                .map(|i| known.get(&i.previous_output).cloned())
                .collect();
            for p in t["prevouts"].as_array().into_iter().flatten() {
                let vin = p["vin"].as_u64().unwrap() as usize;
                prevouts[vin] = Some(script(p["script_pubkey"].as_str().unwrap()));
            }
            let extracted = extract_evidence(tx, &prevouts, false).expect("extraction");
            ev.extend_disclosures(&extracted);
        }
        let last_tx = &txs.last().unwrap().1;
        for (i, o) in case["outputs"].as_array().unwrap().iter().enumerate() {
            let label = o["label"].as_str().unwrap();
            let spk = match o["script_pubkey"].as_str() {
                Some(s) => script(s),
                None => {
                    // "... output N ..." of the case's last transaction.
                    let n: usize = label
                        .split("output ")
                        .nth(1)
                        .and_then(|r| r.split(|c: char| !c.is_ascii_digit()).next())
                        .and_then(|d| d.parse().ok())
                        .expect("output index in label");
                    last_tx.output[n].script_pubkey.clone()
                }
            };
            let want = o["expected_level"]
                .as_str()
                .or_else(|| o["expected_level_with_this_tx_only"].as_str())
                .unwrap();
            let c = classify_output(&spk, &ev);
            if level_name(c.level) != want {
                errors.push(format!(
                    "outputs[{i}] ({label}): expected {want}, got {}",
                    level_name(c.level)
                ));
            }
            let basis = o["basis"].as_str().unwrap_or("");
            let want_reason = if basis.starts_with("structural") {
                Some(Reason::StructuralPublicKey)
            } else if basis.starts_with("derived") || basis.starts_with("own confirmed spend") {
                Some(Reason::DerivedDisclosure)
            } else {
                None
            };
            if let Some(r) = want_reason {
                if !c.reasons.contains(&r) {
                    errors.push(format!(
                        "outputs[{i}]: expected reason {r:?}, got {:?}",
                        c.reasons
                    ));
                }
            }
        }
        // Address cross-checks given in the case data.
        if let Some(addr) = case["address"].as_str() {
            match address_to_script(addr, shorguard::Network::Bitcoin) {
                Ok(s)
                    if Some(hex::encode(s.as_bytes())).as_deref()
                        == case["outputs"][0]["script_pubkey"].as_str() => {}
                other => errors.push(format!("address {addr} decodes to {other:?}")),
            }
        }
        if case_id == "M02" {
            // "output script equals the spent prevout script"
            let spent = known
                .get(&last_tx.input[0].previous_output)
                .expect("block 9 coinbase output known");
            if &last_tx.output[1].script_pubkey != spent {
                errors.push("block 170 output 1 does not pay the spent script".into());
            }
        }
        g.record(case_id, errors);
    }
    // Raw files no case references (e.g. block1_coinbase_0e3e2357.hex): no expected level is
    // given for them, so only check that they parse and that the txid matches the file name.
    for f in raw_files.difference(&files_used) {
        let hex_str = std::fs::read_to_string(vectors_dir().join("mainnet").join(f)).unwrap();
        let errors = match parse_raw_tx(&hex_str) {
            Ok(tx) => {
                let txid = tx.compute_txid().to_string();
                if f.contains(&txid[..8]) {
                    vec![]
                } else {
                    vec![format!("txid {txid} does not match file name")]
                }
            }
            Err(e) => vec![format!("does not parse: {e}")],
        };
        g.record(&format!("{f} (unreferenced; parse + txid only)"), errors);
    }
    g
}

fn main() -> ExitCode {
    let vectors = load("bip362_test_vectors.json");
    let mut doc_ids = BTreeSet::new();
    let groups = vec![
        run_classification_group(&vectors, "script_vectors", "script_vectors", &mut doc_ids),
        run_classification_group(&vectors, "history_vectors", "history_vectors", &mut doc_ids),
        run_classification_group(
            &vectors,
            "classification_vectors",
            "classification_vectors",
            &mut doc_ids,
        ),
        run_extraction_group(&vectors, &mut doc_ids),
        run_appendix_group(&vectors),
        run_malformed_group(),
        run_mainnet_group(),
    ];

    let mut expected_doc: BTreeSet<String> = (1..=13).map(|i| format!("history-{i:02}")).collect();
    expected_doc.extend((1..=11).map(|i| format!("script-{i:02}")));

    println!();
    println!("BIP-362 draft v{} vectors", shorguard::BIP362_DRAFT_VERSION);
    let mut failures = 0;
    for g in &groups {
        let total = g.passed + g.failed.len();
        println!("  {:<42} {:>3} / {:<3} passed", g.name, g.passed, total);
        failures += g.failed.len();
    }
    let doc_ok = doc_ids == expected_doc;
    println!(
        "  BIP document vectors (11 script + 13 history): {} of {} ids covered",
        doc_ids.intersection(&expected_doc).count(),
        expected_doc.len()
    );
    for g in &groups {
        for (id, reason) in &g.failed {
            println!("FAIL [{}] {id}: {reason}", g.name);
        }
    }
    if !doc_ok {
        println!("FAIL BIP document vector coverage differs: {doc_ids:?}");
        failures += 1;
    }
    println!();
    if failures == 0 {
        println!("test result: ok. all vectors passed");
        ExitCode::SUCCESS
    } else {
        println!("test result: FAILED. {failures} failure(s)");
        ExitCode::FAILURE
    }
}
