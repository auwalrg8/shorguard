# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project
aims to follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

No version has been tagged or published to crates.io yet. The first planned release is the
CLI v0.1.0.

## [Unreleased]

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

[Unreleased]: https://github.com/auwalrg8/shorguard/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/auwalrg8/shorguard/releases/tag/v0.1.0
