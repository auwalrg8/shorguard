//! Stub CLI. Phase 1 adds argument parsing (a plain parser or `clap`) and report output.

use std::process::ExitCode;

fn main() -> ExitCode {
    eprintln!(
        "shorguard {} (stub): not implemented yet. See SPEC.md.",
        shorguard::VERSION
    );
    ExitCode::from(2)
}
