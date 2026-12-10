//! Integration tests for the `shorguard` binary: input modes, exit codes, JSON output and errors.
//! Inputs are real mainnet cases from `vectors/mainnet_cases.json`.

mod common;

use common::*;
use serde_json::json;
use shorguard::{build_report, RawTxInput, ReportRequest};

const GENESIS_P2PKH: &str = "1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa";
const REUSED_P2WPKH: &str = "bc1qhxu7w5hw9qdm6nsjvjkrkdz8ut4qs3ctcvetmq";
const REUSED_P2WPKH_SCRIPT: &str = "0014b9b9e752ee281bbd4e1264ac3b3447e2ea08470b";
const P2TR: &str = "bc1pveaamy78cq5hvl74zmfw52fxyjun3lh7lgt44j03ygx02zyk8lesgk06f6";
const GENESIS_TXID: &str = "4a5e1e4baab89f3a32518a88c31bc87f618f76673e2cc77ab2127b7afdeda33b";
// BIP 32 test vector 1, chain m (public test data).
const XPUB_M: &str = "xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8";
const CLOSING: &str =
    "Exposure levels, not a risk score. Quantum computers cannot break Bitcoin today.";

fn genesis_hex() -> String {
    mainnet_hex("genesis_coinbase_4a5e1e4b.hex")
}

/// Text output: header, closing line, and every line within 100 columns.
fn assert_text_report(out: &str) {
    assert!(
        out.starts_with(&format!("shorguard {}", shorguard::VERSION)),
        "{out}"
    );
    assert!(
        out.contains("BIP-362 draft v0.8.0 (draft, not published"),
        "{out}"
    );
    assert!(out.contains("What was counted:"));
    assert!(out.contains("What was not counted:"));
    assert!(out.contains("Summary by level:"));
    assert_eq!(out.lines().last(), Some(CLOSING));
    for l in out.lines() {
        assert!(l.chars().count() <= 100, "line too long: {l}");
    }
    assert!(
        !out.contains('\x1b'),
        "no colour codes when stdout is not a terminal"
    );
}

// ---- help and version ----

#[test]
fn version() {
    let o = run(&["--version"], None);
    assert_eq!(code(&o), 0);
    assert_eq!(stdout(&o), format!("shorguard {}\n", shorguard::VERSION));
}

#[test]
fn help() {
    let o = run(&["--help"], None);
    assert_eq!(code(&o), 0);
    let h = stdout(&o);
    assert!(h.contains("check"), "{h}");
    assert!(h.contains("Offline: no network access"), "{h}");
    assert!(h.contains("Exit codes:"));

    let o = run(&["check", "--help"], None);
    assert_eq!(code(&o), 0);
    let h = stdout(&o);
    for needle in [
        "--file",
        "--network",
        "--evidence",
        "--range",
        "--json",
        "\"addresses\"",
        "\"descriptors\"",
        "\"descriptor_range\"",
        "\"raw_txs\"",
        "\"prevout_scripts\"",
        "\"evidence\"",
        "Not supported yet (exit code 2)",
        "opens no sockets",
        "  3  No output is exposed, but at least one is UNDETERMINED.",
        "Quantum computers cannot break Bitcoin today.",
    ] {
        assert!(
            h.contains(needle),
            "missing {needle:?} in check --help:\n{h}"
        );
    }
    assert!(!h.to_lowercase().contains("quantum-safe"));
}

#[test]
fn no_arguments_prints_help_with_usage_error() {
    let o = run(&[], None);
    assert_eq!(code(&o), 2);
    assert!(stderr(&o).contains("Usage: shorguard"));
}

// ---- input modes ----

#[test]
fn single_address_argument() {
    let o = run(&["check", P2TR], None);
    assert_eq!(code(&o), 1);
    let out = stdout(&o);
    assert_text_report(&out);
    assert!(out.contains(P2TR));
    assert!(out.contains("type:     p2tr"));
    assert!(out.contains("level:    EXPOSED_AT_REST    action: MIGRATE"));
    assert!(out.contains("reason:   structural_public_key"));
    assert!(stderr(&o).is_empty());
}

#[test]
fn single_raw_transaction_argument_genesis_p2pk() {
    let o = run(&["check", "--json", &genesis_hex()], None);
    assert_eq!(code(&o), 1);
    let v = validate_report(&stdout(&o));
    assert_eq!(
        v["outputs"][0]["outpoint"],
        json!({"txid": GENESIS_TXID, "vout": 0})
    );
    assert_eq!(v["outputs"][0]["output_type"], "p2pk");
    assert_eq!(v["outputs"][0]["level"], "EXPOSED_AT_REST");
    assert_eq!(v["outputs"][0]["reasons"], json!(["structural_public_key"]));
    assert_eq!(v["sources"][0]["kind"], "raw_transactions");
}

#[test]
fn single_descriptor_and_xpub_arguments() {
    let d = format!("wpkh({XPUB_M}/0/*)");
    let o = run(&["check", "--json", "--range", "3", &d], None);
    assert_eq!(code(&o), 3);
    let v = validate_report(&stdout(&o));
    assert_eq!(v["outputs"].as_array().unwrap().len(), 3);
    assert!(v["outputs"]
        .as_array()
        .unwrap()
        .iter()
        .all(|o| o["output_type"] == "p2wpkh" && o["level"] == "UNDETERMINED"));
    // The descriptor is never written to the report, in either format.
    assert!(!stdout(&o).contains(XPUB_M));
    let o = run(&["check", "--range", "3", &d], None);
    assert!(!stdout(&o).contains(XPUB_M));

    // Bare xpub: receive and change chains, P2PKH.
    let o = run(&["check", "--json", "-r", "2", XPUB_M], None);
    assert_eq!(code(&o), 3);
    let v = validate_report(&stdout(&o));
    assert_eq!(v["outputs"].as_array().unwrap().len(), 4);
    assert!(v["outputs"]
        .as_array()
        .unwrap()
        .iter()
        .all(|o| o["output_type"] == "p2pkh"));

    // Default range is 20 per chain.
    let o = run(&["check", "--json", &d], None);
    assert_eq!(
        validate_report(&stdout(&o))["outputs"]
            .as_array()
            .unwrap()
            .len(),
        20
    );
}

#[test]
fn several_arguments() {
    let o = run(
        &["check", "--json", GENESIS_P2PKH, REUSED_P2WPKH, P2TR],
        None,
    );
    assert_eq!(code(&o), 1);
    let v = validate_report(&stdout(&o));
    let levels: Vec<_> = v["outputs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|o| o["level"].clone())
        .collect();
    assert_eq!(
        levels,
        vec![
            json!("UNDETERMINED"),
            json!("UNDETERMINED"),
            json!("EXPOSED_AT_REST")
        ]
    );
}

#[test]
fn file_json_request() {
    let o = run(
        &["check", "--json", "--file", "examples/request.json"],
        None,
    );
    assert_eq!(code(&o), 1);
    let v = validate_report(&stdout(&o));
    let outs = v["outputs"].as_array().unwrap();
    // The genesis P2PK output publishes the key behind 1A1z...: derived disclosure.
    assert_eq!(outs[0]["address"], GENESIS_P2PKH);
    assert_eq!(outs[0]["level"], "EXPOSED_AT_REST");
    assert_eq!(outs[0]["reasons"], json!(["derived_disclosure"]));
    // M03: output 0 pays the script whose own spend published its key.
    let m03 = outs
        .iter()
        .find(|o| o["script_pubkey"] == REUSED_P2WPKH_SCRIPT)
        .unwrap();
    assert_eq!(m03["level"], "EXPOSED_AT_REST");
    assert_eq!(m03["outpoint"]["vout"], 0);
    assert_eq!(v["summary"]["by_level"]["NOT_EXPOSED"]["count"], 0);
}

#[test]
fn file_text_list() {
    let o = run(&["check", "--file", "examples/addresses.txt"], None);
    assert_eq!(code(&o), 1);
    let out = stdout(&o);
    assert_text_report(&out);
    assert!(out.contains("Outputs: 3"));
    for a in [GENESIS_P2PKH, REUSED_P2WPKH, P2TR] {
        assert!(out.contains(a));
    }
}

#[test]
fn stdin_text_list_and_dash() {
    let list = format!("# comment\n\n{REUSED_P2WPKH}\n  {GENESIS_P2PKH}  \n");
    // No INPUT, no --file, stdin not a terminal.
    let o = run(&["check", "--json"], Some(&list));
    assert_eq!(code(&o), 3);
    let v = validate_report(&stdout(&o));
    assert_eq!(v["outputs"].as_array().unwrap().len(), 2);
    // Explicit `-`, mixed with an argument.
    let o = run(&["check", "--json", P2TR, "-"], Some(&list));
    assert_eq!(code(&o), 1);
    assert_eq!(
        validate_report(&stdout(&o))["outputs"]
            .as_array()
            .unwrap()
            .len(),
        3
    );
}

#[test]
fn stdin_json_request() {
    let req = json!({
        "addresses": [GENESIS_P2PKH],
        "raw_txs": [genesis_hex()]
    });
    let o = run(&["check", "--json", "-"], Some(&req.to_string()));
    assert_eq!(code(&o), 1);
    let v = validate_report(&stdout(&o));
    assert_eq!(v["outputs"][0]["level"], "EXPOSED_AT_REST");
}

#[test]
fn evidence_flag() {
    let o = run(
        &[
            "check",
            "--json",
            "--evidence",
            "examples/evidence.json",
            GENESIS_P2PKH,
        ],
        None,
    );
    assert_eq!(code(&o), 1);
    let v = validate_report(&stdout(&o));
    assert_eq!(v["outputs"][0]["reasons"], json!(["derived_disclosure"]));
    assert_eq!(v["sources"][0]["kind"], "evidence_file");
    assert_eq!(v["chain"]["evaluated_height"], 979299);
}

#[test]
fn network_flag() {
    // BIP 173 testnet P2WPKH vector.
    let tb = "tb1qw508d6qejxtdg4y5r3zarvary0c5xw7kxpjzsx";
    let o = run(&["check", tb], None);
    assert_eq!(code(&o), 2);
    assert!(stderr(&o).contains("not for network bitcoin"));
    assert!(stderr(&o).contains("--network"));
    let o = run(&["check", "--json", "--network", "testnet", tb], None);
    assert_eq!(code(&o), 3);
    assert_eq!(validate_report(&stdout(&o))["chain"]["network"], "testnet");
}

// ---- --json is exactly the core report ----

#[test]
fn json_output_is_exactly_the_core_report() {
    let o = run(&["check", "--json", GENESIS_P2PKH, &genesis_hex()], None);
    let expected = build_report(&ReportRequest {
        addresses: vec![GENESIS_P2PKH.into()],
        raw_txs: vec![RawTxInput::Hex(genesis_hex())],
        ..Default::default()
    })
    .unwrap();
    assert_eq!(stdout(&o), format!("{}\n", expected.to_json_pretty()));
    assert!(stderr(&o).is_empty());
    validate_report(&stdout(&o));
}

// ---- exit codes ----

#[test]
fn exit_0_when_nothing_is_exposed() {
    // No deployed output type is NOT_EXPOSED, so 0 needs an input with no outputs.
    let o = run(&["check", "--json", "-"], Some("{}"));
    assert_eq!(code(&o), 0);
    let v = validate_report(&stdout(&o));
    assert!(v["outputs"].as_array().unwrap().is_empty());
    let o = run(&["check", "--range", "0", XPUB_M], None);
    assert_eq!(code(&o), 0);
    assert_text_report(&stdout(&o));
}

#[test]
fn exit_1_when_exposed_even_with_undetermined() {
    let o = run(&["check", GENESIS_P2PKH, P2TR], None);
    assert_eq!(code(&o), 1);
}

#[test]
fn exit_3_when_only_undetermined() {
    let o = run(&["check", GENESIS_P2PKH], None);
    assert_eq!(code(&o), 3);
    let out = stdout(&o);
    assert_text_report(&out);
    assert!(out.contains("UNDETERMINED"));
    assert!(out.contains("incomplete_history"));
}

fn assert_input_error(args: &[&str], stdin: Option<&str>, needle: &str) {
    let o = run(args, stdin);
    assert_eq!(code(&o), 2, "args {args:?}: {}", stderr(&o));
    assert!(stdout(&o).is_empty(), "nothing on stdout for errors");
    assert!(stderr(&o).contains(needle), "args {args:?}: {}", stderr(&o));
}

#[test]
fn exit_2_usage_and_input_errors() {
    assert_input_error(&["check", "--bogus"], None, "unexpected argument");
    assert_input_error(
        &["check", "--network", "mainnet", P2TR],
        None,
        "invalid value",
    );
    assert_input_error(&["check", "--range", "-1", P2TR], None, "error");
    assert_input_error(&["frobnicate"], None, "unrecognized subcommand");
    assert_input_error(
        &["check", "not-an-address"],
        None,
        "argument 1: not an address",
    );
    assert_input_error(
        &["check", "--file", "no/such/file"],
        None,
        "cannot read file",
    );
    assert_input_error(
        &["check", "--evidence", "no/such/file", P2TR],
        None,
        "cannot read evidence",
    );
    assert_input_error(&["check", "--json"], None, "no inputs found");
    assert_input_error(
        &["check", "-"],
        Some("# only a comment\n"),
        "no inputs found",
    );
    assert_input_error(&["check", "-"], Some("{\"adresses\": []}"), "unknown field");
    assert_input_error(&["check", "-"], Some("{ not json"), "invalid JSON");
    assert_input_error(&["check", "-", "-"], None, "more than once");
    assert_input_error(&["check", "abandon ability able"], None, "contains spaces");
    // Bad hex that looks like a transaction.
    let bad = "00".repeat(80);
    assert_input_error(&["check", &bad], None, "not a valid raw transaction");
    // Conflicts between flags and a JSON request.
    assert_input_error(
        &["check", "--network", "testnet", "-"],
        Some("{\"network\": \"bitcoin\"}"),
        "conflicting network",
    );
    assert_input_error(
        &["check", "--range", "3", "-"],
        Some("{\"descriptor_range\": 5}"),
        "conflicting descriptor range",
    );
    assert_input_error(
        &["check", "--evidence", "examples/evidence.json", "-"],
        Some("{\"evidence\": {}}"),
        "evidence given twice",
    );
    // An evidence file given as input.
    assert_input_error(
        &["check", "--file", "examples/evidence.json"],
        None,
        "pass it with --evidence",
    );
}

#[test]
fn private_keys_refused_and_not_echoed() {
    let o = run(
        &["check", "wpkh(xprv9s21ZrQH143K-secret-looking/0/*)"],
        None,
    );
    assert_eq!(code(&o), 2);
    let e = stderr(&o);
    assert!(e.contains("private keys are not accepted"), "{e}");
    assert!(!e.contains("secret-looking"));
    let o = run(&["check", "wpkh(xpub-garbage-descriptor/0/*)"], None);
    assert_eq!(code(&o), 2);
    assert!(!stderr(&o).contains("garbage"));
}

// ---- unsupported inputs ----

#[test]
fn unsupported_inputs_are_honest_errors() {
    let utxo = "not supported yet: UTXO set input is planned for a later phase";
    // scantxoutset-style JSON.
    assert_input_error(
        &["check", "-"],
        Some("{\"success\": true, \"unspents\": []}"),
        utxo,
    );
    assert_input_error(&["check", "-"], Some("{\"utxos\": []}"), utxo);
    // A JSON list of UTXOs.
    assert_input_error(
        &["check", "-"],
        Some(&format!("[{{\"txid\": \"{GENESIS_TXID}\", \"vout\": 0}}]")),
        utxo,
    );
    // A Bitcoin Core dumptxoutset snapshot (binary, with the snapshot magic).
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    let snap = dir.join("utxo-snapshot.dat");
    std::fs::write(&snap, b"utxo\xff\x02\x00\x01\x02\x03").unwrap();
    assert_input_error(
        &["check", "--file", snap.to_str().unwrap()],
        None,
        "not supported yet: UTXO set input (Bitcoin Core dumptxoutset snapshots)",
    );
    let bin = dir.join("binary.dat");
    std::fs::write(&bin, [0u8, 159, 146, 150]).unwrap();
    assert_input_error(
        &["check", "--file", bin.to_str().unwrap()],
        None,
        "not supported yet",
    );
    // Outpoint lookups and network sources.
    assert_input_error(
        &["check", &format!("{GENESIS_TXID}:0")],
        None,
        "not supported yet: looking up an outpoint",
    );
    assert_input_error(
        &["check", "https://example.invalid/address/x"],
        None,
        "not supported yet: network sources",
    );
}
