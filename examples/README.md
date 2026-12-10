# Examples

Sample inputs for `shorguard check` and the output the CLI produces for them. All data is public:
mainnet addresses and transactions from `vectors/mainnet_cases.json`, and the BIP 32 test vector 1
master xpub (test data, not a wallet). No private keys or seeds.

Run from the repository root (`cargo run -q -p shorguard-cli -- <arguments>`, or `shorguard` if
installed):

| Example | Command | Exit code | Expected output |
| --- | --- | --- | --- |
| Address list (text) | `shorguard check --file examples/addresses.txt` | 1 | `addresses.expected.txt` / `.json` |
| ReportRequest JSON with raw transactions | `shorguard check --file examples/request.json` | 1 | `request.expected.txt` / `.json` |
| Descriptor (BIP 32 test xpub) | `shorguard check --range 3 --file examples/descriptor.txt` | 3 | `descriptor.expected.txt` / `.json` |
| Evidence file | `shorguard check --evidence examples/evidence.json 1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa` | 1 | `evidence.expected.txt` / `.json` |

Add `--json` to get the `.expected.json` form. The test
`crates/shorguard-cli/tests/examples.rs` re-runs every example and compares the output with these
files. After an intended change, regenerate them with
`SHORGUARD_BLESS=1 cargo test -p shorguard-cli --test examples` and review the diff.

What the examples show:

- `addresses.txt`: with addresses alone, the P2TR output is `EXPOSED_AT_REST` (its key is in the
  scriptPubKey), while the P2PKH and P2WPKH addresses are `UNDETERMINED`: no spend history was
  supplied, and shorguard never assumes `EXPOSED_ON_SPEND`.
- `request.json`: adding the genesis transaction makes `1A1z...` `EXPOSED_AT_REST` (its key was
  published in the genesis P2PK output), and the M03 transaction with its prevout script makes the
  reused P2WPKH change output `EXPOSED_AT_REST`.
- `evidence.json`: the same genesis-key disclosure, supplied as a user evidence file.
