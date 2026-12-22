# Shorguard: design spec for the Rust core `shorguard`

Status: phase 0 draft, 8 Dec 2026. License: MIT.
Owner: Sabi Wallet (Auwal Abubakar). Nothing here has been published.

**Quantum computers cannot break Bitcoin today.** Shorguard reports what the Bitcoin chain shows about
which public keys have already been published. It does not score risk, predict timelines, or make any
coin "quantum-safe". No post-quantum output type is live on Bitcoin.

---

## 1. Purpose and scope

Shorguard is a small, embeddable engine that answers one question for each Bitcoin output:

> Has the public key (or the script) that protects this output already been published on the confirmed chain?

It follows the four levels of the **draft BIP-362, "Output Public Key Exposure Classification"**
(Informational, Draft, v0.8.0, bitcoin/bips pull request #2294). The draft is **not published or ratified**,
and one BIP editor has said he is "on the fence" about publishing it. Everything below that depends on
BIP-362 is therefore marked as not final.

In scope:
- Classify outputs from descriptors, addresses, raw transactions and UTXO sets.
- Report the level, the reason, and what was and was not checked.
- Run fully offline. Optional data sources are plugged in by the caller.

Out of scope:
- Post-quantum signatures or new output types.
- Moving funds. Shorguard never builds or signs transactions in phase 1.
- Risk scores.

## 2. Sources for the rules

| Source | What it is | Status |
| --- | --- | --- |
| BIP-362 draft, `bip-0362.md` in `duncan0k/pubkey-exposure-classification` (commit `148e961804`, synced to the head of PR #2294) | The rules: four levels, derived condition, partial history, Appendix A action keys | Draft, not published |
| bitcoin/bips PR #2294 | The pull request that would publish BIP-362 | Open, not merged (checked 8 Dec 2026) |
| Python reference implementation and `test_vectors.json` in the same repo | Reference behaviour, 14 script + 20 history + 75 classification + 36 extraction vectors | CC0-1.0 for the vectors |
| BIP-360 (P2MR) | Defines "long exposure" and "short exposure", and the P2MR output type | Draft |
| BIP-361 | Migration and legacy-signature sunset proposal | Draft |

The text used is saved locally as `/workspace/quantum-research/bip362.md`, and the vectors as
`vectors/bip362_test_vectors.json`.

## 3. Exposure levels (BIP-362 draft v0.8.0)

The draft defines four levels. **Each output has exactly one.** The first two are BIP 360's long and
short exposure applied to single outputs.

| Level | Meaning (draft wording, condensed) | Appendix A action key |
| --- | --- | --- |
| `EXPOSED_AT_REST` | A published public key lets an adversary derive its private key offline at any time, with no warning. | `MIGRATE` |
| `EXPOSED_ON_SPEND` | Not disclosed, but spending it is assumed to publish a public key. The window opens when a spend is broadcast and closes when it is confirmed and buried. | `SWEEP_WHEN_SPENDING` |
| `NOT_EXPOSED` | The output type's consensus rules require a valid post-quantum signature on every spending path. **The draft says no deployed output type qualifies.** | `NONE` |
| `UNDETERMINED` | The output type is not recognized, or the data does not establish another level. | `MIGRATE` |

Appendix A is informative. Wallets own wording, reasons and urgency.

### 3.1 Two ways an output becomes `EXPOSED_AT_REST` ("disclosed")

1. **Structural:** its `scriptPubKey` contains a public key.
2. **Derived:** a confirmed transaction has revealed what the output's `scriptPubKey` commits to:
   - a redeem or witness script `S` revealed by a spend, where the output is P2SH with script hash
     `HASH160(S)` or `HASH160(0x0020 ‖ SHA256(S))`, or P2WSH with program `SHA256(S)`;
   - a leaf script revealed with its leaf version and Merkle path by a P2TR or P2MR script-path spend,
     where the output is P2MR with a root equal to that leaf hash or a branch hash along the path,
     **unless** spending through that leaf requires a post-quantum signature;
   - one of the six encodings of the two points with a published key's x-coordinate (compressed,
     uncompressed, hybrid), where the output is P2PKH or P2WPKH with key hash `HASH160(e)`, or P2SH
     with script hash `HASH160(0x0014 ‖ HASH160(e))`.

The match is by hash only. No script is rebuilt from published keys, except the P2SH-P2WPKH redeem
script above. The order of transactions does not matter.

### 3.2 Level by output type (when the derived condition does not hold)

From the draft's table "Classification by Output Type". The derived condition overrides every row.

| Output type | On-chain commitment | Level without derived disclosure |
| --- | --- | --- |
| P2PK | public key, in full | `EXPOSED_AT_REST` |
| P2MS (bare multisig) | all `n` public keys, in full | `EXPOSED_AT_REST` |
| P2PKH | `HASH160` of the key | `EXPOSED_ON_SPEND` |
| P2WPKH | `HASH160` of the key | `EXPOSED_ON_SPEND` |
| P2SH | `HASH160` of the redeem script | `EXPOSED_ON_SPEND` |
| P2WSH | `SHA256` of the witness script | `EXPOSED_ON_SPEND` |
| P2TR | 32-byte x-only output key | `EXPOSED_AT_REST` (including script-path-only outputs; a NUMS internal key does not lower it) |
| P2MR (BIP 360) | 32-byte script tree Merkle root | `EXPOSED_ON_SPEND` |
| Other witness versions / programs | undetermined | `UNDETERMINED` |
| Non-standard or unparsable | undetermined | `UNDETERMINED` |

Notes from the draft:
- A witness version 2, 32-byte output is classified as P2MR even before BIP 360 activates, when anyone
  can spend it. Implementations SHOULD flag that case separately, in addition to the level.
- A revealed script that needs no signature leaves every other output committing to it spendable by
  anyone, so those outputs are `EXPOSED_AT_REST` as well.

### 3.3 On-chain events that change the level

| Event (confirmed, best chain only) | Effect |
| --- | --- |
| A confirmed spend of the same `scriptPubKey` of a hash-committed output | Publishes the key (P2PKH/P2WPKH) or reveals the script (P2SH/P2WSH). Remaining and later outputs paying that script are `EXPOSED_AT_REST`. |
| A confirmed spend that publishes a key in another form (e.g. a P2PK output holding the same key) | Derived condition: the hash address of that key becomes `EXPOSED_AT_REST`. |
| Outputs paying the same `scriptPubKey` | Share one exposure window (v0.6.0). |
| Unconfirmed (mempool) transactions, stale blocks | **MUST NOT** be used to set a level. May be reported separately. |

### 3.4 Partial history

Applies only to types whose level depends on history (those otherwise `EXPOSED_ON_SPEND`). P2PK, P2MS
and P2TR are `EXPOSED_AT_REST` from the `scriptPubKey` alone.

| Evidence | Result |
| --- | --- |
| Positive count of confirmed spends of the exact `scriptPubKey`, spends not retrieved | `EXPOSED_AT_REST`, except P2MR |
| Same, but P2MR | Not sufficient. Without a revealed-leaf match: `UNDETERMINED` if history is incomplete, `EXPOSED_ON_SPEND` if complete |
| Count is zero (including from an address-indexed source) | Does **not** establish `EXPOSED_ON_SPEND`. The key may have been published under another `scriptPubKey`. |
| Derived condition checked against every confirmed transaction and not met | `EXPOSED_ON_SPEND` |
| Neither level established | `UNDETERMINED` |

**Indexer blind spots (draft):** address-indexed sources index by the address in the `scriptPubKey`.
P2PK and bare P2MS outputs have no address and are often missing from the history of the P2PKH, P2WPKH
or P2SH-P2WPKH address for the same key. So address history alone cannot establish
`EXPOSED_ON_SPEND`. The draft says implementations SHOULD query a published-key index where one is
available, and MUST document the limitation where none is.

### 3.5 Fail-closed rule

A level other than `UNDETERMINED` MUST NOT be assigned unless the available data establish its
condition. Where none is established, assign `UNDETERMINED`. Under-reporting gives false assurance.
`UNDETERMINED` maps to `MIGRATE`.

### 3.6 Out-of-band disclosure (outside the classification)

The draft lists disclosures with no evidence on the Bitcoin chain: broadcast-but-unconfirmed or replaced
transactions, stale blocks, spends on a fork sharing Bitcoin's UTXO history, an extended public key
given to a third party, key reuse on sidechains or other protocols, and compromise or publication by a
key holder. A level of `EXPOSED_ON_SPEND` or `NOT_EXPOSED` is therefore **not** evidence that no
disclosure has occurred, and implementations MUST NOT report it as such. Such signals SHOULD be
reported separately, labelled as not chain-derived.

### 3.7 What is not final

- BIP-362 itself: Draft, PR #2294 open. The rules changed across v0.1.0 to v0.8.0 (for example, P2MR moved
  from `NOT_EXPOSED` to `EXPOSED_ON_SPEND` in v0.5.0, and v0.8.0 changed the P2MR leaf exception and
  spend-count rule). Shorguard pins the draft version it follows and records it in every report.
- The reference README lists conventions "where BIP 362 leaves a choice open", e.g. a P2PK output with an
  invalid public key or a P2TR program with an invalid x-only key is `UNDETERMINED`. Shorguard follows
  those conventions.
- Post-quantum output types do not exist yet. Core developers said on 3 Dec 2026 that they plan to draft
  proposals by the end of January 2027.

## 4. Inputs

| Input | What the user gives | What Shorguard does | Phase |
| --- | --- | --- | --- |
| Address list | One or more addresses | Decode to `scriptPubKey`, classify | 1 |
| Descriptor | Output descriptor, e.g. `wpkh([fingerprint/84'/0'/0']xpub.../0/*)` | Derive scripts locally for a gap range | 1 (fixed range), 3 (wallet-driven) |
| Extended public key | `xpub`/`ypub`/`zpub` | Treat as a descriptor. **Never sent anywhere.** | 1 |
| Raw transactions | Hex of confirmed transactions | Extract published keys, revealed scripts and leaves (like `extract_evidence` in the reference) | 1 (extraction), 2 |
| UTXO set | List of `(txid, vout, scriptPubKey, value)`, or a Bitcoin Core `dumptxoutset` snapshot | Classify each unspent output | 2 to 3 |
| User-supplied evidence file | JSON of published-key hashes / revealed scripts | Marks derived-condition checks as done or not | 1 |

Only public data is accepted. Seeds, private keys and mnemonics are never inputs (see section 10 for the
Spark exception, which stays in the Sabi app).

## 5. Data sources

The core has no network code. Sources are separate adapters that fill an `EvidenceProvider`.

| Source | Offline? | Gives | Limits |
| --- | --- | --- | --- |
| Local Bitcoin Core node (RPC: `gettxout`, `scantxoutset`, `dumptxoutset`) | Yes, if run locally | UTXO set, scripts | Needs a node. `scantxoutset` does not give spend history. |
| Local index / published-key tables (e.g. the `btc-exposure-index` tables published by the BIP-362 author) | Yes, after download | Whether a key or script hash was published anywhere on chain | Large download. Size not checked. Freshness depends on the publisher. |
| Esplora API (blockstream.info, mempool.space) | No | Address history, tx hex, outspends | Sends the address to the server. Address-indexed, so has the P2PK/P2MS blind spot. Pagination can truncate history. |
| Electrum server (self-hosted) | Yes | Script history | Own server needed. |
| User-supplied files | Yes | Whatever the user exported | Trust the file. |

Phase 1 supports only: no source (structural levels only), user-supplied evidence files, and raw
transactions supplied by the caller.

### 4.1 Evidence file format (phase 1)

```json
{
  "description": "where this came from",
  "published_keys": ["02..."],
  "revealed_scripts": ["5221..."],
  "revealed_leaves": [{ "version": 192, "script": "20...ac", "path": ["<32-byte hex>"] }],
  "own_spend_counts": { "<scriptPubKey hex>": 3 },
  "complete": false,
  "bip360_active": false,
  "evaluated_height": 979299,
  "evaluated_block_hash": null
}
```

Every field is optional. Unknown fields are rejected, so a misspelt field cannot silently drop
evidence. `complete: true` is the file author's claim that the derived condition was checked
against every confirmed transaction; the report lists it under `counted` as not verified.

## 6. Privacy model

Principle: **offline-first, and no address leaves the device by default.**

1. The core never opens sockets. Network adapters are opt-in and live in separate crates.
2. With no source, Shorguard reports structural levels (P2PK, P2MS, P2TR are `EXPOSED_AT_REST`) and
   `UNDETERMINED` for history-dependent types. It never upgrades a missing answer to `EXPOSED_ON_SPEND`.
3. A descriptor or xpub is used locally for derivation only. It is never logged, cached or sent.
4. If a user chooses a public Esplora server, the UI must say that the server sees the queried addresses.
   Tor is a later option, not planned for phase 1.
5. Reports contain addresses and scripts. Reports are written only where the user asks.
6. Reports must say what was not checked (section 3.6): mempool, stale blocks, forks, shared xpubs,
   other protocols.

## 7. Public Rust API

Implemented in phase 1 in `crates/shorguard/src/`. Changes from the phase 0 skeleton are marked
**[changed in phase 1]** with the reason.

```rust
// Levels (level.rs)
pub enum ExposureLevel { ExposedAtRest, ExposedOnSpend, NotExposed, Undetermined }
pub enum ActionKey { Migrate, SweepWhenSpending, None }
impl ExposureLevel { pub fn action_key(self) -> ActionKey; }
pub enum Reason {
    StructuralPublicKey, OwnSpend, DerivedDisclosure, AggregateSpendCount,
    IncompleteHistory, UnrecognizedType, PublishedKeyIndex,
    InvalidPublicKey, CompleteHistoryNotDisclosed,   // [changed in phase 1] added, see below
}

// Output types (output_type.rs)
pub enum OutputType { P2pk, P2ms, P2pkh, P2sh, P2wpkh, P2wsh, P2tr, P2mr, OpReturn, Unknown }
impl OutputType { pub fn base_level(self) -> Option<ExposureLevel>;
                  pub fn is_structural(self) -> bool; pub fn is_hash_committed(self) -> bool; }

// Evidence (evidence.rs)
pub struct ChainEvidence {
    pub published_keys: Vec<Vec<u8>>,
    pub revealed_scripts: Vec<Vec<u8>>,
    pub revealed_leaves: Vec<RevealedLeaf>,          // [changed in phase 1] was Vec<Vec<u8>>
    pub own_spend_count: Option<u64>,
    pub complete: bool,
    pub bip360_active: bool,
}
impl ChainEvidence { pub fn extend_disclosures(&mut self, other: &ChainEvidence); }
pub struct RevealedLeaf { pub version: u8, pub script: Vec<u8>, pub path: Vec<[u8; 32]> }
impl RevealedLeaf { pub fn new(..) -> Result<Self, ShorguardError>; pub fn leaf_hashes(&self) -> Vec<[u8; 32]>; }
pub struct EvidenceFile { /* see section 4.1 */ }
impl EvidenceFile { pub fn from_json(json: &str) -> Result<Self, ShorguardError>;
                    pub fn chain_evidence_for(&self, script_pubkey: &[u8]) -> ChainEvidence; }
pub trait EvidenceProvider {
    type Error: std::error::Error + Send + Sync + 'static;
    fn evidence_for(&self, script_pubkey: &bitcoin::Script) -> Result<ChainEvidence, Self::Error>;
}

// Inputs (input.rs)
pub enum Network { Bitcoin, Testnet, Signet, Regtest }
pub struct OutPoint { pub txid: String, pub vout: u32 }
pub struct OutputRef { pub script_pubkey: Vec<u8>, pub outpoint: Option<OutPoint>,
                       pub value_sat: Option<u64>, pub derivation: Option<String> }
pub fn address_to_script(address: &str, network: Network) -> Result<bitcoin::ScriptBuf, InputError>;
pub fn parse_raw_tx(tx_hex: &str) -> Result<bitcoin::Transaction, InputError>;
pub fn derive_descriptor_outputs(input: &DescriptorInput, range: u32)
    -> Result<Vec<OutputRef>, InputError>;                                       // [added in phase 1]

// Classification (lib.rs, classify.rs, extract.rs)
pub fn recognize_output_type(script_pubkey: &bitcoin::Script) -> OutputType;
pub fn classify(script_pubkey: &bitcoin::Script, evidence: &ChainEvidence)
    -> Result<(ExposureLevel, Vec<Reason>), ShorguardError>;
pub fn classify_output(script_pubkey: &bitcoin::Script, evidence: &ChainEvidence)
    -> Classification;                    // [added in phase 1] type, level, reasons and flags
pub enum Flag { P2mrPreActivation }
pub fn extract_evidence(tx: &bitcoin::Transaction, prevout_scripts: &[Option<bitcoin::ScriptBuf>],
                        bip360_active: bool) -> Result<ChainEvidence, ShorguardError>;

// Report (report.rs)
pub struct ReportRequest {                         // [changed in phase 1]
    pub network: Network,
    pub addresses: Vec<String>,
    pub descriptors: Vec<String>,
    pub descriptor_range: Option<u32>,             // default 20 per chain
    pub raw_txs: Vec<RawTxInput>,                  // was Vec<String>
    pub evidence: Option<EvidenceFile>,
}
pub enum RawTxInput { Hex(String), WithPrevouts { hex: String, prevout_scripts: Vec<Option<String>> } }
pub fn build_report(request: &ReportRequest) -> Result<Report, ShorguardError>;
impl ReportRequest { pub fn from_json(json: &str) -> Result<Self, ShorguardError>; } // [added in phase 2]
```

Reasons for the phase 1 changes:
- `revealed_leaves` needs the leaf version and Merkle path. With bare bytes the P2MR root and
  branch hashes of the derived condition cannot be computed. The JSON form
  `{"version", "script", "path"}` is the one used by the BIP-362 test vectors.
- `InvalidPublicKey`: a P2PK, bare multisig or P2TR output whose keys are all invalid points is
  `UNDETERMINED` (reference convention); `UnrecognizedType` would be wrong for it.
  `CompleteHistoryNotDisclosed`: the reason for `EXPOSED_ON_SPEND`. No skeleton reason fit.
- `ReportRequest` needs a network, the user-supplied evidence file (the phase 1 source) and the
  prevout scripts of raw transactions, which extraction needs to find revealed scripts and leaves.
  In JSON a raw transaction can still be a bare hex string. Its `Debug` output redacts descriptors.
- `OwnSpend` and `PublishedKeyIndex` are kept but not produced in phase 1: a disclosure found in
  a supplied transaction is reported as `DerivedDisclosure`, whichever output's spend made it.

Design choices:
- `classify` is a pure function of `(script, evidence)`. It is deterministic and testable offline.
- `bitcoin::Script` from the `bitcoin` crate (0.32) is the script type. Keys are validated with
  libsecp256k1 (through `bitcoin`), including hybrid `06`/`07` parity checks.
- Matching follows the BIP-362 reference implementation (`exposure_classification.py`, commit
  `148e961804`) exactly, including its conventions where the draft leaves a choice open.
- P2MR leaf exception: under current consensus no leaf can require a post-quantum signature, so
  every revealed leaf discloses (draft, derived condition). The decision is made in one function,
  `leaf_requires_post_quantum_signature`; when it cannot tell, the leaf is not used to disclose.
- `extract_evidence` accepts `None` for a non-coinbase prevout ("unknown"): the input's pushed
  and witness keys still count, but no script or leaf is attributed to it.
- Descriptors use `miniscript` 13. A bare `xpub`/`ypub`/`zpub` (`tpub`/`upub`/`vpub` on test
  networks) becomes `pkh`/`sh(wpkh)`/`wpkh` over `<0;1>/*` (SLIP-132 convention). Extended
  private keys are refused, and error messages never echo the descriptor.

## 8. Output report format (JSON)

Schema version `0.1.0`. Field names are stable within a major schema version.

```json
{
  "schema_version": "0.1.0",
  "tool": { "name": "shorguard", "version": "0.2.2" },
  "rules": {
    "bip362_draft_version": "0.8.0",
    "bip362_status": "draft, not published (bitcoin/bips PR #2294)"
  },
  "chain": {
    "network": "bitcoin",
    "evaluated_height": null,
    "evaluated_block_hash": null
  },
  "sources": [
    { "kind": "none", "description": "structural classification only" }
  ],
  "counted": [
    "output type of each scriptPubKey",
    "public keys in the scriptPubKey itself (P2PK, bare multisig, P2TR)"
  ],
  "not_counted": [
    "unconfirmed (mempool) transactions",
    "stale blocks",
    "spends on forks that share Bitcoin's history",
    "extended public keys shared with third parties",
    "key reuse on sidechains or other protocols",
    "spend history, unless a source that provides it was used"
  ],
  "outputs": [
    {
      "outpoint": { "txid": "4a5e1e4baab89f3a32518a88c31bc87f618f76673e2cc77ab2127b7afdeda33b", "vout": 0 },
      "script_pubkey": "4104678afdb0fe5548271967f1a67130b7105cd6a828e03909a67962e0ea1f61deb649f6bc3f4cef38c4f35504e51ec112de5c384df7ba0b8d578a4c702b6bf11d5fac",
      "address": null,
      "output_type": "p2pk",
      "level": "EXPOSED_AT_REST",
      "action_key": "MIGRATE",
      "reasons": ["structural_public_key"],
      "flags": [],
      "value_sat": 5000000000
    }
  ],
  "summary": {
    "by_level": {
      "EXPOSED_AT_REST": { "count": 1, "value_sat": 5000000000 },
      "EXPOSED_ON_SPEND": { "count": 0, "value_sat": 0 },
      "NOT_EXPOSED": { "count": 0, "value_sat": 0 },
      "UNDETERMINED": { "count": 0, "value_sat": 0 }
    }
  },
  "disclaimer": "Quantum computers cannot break Bitcoin today. Levels describe confirmed on-chain public-key exposure only and are not a risk score."
}
```

Rules for the report:
- `counted` and `not_counted` are required and must be honest for the sources actually used.
- `flags` holds separate signals, e.g. `p2mr_pre_activation` or `out_of_band_disclosure_reported`. They
  never change `level`.
- `NOT_EXPOSED` will appear in summaries with count 0 today, because no deployed type qualifies.
- No seeds, private keys or xpubs are written to a report.

### 8.1 Optional wallet-UX display mapping (0.2.2)

Separate from the report, whose shape does not change. `build_display(&ReportRequest) ->
Result<DisplayReport, ShorguardError>` (`crates/shorguard/src/display.rs`) runs the same
classification as `build_report` and maps each output to a `DisplayLevel` (`NEEDS_ATTENTION`,
`INFORMATIONAL`, `NONE`, `UNDETERMINED`), following the Bitcoin Design guide, "Quantum-ready
wallet", section "Show exposure per coin" (https://deploy-preview-1256--bitcoin-design-site.netlify.app/guide/quantum-ready-wallet/today/#show-exposure-per-coin). A display level is not a BIP-362 level and
not a risk score. `display_level(output_type, level, taproot_spent_or_reused)` is the pure mapping:

1. `UNDETERMINED` -> `UNDETERMINED`, whatever the type.
2. `NOT_EXPOSED` -> `NONE`.
3. P2PK, bare multisig at `EXPOSED_AT_REST` -> `NEEDS_ATTENTION`.
4. P2TR at `EXPOSED_AT_REST` -> `NEEDS_ATTENTION` if the supplied data shows it spent or its
   key/script reused, else `INFORMATIONAL`. Evidence: `own_spend_counts` > 0 for the exact
   `scriptPubKey`; an input of a supplied raw transaction whose prevout script is the
   `scriptPubKey`; a revealed leaf whose leaf or branch hash equals the witness program. A P2TR
   output of a supplied transaction is not evidence, although its key goes into the published keys.
5. P2PKH, P2WPKH, P2SH, P2WSH, P2MR: `EXPOSED_AT_REST` -> `NEEDS_ATTENTION`, `EXPOSED_ON_SPEND` -> `NONE`.
6. Anything else -> `UNDETERMINED` (fail closed).

The display report has `mapping`, `source`, `disclaimer`, `tool_version`, `labels` (label and note
per display level), `outputs` (one per report output, same order: `index`, `outpoint`,
`script_pubkey`, `address`, `output_type`, the unchanged `level`, `display_level`, `label`, `note`,
`taproot_spent_or_reused` (P2TR only, else `null`)) and `summary` (count per display level). The
README shows an example.

JSON Schema: `schema/report-0.1.0.json` (added in phase 1). `reasons` may also contain
`invalid_public_key` and `complete_history_not_disclosed`; `sources[].kind` is `none`,
`raw_transactions` or `evidence_file`. `address` is filled in whenever the script has an address
on the report's network.

## 9. Test vectors

Two groups.

### 9.1 BIP-362 draft vectors (CC0-1.0)

`vectors/bip362_test_vectors.json`, copied from `duncan0k/pubkey-exposure-classification` at commit
`148e961804`. Counts: 14 script vectors, 20 history vectors, 75 classification vectors, 36 extraction
vectors. The reference runner says it checks the 24 vectors in the BIP document (11 script and 13
history). Phase 1 must run all of them and report pass counts per group.

### 9.2 Real mainnet cases

`vectors/mainnet_cases.json`, with raw transactions in `vectors/mainnet/*.hex`. Fetched on 8 Dec 2026 from
the blockstream.info and mempool.space Esplora APIs. Chain tip at fetch time: block 979,299. Each
transaction's txid was recomputed from its hex and matched.

| ID | Case | Expected level | Status |
| --- | --- | --- | --- |
| M01a | Genesis coinbase output `4a5e1e4b…a33b:0`, block 0, P2PK with uncompressed key | `EXPOSED_AT_REST` (structural) | Verified from the raw tx. It is BIP-362 script vector S01. The output is unspendable (a consensus quirk). |
| M01b | P2PKH address of the same key, uncompressed form: `1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa` | `EXPOSED_AT_REST` (derived) | Verified: HASH160 of the genesis public key is `62e907b1…8f18`, the key hash inside that address. Snapshot: 83,755 funded outputs, 0 spent. The BIP-362 draft uses this pair as its example. |
| M02 | Block 170 tx `f4184fc5…9e16` (first person-to-person payment). Spends the block 9 coinbase P2PK `0437cd7f…7c9:0` and pays 40 BTC change to a P2PK with the same key | `EXPOSED_AT_REST` (structural, P2PK) | Verified. Shows key reuse across P2PK outputs, not the hash-address case. |
| M03 | Tx `0fa1ae7c…9f39`, block 979,298. Spends P2WPKH `66ee9215…fa68:1` and sends change (output 0, 25,970,461 sat) back to the same P2WPKH script `0014b9b9…470b` (address `bc1qhxu7…vetmq`) | Output 0: `EXPOSED_AT_REST` (own confirmed spend published the key in the witness). Output 1 (different script): `UNDETERMINED` with this tx alone | Verified from raw tx and prevout. Output 0 unspent at tip. Address snapshot: 157 funded outputs, 155 spent. |
| M04 | Taproot activation block 709,632, tx `777c9986…0b78` output 0, P2TR, `bc1pveaamy…06f6` | `EXPOSED_AT_REST` (structural) | Verified. Spent at block 709,635 by a script-path spend. |

Caveats: address statistics are snapshots and change. M03 is a public address picked because it shows
reuse. Nothing about its owner is known or claimed.

## 10. Sabi / Spark integration

Source: Backend Builder's read-only research, `/workspace/research/sabi-onchain-exposure.md`
(Breez SDK Spark 0.29.0, tag / rev `9deac1b8`). Its own section 5 says it did not verify the BIP-362
level definitions. This section maps its findings to the draft levels. Anything not stated by either
source is marked as my inference.

### 10.1 What sits on-chain, and its BIP-362 level

All Spark on-chain outputs found are **P2TR, key-path only** (BIP-341 tweak with an empty script tree).

| Spark output (from the research) | Key in the output | On-chain when | BIP-362 level | Notes |
| --- | --- | --- | --- | --- |
| Static deposit address (Sabi's on-chain receive) | Aggregate: user key (`3'/0'`) + operators' key, tweaked | While a deposit is unclaimed. Reused by design. Funds sit there only briefly. | `EXPOSED_AT_REST` | Structural: P2TR. Reuse adds no *extra* key, the output key is already public. |
| Tree root / branch / node outputs | Aggregate, tweaked | Only if broadcast (exit). Otherwise only in pre-signed txs. | If on-chain: `EXPOSED_AT_REST`. If not on-chain: not classified (levels use confirmed chain data only). | Which root a leaf hangs under is controlled by the SSP / depositors (inferred by Backend Builder). |
| Leaf refund output (unilateral-exit endpoint) | User-only per-leaf key (`1'/hash(leaf_id)'`), tweaked | Only if a unilateral exit is broadcast | If on-chain: `EXPOSED_AT_REST` | Sabi's UI does not offer unilateral exit. |
| Watchtower / operator-broadcast exit output | Aggregate, tweaked | Once operators broadcast the direct tx | `EXPOSED_AT_REST` | Short-lived. |
| Cooperative exit / withdraw, refund destinations | External address chosen by the user | When used | Depends on that address's type | Not seed-derived by the SDK. |

The conclusion is simple: **every Spark on-chain output that exists is P2TR, so by BIP-362 it is
`EXPOSED_AT_REST`.** There is no "hidden key" state for these outputs. What varies is whether the output
exists on-chain at all, and for how long.

### 10.2 What Sabi can feed Shorguard

The SDK's public API exposes only: the deposit address string (`receivePayment`), deposit
`txid:vout` (`listUnclaimedDeposits`), and refund / recovery `txHex`. It returns no pubkey for deposit or
leaf keys, only the identity key (`getInfo`, `signMessage`). The x-only output key can be read from any
`bc1p` script or from parsed `txHex`. Deriving the seed-side pubkeys needs seed access plus the paths
(`m/8797555'/{account}'`, then `1'/{hash(leaf_id)}'` per leaf and `3'/0'` for static deposit).

Design rule: **Shorguard's core never takes a seed.** If Sabi wants per-key analysis, the Sabi app
derives the needed public keys itself and passes only public scripts or public keys to Shorguard.

### 10.3 What this means for the product

- For Spark balances, an "exposure label" adds little: the answer is fixed (P2TR, exposed at rest).
- The useful Sabi pieces are (a) explaining this honestly to users in plain words, and (b) classifying
  outputs the user controls outside Spark, such as external withdraw or refund destinations.
- Do not promise a migration flow in Sabi until a destination output type exists.

### 10.4 Open uncertainties (from Backend Builder's list, carried over)

1. Operator / SSP server behaviour was not read: how the SSP spends a claimed static-deposit UTXO, and
   whether on-chain roots can ever be keyed to a user-only key.
2. Whether per-leaf `verifying_public_key` stays equal to (user leaf key + SE key) through transfers.
3. Backend Builder had not verified the BIP-362 level definitions. This section uses the draft v0.8.0
   text.
4. Whether any other SDK version rotates the static key index (fixed at 0 in 0.29.0).
5. `exportUnilateralExitState` internals were not decoded.
6. Separate from quantum: on claim, the static-deposit private key is sent ECIES-encrypted to the SSP.
   That is a trust assumption.

## 11. FFI and bindings

| Target | Crate | Tool | Shape |
| --- | --- | --- | --- |
| Dart / Flutter | `dart/rust` (crate `shorguard_dart`) | flutter_rust_bridge 2.x (2.13.0 on crates.io at time of writing) | Functions take and return JSON strings: `classify_json(request_json) -> report_json`, `display_json(request_json) -> display_json` (0.2.2, section 8.1). Keeps the bridge surface tiny and stable. |
| Browser | `crates/shorguard-wasm` | wasm-bindgen (0.2.130 on crates.io at time of writing) | Same JSON-in / JSON-out functions. All work happens in the browser. No fetch. |
| CLI | `crates/shorguard-cli` | `clap` 4 (built) | `shorguard check [INPUT]... [--file PATH] [--evidence file.json] [--json]`; builds a `ReportRequest` and prints the report. See README "Usage". |

Why JSON at the boundary: it avoids mirroring every Rust type in Dart and JS, and the report schema is
the contract. Both bindings parse the request with `ReportRequest::from_json`.

Status (phase 2):
- Browser: built. Exports `classify_json(request_json)`, `display_json(request_json)` (the
  optional wallet-UX labels of section 8.1, since 0.2.2), `core_version()` and one helper,
  `request_from_text(text, network, descriptor_range)`, which turns pasted lines into a request
  with the CLI's detection rules. Errors are thrown as strings. The crate uses no browser API.
  `web/` holds a static offline checker page built on it.
- Dart / Flutter: built. The crate `shorguard_dart` in `dart/rust` exposes `api::classify_json`,
  `api::display_json` (since 0.2.2) and `api::core_version`; flutter_rust_bridge 2.13.0 generated `src/frb_generated.rs` and the
  Dart API in `dart/lib/src/rust/`. `dart/` is a Flutter FFI plugin (package `shorguard`) that
  builds the crate with cargokit. The crate lives inside the package so that it ships on
  pub.dev, and depends on `shorguard` from crates.io (patched to the local core in the
  workspace). The generated FFI code uses `unsafe` and `#[no_mangle]`, so the crate root has
  `deny(unsafe_code)` with an `allow` on `frb_generated` only, and `api.rs` keeps
  `forbid(unsafe_code)`.

## 12. Phase plan (week counts are estimates for focused solo work)

| Phase | Scope | Estimate |
| --- | --- | --- |
| 0 | This spec, README, kickoff prompt, skeleton that compiles, vectors collected | done (this folder) |
| 1 | Offline classifier: output-type recognition, structural levels, evidence model, partial-history rules, fail-closed rule, address and descriptor input, BIP-362 vectors, mainnet cases, JSON report | 3 to 4 weeks |
| 2 | Evidence extraction from raw transactions; published-key index / exposure-table reader (offline); CLI; wasm build; Dart package via flutter_rust_bridge | 3 to 4 weeks |
| 3 | Optional source adapters (local node, self-hosted Electrum); Sabi integration for explanation and external outputs; docs and guides in English, Hausa, Yoruba | 3 to 4 weeks |
| 4 | Post-quantum output types and migration helpers, only after proposals are written and reviewed | open-ended |

Sako (Cashu ecash by SMS) comes first in Sabi's near-term plan. Shorguard phase 1 is planned to start
after it, around Feb 2027.

## 13. Naming and license

- Name: **Shorguard**, picked by Auwal. Availability of the name on crates.io and pub.dev was checked on
  8 Dec 2026 (both returned "not found"). Nothing was reserved.
- License: MIT (see `LICENSE`).
- The BIP-362 vectors are CC0-1.0 and the draft text is BSD-2-Clause OR CC0-1.0. Keep their notices if
  copied.
