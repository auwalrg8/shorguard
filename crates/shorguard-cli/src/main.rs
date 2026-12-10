//! `shorguard` command-line tool: classifies Bitcoin outputs by public-key exposure using the
//! draft BIP-362 levels implemented in the `shorguard` core crate.
//!
//! Offline: this program opens no sockets and makes no network requests. It reads only the
//! arguments, files and standard input the user gives it.

mod inputs;
mod render;

use std::io::{IsTerminal, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand, ValueEnum};
use shorguard::{build_report, Network, Report};

/// Exit code: nothing exposed (every output `NOT_EXPOSED`, or no outputs).
const EXIT_NOT_EXPOSED: u8 = 0;
/// Exit code: at least one output `EXPOSED_AT_REST` or `EXPOSED_ON_SPEND`.
const EXIT_EXPOSED: u8 = 1;
/// Exit code: usage or input error.
const EXIT_INPUT_ERROR: u8 = 2;
/// Exit code: nothing exposed, but at least one output `UNDETERMINED`.
const EXIT_UNDETERMINED: u8 = 3;

const ABOUT: &str = "Classify Bitcoin outputs by public-key exposure, following the levels of the \
draft BIP-362 (not published). Offline: no network access.";

const EXIT_CODES_HELP: &str = "\
Exit codes:
  0  Nothing exposed: every output is NOT_EXPOSED, or there are no outputs.
     No deployed output type is NOT_EXPOSED under the draft, so in practice 0 only
     happens when the input yields no outputs.
  1  At least one output is EXPOSED_AT_REST or EXPOSED_ON_SPEND
     (also when some other outputs are UNDETERMINED).
  2  Usage or input error: bad flag, unreadable file, unparsable or unsupported input.
  3  No output is exposed, but at least one is UNDETERMINED.";

const CHECK_AFTER_HELP: &str = "\
Inputs (public data only; never enter seeds or private keys):
  INPUT may be an address, an output descriptor, an extended public key
  (xpub/ypub/zpub, or tpub/upub/vpub on test networks) or a raw transaction in hex.
  The kind is detected automatically. `-` reads standard input. With no INPUT and no
  --file, standard input is read when it is not a terminal.

  --file and standard input accept either of:
  * A text list: one address, descriptor, extended public key or raw transaction hex
    per line. Blank lines and lines starting with `#` are ignored.
  * A JSON request (the core's ReportRequest). Every field is optional; unknown
    fields are rejected:
      {
        \"network\": \"bitcoin\",            // bitcoin | testnet | signet | regtest
        \"addresses\": [\"bc1q...\"],
        \"descriptors\": [\"wpkh(xpub.../0/*)\", \"zpub...\"],
        \"descriptor_range\": 20,          // indexes derived per chain
        \"raw_txs\": [
          \"0100...\",                       // confirmed transaction hex, or:
          { \"hex\": \"0200...\", \"prevout_scripts\": [\"0014...\", null] }
        ],
        \"evidence\": { ... }              // same shape as an --evidence file
      }
  Outputs of raw transactions are classified, and the keys, scripts and leaves they
  reveal are used as evidence. Raw transactions are treated as confirmed best-chain
  data: only supply confirmed transactions.

Evidence file (--evidence), every field optional, unknown fields rejected:
  { \"description\": \"...\", \"published_keys\": [\"02...\"], \"revealed_scripts\": [\"5221...\"],
    \"revealed_leaves\": [{\"version\": 192, \"script\": \"20...ac\", \"path\": [\"<32-byte hex>\"]}],
    \"own_spend_counts\": {\"<scriptPubKey hex>\": 3}, \"complete\": false,
    \"bip360_active\": false, \"evaluated_height\": 979299, \"evaluated_block_hash\": null }

Not supported yet (exit code 2): UTXO sets and Bitcoin Core dumptxoutset snapshots,
outpoint (txid:vout) lookups and network sources. Without spend history, hash-committed
outputs (P2PKH, P2WPKH, P2SH, P2WSH) are UNDETERMINED, never EXPOSED_ON_SPEND.

Offline: shorguard opens no sockets and makes no network requests. Descriptors and
extended public keys are used locally to derive scripts and are never written to the
report.

Levels are exposure levels, not a risk score. Quantum computers cannot break Bitcoin today.
";

#[derive(Parser, Debug)]
#[command(
    name = "shorguard",
    version,
    about = ABOUT,
    after_help = EXIT_CODES_HELP,
    arg_required_else_help = true,
    disable_help_subcommand = true
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// Classify addresses, descriptors, extended public keys or raw transactions
    #[command(after_help = format!("{CHECK_AFTER_HELP}\n{EXIT_CODES_HELP}"))]
    Check(CheckArgs),
}

#[derive(clap::Args, Debug)]
struct CheckArgs {
    /// Address, descriptor, extended public key or raw transaction hex; `-` for stdin
    #[arg(value_name = "INPUT")]
    inputs: Vec<String>,

    /// Read inputs from a file: a JSON request or a text list (see below)
    #[arg(long, short = 'f', value_name = "PATH")]
    file: Vec<PathBuf>,

    /// Network for decoding addresses and keys [default: bitcoin]
    #[arg(long, short = 'n', value_enum, value_name = "NETWORK")]
    network: Option<NetworkArg>,

    /// User-supplied evidence file (JSON, see below)
    #[arg(long, short = 'e', value_name = "PATH")]
    evidence: Option<PathBuf>,

    /// Indexes derived per chain from ranged descriptors [default: 20]
    #[arg(long, short = 'r', value_name = "N")]
    range: Option<u32>,

    /// Print the JSON report (schema/report-0.1.0.json) instead of text
    #[arg(long)]
    json: bool,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, ValueEnum)]
enum NetworkArg {
    Bitcoin,
    Testnet,
    Signet,
    Regtest,
}

impl From<NetworkArg> for Network {
    fn from(n: NetworkArg) -> Self {
        match n {
            NetworkArg::Bitcoin => Network::Bitcoin,
            NetworkArg::Testnet => Network::Testnet,
            NetworkArg::Signet => Network::Signet,
            NetworkArg::Regtest => Network::Regtest,
        }
    }
}

fn main() -> ExitCode {
    // clap exits with code 2 on usage errors and 0 for --help / --version.
    let cli = Cli::parse();
    match cli.command {
        Command::Check(args) => match check(&args) {
            Ok(code) => ExitCode::from(code),
            Err(msg) => {
                eprintln!("error: {msg}");
                ExitCode::from(EXIT_INPUT_ERROR)
            }
        },
    }
}

fn check(args: &CheckArgs) -> Result<u8, String> {
    let options = inputs::Options {
        network: args.network.map(Network::from),
        range: args.range,
        evidence: args.evidence.clone(),
    };
    let request = inputs::collect(&args.inputs, &args.file, &options)?;
    let report = build_report(&request).map_err(|e| {
        // The core wraps input errors that already say "invalid input".
        e.to_string()
            .replace("invalid input: invalid input: ", "invalid input: ")
    })?;

    let mut out = std::io::stdout().lock();
    let text = if args.json {
        format!("{}\n", report.to_json_pretty())
    } else {
        let color = std::io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none();
        render::text(&report, color)
    };
    // A closed pipe (e.g. `| head`) is not an input error; the exit code still reports levels.
    let _ = out.write_all(text.as_bytes()).and_then(|_| out.flush());
    Ok(exit_code(&report))
}

/// Exit code for a report: 1 if anything is exposed, else 3 if anything is undetermined, else 0.
fn exit_code(report: &Report) -> u8 {
    let s = &report.summary.by_level;
    if s.exposed_at_rest.count > 0 || s.exposed_on_spend.count > 0 {
        EXIT_EXPOSED
    } else if s.undetermined.count > 0 {
        EXIT_UNDETERMINED
    } else {
        EXIT_NOT_EXPOSED
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn cli_definition_is_valid() {
        Cli::command().debug_assert();
    }
}
