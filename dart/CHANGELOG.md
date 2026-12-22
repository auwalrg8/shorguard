# Changelog

## 0.2.2

- Added: `displayJson(requestJson:)`, an optional wallet-UX display mapping on top of the BIP-362
  levels, following the Bitcoin Design guide, "Quantum-ready wallet", section "Show exposure per
  coin". It returns one label per report output (Needs attention, Informational, None,
  Undetermined), in the same order. Not a BIP-362 level and not a risk score; the report and its
  schema are unchanged.
- Added: `ShorguardDisplayLevel`, a pure-Dart enum that parses the display codes and gives their
  labels. Unknown codes parse as `undetermined`.
- Changed: `rust/Cargo.toml` depends on the `shorguard` 0.2.2 crate.

## 0.2.1

- Fix: the native library was built but not bundled into Flutter apps. cargokit names the
  expected artifact after the Cargo package (`libshorguard-dart.so`) while Cargo writes
  `libshorguard_dart.so`, and missing artifacts are skipped without an error. The crate is now
  named `shorguard_dart`, so the names match on Android, iOS, macOS, Linux and Windows.

- Fix: the iOS and macOS podspecs still force-loaded `libshorguard.a`, but cargokit writes
  `libshorguard_dart.a`. Both podspecs now point at `libshorguard_dart.a`. Not yet verified in Xcode.

- Changed: `rust/Cargo.toml` now depends on the `shorguard` 0.2.1 crate from crates.io, so the
  package builds with the fixed private-key check.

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
