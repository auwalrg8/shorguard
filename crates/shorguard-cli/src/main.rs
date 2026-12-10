//! Stub CLI. Only `--help` and `--version` work so far; report output comes in a later phase
//! (see SPEC.md). Arguments are parsed by hand to keep the dependency list short.

use std::process::ExitCode;

fn help_text() -> String {
    format!(
        "\
shorguard {version}
Classify Bitcoin outputs by public-key exposure, following the draft BIP-362 (v{draft}) levels.
Offline: no network access.

This command-line tool is a stub. Classification is available in the `shorguard` library crate;
CLI commands are not implemented yet. See SPEC.md.

Usage: shorguard [OPTIONS]

Options:
  -h, --help       Print this help and exit
  -V, --version    Print the version and exit
",
        version = shorguard::VERSION,
        draft = shorguard::BIP362_DRAFT_VERSION,
    )
}

fn main() -> ExitCode {
    let mut args = std::env::args_os().skip(1);
    if let Some(first) = args.next() {
        if args.next().is_none() {
            match first.to_str() {
                Some("-h" | "--help") => {
                    print!("{}", help_text());
                    return ExitCode::SUCCESS;
                }
                Some("-V" | "--version") => {
                    println!("shorguard {}", shorguard::VERSION);
                    return ExitCode::SUCCESS;
                }
                _ => {}
            }
        }
    }

    // Everything else keeps the original stub behaviour.
    eprintln!(
        "shorguard {} (stub): not implemented yet. See SPEC.md.",
        shorguard::VERSION
    );
    ExitCode::from(2)
}
