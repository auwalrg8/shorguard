//! Output types recognized by shorguard.

use serde::{Deserialize, Serialize};

use crate::script::{
    instructions, small_int, witness_program, OP_CHECKMULTISIG, OP_CHECKSIG, OP_RETURN,
};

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
    /// BIP 360 activates; the report adds the `p2mr_pre_activation` flag in that case.
    P2mr,
    /// A data-carrying `OP_RETURN` output. Cannot hold spendable funds.
    OpReturn,
    /// Anything else, including unassigned witness versions and unparsable scripts.
    Unknown,
}

impl OutputType {
    /// The level an output of this type gets when the derived condition does not hold and the
    /// history is complete (the draft's table "Classification by Output Type").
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
    /// BIP 360 activates and SHOULD be flagged separately.
    pub fn is_witness_v2_p2mr(self) -> bool {
        matches!(self, OutputType::P2mr)
    }

    /// True for the types whose `scriptPubKey` holds public keys (structural condition).
    pub fn is_structural(self) -> bool {
        matches!(self, OutputType::P2pk | OutputType::P2ms | OutputType::P2tr)
    }

    /// True for the hash-committed types whose level depends on history.
    pub fn is_hash_committed(self) -> bool {
        matches!(
            self,
            OutputType::P2pkh
                | OutputType::P2sh
                | OutputType::P2wpkh
                | OutputType::P2wsh
                | OutputType::P2mr
        )
    }
}

/// A recognized `scriptPubKey`: its type, the hash it commits to (hash-committed types) and the
/// public keys it carries (structural types). Keys are not validated here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Recognized<'a> {
    pub output_type: OutputType,
    pub commitment: &'a [u8],
    pub keys: Vec<&'a [u8]>,
}

impl<'a> Recognized<'a> {
    fn new(output_type: OutputType) -> Self {
        Recognized {
            output_type,
            commitment: &[],
            keys: Vec::new(),
        }
    }

    fn with_commitment(output_type: OutputType, commitment: &'a [u8]) -> Self {
        Recognized {
            output_type,
            commitment,
            keys: Vec::new(),
        }
    }
}

/// Template matching, following `recognize` in the reference implementation.
pub(crate) fn recognize(script: &[u8]) -> Recognized<'_> {
    if script.first() == Some(&OP_RETURN) {
        return Recognized::new(OutputType::OpReturn);
    }
    if let Some((version, program)) = witness_program(script) {
        return match (version, program.len()) {
            (0, 20) => Recognized::with_commitment(OutputType::P2wpkh, program),
            (0, 32) => Recognized::with_commitment(OutputType::P2wsh, program),
            (1, 32) => Recognized {
                output_type: OutputType::P2tr,
                commitment: &[],
                keys: vec![program],
            },
            (2, 32) => Recognized::with_commitment(OutputType::P2mr, program),
            // Witness v0 of another length, P2A (v1, 2 bytes), and unassigned versions or
            // lengths: the draft's "Other witness versions / programs" row.
            _ => Recognized::new(OutputType::Unknown),
        };
    }
    if script.len() == 25
        && script[..3] == [0x76, 0xa9, 0x14]
        && script[23..] == [0x88, OP_CHECKSIG]
    {
        return Recognized::with_commitment(OutputType::P2pkh, &script[3..23]);
    }
    if script.len() == 23 && script[..2] == [0xa9, 0x14] && script[22] == 0x87 {
        return Recognized::with_commitment(OutputType::P2sh, &script[2..22]);
    }
    // Requiring every byte to decode excludes truncated trailing pushes.
    let (ops, complete) = instructions(script);
    if !complete {
        return Recognized::new(OutputType::Unknown);
    }
    let is_key = |d: Option<&[u8]>| matches!(d, Some(k) if k.len() == 33 || k.len() == 65);
    if ops.len() == 2 && ops[1].op == OP_CHECKSIG && is_key(ops[0].data) {
        if let Some(key) = ops[0].data {
            return Recognized {
                output_type: OutputType::P2pk,
                commitment: &[],
                keys: vec![key],
            };
        }
    }
    // Bare multisig: small-integer m, exactly n pushes of 33 or 65 bytes, small-integer n,
    // OP_CHECKMULTISIG, 0 <= m <= n <= 16.
    if ops.len() >= 3 && ops[ops.len() - 1].op == OP_CHECKMULTISIG {
        let m = small_int(ops[0].op);
        let n = small_int(ops[ops.len() - 2].op);
        let key_ops = &ops[1..ops.len() - 2];
        if let (Some(m), Some(n)) = (m, n) {
            if m <= n && n as usize == key_ops.len() && key_ops.iter().all(|i| is_key(i.data)) {
                return Recognized {
                    output_type: OutputType::P2ms,
                    commitment: &[],
                    keys: key_ops.iter().filter_map(|i| i.data).collect(),
                };
            }
        }
    }
    Recognized::new(OutputType::Unknown)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(script_hex: &str) -> OutputType {
        recognize(&hex::decode(script_hex).unwrap()).output_type
    }

    const K: &str = "0279be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798";

    #[test]
    fn each_type() {
        assert_eq!(t(&format!("21{K}ac")), OutputType::P2pk);
        assert_eq!(t(&format!("5121{K}21{K}52ae")), OutputType::P2ms);
        assert_eq!(
            t("76a91489abcdefabbaabbaabbaabbaabbaabbaabbaabba88ac"),
            OutputType::P2pkh
        );
        assert_eq!(
            t("a91489abcdefabbaabbaabbaabbaabbaabbaabbaabba87"),
            OutputType::P2sh
        );
        assert_eq!(
            t("001489abcdefabbaabbaabbaabbaabbaabbaabbaabba"),
            OutputType::P2wpkh
        );
        assert_eq!(t(&format!("0020{}", "11".repeat(32))), OutputType::P2wsh);
        assert_eq!(t(&format!("5120{}", &K[2..])), OutputType::P2tr);
        assert_eq!(t(&format!("5220{}", "11".repeat(32))), OutputType::P2mr);
        assert_eq!(t("6a"), OutputType::OpReturn);
        assert_eq!(t(&format!("6a21{K}")), OutputType::OpReturn);
        assert_eq!(t(""), OutputType::Unknown);
    }

    #[test]
    fn unknown_witness_programs() {
        assert_eq!(t("51024e73"), OutputType::Unknown); // P2A
        assert_eq!(t("00021122"), OutputType::Unknown); // wrong-length v0
        assert_eq!(
            t("5210751e76e8199196d454941c45d1b3a323"),
            OutputType::Unknown
        ); // v2, 16 bytes
        assert_eq!(t(&format!("6028{}", "5f".repeat(40))), OutputType::Unknown); // v16
        assert_eq!(
            t(&format!("004c14{}", "11".repeat(20))),
            OutputType::Unknown
        ); // PUSHDATA1
        assert_eq!(
            t("001489abcdefabbaabbaabbaabbaabbaabbaabbaabba00"),
            OutputType::Unknown
        );
    }

    #[test]
    fn multisig_shapes() {
        assert_eq!(t("0000ae"), OutputType::P2ms); // 0-of-0 is recognized; level decides later
        assert_eq!(t(&format!("5121{K}52ae")), OutputType::Unknown); // n mismatch
        assert_eq!(t(&format!("5221{K}51ae")), OutputType::Unknown); // m > n
        assert_eq!(t(&format!("514d2100{K}51ae")), OutputType::P2ms); // non-minimal push
        assert_eq!(t(&format!("5120{}51ae", &K[2..])), OutputType::Unknown); // 32-byte push
    }

    #[test]
    fn p2pk_shapes() {
        assert_eq!(t(&format!("4c21{K}ac")), OutputType::P2pk); // non-minimal push
        assert_eq!(t(&format!("21{K}ac4cffac")), OutputType::Unknown); // truncated suffix
        assert_eq!(t(&format!("20{}ac", &K[2..])), OutputType::Unknown); // 32-byte push
    }
}
