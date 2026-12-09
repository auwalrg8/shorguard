//! Chain evidence used to decide a level, and the derived-condition match sets built from it.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use serde::{Deserialize, Serialize};

use crate::script::{
    compact_size, hash160, key_encodings, key_x, revealed_script_key_xs, sha256, tagged_hash,
};
use crate::ShorguardError;

/// A leaf script revealed, with its leaf version and Merkle path, by a confirmed P2TR or P2MR
/// script-path spend (BIP-362 draft, derived condition, second bullet).
///
/// In JSON: `{"version": 192, "script": "<hex>", "path": ["<32-byte hex>", ...]}`, as in the
/// BIP-362 test vectors.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "RevealedLeafJson", into = "RevealedLeafJson")]
pub struct RevealedLeaf {
    /// Leaf version (control byte with the parity bit cleared). Even, 0..=254.
    pub version: u8,
    /// Leaf script bytes.
    pub script: Vec<u8>,
    /// Merkle path from the leaf towards the root (sibling hashes).
    pub path: Vec<[u8; 32]>,
}

impl RevealedLeaf {
    /// Build a leaf, rejecting odd leaf versions (the low bit of a control byte is not part of
    /// the version).
    pub fn new(version: u8, script: Vec<u8>, path: Vec<[u8; 32]>) -> Result<Self, ShorguardError> {
        if version & 1 != 0 {
            return Err(ShorguardError::InvalidInput(format!(
                "invalid leaf version {version}: must be even"
            )));
        }
        Ok(RevealedLeaf {
            version,
            script,
            path,
        })
    }

    /// The leaf hash `k_0` and every branch hash `k_1..k_m` computed along the path
    /// (BIP 341 / BIP 360 tagged hashes). Sibling hashes are not included: a sibling is not
    /// revealed by the spend.
    pub fn leaf_hashes(&self) -> Vec<[u8; 32]> {
        let mut h = tagged_hash(
            b"TapLeaf",
            &[
                &[self.version],
                &compact_size(self.script.len() as u64),
                &self.script,
            ],
        );
        let mut out = Vec::with_capacity(self.path.len() + 1);
        out.push(h);
        for sibling in &self.path {
            let (a, b) = if h <= *sibling {
                (h, *sibling)
            } else {
                (*sibling, h)
            };
            h = tagged_hash(b"TapBranch", &[&a, &b]);
            out.push(h);
        }
        out
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct RevealedLeafJson {
    version: u8,
    script: String,
    path: Vec<String>,
}

impl TryFrom<RevealedLeafJson> for RevealedLeaf {
    type Error = ShorguardError;
    fn try_from(j: RevealedLeafJson) -> Result<Self, Self::Error> {
        let script = decode_hex(&j.script)?;
        let path = j
            .path
            .iter()
            .map(|h| {
                decode_hex(h)?.try_into().map_err(|_| {
                    ShorguardError::InvalidInput("Merkle path hash must be 32 bytes".into())
                })
            })
            .collect::<Result<Vec<[u8; 32]>, _>>()?;
        RevealedLeaf::new(j.version, script, path)
    }
}

impl From<RevealedLeaf> for RevealedLeafJson {
    fn from(l: RevealedLeaf) -> Self {
        RevealedLeafJson {
            version: l.version,
            script: hex::encode(&l.script),
            path: l.path.iter().map(hex::encode).collect(),
        }
    }
}

pub(crate) fn decode_hex(s: &str) -> Result<Vec<u8>, ShorguardError> {
    hex::decode(s.trim()).map_err(|_| ShorguardError::InvalidInput("invalid hex".into()))
}

mod hex_list {
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(v: &[Vec<u8>], s: S) -> Result<S::Ok, S::Error> {
        s.collect_seq(v.iter().map(hex::encode))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<Vec<u8>>, D::Error> {
        Vec::<String>::deserialize(d)?
            .iter()
            .map(|h| hex::decode(h.trim()).map_err(serde::de::Error::custom))
            .collect()
    }
}

/// Evidence about the confirmed best chain, mirroring `ChainEvidence` in the BIP-362 draft's
/// Python reference implementation. The JSON form (hex strings) is the one used by the BIP-362
/// test vectors.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChainEvidence {
    /// Public keys published in confirmed transactions (SEC or x-only encodings). Invalid keys
    /// are ignored.
    #[serde(default, with = "hex_list")]
    pub published_keys: Vec<Vec<u8>>,
    /// Redeem or witness scripts revealed by confirmed spends.
    #[serde(default, with = "hex_list")]
    pub revealed_scripts: Vec<Vec<u8>>,
    /// Leaf scripts revealed with their leaf version and Merkle path by confirmed P2TR or P2MR
    /// script-path spends.
    #[serde(default)]
    pub revealed_leaves: Vec<RevealedLeaf>,
    /// Number of confirmed spends of the exact `scriptPubKey` being classified, if known.
    #[serde(default)]
    pub own_spend_count: Option<u64>,
    /// True only when the derived condition was checked against every confirmed transaction
    /// through the evaluated block.
    #[serde(default)]
    pub complete: bool,
    /// Whether BIP 360 is active at the evaluated block. Only affects the separate
    /// pre-activation flag, not the level.
    #[serde(default)]
    pub bip360_active: bool,
}

impl ChainEvidence {
    /// Add the published keys, revealed scripts and revealed leaves of `other` (for example,
    /// evidence extracted from one more transaction). The count, `complete` and `bip360_active`
    /// are left unchanged: the union of partial evidence is still partial.
    pub fn extend_disclosures(&mut self, other: &ChainEvidence) {
        self.published_keys
            .extend(other.published_keys.iter().cloned());
        self.revealed_scripts
            .extend(other.revealed_scripts.iter().cloned());
        self.revealed_leaves
            .extend(other.revealed_leaves.iter().cloned());
    }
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

/// A user-supplied evidence file (phase 1's only evidence source besides raw transactions).
///
/// ```json
/// {
///   "description": "exported from my node at height 979299",
///   "published_keys": ["02..."],
///   "revealed_scripts": ["5221..."],
///   "revealed_leaves": [{"version": 192, "script": "20...ac", "path": []}],
///   "own_spend_counts": {"0014...": 3},
///   "complete": false,
///   "bip360_active": false,
///   "evaluated_height": 979299,
///   "evaluated_block_hash": null
/// }
/// ```
///
/// Shorguard trusts the file. `complete: true` is a claim by whoever made the file that the
/// derived condition was checked against every confirmed transaction; the report says so.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EvidenceFile {
    /// Free-text description of where the evidence came from.
    #[serde(default)]
    pub description: Option<String>,
    /// Published public keys (hex).
    #[serde(default, with = "hex_list")]
    pub published_keys: Vec<Vec<u8>>,
    /// Revealed redeem or witness scripts (hex).
    #[serde(default, with = "hex_list")]
    pub revealed_scripts: Vec<Vec<u8>>,
    /// Revealed leaves with version and Merkle path.
    #[serde(default)]
    pub revealed_leaves: Vec<RevealedLeaf>,
    /// Confirmed spend counts keyed by `scriptPubKey` hex. A script that is absent has an
    /// unknown count.
    #[serde(default)]
    pub own_spend_counts: BTreeMap<String, u64>,
    /// See [`ChainEvidence::complete`].
    #[serde(default)]
    pub complete: bool,
    /// See [`ChainEvidence::bip360_active`].
    #[serde(default)]
    pub bip360_active: bool,
    /// Height of the evaluated block, if known.
    #[serde(default)]
    pub evaluated_height: Option<u32>,
    /// Hash of the evaluated block, if known.
    #[serde(default)]
    pub evaluated_block_hash: Option<String>,
}

impl EvidenceFile {
    /// Parse an evidence file from JSON. Unknown fields are rejected, so a misspelt field
    /// cannot silently drop evidence.
    pub fn from_json(json: &str) -> Result<Self, ShorguardError> {
        let mut file: EvidenceFile = serde_json::from_str(json)
            .map_err(|e| ShorguardError::InvalidInput(format!("evidence file: {e}")))?;
        let mut counts = BTreeMap::new();
        for (script, count) in std::mem::take(&mut file.own_spend_counts) {
            let bytes = decode_hex(&script).map_err(|_| {
                ShorguardError::InvalidInput(
                    "evidence file: own_spend_counts key is not hex".into(),
                )
            })?;
            counts.insert(hex::encode(bytes), count);
        }
        file.own_spend_counts = counts;
        Ok(file)
    }

    /// The evidence for one `scriptPubKey`.
    pub fn chain_evidence_for(&self, script_pubkey: &[u8]) -> ChainEvidence {
        ChainEvidence {
            published_keys: self.published_keys.clone(),
            revealed_scripts: self.revealed_scripts.clone(),
            revealed_leaves: self.revealed_leaves.clone(),
            own_spend_count: self
                .own_spend_counts
                .get(&hex::encode(script_pubkey))
                .copied(),
            complete: self.complete,
            bip360_active: self.bip360_active,
        }
    }
}

/// Whether spending through a revealed leaf requires a post-quantum signature, under the
/// consensus rules this release knows. `Some(false)`: it does not. `Some(true)`: it does.
/// `None`: this implementation cannot tell.
///
/// BIP-362 draft v0.8.0, derived condition: "BIP 360 defines no post-quantum signature check,
/// and at the time of writing the consensus rules give a leaf no other way to require one, so
/// every revealed leaf discloses the outputs it matches." Every leaf, whatever its version or
/// opcodes, therefore gets `Some(false)` here.
///
/// When a soft fork adds a post-quantum signature check, this function must return `None` (or
/// `Some(true)` once it can be evaluated) for leaves that use it. Per the draft, a leaf whose
/// requirement cannot be told is not used to disclose (fail-closed), and the exception never
/// holds at depth zero while BIP 360 skips script execution there.
fn leaf_requires_post_quantum_signature(_leaf: &RevealedLeaf) -> Option<bool> {
    Some(false)
}

/// Precomputed match sets for the derived condition (BIP-362 draft, `EXPOSED_AT_REST`,
/// "Derived"), equivalent to the frozen sets in the reference `ChainEvidence`.
#[derive(Debug, Clone, Default)]
pub(crate) struct MatchSet {
    /// x-coordinates of every valid published key, including keys pushed by revealed scripts
    /// and leaves.
    pub xs: BTreeSet<[u8; 32]>,
    /// `HASH160(S)` and `HASH160(0x0020 || SHA256(S))` for each revealed script `S`.
    pub p2sh: HashSet<[u8; 20]>,
    /// `SHA256(S)` for each revealed script `S`.
    pub p2wsh: HashSet<[u8; 32]>,
    /// Leaf hash and branch hashes along each usable revealed leaf's path.
    pub p2mr: HashSet<[u8; 32]>,
    /// `HASH160(e)` for the six encodings `e` of each published x-coordinate.
    pub key_hashes: HashSet<[u8; 20]>,
    /// `HASH160(0x0014 || HASH160(e))`: P2SH-P2WPKH.
    pub wrapped_key_hashes: HashSet<[u8; 20]>,
}

impl MatchSet {
    pub fn new(evidence: &ChainEvidence) -> Self {
        let mut m = MatchSet::default();
        m.xs.extend(evidence.published_keys.iter().filter_map(|k| key_x(k)));
        let scripts: BTreeSet<&Vec<u8>> = evidence.revealed_scripts.iter().collect();
        for script in scripts {
            m.xs.extend(revealed_script_key_xs(script, false));
            let digest = sha256(script);
            m.p2sh.insert(hash160(script));
            let mut nested = vec![0x00, 0x20];
            nested.extend_from_slice(&digest);
            m.p2sh.insert(hash160(&nested));
            m.p2wsh.insert(digest);
        }
        for leaf in &evidence.revealed_leaves {
            // A revealed leaf publishes its keys whatever it requires.
            m.xs.extend(revealed_script_key_xs(&leaf.script, true));
            if leaf.version & 1 != 0 {
                // Not a valid leaf version: do not use it (fail-closed).
                continue;
            }
            // Only a leaf known not to require a post-quantum signature discloses. If the
            // exception holds (`Some(true)`) or cannot be told (`None`), it does not.
            if leaf_requires_post_quantum_signature(leaf) == Some(false) {
                m.p2mr.extend(leaf.leaf_hashes());
            }
        }
        for x in &m.xs {
            let Some(encodings) = key_encodings(x) else {
                continue;
            };
            for e in encodings {
                let digest = hash160(&e);
                m.key_hashes.insert(digest);
                let mut wrapped = vec![0x00, 0x14];
                wrapped.extend_from_slice(&digest);
                m.wrapped_key_hashes.insert(hash160(&wrapped));
            }
        }
        m
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leaf_merkle_matches_independent_calculation() {
        let leaf = RevealedLeaf::new(0xc0, vec![0x51], vec![[0x11; 32], [0x22; 32]]).unwrap();
        let leaf_digest = tagged_hash(b"TapLeaf", &[&[0xc0, 0x01, 0x51]]);
        let (a, b) = if leaf_digest <= [0x11; 32] {
            (leaf_digest, [0x11; 32])
        } else {
            ([0x11; 32], leaf_digest)
        };
        let branch = tagged_hash(b"TapBranch", &[&a, &b]);
        let (a, b) = if branch <= [0x22; 32] {
            (branch, [0x22; 32])
        } else {
            ([0x22; 32], branch)
        };
        let root = tagged_hash(b"TapBranch", &[&a, &b]);
        assert_eq!(leaf.leaf_hashes(), vec![leaf_digest, branch, root]);
    }

    #[test]
    fn odd_leaf_version_rejected() {
        assert!(RevealedLeaf::new(0xc1, vec![], vec![]).is_err());
        let json = r#"{"version": 193, "script": "51", "path": []}"#;
        assert!(serde_json::from_str::<RevealedLeaf>(json).is_err());
    }

    #[test]
    fn evidence_file_rejects_unknown_fields() {
        assert!(EvidenceFile::from_json(r#"{"publishd_keys": []}"#).is_err());
        let f = EvidenceFile::from_json(r#"{"own_spend_counts": {"0014AA": 2}}"#).unwrap();
        assert_eq!(
            f.chain_evidence_for(&[0x00, 0x14, 0xaa]).own_spend_count,
            Some(2)
        );
        assert_eq!(f.chain_evidence_for(&[0x00]).own_spend_count, None);
    }
}
