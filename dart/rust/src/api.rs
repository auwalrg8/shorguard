//! The functions exposed to Dart. `flutter_rust_bridge_codegen` reads this module
//! (`rust_input: crate::api` in `flutter_rust_bridge.yaml`) and generates the Dart side.
//!
//! JSON in, JSON out (SPEC.md section 11): the report schema (`schema/report-0.1.0.json`) is the
//! contract, so no Rust type has to be mirrored in Dart. Both functions are offline and pure.
//! The bridge runs them off the Dart UI isolate and returns a `Future`; an `Err` is thrown in
//! Dart as an exception that carries the message.
#![forbid(unsafe_code)]

/// Classify a report request given as JSON and return the report as pretty JSON.
///
/// The request has the shape of `ReportRequest` (README, "Usage"): every field is optional and
/// unknown fields are rejected. On error the message is returned and no report is produced.
/// Messages never echo descriptors or extended keys.
pub fn classify_json(request_json: String) -> Result<String, String> {
    let request = shorguard::ReportRequest::from_json(&request_json).map_err(|e| e.to_string())?;
    let report = shorguard::build_report(&request).map_err(|e| e.to_string())?;
    Ok(report.to_json_pretty())
}

/// Version of the underlying core crate. A Dart caller can compare it with the `tool.version`
/// field of a report.
pub fn core_version() -> String {
    shorguard::VERSION.to_string()
}
