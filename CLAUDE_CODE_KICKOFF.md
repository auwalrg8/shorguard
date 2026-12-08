# Claude Code kickoff: Shorguard phase 1

Paste everything inside the block below into Claude Code, from the folder `/workspace/shorguard`
(or a copy of it on the PC).

````markdown
You are working in the Shorguard repository (a Cargo workspace). Read SPEC.md first, then README.md.
Follow SPEC.md. Where SPEC.md and this prompt disagree, stop and ask.

## Goal
Implement phase 1: an OFFLINE classifier in the core crate `crates/shorguard` that assigns each Bitcoin
output one of the four draft BIP-362 exposure levels:
EXPOSED_AT_REST, EXPOSED_ON_SPEND, NOT_EXPOSED, UNDETERMINED.
Then run it against the test vectors in `vectors/`.

## Hard rules
- Do not create a GitHub repo, push, publish to crates.io/pub.dev, or post anywhere.
- No network access in the core crate. No HTTP client dependency in `crates/shorguard`.
- Never accept, store or log seeds, private keys or mnemonics. Descriptors and xpubs are public inputs,
  but never write them to a report or log.
- Do not invent rules. The rules are in the BIP-362 draft v0.8.0 (SPEC.md section 3). If a case is not
  covered, return UNDETERMINED (fail-closed) and add a note in the code comment.
- Do not use the words "quantum-safe" in code, docs or output. Say "exposure".
- Keep the skeleton's public API unless there is a good reason; if you change it, update SPEC.md.

## Workspace layout (already scaffolded)
- crates/shorguard       core library (types exist, functions are stubs)
- crates/shorguard-cli   CLI stub
- crates/shorguard-wasm  wasm-bindgen stub
- crates/shorguard-dart  flutter_rust_bridge stub

## Phase 1 tasks
1. Output-type recognition (`recognize_output_type`): P2PK, bare multisig (P2MS), P2PKH, P2SH, P2WPKH,
   P2WSH, P2TR, P2MR (witness v2, 32-byte), OP_RETURN, Unknown. Validate that pushed public keys are
   valid secp256k1 points where the draft/reference requires it (invalid -> UNDETERMINED).
   Bare multisig recognition: small-integer m, exactly n key pushes of 33 or 65 bytes, small-integer n,
   OP_CHECKMULTISIG, 0 <= m <= n <= 16.
2. Structural levels: P2PK, P2MS, P2TR -> EXPOSED_AT_REST. Hash-committed types -> EXPOSED_ON_SPEND only
   when evidence shows the derived condition was checked against all confirmed history; otherwise
   UNDETERMINED.
3. Evidence model (`ChainEvidence`): published_keys, revealed_scripts, revealed_leaves, own_spend_count,
   complete, bip360_active. Fill in from user-supplied evidence files (JSON) only.
4. Derived condition (SPEC.md 3.1):
   - published key -> six encodings (02/03 compressed, 04 uncompressed, 06/07 hybrid) -> HASH160 ->
     match P2PKH / P2WPKH key hash, and P2SH script hash of 0x0014 || HASH160(e) (nested P2WPKH);
   - revealed redeem/witness script -> HASH160(S), HASH160(0x0020 || SHA256(S)), SHA256(S);
   - revealed P2TR/P2MR leaf with Merkle path -> P2MR root. Implement the P2MR leaf exception only as far
     as the draft states it; when you cannot tell what a leaf requires, do not use that leaf to disclose.
5. Partial-history and aggregate count rules (SPEC.md 3.4), including the P2MR exception: a positive
   spend count alone does not make P2MR EXPOSED_AT_REST.
6. Address input: decode base58check and bech32/bech32m addresses to scriptPubKey (mainnet, testnet,
   signet, regtest). Use the `bitcoin` crate.
7. Descriptor input: parse output descriptors / xpub with the `miniscript` crate and derive scripts for a
   fixed range (default 0..20 per chain, receive and change). Keep it local.
8. Report: JSON output per SPEC.md section 8, including required `counted` and `not_counted` lists, the
   draft version, and the Appendix A action key for each level.
9. Tests:
   - Load `vectors/bip362_test_vectors.json` (script_vectors, history_vectors, classification_vectors,
     extraction_vectors). Run every vector. Print pass counts per group. Extraction vectors test evidence
     extraction from raw transactions; implement `extract_evidence` if time allows, otherwise mark those
     tests `#[ignore]` with a reason.
   - Load `vectors/mainnet_cases.json` and the raw hex in `vectors/mainnet/`. Check each case's expected
     level. Where a case gives `expected_level_with_this_tx_only`, test exactly that.
   - Unit tests for each output type and each fail-closed path.

## Acceptance criteria
- `cargo test --workspace` passes, and prints per-group pass counts for the BIP-362 vectors. Any vector
  that does not pass is listed with its id and the reason. Do not delete or weaken vectors to make them pass.
- `cargo clippy --workspace --all-targets -- -D warnings` passes.
- `cargo fmt --all --check` passes.
- `cargo build --workspace` passes.
- The core crate has no network dependency (show `cargo tree -p shorguard`).
- Report JSON matches SPEC.md section 8 and always contains `counted` and `not_counted`.
- A short note at the end: what is done, what is not, any rule you found ambiguous in the draft.

## Commands
```
cargo build --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
cargo tree -p shorguard
```
If `cargo fmt` or `cargo clippy` is missing, install the components with rustup
(`rustup component add rustfmt clippy`) only if that is quick; otherwise say so.

## Out of scope for phase 1
Esplora/mempool adapters, node adapters, wasm and Dart bindings beyond stubs, any transaction building,
post-quantum signature work.
````
