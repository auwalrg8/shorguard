//! Tests of the functions flutter_rust_bridge exposes to Dart: valid requests, errors and the
//! version.

use serde_json::{json, Value};
use shorguard_dart::api::{classify_json, core_version};

const GENESIS_TX: &str = "01000000010000000000000000000000000000000000000000000000000000000000000000ffffffff4d04ffff001d0104455468652054696d65732030332f4a616e2f32303039204368616e63656c6c6f72206f6e206272696e6b206f66207365636f6e64206261696c6f757420666f722062616e6b73ffffffff0100f2052a01000000434104678afdb0fe5548271967f1a67130b7105cd6a828e03909a67962e0ea1f61deb649f6bc3f4cef38c4f35504e51ec112de5c384df7ba0b8d578a4c702b6bf11d5fac00000000";
const GENESIS_KEY: &str = "04678afdb0fe5548271967f1a67130b7105cd6a828e03909a67962e0ea1f61deb649f6bc3f4cef38c4f35504e51ec112de5c384df7ba0b8d578a4c702b6bf11d5f";
const GENESIS_P2PKH: &str = "1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa";
// BIP 32 test vector 1, chain m.
const XPUB_M: &str = "xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8";
const XPRV_M: &str = "xprv9s21ZrQH143K3QTDL4LXw2F7HEK3wJUD2nW2nRk4stbPy6cq3jPPqjiChkVvvNKmPGJxWUtg6LnF5kejMRNNU3TGtRBeJgk33yuGBxrMPHi";

fn report(request: Value) -> Value {
    serde_json::from_str(&classify_json(request.to_string()).unwrap()).unwrap()
}

#[test]
fn version_matches_core_and_report() {
    assert_eq!(core_version(), shorguard::VERSION);
    assert_eq!(core_version(), env!("CARGO_PKG_VERSION"));
    let r = report(json!({}));
    assert_eq!(r["tool"]["version"], core_version());
    assert_eq!(r["schema_version"], shorguard::REPORT_SCHEMA_VERSION);
}

#[test]
fn reexports_are_the_api() {
    assert_eq!(shorguard_dart::core_version(), core_version());
    assert_eq!(
        shorguard_dart::classify_json("{}".into()),
        classify_json("{}".into())
    );
}

#[test]
fn valid_requests() {
    // Empty request: a valid report with no outputs.
    let r = report(json!({}));
    assert_eq!(r["outputs"], json!([]));

    let r = report(json!({"raw_txs": [GENESIS_TX]}));
    assert_eq!(r["outputs"][0]["output_type"], "p2pk");
    assert_eq!(r["outputs"][0]["level"], "EXPOSED_AT_REST");
    assert_eq!(r["outputs"][0]["action_key"], "MIGRATE");

    let r = report(json!({"addresses": [GENESIS_P2PKH]}));
    assert_eq!(r["outputs"][0]["level"], "UNDETERMINED");

    let r = report(json!({
        "addresses": [GENESIS_P2PKH],
        "evidence": {"published_keys": [GENESIS_KEY]}
    }));
    assert_eq!(r["outputs"][0]["level"], "EXPOSED_AT_REST");
    assert_eq!(r["summary"]["by_level"]["EXPOSED_AT_REST"]["count"], 1);

    // Descriptors are derived locally and never written to the report.
    let r = report(json!({"descriptors": [XPUB_M], "descriptor_range": 3}));
    assert_eq!(r["outputs"].as_array().unwrap().len(), 6);
    assert!(!r.to_string().contains(&XPUB_M[4..20]));
}

#[test]
fn same_report_as_core() {
    let request = json!({"addresses": [GENESIS_P2PKH], "raw_txs": [GENESIS_TX]}).to_string();
    let core = shorguard::build_report(&shorguard::ReportRequest::from_json(&request).unwrap())
        .unwrap()
        .to_json_pretty();
    assert_eq!(classify_json(request).unwrap(), core);
}

#[test]
fn invalid_json_is_an_error() {
    for bad in ["", "not json", "{", "[]", "null", "42"] {
        let e = classify_json(bad.into()).unwrap_err();
        assert!(e.contains("request"), "{bad}: {e}");
    }
}

#[test]
fn invalid_requests_are_errors() {
    for bad in [
        json!({"adresses": []}),
        json!({"network": "mainnet"}),
        json!({"addresses": ["nope"]}),
        json!({"raw_txs": ["00"]}),
        json!({"descriptors": ["wpkh("]}),
        json!({"evidence": {"published_keys": ["zz"]}}),
        json!({"evidence": {"unknown": 1}}),
    ] {
        assert!(classify_json(bad.to_string()).is_err(), "{bad}");
    }
}

#[test]
fn private_keys_are_refused_and_not_echoed() {
    let e = classify_json(json!({"descriptors": [format!("wpkh({XPRV_M}/0/*)")]}).to_string())
        .unwrap_err();
    assert!(!e.contains(&XPRV_M[4..20]), "{e}");
}
