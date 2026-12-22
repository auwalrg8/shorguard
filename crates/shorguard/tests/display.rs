//! Optional wallet-UX display mapping (Bitcoin Design "Quantum-ready wallet" guide): per-output
//! display levels, alignment with the unchanged BIP-362 report, and fail-closed behaviour.

use bitcoin::consensus::encode::serialize_hex;
use bitcoin::hashes::{hash160, sha256, Hash};
use bitcoin::{absolute, transaction, Amount, ScriptBuf, Transaction, TxIn, TxOut, Witness};
use serde_json::{json, Value};
use shorguard::{
    build_display, build_report, DisplayLevel, DisplayReport, ExposureLevel, OutputType,
    RawTxInput, ReportRequest, RevealedLeaf, DISPLAY_DISCLAIMER, TAPROOT_NOTE,
};

const GENESIS_TX: &str = "01000000010000000000000000000000000000000000000000000000000000000000000000ffffffff4d04ffff001d0104455468652054696d65732030332f4a616e2f32303039204368616e63656c6c6f72206f6e206272696e6b206f66207365636f6e64206261696c6f757420666f722062616e6b73ffffffff0100f2052a01000000434104678afdb0fe5548271967f1a67130b7105cd6a828e03909a67962e0ea1f61deb649f6bc3f4cef38c4f35504e51ec112de5c384df7ba0b8d578a4c702b6bf11d5fac00000000";
const GENESIS_KEY: &str = "04678afdb0fe5548271967f1a67130b7105cd6a828e03909a67962e0ea1f61deb649f6bc3f4cef38c4f35504e51ec112de5c384df7ba0b8d578a4c702b6bf11d5f";
const GENESIS_P2PKH: &str = "1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa";
/// Generator point G, compressed.
const K: &str = "0279be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798";
/// 2G, compressed: a key no other fixture publishes.
const K2: &str = "02c6047f9441ed7d6d3045406e95c07cd85c778e4b8cef3ca7abac09b95c709ee5";

fn h(s: &str) -> Vec<u8> {
    hex::decode(s).unwrap()
}

fn key() -> Vec<u8> {
    h(K)
}

fn p2pk(k: &[u8]) -> Vec<u8> {
    let mut s = vec![k.len() as u8];
    s.extend(k);
    s.push(0xac);
    s
}

fn p2ms(k: &[u8]) -> Vec<u8> {
    let mut s = vec![0x51, k.len() as u8];
    s.extend(k);
    s.extend([0x51, 0xae]);
    s
}

fn p2pkh(k: &[u8]) -> Vec<u8> {
    let mut s = vec![0x76, 0xa9, 0x14];
    s.extend(hash160::Hash::hash(k).to_byte_array());
    s.extend([0x88, 0xac]);
    s
}

fn p2wpkh(k: &[u8]) -> Vec<u8> {
    let mut s = vec![0x00, 0x14];
    s.extend(hash160::Hash::hash(k).to_byte_array());
    s
}

fn p2sh(redeem: &[u8]) -> Vec<u8> {
    let mut s = vec![0xa9, 0x14];
    s.extend(hash160::Hash::hash(redeem).to_byte_array());
    s.push(0x87);
    s
}

fn p2wsh(witness_script: &[u8]) -> Vec<u8> {
    let mut s = vec![0x00, 0x20];
    s.extend(sha256::Hash::hash(witness_script).to_byte_array());
    s
}

fn p2tr(program: &[u8]) -> Vec<u8> {
    let mut s = vec![0x51, 0x20];
    s.extend(program);
    s
}

/// A transaction with one (non-coinbase) input and the given outputs, as hex.
fn tx_hex(seed: u8, outputs: &[Vec<u8>]) -> String {
    let tx = Transaction {
        version: transaction::Version::TWO,
        lock_time: absolute::LockTime::ZERO,
        input: vec![TxIn {
            previous_output: bitcoin::OutPoint {
                txid: bitcoin::Txid::from_byte_array([seed; 32]),
                vout: 0,
            },
            witness: Witness::new(),
            ..TxIn::default()
        }],
        output: outputs
            .iter()
            .map(|s| TxOut {
                value: Amount::from_sat(1_000),
                script_pubkey: ScriptBuf::from_bytes(s.clone()),
            })
            .collect(),
    };
    serialize_hex(&tx)
}

fn request(v: Value) -> ReportRequest {
    ReportRequest::from_json(&v.to_string()).unwrap()
}

fn display(v: Value) -> DisplayReport {
    let req = request(v);
    let d = build_display(&req).unwrap();
    // The display report always aligns with the unchanged report.
    let report = build_report(&req).unwrap();
    assert_eq!(d.outputs.len(), report.outputs.len());
    for (i, (o, r)) in d.outputs.iter().zip(&report.outputs).enumerate() {
        assert_eq!(o.index, i);
        assert_eq!(o.script_pubkey, r.script_pubkey);
        assert_eq!(o.output_type, r.output_type);
        assert_eq!(o.level, r.level);
        assert_eq!(o.outpoint, r.outpoint);
        assert_eq!(o.address, r.address);
        assert_eq!(o.label, o.display_level.label());
        assert_eq!(o.note, o.display_level.note());
        assert_eq!(
            o.taproot_spent_or_reused.is_some(),
            o.output_type == OutputType::P2tr
        );
    }
    d
}

/// Display level of the outputs of one supplied transaction with the given scripts.
fn levels_of(
    outputs: &[Vec<u8>],
    evidence: Value,
) -> Vec<(OutputType, ExposureLevel, DisplayLevel)> {
    display(json!({"raw_txs": [tx_hex(1, outputs)], "evidence": evidence}))
        .outputs
        .iter()
        .map(|o| (o.output_type, o.level, o.display_level))
        .collect()
}

use DisplayLevel as D;
use ExposureLevel as L;
use OutputType as T;

#[test]
fn p2pk_and_bare_multisig_need_attention() {
    let d = display(json!({"raw_txs": [GENESIS_TX]}));
    assert_eq!(d.outputs[0].output_type, T::P2pk);
    assert_eq!(d.outputs[0].display_level, D::NeedsAttention);
    assert_eq!(d.outputs[0].label, "Needs attention");

    let got = levels_of(&[p2pk(&key()), p2ms(&key())], json!({}));
    assert_eq!(
        got,
        vec![
            (T::P2pk, L::ExposedAtRest, D::NeedsAttention),
            (T::P2ms, L::ExposedAtRest, D::NeedsAttention),
        ]
    );
}

#[test]
fn unspent_taproot_is_informational() {
    let tr = p2tr(&key()[1..]);
    // As an output of a supplied transaction: its key is added to published_keys by the
    // extraction, but that is not a spend.
    let d = display(json!({"raw_txs": [tx_hex(1, std::slice::from_ref(&tr))]}));
    let o = &d.outputs[0];
    assert_eq!(
        (o.output_type, o.level, o.display_level),
        (T::P2tr, L::ExposedAtRest, D::Informational)
    );
    assert_eq!(o.taproot_spent_or_reused, Some(false));
    assert_eq!(o.label, "Informational");
    assert_eq!(o.note, TAPROOT_NOTE);
    assert!(o.note.contains("nothing you need to do right now"));

    // Same with complete history and a zero count.
    let got = levels_of(
        std::slice::from_ref(&tr),
        json!({"complete": true, "own_spend_counts": {hex::encode(&tr): 0}}),
    );
    assert_eq!(got[0].2, D::Informational);
}

#[test]
fn taproot_spent_per_own_spend_count_needs_attention() {
    let tr = p2tr(&key()[1..]);
    let d = display(json!({
        "raw_txs": [tx_hex(1, std::slice::from_ref(&tr))],
        "evidence": {"own_spend_counts": {hex::encode(&tr): 2}}
    }));
    assert_eq!(d.outputs[0].display_level, D::NeedsAttention);
    assert_eq!(d.outputs[0].taproot_spent_or_reused, Some(true));
}

#[test]
fn taproot_spent_by_supplied_raw_tx_needs_attention() {
    let tr = p2tr(&key()[1..]);
    // The P2TR is an output of tx A; tx B spends it with an explicit prevout script.
    let spender = tx_hex(2, &[p2wpkh(&key())]);
    let d = display(json!({
        "raw_txs": [
            tx_hex(1, std::slice::from_ref(&tr)),
            {"hex": spender, "prevout_scripts": [hex::encode(&tr)]}
        ]
    }));
    assert_eq!(d.outputs[0].output_type, T::P2tr);
    assert_eq!(d.outputs[0].display_level, D::NeedsAttention);
    assert_eq!(d.outputs[0].taproot_spent_or_reused, Some(true));

    // Prevout found among the supplied transactions instead of given explicitly.
    let a = tx_hex(1, std::slice::from_ref(&tr));
    let txid = bitcoin::consensus::encode::deserialize_hex::<Transaction>(&a)
        .unwrap()
        .compute_txid();
    let b = Transaction {
        version: transaction::Version::TWO,
        lock_time: absolute::LockTime::ZERO,
        input: vec![TxIn {
            previous_output: bitcoin::OutPoint { txid, vout: 0 },
            ..TxIn::default()
        }],
        output: vec![TxOut {
            value: Amount::from_sat(500),
            script_pubkey: ScriptBuf::from_bytes(p2wpkh(&key())),
        }],
    };
    let d = display(json!({"raw_txs": [a, serialize_hex(&b)]}));
    assert_eq!(d.outputs[0].display_level, D::NeedsAttention);

    // An unrelated spend does not count.
    let d = display(json!({
        "raw_txs": [
            tx_hex(1, &[tr]),
            {"hex": tx_hex(3, &[]), "prevout_scripts": [hex::encode(p2wpkh(&key()))]}
        ]
    }));
    assert_eq!(d.outputs[0].display_level, D::Informational);
}

#[test]
fn taproot_disclosed_by_revealed_leaf_needs_attention() {
    // Find a leaf whose leaf hash is a valid x-only key, so that a P2TR with that witness
    // program is EXPOSED_AT_REST (valid key) and matched by the revealed leaf.
    let (leaf, program) = (0u8..=255)
        .find_map(|b| {
            let leaf = RevealedLeaf::new(0xc0, vec![0x01, b, 0x75, 0x51], vec![]).unwrap();
            let program = leaf.leaf_hashes()[0];
            bitcoin::XOnlyPublicKey::from_slice(&program)
                .is_ok()
                .then_some((leaf, program))
        })
        .expect("some leaf hash is a valid x-only key");
    let tr = p2tr(&program);
    let leaf_json = serde_json::to_value(&leaf).unwrap();
    let got = levels_of(
        std::slice::from_ref(&tr),
        json!({"revealed_leaves": [leaf_json]}),
    );
    assert_eq!(got, vec![(T::P2tr, L::ExposedAtRest, D::NeedsAttention)]);
    // Without the leaf: Informational.
    assert_eq!(levels_of(&[tr], json!({}))[0].2, D::Informational);
}

#[test]
fn hash_committed_with_complete_history_unspent_is_none() {
    let redeem = vec![0x51];
    let got = levels_of(
        &[p2wpkh(&key()), p2pkh(&key()), p2sh(&redeem), p2wsh(&redeem)],
        json!({"complete": true}),
    );
    for (t, l, d) in &got {
        assert_eq!((*l, *d), (L::ExposedOnSpend, D::None), "{t:?}");
    }
    let d = display(json!({"addresses": [GENESIS_P2PKH], "evidence": {"complete": true}}));
    assert_eq!(d.outputs[0].display_level, D::None);
    assert_eq!(d.outputs[0].label, "None");
}

#[test]
fn hash_committed_spent_or_reused_needs_attention() {
    // Key published by an earlier spend (genesis key as evidence).
    let d = display(json!({
        "addresses": [GENESIS_P2PKH],
        "evidence": {"published_keys": [GENESIS_KEY]}
    }));
    assert_eq!(
        (d.outputs[0].level, d.outputs[0].display_level),
        (L::ExposedAtRest, D::NeedsAttention)
    );
    // Positive spend count of the exact scriptPubKey.
    let w = p2wpkh(&key());
    let got = levels_of(
        &[w.clone(), p2pkh(&key())],
        json!({"own_spend_counts": {hex::encode(&w): 1}, "published_keys": []}),
    );
    assert_eq!(got[0], (T::P2wpkh, L::ExposedAtRest, D::NeedsAttention));
    // Key reuse: the same key pushed by a revealed script discloses the P2PKH.
    let got = levels_of(&[p2pkh(&key())], json!({"published_keys": [K]}));
    assert_eq!(got[0].2, D::NeedsAttention);
}

#[test]
fn hash_committed_without_complete_history_is_undetermined() {
    let w = p2wpkh(&key());
    for ev in [
        json!({}),
        json!({"own_spend_counts": {hex::encode(&w): 0}}),
        json!({"complete": false}),
    ] {
        let got = levels_of(&[w.clone(), p2pkh(&key())], ev);
        for (_, l, d) in got {
            assert_eq!((l, d), (L::Undetermined, D::Undetermined));
        }
    }
    let d = display(json!({"addresses": [GENESIS_P2PKH]}));
    assert_eq!(d.outputs[0].display_level, D::Undetermined);
    assert_eq!(d.outputs[0].label, "Undetermined");
}

#[test]
fn invalid_keys_and_unknown_types_are_undetermined() {
    let mut bad_key = vec![0x02];
    bad_key.extend([0xff; 32]);
    let got = levels_of(
        &[
            p2pk(&bad_key),
            p2tr(&[0xff; 32]),
            vec![0x00, 0x00, 0xae],       // 0-of-0 bare multisig: no key
            vec![0x6a, 0x01, 0x01],       // OP_RETURN
            vec![0x51, 0x02, 0x4e, 0x73], // P2A: unknown
            vec![0x51],                   // OP_TRUE: unknown
        ],
        json!({"complete": true, "published_keys": [K]}),
    );
    for (t, l, d) in got {
        assert_eq!((l, d), (L::Undetermined, D::Undetermined), "{t:?}");
    }
}

#[test]
fn summary_labels_and_credit() {
    let tr = p2tr(&key()[1..]);
    let d = display(json!({
        "addresses": [GENESIS_P2PKH],
        "raw_txs": [GENESIS_TX, tx_hex(1, &[tr, p2wpkh(&h(K2))])],
        "evidence": {"complete": true}
    }));
    // P2PKH of the genesis key: the genesis P2PK output publishes it. The P2WPKH uses another
    // key than the P2TR output (which publishes G).
    let codes: Vec<D> = d.outputs.iter().map(|o| o.display_level).collect();
    assert_eq!(
        codes,
        vec![
            D::NeedsAttention,
            D::NeedsAttention,
            D::Informational,
            D::None
        ]
    );
    let v = serde_json::to_value(&d).unwrap();
    assert_eq!(
        v["summary"],
        json!({"NEEDS_ATTENTION": 2, "INFORMATIONAL": 1, "NONE": 1, "UNDETERMINED": 0})
    );
    assert_eq!(v["outputs"][2]["display_level"], "INFORMATIONAL");
    assert_eq!(v["outputs"][3]["taproot_spent_or_reused"], Value::Null);
    assert_eq!(v["labels"]["NEEDS_ATTENTION"]["label"], "Needs attention");
    let mut keys: Vec<&String> = v["labels"].as_object().unwrap().keys().collect();
    keys.sort();
    assert_eq!(
        keys,
        vec!["INFORMATIONAL", "NEEDS_ATTENTION", "NONE", "UNDETERMINED"]
    );
    assert!(v["source"].as_str().unwrap().contains("Bitcoin Design"));
    assert!(v["source"]
        .as_str()
        .unwrap()
        .contains("Quantum-ready wallet"));
    assert_eq!(v["disclaimer"], DISPLAY_DISCLAIMER);
    assert!(DISPLAY_DISCLAIMER.contains("not BIP-362 levels and not a risk score"));
    assert_eq!(v["tool_version"], shorguard::VERSION);
}

#[test]
fn report_json_is_unchanged_by_the_display_mapping() {
    // The report has no display field, and the display run does not alter it.
    let req = request(json!({
        "addresses": [GENESIS_P2PKH],
        "raw_txs": [GENESIS_TX, RawTxInput::Hex(tx_hex(1, &[p2tr(&key()[1..])]))],
    }));
    let before = build_report(&req).unwrap().to_json_pretty();
    build_display(&req).unwrap();
    assert_eq!(build_report(&req).unwrap().to_json_pretty(), before);
    let v: Value = serde_json::from_str(&before).unwrap();
    for o in v["outputs"].as_array().unwrap() {
        assert!(o.get("display_level").is_none());
        assert!(o.get("label").is_none());
    }
    assert!(v.get("display").is_none());
}

#[test]
fn errors_match_build_report() {
    let req = request(json!({"raw_txs": ["00"]}));
    assert_eq!(
        build_display(&req).unwrap_err(),
        build_report(&req).unwrap_err()
    );
}
