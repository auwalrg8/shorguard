# shorguard-dart

Dart / Flutter bindings for the shorguard core, for Sabi Wallet and other Flutter apps. The
surface is two functions in `src/api.rs`, JSON in and JSON out (SPEC.md section 11):

```rust
pub fn classify_json(request_json: String) -> Result<String, String>; // ReportRequest -> report
pub fn core_version() -> String;
```

The report follows `schema/report-0.1.0.json`, so the Dart side needs no mirror of the Rust
types. Both functions are offline: no network code, no keys held, nothing stored.

## Status

The Rust side is implemented and tested (`cargo test -p shorguard-dart`). The Dart bindings are
**not generated or checked in yet**, and nothing is published to pub.dev. They are produced by
`flutter_rust_bridge_codegen` 2.x from the `api` module, as below.

## Generating the Dart bindings

```sh
cargo install flutter_rust_bridge_codegen --version <2.x> --locked
cd crates/shorguard-dart
flutter_rust_bridge_codegen generate      # reads flutter_rust_bridge.yaml
```

`flutter_rust_bridge.yaml` sets `rust_input: crate::api` and a `dart_output` path; point
`dart_output` at the Flutter app or package that should own the bindings. Codegen also:

- adds the `flutter_rust_bridge` crate as a dependency (its version must equal the codegen
  version), and
- writes `src/frb_generated.rs` and adds `mod frb_generated;` to `src/lib.rs`.

The generated module contains `unsafe` FFI code and `#[no_mangle]` exports, which
`#![forbid(unsafe_code)]` rejects. When the generated code is committed, change the crate-level
attribute to `#![deny(unsafe_code)]` and put `#[allow(unsafe_code)]` on the `frb_generated`
module only, so every hand-written line stays unsafe-free.

For Sabi Wallet, the usual layout is a `rust_builder` (cargokit) package in the app that depends
on this crate; see the flutter_rust_bridge documentation on integrating an existing crate.

## Calling from Dart (after codegen)

```dart
await RustLib.init();
final version = await coreVersion();
final reportJson = await classifyJson(
  requestJson: jsonEncode({'addresses': ['1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa']}),
);
final report = jsonDecode(reportJson) as Map<String, dynamic>;
```

An `Err` arrives in Dart as a thrown exception carrying the message. Messages never echo
descriptors or extended keys, and private keys are refused.
