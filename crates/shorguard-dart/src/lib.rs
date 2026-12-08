//! Stub for the Dart/Flutter bindings. Phase 2 wires this to flutter_rust_bridge
//! (see SPEC.md, "FFI and bindings"). The functions below are the shape the bridge will expose.
#![forbid(unsafe_code)]

/// Classify a report request given as JSON. Not implemented yet.
pub fn classify_json(_request_json: String) -> Result<String, String> {
    Err("shorguard-dart: not implemented yet".to_string())
}

/// Version of the underlying core crate.
pub fn core_version() -> String {
    shorguard::VERSION.to_string()
}
