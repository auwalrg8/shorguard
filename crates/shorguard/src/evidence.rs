//! Chain evidence used to decide a level.

use serde::{Deserialize, Serialize};

/// Evidence about the confirmed best chain, mirroring `ChainEvidence` in the BIP-362 draft's
/// Python reference implementation.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChainEvidence {
    /// Public keys published in confirmed transactions (any encoding, hex-decoded bytes).
    pub published_keys: Vec<Vec<u8>>,
    /// Redeem or witness scripts revealed by confirmed spends.
    pub revealed_scripts: Vec<Vec<u8>>,
    /// Leaf scripts revealed with their Merkle path by confirmed P2TR or P2MR script-path spends.
    pub revealed_leaves: Vec<Vec<u8>>,
    /// Number of confirmed spends of the exact `scriptPubKey` being classified, if known.
    pub own_spend_count: Option<u64>,
    /// True only when the derived condition was checked against every confirmed transaction
    /// through the evaluated block.
    pub complete: bool,
    /// Whether BIP 360 is active at the evaluated block. Only affects the separate
    /// pre-activation flag, not the level.
    pub bip360_active: bool,
}

/// The evidence available for a classification run, plus a description of where it came from.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Evidence {
    /// Evidence merged from the sources the caller supplied.
    pub chain: ChainEvidence,
    /// Height of the best-chain block up to which the evidence is valid, if known.
    pub evaluated_height: Option<u32>,
}

/// A source of chain evidence. Implementations live outside the core (CLI, app, tests), so the
/// core never opens a network connection.
pub trait EvidenceProvider {
    /// Error type of the provider.
    type Error: std::error::Error + Send + Sync + 'static;

    /// Return the evidence relevant to `script_pubkey`.
    fn evidence_for(&self, script_pubkey: &bitcoin::Script) -> Result<ChainEvidence, Self::Error>;
}
