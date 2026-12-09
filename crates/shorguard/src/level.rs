//! Exposure levels and action keys from the BIP-362 draft (v0.8.0).

use serde::{Deserialize, Serialize};

/// The four exposure levels of the BIP-362 draft. Each output has exactly one level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ExposureLevel {
    /// A published public key lets an adversary derive the private key offline at any time.
    /// BIP 360's "long exposure" applied to one output.
    ExposedAtRest,
    /// Not disclosed, but spending is assumed to publish a public key while the spend is
    /// unconfirmed. BIP 360's "short exposure".
    ExposedOnSpend,
    /// The output type's consensus rules require a post-quantum signature on every spending
    /// path. The draft states that no deployed output type qualifies.
    NotExposed,
    /// The output type is not recognized, or the data does not establish another level.
    /// Assigned by the fail-closed rule.
    Undetermined,
}

/// Fixed action keys from Appendix A (informative) of the BIP-362 draft.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ActionKey {
    /// Move funds to an output type that is not exposed at rest as soon as one the holder
    /// trusts is available; until then do not add funds.
    Migrate,
    /// Stop giving out the address; when spending, spend every output paying the same script in
    /// one transaction and do not send change or new funds back to it.
    SweepWhenSpending,
    /// No action.
    None,
}

impl ExposureLevel {
    /// The Appendix A action key for this level.
    pub fn action_key(self) -> ActionKey {
        match self {
            ExposureLevel::ExposedAtRest => ActionKey::Migrate,
            ExposureLevel::ExposedOnSpend => ActionKey::SweepWhenSpending,
            ExposureLevel::NotExposed => ActionKey::None,
            ExposureLevel::Undetermined => ActionKey::Migrate,
        }
    }
}

/// Why a level was assigned. Reported as a separate attribute so the mechanism never changes
/// the level (BIP-362 draft, Rationale).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Reason {
    /// The `scriptPubKey` itself contains a public key (P2PK, bare multisig, P2TR).
    StructuralPublicKey,
    /// A confirmed spend of this exact `scriptPubKey` published the key or revealed the script.
    OwnSpend,
    /// A published key or revealed script/leaf from another output matches this output's hash.
    DerivedDisclosure,
    /// A positive aggregate count of confirmed spends of this `scriptPubKey`.
    AggregateSpendCount,
    /// History was incomplete, so the derived condition could not be ruled out.
    IncompleteHistory,
    /// The output type is not recognized.
    UnrecognizedType,
    /// A published-key index or exposure table was consulted.
    PublishedKeyIndex,
    /// The output type carries public keys, but none of them is a valid secp256k1 point, so the
    /// structural condition is not established (reference convention: `UNDETERMINED`).
    InvalidPublicKey,
    /// The derived condition was checked against every confirmed transaction and is not met.
    /// This does not mean no disclosure happened off-chain (draft, "Out-of-Band Disclosure").
    CompleteHistoryNotDisclosed,
}
