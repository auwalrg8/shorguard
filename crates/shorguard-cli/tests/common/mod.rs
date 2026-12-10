//! Helpers shared by the CLI integration tests.
#![allow(dead_code)]

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

use serde_json::{json, Value};

/// Repository root.
pub fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Run `shorguard` from the repository root with the given arguments and stdin.
/// `stdin = None` gives an empty, non-terminal standard input.
pub fn run(args: &[&str], stdin: Option<&str>) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_shorguard"))
        .args(args)
        .current_dir(root())
        .env_remove("NO_COLOR")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("run shorguard");
    {
        let mut input = child.stdin.take().unwrap();
        if let Some(s) = stdin {
            // The binary may exit before reading (e.g. on a usage error).
            let _ = input.write_all(s.as_bytes());
        }
    }
    child.wait_with_output().unwrap()
}

pub fn stdout(o: &Output) -> String {
    String::from_utf8(o.stdout.clone()).unwrap()
}

pub fn stderr(o: &Output) -> String {
    String::from_utf8(o.stderr.clone()).unwrap()
}

pub fn code(o: &Output) -> i32 {
    o.status.code().expect("exit code")
}

/// Read a hex file from `vectors/mainnet`.
pub fn mainnet_hex(name: &str) -> String {
    std::fs::read_to_string(root().join("vectors/mainnet").join(name))
        .unwrap()
        .trim()
        .to_string()
}

/// Parse a JSON report and validate it against `schema/report-0.1.0.json`.
pub fn validate_report(text: &str) -> Value {
    let v: Value = serde_json::from_str(text).expect("stdout is exactly one JSON document");
    let s: Value = serde_json::from_str(
        &std::fs::read_to_string(root().join("schema/report-0.1.0.json")).unwrap(),
    )
    .unwrap();
    let mut errs = Vec::new();
    validate(&s, &s, &v, "$", &mut errs);
    assert!(errs.is_empty(), "schema errors: {errs:#?}");
    v
}

// Copy of the minimal JSON Schema validator in crates/shorguard/tests/report.rs (the `jsonschema`
// crate is not used: its default features pull in an HTTP client).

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
