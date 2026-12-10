# Shorguard

[![CI](https://github.com/auwalrg8/shorguard/actions/workflows/ci.yml/badge.svg)](https://github.com/auwalrg8/shorguard/actions/workflows/ci.yml)

Shorguard is an open-source toolkit that checks whether the public key protecting a Bitcoin output has
already been published on the blockchain. It follows the four exposure levels of the draft BIP-362
("Output Public Key Exposure Classification"), which is not published or ratified yet.

**Quantum computers cannot break Bitcoin today.** Shorguard does not make any coin "quantum-safe", and
it does not score risk. It reports what the confirmed chain shows, and it says what it did not check.

![How Shorguard works: inputs (addresses, descriptors or xpubs, raw transactions, UTXO set (planned), evidence file) go into the offline Rust core, which applies the draft BIP-362 rules and produces a JSON exposure report with one of four exposure levels. Delivery: Rust crate (built), CLI (stub), WebAssembly checker and Dart/Flutter package (planned).](docs/shorguard-how-it-works.png)

## How it works

```mermaid
flowchart LR
    subgraph IN["Inputs (public data only)"]
        A1["Address list"]
        A2["Descriptor / xpub<br/>(derived locally, never sent)"]
        A3["Raw transactions (hex)"]
        A4["UTXO set (planned)"]
        A5["Evidence file (JSON)"]
    end

    ENGINE["Shorguard analysis engine<br/>Rust core crate, offline<br/>BIP-362 draft v0.8.0 rules"]

    subgraph OUT["Outputs"]
        R["Exposure report (JSON)<br/>schema/report-0.1.0.json"]
        L["Four exposure levels<br/>EXPOSED_AT_REST<br/>EXPOSED_ON_SPEND<br/>NOT_EXPOSED<br/>UNDETERMINED"]
    end

    subgraph DEL["Delivery targets"]
        D1["Rust crate shorguard (built)"]
        D2["CLI (stub: --help / --version only)"]
        D3["WASM in-browser checker (planned)"]
        D4["Dart/Flutter package for wallets like Sabi (planned)"]
    end

    A1 & A2 & A3 & A4 & A5 --> ENGINE
    ENGINE --> R
    ENGINE --> L
    OUT --> DEL
```

The levels are exposure levels, not a risk score. The draft does no risk scoring. Each output gets
exactly one level, with the reason and a list of what was and was not checked.

## Workspace layout

```mermaid
flowchart TD
    ROOT["Cargo workspace (repo root)"]
    ROOT --> CORE["crates/shorguard<br/>core library (built)"]
    ROOT --> CLI["crates/shorguard-cli<br/>command-line tool (stub)"]
    ROOT --> WASM["crates/shorguard-wasm<br/>browser bindings (stub)"]
    ROOT --> DART["crates/shorguard-dart<br/>Flutter bindings (stub)"]
    ROOT --> VEC["vectors/<br/>BIP-362 test vectors, mainnet cases"]
    ROOT --> SCH["schema/<br/>report-0.1.0.json"]
    ROOT --> GH[".github/workflows/<br/>CI and release"]
    CLI --> CORE
    WASM --> CORE
    DART --> CORE
```

The graphic above is rendered from `docs/shorguard-how-it-works.html` (see the comment at the top of
that file for the command).

## What it is

- A Rust core crate, `shorguard`, with no network code. It is offline by default.
- Planned: a command-line tool, a browser build (WebAssembly) and a Flutter/Dart package.
- Built by the Sabi Wallet project.

## Status

Phase 1 (offline classifier) is implemented in the core crate: output-type recognition, the
structural and derived conditions, partial-history rules, evidence extraction from raw
transactions, address and descriptor input, and the JSON report (`schema/report-0.1.0.json`).
All BIP-362 draft test vectors and the mainnet cases in `vectors/` pass (`cargo test`). The CLI,
WebAssembly and Dart crates are still stubs. The source is public on GitHub; nothing has been
published to crates.io or pub.dev.

## Honest limits

- The rules come from a draft (BIP-362 v0.8.0). They may change.
- A result of "not exposed" from confirmed chain data does not prove a key was never revealed. Keys can
  leak off-chain, in the mempool, in stale blocks, on forks, or through a shared extended public key.
- When Shorguard cannot tell, it reports `UNDETERMINED`, which the draft treats like "migrate".
- No post-quantum output type is live on Bitcoin, so there is no "safe" destination to migrate to yet.

## License

MIT. See `LICENSE`. The BIP-362 test vectors in `vectors/` are CC0-1.0.
