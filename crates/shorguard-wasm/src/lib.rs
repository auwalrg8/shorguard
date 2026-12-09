//! Stub for the browser bindings. Phase 2 adds `#[wasm_bindgen]` exports that take and return
//! JSON strings (see SPEC.md, "FFI and bindings"). No network access is added here.
#![forbid(unsafe_code)]

/// Classify a report request given as JSON. Not implemented yet.
pub fn classify_json(_request_json: &str) -> Result<String, String> {
    Err("shorguard-wasm: not implemented yet".to_string())
}

/// Version of the underlying core crate.
pub fn core_version() -> String {
    shorguard::VERSION.to_string()
}
