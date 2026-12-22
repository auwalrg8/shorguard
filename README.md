# Shorguard

[![CI](https://github.com/auwalrg8/shorguard/actions/workflows/ci.yml/badge.svg)](https://github.com/auwalrg8/shorguard/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/shorguard)](https://crates.io/crates/shorguard)
[![pub package](https://img.shields.io/pub/v/shorguard)](https://pub.dev/packages/shorguard)

Shorguard is an open-source toolkit that checks whether the public key protecting a Bitcoin output has
already been published on the blockchain. It follows the four exposure levels of the draft BIP-362
("Output Public Key Exposure Classification"), which is not published or ratified yet.

**Quantum computers cannot break Bitcoin today.** Shorguard does not make any coin "quantum-safe", and
it does not score risk. It reports what the confirmed chain shows, and it says what it did not check.

![How Shorguard works: inputs (addresses, descriptors or xpubs, raw transactions, UTXO set (planned), evidence file) go into the offline Rust core, which applies the draft BIP-362 rules and produces a JSON exposure report with one of four exposure levels. Delivery: Rust crate (built), CLI (built), WebAssembly checker (built), Dart/Flutter package (built).](docs/shorguard-how-it-works.png)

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
        D2["CLI shorguard check (built)"]
        D3["WASM in-browser checker (built)"]
        D4["Dart/Flutter package for wallets like Sabi (built)"]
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
    ROOT --> CLI["crates/shorguard-cli<br/>command-line tool (built)"]
    ROOT --> WASM["crates/shorguard-wasm<br/>browser bindings (built)"]
    ROOT --> DARTPKG["dart/<br/>Flutter plugin package shorguard<br/>(Rust side in dart/rust)"]
    ROOT --> WEB["web/<br/>offline browser checker (built)"]
    ROOT --> VEC["vectors/<br/>BIP-362 test vectors, mainnet cases"]
    ROOT --> SCH["schema/<br/>report-0.1.0.json"]
    ROOT --> EX["examples/<br/>sample inputs and expected CLI output"]
    ROOT --> GH[".github/workflows/<br/>CI and release"]
    CLI --> CORE
    WASM --> CORE
    WEB --> WASM
    DARTPKG --> CORE
```

The graphic above is rendered from `docs/shorguard-how-it-works.html` (see the comment at the top of
that file for the command).

## What it is

- A Rust core crate, `shorguard`, with no network code. It is offline by default.
- A command-line tool, `shorguard check`, built on the core. It is offline too.
- A browser build (WebAssembly, `crates/shorguard-wasm`) and a static offline checker page
  (`web/`). Classification runs in the tab; the page makes no network requests.
- A Flutter plugin package (`dart/`, Dart package `shorguard`) built with flutter_rust_bridge,
  for Sabi Wallet and other Flutter apps. Its Rust side is `dart/rust`.
- Built by the Sabi Wallet project.

## Status

Phase 1 (offline classifier) is implemented in the core crate: output-type recognition, the
structural and derived conditions, partial-history rules, evidence extraction from raw
transactions, address and descriptor input, and the JSON report (`schema/report-0.1.0.json`).
All BIP-362 draft test vectors and the mainnet cases in `vectors/` pass (`cargo test`). The CLI
(`shorguard check`) is built on the core; see [Usage](#usage).

Phase 2 bindings (0.2.0):

| Part | State |
| --- | --- |
| `shorguard-wasm`: `classify_json`, `display_json`, `core_version`, `request_from_text` via wasm-bindgen | Built. Tested natively; CI checks and builds it for `wasm32-unknown-unknown`. |
| `web/` offline checker page | Built. Deployed to GitHub Pages at <https://auwalrg8.github.io/shorguard/> on each push to `main`; see [`web/README.md`](web/README.md). |
| `dart/` Flutter plugin (Rust side `dart/rust`): `classifyJson`, `displayJson`, `coreVersion` (flutter_rust_bridge 2.13.0) | Built. Dart bindings generated and tested with `flutter test` against the native library on Windows; CI runs them on Linux. Not yet built into an Android or iOS app. See [`dart/README.md`](dart/README.md). |
| UTXO set input, published-key index | Planned. |

The core crate `shorguard` 0.2.1 is on crates.io
([crates.io/crates/shorguard](https://crates.io/crates/shorguard)), and the Dart package
`shorguard` 0.2.1 is on pub.dev ([pub.dev/packages/shorguard](https://pub.dev/packages/shorguard)).
The CLI and WebAssembly crates are not published to a registry. Prebuilt CLI binaries are attached to
the [GitHub releases](https://github.com/auwalrg8/shorguard/releases).

Install (version 0.2.2):

```toml
# Cargo.toml (Rust)
[dependencies]
shorguard = "0.2.2"
```

```yaml
# pubspec.yaml (Dart / Flutter)
dependencies:
  shorguard: ^0.2.2
```

Shorguard was cross-checked against [BTC Migration Kit](https://btcmigrationkit.com)'s 103 known-answer mainnet outputs at block 975,019, with the same level on all 103. The data and the test are in [`vectors/cross-check/btc-migration-kit-975019/`](vectors/cross-check/btc-migration-kit-975019/). Thanks to Mounir R'Quiba for running the cross-check and contributing it in [#13](https://github.com/auwalrg8/shorguard/pull/13).

## Usage

The CLI is not published to crates.io. Download a prebuilt binary from the
[GitHub releases](https://github.com/auwalrg8/shorguard/releases), or build it from this repository
(Rust 1.85 or newer):

```sh
cargo build --release -p shorguard-cli     # binary: target/release/shorguard
# or run it in place:
cargo run -q -p shorguard-cli -- check <INPUT>
```

`shorguard check` takes public data only, and detects what each input is:

```sh
# An address, a descriptor, an extended public key (xpub/ypub/zpub), or a raw transaction in hex
shorguard check bc1pveaamy78cq5hvl74zmfw52fxyjun3lh7lgt44j03ygx02zyk8lesgk06f6
shorguard check --range 5 'wpkh(xpub.../0/*)'
shorguard check "$(cat vectors/mainnet/genesis_coinbase_4a5e1e4b.hex)"

# A file: a text list (one input per line, `#` comments) or a JSON request (see below)
shorguard check --file examples/addresses.txt
shorguard check --file examples/request.json

# Standard input, same formats as --file (`-`, or no INPUT when stdin is not a terminal)
cat examples/addresses.txt | shorguard check

# A user-supplied evidence file, another network, the JSON report
shorguard check --evidence examples/evidence.json 1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa
shorguard check --network testnet tb1qw508d6qejxtdg4y5r3zarvary0c5xw7kxpjzsx
shorguard check --json --file examples/request.json
```

Real output of the evidence-file example (exit code 1). The evidence file lists the genesis public
key, which was published in block 0, so the P2PKH address of that key is `EXPOSED_AT_REST`:

```text
$ shorguard check --evidence examples/evidence.json 1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa
shorguard 0.2.2: public-key exposure report (offline)
Rules: BIP-362 draft v0.8.0 (draft, not published (bitcoin/bips PR #2294))
Network: bitcoin    Evaluated height: 979299
Source: evidence_file (example: the genesis coinbase public key, published in block 0 (public
  data))

Outputs: 1

[1] 1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa
    type:     p2pkh
    level:    EXPOSED_AT_REST    action: MIGRATE
    reason:   derived_disclosure: a public key, script or leaf published in the supplied data
              matches this output's hash

Summary by level:
  EXPOSED_AT_REST      1
  EXPOSED_ON_SPEND     0
  NOT_EXPOSED          0  (the draft says no deployed output type qualifies)
  UNDETERMINED         0

What was counted:
  - output type of each scriptPubKey
  - public keys in the scriptPubKey itself (P2PK, bare multisig, P2TR)
  - published keys, revealed scripts and revealed leaves listed in the evidence file (not
    verified by shorguard)
What was not counted:
  - unconfirmed (mempool) transactions
  - stale blocks
  - spends on forks that share Bitcoin's history
  - extended public keys shared with third parties
  - key reuse on sidechains or other protocols
  - compromise or publication of keys by anyone holding them
  - an index of published keys (none consulted): P2PK and bare multisig outputs are often
    missing from address-indexed history
  - complete confirmed history: hash-committed outputs (P2PKH, P2WPKH, P2SH, P2WSH, P2MR) with
    no disclosure found are UNDETERMINED, not EXPOSED_ON_SPEND
  - spend history, unless a source that provides it was used

Exposure levels, not a risk score. Quantum computers cannot break Bitcoin today.
```

Without the evidence file, the same address is `UNDETERMINED` (exit code 3): from the address alone
shorguard cannot rule out that the key was published, and it never assumes `EXPOSED_ON_SPEND`.

`--json` prints exactly the core report and nothing else on stdout; it follows
[`schema/report-0.1.0.json`](schema/report-0.1.0.json). Errors go to stderr.

The JSON request accepted by `--file` and stdin (every field optional, unknown fields rejected):

```json
{
  "network": "bitcoin",
  "addresses": ["bc1q..."],
  "descriptors": ["wpkh(xpub.../0/*)", "zpub..."],
  "descriptor_range": 20,
  "raw_txs": [
    "0100...",
    { "hex": "0200...", "prevout_scripts": ["0014...", null] }
  ],
  "evidence": { "published_keys": ["04..."] }
}
```

`raw_txs` are treated as confirmed best-chain transactions: their outputs are classified, and the
keys, scripts and leaves they reveal are used as evidence. `evidence` has the shape of an
`--evidence` file (SPEC.md section 4.1). More examples, with their expected output, are in
[`examples/`](examples/README.md). Run `shorguard check --help` for every option.

### Exit codes

| Code | Meaning |
| --- | --- |
| 0 | Nothing exposed: every output is `NOT_EXPOSED`, or there are no outputs. No deployed output type is `NOT_EXPOSED` under the draft, so in practice 0 only happens when the input yields no outputs. |
| 1 | At least one output is `EXPOSED_AT_REST` or `EXPOSED_ON_SPEND` (also when others are `UNDETERMINED`). |
| 2 | Usage or input error: bad flag, unreadable file, unparsable input, or input that is not supported yet. |
| 3 | No output is exposed, but at least one is `UNDETERMINED`. |

### CLI limits

- Offline: the CLI opens no sockets and makes no network requests. It reads only the arguments,
  files and standard input you give it.
- No UTXO set yet. UTXO lists, Bitcoin Core `dumptxoutset` snapshots, `txid:vout` lookups and
  network sources give a "not supported yet" error (exit code 2), never a made-up result.
- Without spend history, hash-committed outputs (P2PKH, P2WPKH, P2SH, P2WSH) are `UNDETERMINED`.
  Supply raw transactions or an evidence file to show what the chain revealed.
- The levels follow BIP-362 draft v0.8.0, which is not published and may change.

## Browser checker

`web/` is a static page that runs the core as WebAssembly. Paste addresses, descriptors or
xpubs, raw transaction hex, or a JSON request; it shows each output's level and the JSON report.

Open it at <https://auwalrg8.github.io/shorguard/>. The workflow `.github/workflows/pages.yml` builds it from `main`. To run
it yourself instead:

```sh
rustup target add wasm32-unknown-unknown
web/build.sh                          # needs wasm-pack or wasm-bindgen-cli, and clang for wasm32
python3 -m http.server -d web 8000    # then open http://localhost:8000
```

The page loads only its own files, and its Content-Security-Policy blocks every other host. The
WebAssembly crate uses no browser API. See [`web/README.md`](web/README.md).

## Flutter package

`dart/` is a Flutter FFI plugin. Add it to an app from git (`path: dart`); its build compiles
the Rust crate in `dart/rust` with cargokit, so the build machine needs rustup. Then:

```dart
await RustLib.init();
final report = jsonDecode(await classifyJson(requestJson: jsonEncode({'addresses': [address]})));
```

See [`dart/README.md`](dart/README.md).

## Wallet-UX display mapping

Optional, since 0.2.2. Next to the BIP-362 level, Shorguard can suggest the label a wallet could
show for each coin, following the Bitcoin Design guide, "Quantum-ready wallet", section
["Show exposure per coin"](https://deploy-preview-1256--bitcoin-design-site.netlify.app/guide/quantum-ready-wallet/today/#show-exposure-per-coin). The mapping is additive: the four BIP-362 levels, their
reasons and action keys, and the report (`schema/report-0.1.0.json`) are unchanged. A display
label is not a BIP-362 level and not a risk score.

| Output | BIP-362 level | Display level | Label |
| --- | --- | --- | --- |
| Any type, including unrecognized types, invalid public keys and incomplete history | `UNDETERMINED` | `UNDETERMINED` | Undetermined (never collapsed into None) |
| P2PK, bare multisig | `EXPOSED_AT_REST` | `NEEDS_ATTENTION` | Needs attention |
| P2TR, the supplied data shows it spent or its key/script reused | `EXPOSED_AT_REST` | `NEEDS_ATTENTION` | Needs attention |
| P2TR, otherwise | `EXPOSED_AT_REST` | `INFORMATIONAL` | Informational (neutral note, no warning) |
| P2PKH, P2WPKH, P2SH, P2WSH, P2MR: key or script revealed by an earlier spend or reuse | `EXPOSED_AT_REST` | `NEEDS_ATTENTION` | Needs attention |
| P2PKH, P2WPKH, P2SH, P2WSH, P2MR: complete history, nothing revealed | `EXPOSED_ON_SPEND` | `NONE` | None |
| Any type | `NOT_EXPOSED` | `NONE` | None |
| Any other combination | | `UNDETERMINED` | Undetermined (fail closed) |

A P2TR output counts as spent or reused only on this evidence: a positive `own_spend_counts` entry
for its exact `scriptPubKey`; a supplied raw transaction with an input whose prevout script is its
`scriptPubKey`; or a revealed leaf whose leaf or branch hash equals its 32-byte witness program.
Raw transactions publish the output key of every P2TR *output* they create; that alone is not
evidence of a spend.

The Informational note, adapted from the guide: "Taproot addresses show their public key on the
blockchain. A future bitcoin upgrade may make it possible to protect coins like this one without
moving them. There's nothing you need to do right now."

API: `shorguard::build_display(&request)` (Rust), `display_json(request_json)` (WebAssembly),
`displayJson(requestJson:)` and `ShorguardDisplayLevel` (Dart). They take the same request as the
report and return a separate display report, with one entry per report output in the same order:

```json
{
  "mapping": "bitcoin-design-quantum-ready-wallet",
  "source": "Bitcoin Design guide, \"Quantum-ready wallet\", section \"Show exposure per coin\" (https://...)",
  "disclaimer": "Optional wallet-UX display mapping. Display labels are not BIP-362 levels and not a risk score; the BIP-362 level stays the classification.",
  "tool_version": "0.2.2",
  "labels": {
    "NEEDS_ATTENTION": { "label": "Needs attention", "note": "..." },
    "INFORMATIONAL": { "label": "Informational", "note": "Taproot addresses show their public key ..." },
    "NONE": { "label": "None", "note": "..." },
    "UNDETERMINED": { "label": "Undetermined", "note": "..." }
  },
  "outputs": [
    {
      "index": 0,
      "outpoint": null,
      "script_pubkey": "5120...",
      "address": "bc1p...",
      "output_type": "p2tr",
      "level": "EXPOSED_AT_REST",
      "display_level": "INFORMATIONAL",
      "label": "Informational",
      "note": "Taproot addresses show their public key on the blockchain. ...",
      "taproot_spent_or_reused": false
    }
  ],
  "summary": { "NEEDS_ATTENTION": 0, "INFORMATIONAL": 1, "NONE": 0, "UNDETERMINED": 0 }
}
```

`taproot_spent_or_reused` is `null` for every type but P2TR. The web checker shows the label next
to each output's level. The CLI output is unchanged.

## Honest limits

- The rules come from a draft (BIP-362 v0.8.0). They may change.
- A result of "not exposed" from confirmed chain data does not prove a key was never revealed. Keys can
  leak off-chain, in the mempool, in stale blocks, on forks, or through a shared extended public key.
- When Shorguard cannot tell, it reports `UNDETERMINED`, which the draft treats like "migrate".
- No post-quantum output type is live on Bitcoin, so there is no "safe" destination to migrate to yet.

## License

MIT. See `LICENSE`. The BIP-362 test vectors in `vectors/` are CC0-1.0.
