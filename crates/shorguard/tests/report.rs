//! Report tests: SPEC.md section 8 shape, `schema/report-0.1.0.json`, honest `counted` /
//! `not_counted`, and privacy (descriptors never appear in a report).

use std::path::PathBuf;

use serde_json::{json, Value};
use shorguard::{build_report, EvidenceFile, RawTxInput, Report, ReportRequest};

const GENESIS_TX: &str = "01000000010000000000000000000000000000000000000000000000000000000000000000ffffffff4d04ffff001d0104455468652054696d65732030332f4a616e2f32303039204368616e63656c6c6f72206f6e206272696e6b206f66207365636f6e64206261696c6f757420666f722062616e6b73ffffffff0100f2052a01000000434104678afdb0fe5548271967f1a67130b7105cd6a828e03909a67962e0ea1f61deb649f6bc3f4cef38c4f35504e51ec112de5c384df7ba0b8d578a4c702b6bf11d5fac00000000";

const M03_TX: &str = "0200000000010168fac77043659c4360ce5e2e06d55e602650742853c85228eeb4cb0d1592ee660100000000ffffffff021d478c0100000000160014b9b9e752ee281bbd4e1264ac3b3447e2ea08470bbc5300000000000016001475bb5b101d9feb54b699d981ad4f42b83b95484f02483045022100e69746a0265ef28fd70eacf91e8ca4b915a5dc67d18a7b3390cb398d1274f73602200b37ff320d2e733a1fe993782b39f966c5bf99ae307c9a06eab82ec0829d5fc2012103c65f67f2f38ebac0e44e8f0be56f743997527a786787fe7c16bdb0f99c5a9b4f00000000";

// BIP 32 test vector 1, chain m.
const XPUB_M: &str = "xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8";

fn schema() -> Value {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../schema/report-0.1.0.json");
    serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap()
}

/// Minimal validator for the JSON Schema subset the report schema uses.
fn validate(root: &Value, schema: &Value, v: &Value, path: &str, errs: &mut Vec<String>) {
    if let Some(r) = schema["$ref"].as_str() {
        let name = r.trim_start_matches("#/$defs/");
        return validate(root, &root["$defs"][name], v, path, errs);
    }
    if let Some(options) = schema["oneOf"].as_array() {
        let ok = options
            .iter()
            .filter(|s| {
                let mut e = Vec::new();
                validate(root, s, v, path, &mut e);
                e.is_empty()
            })
            .count();
        if ok != 1 {
            errs.push(format!("{path}: matches {ok} oneOf branches"));
        }
        return;
    }
    if let Some(c) = schema.get("const") {
        if c != v {
            errs.push(format!("{path}: expected const {c}, got {v}"));
        }
    }
    if let Some(e) = schema["enum"].as_array() {
        if !e.contains(v) {
            errs.push(format!("{path}: {v} not in enum"));
        }
    }
    let types: Vec<&str> = match &schema["type"] {
        Value::String(s) => vec![s.as_str()],
        Value::Array(a) => a.iter().filter_map(Value::as_str).collect(),
        _ => vec![],
    };
    if !types.is_empty() {
        let ok = types.iter().any(|t| match *t {
            "object" => v.is_object(),
            "array" => v.is_array(),
            "string" => v.is_string(),
            "integer" => v.is_u64() || v.is_i64(),
            "null" => v.is_null(),
            _ => false,
        });
        if !ok {
            errs.push(format!("{path}: {v} is not {types:?}"));
            return;
        }
    }
    if let Some(obj) = v.as_object() {
        for r in schema["required"].as_array().into_iter().flatten() {
            if !obj.contains_key(r.as_str().unwrap()) {
                errs.push(format!("{path}: missing {r}"));
            }
        }
        for (k, val) in obj {
            match schema["properties"].get(k) {
                Some(s) => validate(root, s, val, &format!("{path}.{k}"), errs),
                None if schema["additionalProperties"] == json!(false) => {
                    errs.push(format!("{path}: unexpected field {k}"))
                }
                None => {}
            }
        }
    }
    if let Some(arr) = v.as_array() {
        if let Some(min) = schema["minItems"].as_u64() {
            if (arr.len() as u64) < min {
                errs.push(format!("{path}: fewer than {min} items"));
            }
        }
        for (i, item) in arr.iter().enumerate() {
            if schema.get("items").is_some() {
                validate(root, &schema["items"], item, &format!("{path}[{i}]"), errs);
            }
        }
    }
}

fn check_schema(report: &Report) -> Value {
    let v = serde_json::to_value(report).unwrap();
    let s = schema();
    let mut errs = Vec::new();
    validate(&s, &s, &v, "$", &mut errs);
    assert!(errs.is_empty(), "schema errors: {errs:#?}");
    v
}

#[test]
fn genesis_output_matches_spec_example() {
    let report = build_report(&ReportRequest {
        raw_txs: vec![RawTxInput::Hex(GENESIS_TX.into())],
        ..Default::default()
    })
    .unwrap();
    let v = check_schema(&report);
    // The output entry given in SPEC.md section 8.
    assert_eq!(
        v["outputs"][0],
        json!({
            "outpoint": { "txid": "4a5e1e4baab89f3a32518a88c31bc87f618f76673e2cc77ab2127b7afdeda33b", "vout": 0 },
            "script_pubkey": "4104678afdb0fe5548271967f1a67130b7105cd6a828e03909a67962e0ea1f61deb649f6bc3f4cef38c4f35504e51ec112de5c384df7ba0b8d578a4c702b6bf11d5fac",
            "address": null,
            "output_type": "p2pk",
            "level": "EXPOSED_AT_REST",
            "action_key": "MIGRATE",
            "reasons": ["structural_public_key"],
            "flags": [],
            "value_sat": 5000000000u64
        })
    );
    assert_eq!(
        v["summary"]["by_level"],
        json!({
            "EXPOSED_AT_REST": { "count": 1, "value_sat": 5000000000u64 },
            "EXPOSED_ON_SPEND": { "count": 0, "value_sat": 0 },
            "NOT_EXPOSED": { "count": 0, "value_sat": 0 },
            "UNDETERMINED": { "count": 0, "value_sat": 0 }
        })
    );
    assert_eq!(v["rules"]["bip362_draft_version"], "0.8.0");
    assert_eq!(v["schema_version"], "0.1.0");
    assert_eq!(v["chain"]["network"], "bitcoin");
}

#[test]
fn structural_only_report_is_honest() {
    let report = build_report(&ReportRequest {
        addresses: vec![
            "1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa".into(),
            "bc1pveaamy78cq5hvl74zmfw52fxyjun3lh7lgt44j03ygx02zyk8lesgk06f6".into(),
        ],
        ..Default::default()
    })
    .unwrap();
    let v = check_schema(&report);
    assert_eq!(
        v["sources"],
        json!([{ "kind": "none", "description": "structural classification only" }])
    );
    // Without evidence the P2PKH address is UNDETERMINED, never EXPOSED_ON_SPEND.
    assert_eq!(v["outputs"][0]["level"], "UNDETERMINED");
    assert_eq!(v["outputs"][0]["reasons"], json!(["incomplete_history"]));
    assert_eq!(v["outputs"][1]["level"], "EXPOSED_AT_REST");
    let nc: Vec<&str> = v["not_counted"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s.as_str().unwrap())
        .collect();
    for must in [
        "unconfirmed (mempool) transactions",
        "stale blocks",
        "spends on forks that share Bitcoin's history",
        "extended public keys shared with third parties",
        "key reuse on sidechains or other protocols",
        "spend history, unless a source that provides it was used",
    ] {
        assert!(nc.contains(&must), "not_counted lacks {must}");
    }
    assert!(nc.iter().any(|s| s.contains("index of published keys")));
}

#[test]
fn genesis_key_discloses_its_p2pkh_address() {
    // M01b: the genesis P2PK output publishes the key; 1A1z... is its P2PKH address.
    let report = build_report(&ReportRequest {
        addresses: vec!["1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa".into()],
        raw_txs: vec![RawTxInput::Hex(GENESIS_TX.into())],
        ..Default::default()
    })
    .unwrap();
    let v = check_schema(&report);
    assert_eq!(v["outputs"][0]["level"], "EXPOSED_AT_REST");
    assert_eq!(v["outputs"][0]["reasons"], json!(["derived_disclosure"]));
    assert_eq!(v["sources"][0]["kind"], "raw_transactions");
}

#[test]
fn m03_with_prevouts_from_request_json() {
    let request: ReportRequest = serde_json::from_value(json!({
        "raw_txs": [{
            "hex": M03_TX,
            "prevout_scripts": ["0014b9b9e752ee281bbd4e1264ac3b3447e2ea08470b"]
        }]
    }))
    .unwrap();
    let report = build_report(&request).unwrap();
    let v = check_schema(&report);
    assert_eq!(v["outputs"][0]["level"], "EXPOSED_AT_REST");
    assert_eq!(
        v["outputs"][0]["address"],
        "bc1qhxu7w5hw9qdm6nsjvjkrkdz8ut4qs3ctcvetmq"
    );
    assert_eq!(v["outputs"][0]["value_sat"], 25970461);
    assert_eq!(v["outputs"][1]["level"], "UNDETERMINED");
    assert!(v["sources"][0]["description"]
        .as_str()
        .unwrap()
        .contains("prevout scripts known for 1 of 1"));
}

#[test]
fn complete_evidence_file_gives_exposed_on_spend_and_says_so() {
    let file = EvidenceFile::from_json(
        r#"{
            "description": "test evidence",
            "complete": true,
            "evaluated_height": 979299,
            "own_spend_counts": {"0014b9b9e752ee281bbd4e1264ac3b3447e2ea08470b": 155}
        }"#,
    )
    .unwrap();
    let report = build_report(&ReportRequest {
        addresses: vec![
            "1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa".into(),
            "bc1qhxu7w5hw9qdm6nsjvjkrkdz8ut4qs3ctcvetmq".into(),
        ],
        evidence: Some(file),
        ..Default::default()
    })
    .unwrap();
    let v = check_schema(&report);
    assert_eq!(v["outputs"][0]["level"], "EXPOSED_ON_SPEND");
    assert_eq!(v["outputs"][0]["action_key"], "SWEEP_WHEN_SPENDING");
    assert_eq!(
        v["outputs"][0]["reasons"],
        json!(["complete_history_not_disclosed"])
    );
    assert_eq!(v["outputs"][1]["level"], "EXPOSED_AT_REST");
    assert_eq!(v["outputs"][1]["reasons"], json!(["aggregate_spend_count"]));
    assert_eq!(v["chain"]["evaluated_height"], 979299);
    let counted = v["counted"].to_string();
    assert!(counted.contains("not verified by shorguard"));
    // Off-chain disclosure is still listed as not counted.
    assert!(v["not_counted"].to_string().contains("mempool"));
}

#[test]
fn p2mr_is_flagged_before_activation() {
    let wp = bitcoin::WitnessProgram::new(bitcoin::WitnessVersion::V2, &[0x11; 32]).unwrap();
    let addr = bitcoin::Address::from_witness_program(wp, bitcoin::KnownHrp::Mainnet).to_string();
    let report = build_report(&ReportRequest {
        addresses: vec![addr],
        ..Default::default()
    })
    .unwrap();
    let v = check_schema(&report);
    assert_eq!(v["outputs"][0]["output_type"], "p2mr");
    assert_eq!(v["outputs"][0]["level"], "UNDETERMINED");
    assert_eq!(v["outputs"][0]["flags"], json!(["p2mr_pre_activation"]));
}

#[test]
fn descriptors_never_appear_in_report_or_debug() {
    let request = ReportRequest {
        descriptors: vec![XPUB_M.into(), format!("wpkh({XPUB_M}/0/*)")],
        descriptor_range: Some(5),
        ..Default::default()
    };
    let report = build_report(&request).unwrap();
    let json = report.to_json_pretty();
    check_schema(&report);
    assert_eq!(report.outputs.len(), 10 + 5);
    assert!(!json.contains("xpub"));
    assert!(!json.contains(&XPUB_M[4..20]));
    assert!(!format!("{request:?}").contains(&XPUB_M[4..20]));
}

#[test]
fn bad_inputs_are_errors() {
    for req in [
        ReportRequest {
            addresses: vec!["nope".into()],
            ..Default::default()
        },
        ReportRequest {
            raw_txs: vec![RawTxInput::Hex("00".into())],
            ..Default::default()
        },
        ReportRequest {
            descriptors: vec!["wpkh(".into()],
            ..Default::default()
        },
    ] {
        assert!(build_report(&req).is_err());
    }
    assert!(serde_json::from_value::<ReportRequest>(json!({"adresses": []})).is_err());
}

#[test]
fn request_from_json() {
    let req = ReportRequest::from_json(
        &json!({
            "network": "testnet",
            "addresses": ["tb1qw508d6qejxtdg4y5r3zarvary0c5xw7kxpjzsx"],
            "descriptor_range": 3,
            "raw_txs": [GENESIS_TX, {"hex": M03_TX, "prevout_scripts": [null]}],
            "evidence": {"own_spend_counts": {"0014ABCD": 1}}
        })
        .to_string(),
    )
    .unwrap();
    assert_eq!(req.network, shorguard::Network::Testnet);
    assert_eq!(req.descriptor_range, Some(3));
    assert_eq!(req.raw_txs.len(), 2);
    // Evidence goes through EvidenceFile::from_json, which normalizes hex keys.
    let ev = req.evidence.unwrap();
    assert_eq!(ev.own_spend_counts.get("0014abcd"), Some(&1));

    assert_eq!(
        ReportRequest::from_json("{}").unwrap(),
        ReportRequest::default()
    );
    for bad in [
        "",
        "not json",
        "[]",
        r#"{"adresses": []}"#,
        r#"{"evidence": {"published_keys": ["zz"]}}"#,
    ] {
        assert!(ReportRequest::from_json(bad).is_err(), "{bad}");
    }
}
