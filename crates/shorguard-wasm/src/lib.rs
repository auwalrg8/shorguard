//! Browser bindings for `shorguard` (SPEC.md section 11, "FFI and bindings").
//!
//! JSON in, JSON out: [`classify_json`] takes a `ReportRequest` as JSON and returns the report
//! (`schema/report-0.1.0.json`). [`display_json`] takes the same request and returns the
//! optional wallet-UX display labels (Bitcoin Design "Quantum-ready wallet" guide), which are
//! not BIP-362 levels and leave the report unchanged. Everything runs inside the WebAssembly module. This crate uses
//! no browser API at all (no `web-sys`, no `js-sys`), so it cannot fetch, send or store
//! anything.
//!
//! The functions are plain Rust functions too, so they are tested natively with `cargo test`.
//! On `wasm32` targets `#[wasm_bindgen]` exports them to JavaScript; an `Err` becomes a thrown
//! string.
#![forbid(unsafe_code)]

use shorguard::{
    address_to_script, build_display, build_report, parse_raw_tx, Network, RawTxInput,
    ReportRequest,
};
use wasm_bindgen::prelude::wasm_bindgen;

/// Classify a report request given as JSON and return the report as pretty JSON.
///
/// The request has the shape of `ReportRequest` (see the README): every field is optional and
/// unknown fields are rejected. Errors are returned as a message, never as a partial report.
#[wasm_bindgen]
pub fn classify_json(request_json: &str) -> Result<String, String> {
    let request = ReportRequest::from_json(request_json).map_err(|e| e.to_string())?;
    let report = build_report(&request).map_err(|e| e.to_string())?;
    Ok(report.to_json_pretty())
}

/// Map a report request given as JSON to the optional wallet-UX display labels and return the
/// display report as pretty JSON (README, "Wallet-UX display mapping").
///
/// Takes the same request as [`classify_json`] and runs the same classification; the display
/// report's `outputs` are in the same order as the report's. A display level is not a BIP-362
/// level and not a risk score.
#[wasm_bindgen]
pub fn display_json(request_json: &str) -> Result<String, String> {
    let request = ReportRequest::from_json(request_json).map_err(|e| e.to_string())?;
    let display = build_display(&request).map_err(|e| e.to_string())?;
    Ok(display.to_json_pretty())
}

/// Version of the underlying core crate.
#[wasm_bindgen]
pub fn core_version() -> String {
    shorguard::VERSION.to_string()
}

/// Turn pasted text (one address, descriptor, extended public key or raw transaction hex per
/// line; blank lines and `#` comments ignored) into a request JSON for [`classify_json`].
///
/// `network` is `bitcoin`, `testnet`, `signet` or `regtest`. `descriptor_range` is the number of
/// indexes derived per chain (default 20). Detection follows the CLI. Errors name the line by
/// number, never by content: a line could be a descriptor or, by mistake, private data.
#[wasm_bindgen]
pub fn request_from_text(
    text: &str,
    network: &str,
    descriptor_range: Option<u32>,
) -> Result<String, String> {
    let network: Network = serde_json::from_value(serde_json::Value::String(network.into()))
        .map_err(|_| "unknown network: use bitcoin, testnet, signet or regtest".to_string())?;
    let mut request = ReportRequest {
        network,
        descriptor_range,
        ..ReportRequest::default()
    };
    for (n, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        add_line(&format!("line {}", n + 1), line, network, &mut request)?;
    }
    if request.addresses.is_empty() && request.descriptors.is_empty() && request.raw_txs.is_empty()
    {
        return Err(
            "no inputs found: the text is empty or has only blank lines and comments".into(),
        );
    }
    serde_json::to_string_pretty(&request).map_err(|e| e.to_string())
}

/// Detect what one line is and add it to the request.
fn add_line(
    label: &str,
    s: &str,
    network: Network,
    request: &mut ReportRequest,
) -> Result<(), String> {
    if s.split_whitespace().nth(1).is_some() {
        return Err(format!(
            "{label}: contains spaces. Give one address, descriptor, extended public key or raw \
             transaction per line. Never enter seed words or private keys"
        ));
    }
    if s.contains("://") {
        return Err(format!(
            "{label}: URLs are not supported. shorguard is offline and never fetches data"
        ));
    }
    if is_outpoint(s) {
        return Err(format!(
            "{label}: looking up an outpoint (txid:vout) needs chain data, which shorguard does \
             not fetch. Paste the raw transaction hex instead"
        ));
    }
    if s.contains('(') || is_extended_key(s) {
        // The core derives it locally, refuses private keys and never echoes it in errors.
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
        " Choose another network."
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
}
