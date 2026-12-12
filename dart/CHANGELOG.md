# Changelog

## 0.2.0

First release of the Dart / Flutter package.

- `classifyJson(requestJson:)`: classify Bitcoin outputs by public-key exposure using the four
  levels of the draft BIP-362 (v0.8.0, not published or ratified). Takes a `ReportRequest` JSON
  string (addresses, descriptors or extended public keys, raw transactions, evidence) and
  returns the report JSON (`schema/report-0.1.0.json` in the repository).
- `coreVersion()`: version of the shorguard core.
- Runs on the device, offline: no network requests. Descriptors are derived locally and never
  written to the report; private keys are refused.
- Flutter FFI plugin for Android, iOS, macOS, Linux and Windows. The Rust code ships in `rust/`
  and is compiled by cargokit during `flutter build`, so the build machine needs rustup.
- Built on the `shorguard` 0.2.0 crate (crates.io) and flutter_rust_bridge 2.13.0.
