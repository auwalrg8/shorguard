//! Report types. The JSON shape is defined in `SPEC.md` ("Output report format").

use serde::{Deserialize, Serialize};

use crate::{ActionKey, ExposureLevel, OutPoint, OutputType, Reason};

/// What the caller asks for.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReportRequest {
    /// Addresses to classify.
    pub addresses: Vec<String>,
    /// Descriptors or extended public keys to derive from (public data only).
    pub descriptors: Vec<String>,
    /// Raw transactions (hex) used as evidence.
    pub raw_txs: Vec<String>,
}

/// One classified output in a report.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OutputReport {
    /// Outpoint, if known.
    pub outpoint: Option<OutPoint>,
    /// `scriptPubKey` in hex.
    pub script_pubkey: String,
    /// Recognized output type.
    pub output_type: OutputType,
    /// Assigned level.
    pub level: ExposureLevel,
    /// Appendix A action key for the level.
    pub action_key: ActionKey,
    /// Reasons that established the level.
    pub reasons: Vec<Reason>,
}

/// The full report.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Report {
    /// Report schema version, e.g. `"0.1.0"`.
    pub schema_version: String,
    /// Version of the shorguard core that produced the report.
    pub tool_version: String,
    /// Draft BIP-362 version the rules follow.
    pub bip362_draft_version: String,
    /// Classified outputs.
    pub outputs: Vec<OutputReport>,
}

/// Build a report for a request. Stub in the skeleton.
pub fn build_report(_request: &ReportRequest) -> Result<Report, crate::ShorguardError> {
    Err(crate::ShorguardError::NotImplemented("build_report"))
}
