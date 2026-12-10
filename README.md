# Shorguard

[![CI](https://github.com/auwalrg8/shorguard/actions/workflows/ci.yml/badge.svg)](https://github.com/auwalrg8/shorguard/actions/workflows/ci.yml)

Shorguard is an open-source toolkit that checks whether the public key protecting a Bitcoin output has
already been published on the blockchain. It follows the four exposure levels of the draft BIP-362
("Output Public Key Exposure Classification"), which is not published or ratified yet.

**Quantum computers cannot break Bitcoin today.** Shorguard does not make any coin "quantum-safe", and
it does not score risk. It reports what the confirmed chain shows, and it says what it did not check.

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
