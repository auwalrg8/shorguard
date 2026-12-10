# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project
aims to follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

No version has been tagged or published to crates.io yet. The first planned release is the
CLI v0.1.0.

## [Unreleased]

### Added

- GitHub Actions CI: rustfmt, clippy (`-D warnings`), `cargo test` on stable with a separate
  "Run test vectors" step, `cargo test` on the MSRV toolchain (1.85), and a gitleaks scan of the
  full git history. All actions are pinned to commit SHAs.
- Release workflow skeleton for `v*` tags: builds the CLI binary for Linux (x86_64, aarch64),
  macOS (x86_64, aarch64) and Windows (x86_64) and uploads them as workflow artifacts. It does
  not publish to crates.io.
- CLI: `shorguard --help` and `shorguard --version`. Other arguments still print the stub
  message and exit with status 2.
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
