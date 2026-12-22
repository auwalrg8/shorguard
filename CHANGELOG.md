# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project
aims to follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

Nothing yet.

## [0.2.2]

### Added

- An optional, additive wallet-UX display mapping on top of the BIP-362 levels, following the
  Bitcoin Design guide, "Quantum-ready wallet", section "Show exposure per coin"
  (<https://deploy-preview-1256--bitcoin-design-site.netlify.app/guide/quantum-ready-wallet/today/#show-exposure-per-coin>). Display levels: `NEEDS_ATTENTION`, `INFORMATIONAL`, `NONE`, `UNDETERMINED`.
  P2PK and bare multisig need attention; a Taproot output is Informational (a neutral note) unless
  the supplied data shows it spent or reused; hash-committed outputs need attention when their key
  or script was revealed and are None with complete history; `UNDETERMINED` always stays
  Undetermined. A display level is not a BIP-362 level and not a risk score. See the README,
  "Wallet-UX display mapping", and `SPEC.md` section 8.1.
  - Rust core: `build_display`, `display_level`, `DisplayLevel`, `DisplayReport`, `DisplayOutput`,
    `DisplaySummary`, `DisplayLabel` and the `DISPLAY_*` / `TAPROOT_NOTE` constants.
  - WebAssembly: `display_json(request_json)`. The web checker shows the label next to each
    output's BIP-362 level, with the neutral Taproot note and a credit to the guide.
  - Dart package: `displayJson(requestJson:)` and the `ShorguardDisplayLevel` enum.

### Unchanged

- The four BIP-362 levels, their reasons, action keys and classification logic, and the report
  (`schema/report-0.1.0.json`): `build_report` / `classify_json` output is identical apart from
  the tool version. The CLI output is unchanged.

## [0.2.1]

### Added

- GitHub Pages deployment of the web checker (`.github/workflows/pages.yml`), at
  <https://auwalrg8.github.io/shorguard/>. It builds `web/pkg` in CI and publishes only the files the page loads.
- A cross-check against BTC Migration Kit's 103 known-answer outputs at block 975,019
  (`vectors/cross-check/btc-migration-kit-975019/`, run by `crates/shorguard/tests/cross_check.rs`).

### Fixed

- A valid extended public key that happens to contain the letters `xprv`, `tprv` and so on (roughly 1 in
  1,000 keys) was refused as a private key. The check now decodes each base58 run and refuses only
  keys with a private-key version (xprv, tprv, yprv, zprv, uprv, vprv and the Yprv, Zprv, Uprv, Vprv
  variants). Truncated or damaged strings that start with a private-key prefix are still refused.
- The iOS and macOS podspecs force-loaded `libshorguard.a` instead of `libshorguard_dart.a`.
- `SPEC.md` and the READMEs named the Dart crate `shorguard-dart`; it is `shorguard_dart`.

Thanks to Mounir R'Quiba (btcmigrationkit.com) for the report and for running Shorguard against
103 known-answer outputs, all of which matched.

### Changed

- The Dart crate moved from `crates/shorguard-dart` to `dart/rust`, inside the Flutter package,
  so that it ships on pub.dev. It no longer inherits from the workspace and depends on
  `shorguard` 0.2.0 from crates.io; the root `Cargo.toml` patches that to the local core.
- `dart/` is ready for pub.dev: `LICENSE`, `CHANGELOG.md`, topics and issue tracker added,
  `publish_to: none` removed. `flutter pub publish --dry-run` passes. Published to pub.dev as 0.2.0.
- Web checker redesign (`web/`):
  - Layout is mobile first, with one spacing scale, system fonts and no outside assets. The
    Bitcoin orange accent is used only for the main action and the illustration.
  - The theme follows the system, with a System/Light/Dark toggle stored in the browser.
  - New: an inline SVG illustration of a key revealed on-chain, a three-step "how it works"
    strip, and a bar showing each level's share plus level tiles that act as filters.
  - Outputs are a table on desktop and cards on phones. Each expands to a plain-English reason
    with copy buttons.
  - Live per-line detection chips, one-tap samples, file open and drag-and-drop (read locally),
    search, and Ctrl/Cmd+Enter.
  - A live counter of network requests since load, and a guide to the four levels.
  - Repeated "invalid input:" prefixes are removed from errors.
  - Checked in headless Chromium:
    - functions, with the network cut after load
    - 360 to 1920 px wide in both themes, with no sideways scrolling
    - text contrast at WCAG AA or better
    - keyboard use and reduced motion

## [0.2.0] - 2026-12-12

The core crate `shorguard` 0.2.0 is published to crates.io. The CLI, WebAssembly and Dart
crates are not published.

### Added

- `ReportRequest::from_json` in the core: parses a request from JSON, reading `evidence` through
  `EvidenceFile::from_json` so it is checked and normalized like an evidence file. It is the
  entry point of both JSON bindings.
- `shorguard-wasm` (browser bindings, wasm-bindgen 0.2): `classify_json(request_json)` returns
  the report JSON, `core_version()`, and `request_from_text(text, network, descriptor_range)`,
  which turns pasted lines (addresses, descriptors, extended public keys, raw transaction hex)
  into a request with the CLI's detection rules. Errors are thrown as strings and name lines by
  number, never by content. No `web-sys` or `js-sys`: the module uses no browser API. Native
  tests in `crates/shorguard-wasm/tests/`.
- `web/`: a static offline checker page (HTML, CSS, one ES module, no external assets) that
  loads the WebAssembly build from `web/pkg/` and shows each output's level, a count per level,
  what was and was not counted, and the JSON report (with a local "Save JSON" download). A
  Content-Security-Policy limits scripts, styles and connections to the page's own files.
  `web/build.sh` builds the module with wasm-pack or wasm-bindgen-cli; `web/pkg/` is git-ignored.
  Checked in headless Chromium: the only requests are the page's own five files.
- `shorguard-dart`: `api::classify_json(request_json)` and `api::core_version()`, with the
  bridge generated by flutter_rust_bridge 2.13.0 (`src/frb_generated.rs`). The crate root
  denies `unsafe_code` and allows it only on the generated module; `api.rs` forbids it. Rust
  tests cover valid requests, invalid JSON and request errors, private-key refusal and version
  matching.
- `dart/`: Flutter FFI plugin package `shorguard` (Android, iOS, macOS, Linux, Windows) with the
  generated Dart API (`classifyJson`, `coreVersion`, `RustLib`), cargokit to build
  `crates/shorguard-dart`, and `flutter test` tests that call the bindings against the native
  library. Used from git; not published to pub.dev.
- New dependency: `flutter_rust_bridge` `=2.13.0` (Dart crate only). It brings `tokio` with
  only `rt`, `rt-multi-thread` and `sync`; no networking features. `backtrace` is locked to
  0.3.75 so the workspace still builds on the MSRV 1.85.
- CI job "bindings (wasm, dart)": native tests of both binding crates, `cargo check` and a
  release build for `wasm32-unknown-unknown`, and a check that the wasm build pulls in no
  browser-API or network crates. CI job "dart package": builds the native library, then
  `flutter analyze` and `flutter test` in `dart/`.

### Changed

- README: status table for the phase 2 bindings, browser checker section, diagrams and
  `docs/shorguard-how-it-works.png` updated (WebAssembly checker and Dart/Flutter package built).

### Fixed

- `shorguard` crate package: `tests/` is excluded, because the integration tests read
  `../../vectors` and `../../schema`, which are not in the package. `cargo test` in the
  unpacked crate now runs the unit tests and passes. The tests still run from the repository.

## [0.1.0] - 2026-12-10

### Added

- GitHub Actions CI: rustfmt, clippy (`-D warnings`), `cargo test` on stable with a separate
  "Run test vectors" step, `cargo test` on the MSRV toolchain (1.85), and a gitleaks scan of the
  full git history. All actions are pinned to commit SHAs.
- Release workflow skeleton for `v*` tags: builds the CLI binary for Linux (x86_64, aarch64),
  macOS (x86_64, aarch64) and Windows (x86_64) and uploads them as workflow artifacts. It does
  not publish to crates.io.
- CLI `shorguard check` (crate `shorguard-cli`, binary `shorguard`), built on the phase 1 core.
  Offline: no network code and no network crates.
  - Inputs, detected automatically: addresses, output descriptors, extended public keys
    (xpub/ypub/zpub, tpub/upub/vpub) and raw transaction hex as arguments; `--file` and standard
    input (`-`, or no input when stdin is not a terminal) with either a text list (one input per
    line, blank lines and `#` comments ignored) or the core's `ReportRequest` JSON (addresses,
    descriptors, descriptor range, raw transactions with optional prevout scripts, evidence).
  - Options: `--network <bitcoin|testnet|signet|regtest>`, `--evidence <PATH>` (user-supplied
    evidence file), `--range <N>` (descriptor derivation range, default 20 per chain), `--json`.
    Conflicting settings between flags and a JSON request are an error.
  - Text report: tool version, BIP-362 draft version and status, one block per output (outpoint,
    address or script, type, value, level, action key, reasons, flags), a count per level, what
    was and was not counted, and "Exposure levels, not a risk score. Quantum computers cannot
    break Bitcoin today." Colour only when stdout is a terminal (and `NO_COLOR` is not set).
  - `--json` prints exactly the core report (`schema/report-0.1.0.json`) on stdout; errors go to
    stderr.
  - Exit codes: 0 nothing exposed (all outputs `NOT_EXPOSED` or no outputs; since no deployed
    output type is `NOT_EXPOSED`, in practice only when there are no outputs), 1 at least one
    output `EXPOSED_AT_REST` or `EXPOSED_ON_SPEND`, 3 none exposed but at least one
    `UNDETERMINED`, 2 usage or input error.
  - UTXO sets, Bitcoin Core `dumptxoutset` snapshots, `txid:vout` lookups and network sources
    give a "not supported yet" error with exit code 2.
  - Error messages name inputs by position, never by content; private keys are refused by the
    core.
  - New dependency: `clap` 4 (default features off), which builds on the MSRV 1.85.
- CLI tests (`crates/shorguard-cli/tests/`): every input mode, `--evidence`, `--network`,
  `--range`, `--json` output equal to the core report and valid against the schema, each exit
  code, unsupported inputs, private-key refusal, `--help` and `--version`, using the mainnet cases
  from `vectors/`.
- `examples/`: public sample inputs (address list, `ReportRequest` JSON with mainnet raw
  transactions, a descriptor over the BIP 32 test vector xpub, an evidence file) with the CLI's
  expected text and JSON output. A test re-runs them so they cannot go stale.
- README: Usage section with real CLI output, exit-code table and CLI limits; CLI marked as
  built in the diagrams and in `docs/shorguard-how-it-works.png` (regenerated).
- `shorguard-wasm`: `core_version()` stub, matching `shorguard-dart`.
- Crate metadata (repository, keywords, categories, readme) for all crates.
- This changelog and a CI badge in the README.

### Fixed

- Cargo manifest warnings: empty workspace `repository` field and unused `shorguard`
  dependency in `shorguard-wasm`.

## [0.0.1] - 2026-12-08

Workspace version used for phase 0 and phase 1. Not tagged and not published.

### Added

- Phase 1, offline classifier (`d96399c`, merged in #1). Implements the draft BIP-362 v0.8.0
  exposure levels in the core crate:
  - Output-type recognition (P2PK, P2MS, P2PKH, P2SH, P2WPKH, P2WSH, P2TR, P2MR, OP_RETURN,
    unknown) with secp256k1 key validation.
  - Structural and derived conditions, partial-history and spend-count rules (including the
    P2MR exception), and the fail-closed rule.
  - `extract_evidence` for raw transactions.
  - Address input and local descriptor/xpub derivation (miniscript 13).
  - JSON report per SPEC.md section 8, with `schema/report-0.1.0.json`.
  - Tests: all BIP-362 draft vector groups (14 script, 20 history, 75 classification,
    36 extraction) and the mainnet cases pass.
  - API changes (`revealed_leaves` carries version and Merkle path, new `Reason` variants,
    extended `ReportRequest`) are documented in SPEC.md.
- Phase 0, project setup (`f6e6135`): SPEC.md, README, MIT license, the Rust workspace
  skeleton (core, CLI, WebAssembly and Dart crates), and the BIP-362 draft test vectors and
  mainnet cases in `vectors/` (CC0-1.0).

[Unreleased]: https://github.com/auwalrg8/shorguard/compare/v0.2.0...HEAD
[0.2.0]: https://github.com/auwalrg8/shorguard/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/auwalrg8/shorguard/releases/tag/v0.1.0
