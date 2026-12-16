//! Cross-check against BTC Migration Kit's known answers at block 975,019
//! (`vectors/cross-check/btc-migration-kit-975019/`, see its README).
//!
//! `request.json` holds the 127 transactions of the histories of 40 mainnet scripts up to block
//! 975,019, with their prevout scripts and the scripts' spend counts. `expected-levels.tsv` gives,
//! for the 103 outputs of those scripts that were unspent at that block, the level BTC Migration
//! Kit gives them with a partial history (with and without the spend counts) and, where it is
//! established, with a complete history.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use serde_json::Value;
use shorguard::{build_report, ReportRequest};

const BLOCK_HEIGHT: u64 = 975_019;
const BLOCK_HASH: &str = "0000000000000000000158c9898f947463d71d98c97f1dad1639e25114a1dae6";
const NOT_ESTABLISHED: &str = "not established";

fn dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../vectors/cross-check/btc-migration-kit-975019")
}

fn request_value() -> Value {
    let text = std::fs::read_to_string(dir().join("request.json")).unwrap();
    serde_json::from_str(&text).unwrap()
}

struct Expected {
    script: String,
    partial: String,
    no_counts: String,
    complete: String,
}

/// Outpoint -> expected levels, from `expected-levels.tsv`.
fn expected() -> BTreeMap<String, Expected> {
    let text = std::fs::read_to_string(dir().join("expected-levels.tsv")).unwrap();
    let mut lines = text.lines();
    assert_eq!(
        lines.next(),
        Some("outpoint\tscript\ttype\tpartial_history\tpartial_history_no_spend_counts\tcomplete_history")
    );
    let mut out = BTreeMap::new();
    for line in lines {
        let c: Vec<&str> = line.split('\t').collect();
        assert_eq!(c.len(), 6, "bad row: {line}");
        let prev = out.insert(
            c[0].to_string(),
            Expected {
                script: c[1].to_string(),
                partial: c[3].to_string(),
                no_counts: c[4].to_string(),
                complete: c[5].to_string(),
            },
        );
        assert!(prev.is_none(), "duplicate outpoint {}", c[0]);
    }
    out
}

/// Runs a request and returns outpoint -> level for every classified output.
fn levels(request: &Value) -> BTreeMap<String, String> {
    let req = ReportRequest::from_json(&request.to_string()).unwrap();
    let report = build_report(&req).unwrap();
    let v = serde_json::to_value(&report).unwrap();
    assert_eq!(v["chain"]["evaluated_height"], BLOCK_HEIGHT);
    assert_eq!(v["chain"]["evaluated_block_hash"], BLOCK_HASH);
    report
        .outputs
        .iter()
        .filter_map(|o| {
            let op = o.outpoint.as_ref()?;
            let level = serde_json::to_value(o.level).unwrap();
            Some((
                format!("{}:{}", op.txid, op.vout),
                level.as_str().unwrap().to_string(),
            ))
        })
        .collect()
}

/// Compares the report's levels with one column of the table; returns how many were compared.
fn compare(got: &BTreeMap<String, String>, pick: impl Fn(&Expected) -> &str, run: &str) -> usize {
    let mut errors = Vec::new();
    let mut compared = 0;
    for (op, e) in expected() {
        let want = pick(&e);
        if want == NOT_ESTABLISHED {
            continue;
        }
        compared += 1;
        match got.get(&op) {
            Some(l) if l == want => {}
            other => errors.push(format!(
                "{op} ({}): expected {want}, got {other:?}",
                e.script
            )),
        }
    }
    assert!(errors.is_empty(), "{run}: {errors:#?}");
    compared
}

#[test]
fn partial_history_with_spend_counts_matches_all_103() {
    let got = levels(&request_value());
    assert_eq!(compare(&got, |e| &e.partial, "partial"), 103);
}

#[test]
fn spend_counts_change_no_level() {
    // The transactions alone carry the same disclosures: the counts only add a reason.
    let mut req = request_value();
    let ev = req["evidence"].as_object_mut().unwrap();
    assert!(ev.remove("own_spend_counts").is_some());
    let got = levels(&req);
    assert_eq!(compare(&got, |e| &e.no_counts, "no spend counts"), 103);
    assert_eq!(got, levels(&request_value()));
}

#[test]
fn complete_history_matches_the_95_established_levels() {
    let mut req = request_value();
    req["evidence"]["complete"] = Value::Bool(true);
    let got = levels(&req);
    assert_eq!(compare(&got, |e| &e.complete, "complete"), 95);
    // The 8 left out are hash-committed outputs whose scripts were spent after the block: under
    // `complete: true` Shorguard reads no disclosure in the request, which is all it can do.
    for (op, e) in expected() {
        if e.complete == NOT_ESTABLISHED {
            assert_eq!(got[&op], "EXPOSED_ON_SPEND", "{op}");
        }
    }
}

#[test]
fn a_transaction_missing_a_prevout_script_is_refused() {
    let mut req = request_value();
    let tx = req["raw_txs"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|t| t["prevout_scripts"].as_array().unwrap().len() > 1)
        .unwrap();
    tx["prevout_scripts"].as_array_mut().unwrap().pop();
    let parsed = ReportRequest::from_json(&req.to_string()).unwrap();
    let err = build_report(&parsed).unwrap_err().to_string();
    assert!(err.contains("prevout scripts for"), "{err}");
}

#[test]
fn table_and_request_agree() {
    let table = expected();
    assert_eq!(table.len(), 103);
    let scripts: BTreeSet<&str> = table.values().map(|e| e.script.as_str()).collect();
    assert_eq!(scripts.len(), 40);
    let req = request_value();
    assert_eq!(req["network"], "bitcoin");
    assert_eq!(req["raw_txs"].as_array().unwrap().len(), 127);
    assert_eq!(req["evidence"]["evaluated_height"], BLOCK_HEIGHT);
    assert_eq!(req["evidence"]["evaluated_block_hash"], BLOCK_HASH);
    assert_eq!(req["evidence"]["complete"], false);
    assert_eq!(
        req["evidence"]["own_spend_counts"]
            .as_object()
            .unwrap()
            .len(),
        40
    );
    // Every listed output is an output of the request, whatever the evidence says.
    let got = levels(&req);
    for op in table.keys() {
        assert!(
            got.contains_key(op),
            "{op} is not an output of request.json"
        );
    }
}
