//! JSON-in / JSON-out tests for the browser bindings, run natively (`cargo test`). The same
//! functions are exported to JavaScript on wasm32.

use serde_json::{json, Value};
use shorguard_wasm::{classify_json, core_version, display_json, request_from_text};

const GENESIS_TX: &str = "01000000010000000000000000000000000000000000000000000000000000000000000000ffffffff4d04ffff001d0104455468652054696d65732030332f4a616e2f32303039204368616e63656c6c6f72206f6e206272696e6b206f66207365636f6e64206261696c6f757420666f722062616e6b73ffffffff0100f2052a01000000434104678afdb0fe5548271967f1a67130b7105cd6a828e03909a67962e0ea1f61deb649f6bc3f4cef38c4f35504e51ec112de5c384df7ba0b8d578a4c702b6bf11d5fac00000000";
const GENESIS_KEY: &str = "04678afdb0fe5548271967f1a67130b7105cd6a828e03909a67962e0ea1f61deb649f6bc3f4cef38c4f35504e51ec112de5c384df7ba0b8d578a4c702b6bf11d5f";
const GENESIS_P2PKH: &str = "1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa";
// BIP 32 test vector 1, chain m.
const XPUB_M: &str = "xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8";
const XPRV_M: &str = "xprv9s21ZrQH143K3QTDL4LXw2F7HEK3wJUD2nW2nRk4stbPy6cq3jPPqjiChkVvvNKmPGJxWUtg6LnF5kejMRNNU3TGtRBeJgk33yuGBxrMPHi";

fn report(request: Value) -> Value {
    serde_json::from_str(&classify_json(&request.to_string()).unwrap()).unwrap()
}

#[test]
fn version_matches_core() {
    assert_eq!(core_version(), shorguard::VERSION);
    assert_eq!(core_version(), env!("CARGO_PKG_VERSION"));
}

#[test]
fn classify_json_matches_core_report() {
    let request = json!({"addresses": [GENESIS_P2PKH], "raw_txs": [GENESIS_TX]});
    let out = classify_json(&request.to_string()).unwrap();
    let core = shorguard::build_report(
        &shorguard::ReportRequest::from_json(&request.to_string()).unwrap(),
    )
    .unwrap()
    .to_json_pretty();
    assert_eq!(out, core);
}

#[test]
fn levels() {
    // The genesis coinbase output is P2PK: the key sits in the scriptPubKey.
    let r = report(json!({"raw_txs": [GENESIS_TX]}));
    assert_eq!(r["outputs"][0]["level"], "EXPOSED_AT_REST");
    assert_eq!(r["outputs"][0]["output_type"], "p2pk");

    // P2PKH with no evidence: UNDETERMINED, never assumed EXPOSED_ON_SPEND.
    let r = report(json!({"addresses": [GENESIS_P2PKH]}));
    assert_eq!(r["outputs"][0]["level"], "UNDETERMINED");

    // With the genesis key as evidence, the P2PKH of that key is disclosed.
    let r = report(json!({
        "addresses": [GENESIS_P2PKH],
        "evidence": {"published_keys": [GENESIS_KEY]}
    }));
    assert_eq!(r["outputs"][0]["level"], "EXPOSED_AT_REST");
}

fn display(request: Value) -> Value {
    serde_json::from_str(&display_json(&request.to_string()).unwrap()).unwrap()
}

#[test]
fn display_json_matches_core_and_aligns_with_report() {
    let request = json!({
        "addresses": [GENESIS_P2PKH],
        "descriptors": [format!("tr({XPUB_M}/0/*)")],
        "descriptor_range": 1,
        "raw_txs": [GENESIS_TX]
    });
    let out = display_json(&request.to_string()).unwrap();
    let core = shorguard::build_display(
        &shorguard::ReportRequest::from_json(&request.to_string()).unwrap(),
    )
    .unwrap()
    .to_json_pretty();
    assert_eq!(out, core);

    let d: Value = serde_json::from_str(&out).unwrap();
    let r = report(request);
    let (d_out, r_out) = (
        d["outputs"].as_array().unwrap(),
        r["outputs"].as_array().unwrap(),
    );
    assert_eq!(d_out.len(), r_out.len());
    for (i, (a, b)) in d_out.iter().zip(r_out).enumerate() {
        assert_eq!(a["index"], i);
        assert_eq!(a["script_pubkey"], b["script_pubkey"]);
        assert_eq!(a["output_type"], b["output_type"]);
        assert_eq!(a["level"], b["level"]);
    }
    // The report is unchanged: no display fields.
    assert!(r_out.iter().all(|o| o.get("display_level").is_none()));
    assert!(d["disclaimer"]
        .as_str()
        .unwrap()
        .contains("not a risk score"));
    assert!(d["source"].as_str().unwrap().contains("Bitcoin Design"));
}

#[test]
fn display_levels() {
    // P2PKH without history: Undetermined, never None.
    let d = display(json!({"addresses": [GENESIS_P2PKH]}));
    assert_eq!(d["outputs"][0]["display_level"], "UNDETERMINED");
    assert_eq!(d["outputs"][0]["label"], "Undetermined");
    // Complete history, nothing disclosed: None.
    let d = display(json!({"addresses": [GENESIS_P2PKH], "evidence": {"complete": true}}));
    assert_eq!(d["outputs"][0]["level"], "EXPOSED_ON_SPEND");
    assert_eq!(d["outputs"][0]["display_level"], "NONE");
    // Genesis P2PK: Needs attention; the P2PKH of the same key too.
    let d = display(json!({"addresses": [GENESIS_P2PKH], "raw_txs": [GENESIS_TX]}));
    assert_eq!(d["outputs"][0]["display_level"], "NEEDS_ATTENTION");
    assert_eq!(d["outputs"][1]["display_level"], "NEEDS_ATTENTION");
    assert_eq!(d["outputs"][1]["label"], "Needs attention");
    // Unspent Taproot: Informational with the neutral note; spent: Needs attention.
    let request = json!({"descriptors": [format!("tr({XPUB_M}/0/*)")], "descriptor_range": 1});
    let d = display(request.clone());
    let o = &d["outputs"][0];
    assert_eq!(o["output_type"], "p2tr");
    assert_eq!(o["level"], "EXPOSED_AT_REST");
    assert_eq!(o["display_level"], "INFORMATIONAL");
    assert_eq!(o["taproot_spent_or_reused"], false);
    assert!(o["note"]
        .as_str()
        .unwrap()
        .contains("nothing you need to do"));
    let spk = o["script_pubkey"].as_str().unwrap().to_string();
    let mut spent = request;
    spent["evidence"] = json!({"own_spend_counts": {spk: 1}});
    let d = display(spent);
    assert_eq!(d["outputs"][0]["display_level"], "NEEDS_ATTENTION");
    assert_eq!(d["outputs"][0]["taproot_spent_or_reused"], true);
    assert_eq!(d["summary"]["NEEDS_ATTENTION"], 1);
    assert_eq!(d["summary"]["INFORMATIONAL"], 0);
}

#[test]
fn display_errors_are_messages() {
    for bad in ["", "[]", r#"{"raw_txs": ["00"]}"#] {
        assert!(!display_json(bad).unwrap_err().is_empty(), "{bad}");
    }
    let e = display_json(&json!({"descriptors": [format!("wpkh({XPRV_M}/0/*)")]}).to_string())
        .unwrap_err();
    assert!(!e.contains(&XPRV_M[4..20]), "{e}");
}

#[test]
fn errors_are_messages() {
    for bad in [
        "".to_string(),
        "not json".to_string(),
        "[]".to_string(),
        json!({"adresses": []}).to_string(),
        json!({"addresses": ["nope"]}).to_string(),
        json!({"raw_txs": ["00"]}).to_string(),
        json!({"evidence": {"published_keys": ["zz"]}}).to_string(),
    ] {
        let e = classify_json(&bad).unwrap_err();
        assert!(!e.is_empty(), "{bad}");
    }
}

#[test]
fn private_keys_are_refused_and_not_echoed() {
    let e = classify_json(&json!({"descriptors": [format!("wpkh({XPRV_M}/0/*)")]}).to_string())
        .unwrap_err();
    assert!(!e.contains(&XPRV_M[4..20]), "{e}");
    let e = request_from_text(XPRV_M, "bitcoin", None)
        .and_then(|r| classify_json(&r))
        .unwrap_err();
    assert!(!e.contains(&XPRV_M[4..20]), "{e}");
}

#[test]
fn text_detection() {
    let text =
        format!("# a comment\n\n{GENESIS_P2PKH}\n{XPUB_M}\nwpkh({XPUB_M}/0/*)\n{GENESIS_TX}\n");
    let req: Value =
        serde_json::from_str(&request_from_text(&text, "bitcoin", Some(2)).unwrap()).unwrap();
    assert_eq!(req["network"], "bitcoin");
    assert_eq!(req["descriptor_range"], 2);
    assert_eq!(req["addresses"], json!([GENESIS_P2PKH]));
    assert_eq!(req["descriptors"].as_array().unwrap().len(), 2);
    assert_eq!(req["raw_txs"], json!([GENESIS_TX]));

    // The request feeds straight into classify_json: 1 address, xpub (2 chains x 2) + wpkh (2),
    // 1 coinbase output.
    let r = report(req);
    assert_eq!(r["outputs"].as_array().unwrap().len(), 1 + 4 + 2 + 1);
    // Descriptors never appear in the report.
    assert!(!r.to_string().contains(&XPUB_M[4..20]));
}

#[test]
fn text_errors_name_the_line_not_the_content() {
    let cases = [
        ("bc1q... and more", "line 1"),
        ("\n\nhttps://example.com/addr", "line 3"),
        (
            "4a5e1e4baab89f3a32518a88c31bc87f618f76673e2cc77ab2127b7afdeda33b:0",
            "line 1",
        ),
        ("secretword", "line 1"),
    ];
    for (text, label) in cases {
        let e = request_from_text(text, "bitcoin", None).unwrap_err();
        assert!(e.starts_with(label), "{e}");
        assert!(
            !e.contains("secretword") && !e.contains("example.com"),
            "{e}"
        );
    }
    assert!(request_from_text("# only a comment\n", "bitcoin", None).is_err());
    assert!(request_from_text(GENESIS_P2PKH, "mainnet", None).is_err());
    // A mainnet address on testnet points at the network setting.
    let e = request_from_text(GENESIS_P2PKH, "testnet", None).unwrap_err();
    assert!(e.contains("network"), "{e}");
}
