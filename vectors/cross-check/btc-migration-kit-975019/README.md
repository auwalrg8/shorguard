# Cross-check: BTC Migration Kit known answers at block 975,019

103 real mainnet outputs (40 scripts) and the level each gets at block 975,019
(`0000000000000000000158c9898f947463d71d98c97f1dad1639e25114a1dae6`), run through Shorguard and
compared with [BTC Migration Kit](https://btcmigrationkit.com). Shorguard gives every one of the
103 outputs the same level as the kit, in all three runs below.

## Where it comes from

The outputs are the known-answer set of BTC Migration Kit,
[`vectors/known-answers-975019`](https://github.com/btcmigrationkit/btc-migration-kit/tree/cb8a224cd60e8444f3019a99ecc9e4679280e88a/vectors/known-answers-975019)
(commit `cb8a224`). That set was read from mempool.space and blockstream.info as the chain stood at
block 975,019, each transaction checked against its txid and a Merkle proof; its levels were
established by its own script (`refetch.mjs`), not by the kit's code. Its README explains how each
script was chosen and how each level was established.

## Files

| File | What it holds |
| --- | --- |
| `request.json` | A Shorguard request (`ReportRequest`): the 127 transactions of the histories of the 40 scripts up to block 975,019, each with its `prevout_scripts`, and an `evidence` object with the confirmed spend count of each script at that block, `complete: false`, the block height and hash. Built from `facts-975019-mempool.space.json` of the set (the facts read from blockstream.info are the same). About 1 MB, nearly all of it transaction hex. |
| `expected-levels.tsv` | One row per output (outpoint, script name in the kit's set, type) with the expected level in each run. `not established` marks the 8 outputs whose level under a complete history the kit's facts do not settle. |

Shorguard classifies every output of the 127 transactions (9,227); only the 103 listed are compared.

## The three runs

| Run | Request | Outputs compared | Differences |
| --- | --- | --- | --- |
| Partial history, with spend counts | `request.json` as it is | 103 | 0 |
| Partial history, without spend counts | `evidence.own_spend_counts` removed | 103 | 0 |
| Complete history | `evidence.complete` set to `true` | 95 | 0 |

In the third run, the 8 outputs left out are P2PKH, P2WPKH and P2WSH outputs whose scripts were spent
after the block. Shorguard gives them `EXPOSED_ON_SPEND`, which is right for the request as given;
the kit leaves their level under a complete history open, since its facts cannot rule out a
disclosure elsewhere at or below the block.

## Run it again

`crates/shorguard/tests/cross_check.rs` runs the three requests and checks every level:

```sh
cargo test -p shorguard --test cross_check
```

With the CLI:

```sh
shorguard check --json --file vectors/cross-check/btc-migration-kit-975019/request.json
```

The other two runs are the same file with `jq 'del(.evidence.own_spend_counts)'` or
`jq '.evidence.complete = true'` applied first.

## Licence

These files are contributed under this repository's MIT licence (see `LICENSE`). The same data are
part of BTC Migration Kit, under MIT or Apache-2.0. The transactions themselves are public
blockchain data.
