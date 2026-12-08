//! # shorguard
//!
//! Classifies Bitcoin outputs by public-key exposure using the four levels of the draft
//! **BIP-362, "Output Public Key Exposure Classification"** (status: Draft, not published;
//! bitcoin/bips pull request #2294). The design is in `SPEC.md` at the workspace root.
//!
//! Quantum computers cannot break Bitcoin today. This crate reports what the chain shows about
//! public keys. It does not score risk and it does not make anything "quantum-safe".
//!
//! The core is offline by design: it performs no network access and holds no keys. Chain
//! evidence is supplied by the caller through [`EvidenceProvider`] or [`Evidence`].
//!
//! Status: skeleton. Every function that returns [`ShorguardError::NotImplemented`] is a stub.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod evidence;
mod input;
mod level;
mod output_type;
mod report;

pub use evidence::{ChainEvidence, Evidence, EvidenceProvider};
pub use input::{
    address_to_script, parse_raw_tx, DescriptorInput, InputError, Network, OutPoint, OutputRef,
};
pub use level::{ActionKey, ExposureLevel, Reason};
pub use output_type::OutputType;
pub use report::{build_report, OutputReport, Report, ReportRequest};

/// Crate version, taken from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The draft BIP-362 text this implementation follows.
pub const BIP362_DRAFT_VERSION: &str = "0.8.0";

/// Errors returned by shorguard.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ShorguardError {
    /// The function is a stub and has not been implemented yet.
    #[error("not implemented yet: {0}")]
    NotImplemented(&'static str),
    /// Input could not be parsed (bad hex, bad address, bad descriptor, ...).
    #[error("invalid input: {0}")]
    InvalidInput(String),
}

/// Classify one `scriptPubKey` against supplied evidence, following the BIP-362 draft rules
/// (structural condition, derived condition, partial-history rules and the fail-closed rule).
///
/// Returns the level and the reasons that established it.
pub fn classify(
    script_pubkey: &bitcoin::Script,
    evidence: &ChainEvidence,
) -> Result<(ExposureLevel, Vec<Reason>), ShorguardError> {
    let _ = (script_pubkey, evidence);
    Err(ShorguardError::NotImplemented("classify"))
}

/// Recognize the output type of a `scriptPubKey`. Never fails: unknown scripts are
/// [`OutputType::Unknown`].
pub fn recognize_output_type(script_pubkey: &bitcoin::Script) -> OutputType {
    let _ = script_pubkey;
    // Stub. Phase 1 replaces this with real script-template matching.
    OutputType::Unknown
}
