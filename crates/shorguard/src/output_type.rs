//! Output types recognized by shorguard.

use serde::{Deserialize, Serialize};

/// Output type of a `scriptPubKey`. Names follow the BIP-362 draft's table
/// "Classification by Output Type".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OutputType {
    /// Pay-to-public-key: `<pubkey> OP_CHECKSIG`.
    P2pk,
    /// Bare multisig: `OP_m <pubkey>... OP_n OP_CHECKMULTISIG`.
    P2ms,
    /// Pay-to-public-key-hash.
    P2pkh,
    /// Pay-to-script-hash (includes nested SegWit).
    P2sh,
    /// Native SegWit v0, 20-byte program.
    P2wpkh,
    /// Native SegWit v0, 32-byte program.
    P2wsh,
    /// Taproot, witness v1, 32-byte program.
    P2tr,
    /// Pay-to-Merkle-Root, witness v2, 32-byte program (BIP 360). Recognized even before
    /// BIP 360 activates; see [`OutputType::p2mr_pre_activation`].
    P2mr,
    /// A data-carrying `OP_RETURN` output. Cannot hold spendable funds.
    OpReturn,
    /// Anything else, including unassigned witness versions and unparsable scripts.
    Unknown,
}

impl OutputType {
    /// The level an output of this type gets when the derived condition does not hold and the
    /// history is complete. `None` means the BIP-362 draft's table does not give a fixed level;
    /// the caller must use evidence (fail-closed to `UNDETERMINED`).
    pub fn base_level(self) -> Option<crate::ExposureLevel> {
        use crate::ExposureLevel::*;
        match self {
            OutputType::P2pk | OutputType::P2ms | OutputType::P2tr => Some(ExposedAtRest),
            OutputType::P2pkh
            | OutputType::P2sh
            | OutputType::P2wpkh
            | OutputType::P2wsh
            | OutputType::P2mr => Some(ExposedOnSpend),
            OutputType::OpReturn | OutputType::Unknown => Some(Undetermined),
        }
    }

    /// True for witness v2, 32-byte outputs, which the draft says are spendable by anyone until
    /// BIP 360 activates and SHOULD be flagged separately. The skeleton cannot know the
    /// activation state, so it only reports the type.
    pub fn is_witness_v2_p2mr(self) -> bool {
        matches!(self, OutputType::P2mr)
    }
}
