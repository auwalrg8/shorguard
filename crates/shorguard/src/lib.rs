//! # shorguard
//!
//! Classifies Bitcoin outputs by public-key exposure using the four levels of the draft
//! **BIP-362, "Output Public Key Exposure Classification"** (v0.8.0; status: Draft, not
//! published; bitcoin/bips pull request #2294). The design is in `SPEC.md` at the workspace root.
//!
//! Quantum computers cannot break Bitcoin today. This crate reports what the confirmed chain
//! shows about public keys. It does not score risk, and no level means a coin is protected.
//!
//! The core is offline by design: it performs no network access and holds no keys. Chain
//! evidence is supplied by the caller as a [`ChainEvidence`], an [`EvidenceFile`] or raw
//! transactions passed through [`extract_evidence`].
//!
//! `NOT_EXPOSED` is never assigned: the draft says no deployed output type qualifies.
//!
//! Optionally, [`build_display`] maps each output to a wallet-UX [`DisplayLevel`] following the
//! Bitcoin Design guide, "Quantum-ready wallet" ("Show exposure per coin"). The mapping is
//! additive: it is not a BIP-362 level, not a risk score, and the report is unchanged.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod classify;
mod display;
mod evidence;
mod extract;
mod input;
mod level;
mod output_type;
mod report;
mod script;

pub use classify::{classify_output, Classification, Flag};
pub use display::{
    build_display, display_level, DisplayLabel, DisplayLevel, DisplayOutput, DisplayReport,
    DisplaySummary, DISPLAY_DISCLAIMER, DISPLAY_MAPPING, DISPLAY_SOURCE, TAPROOT_NOTE,
};
pub use evidence::{ChainEvidence, Evidence, EvidenceFile, EvidenceProvider, RevealedLeaf};
pub use extract::extract_evidence;
pub use input::{
    address_to_script, derive_descriptor_outputs, parse_raw_tx, DescriptorInput, InputError,
    Network, OutPoint, OutputRef, DEFAULT_DESCRIPTOR_RANGE,
};
pub use level::{ActionKey, ExposureLevel, Reason};
pub use output_type::OutputType;
pub use report::{
    build_report, ByLevel, ChainInfo, LevelTotal, OutputReport, RawTxInput, Report, ReportRequest,
    RulesInfo, SourceInfo, Summary, ToolInfo, BIP362_STATUS, DISCLAIMER, REPORT_SCHEMA_VERSION,
};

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
/// Returns the level and the reasons that established it. Use [`classify_output`] to also get
/// the output type and flags.
pub fn classify(
    script_pubkey: &bitcoin::Script,
    evidence: &ChainEvidence,
) -> Result<(ExposureLevel, Vec<Reason>), ShorguardError> {
    let c = classify_output(script_pubkey, evidence);
    Ok((c.level, c.reasons))
}

/// Recognize the output type of a `scriptPubKey`. Never fails: unknown scripts are
/// [`OutputType::Unknown`].
pub fn recognize_output_type(script_pubkey: &bitcoin::Script) -> OutputType {
    output_type::recognize(script_pubkey.as_bytes()).output_type
}
