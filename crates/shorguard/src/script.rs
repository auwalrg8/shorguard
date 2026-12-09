//! Low-level script, key and hash helpers.
//!
//! These follow the BIP-362 draft v0.8.0 reference implementation
//! (`exposure_classification.py`, commit `148e961804`) so that the published test vectors give
//! the same results. Key validation uses libsecp256k1 through the `bitcoin` crate.

use bitcoin::hashes::{hash160, sha256, Hash, HashEngine};
use bitcoin::secp256k1::{Parity, PublicKey, XOnlyPublicKey};

pub(crate) const OP_0: u8 = 0x00;
pub(crate) const OP_PUSHDATA1: u8 = 0x4c;
pub(crate) const OP_PUSHDATA2: u8 = 0x4d;
pub(crate) const OP_PUSHDATA4: u8 = 0x4e;
pub(crate) const OP_1NEGATE: u8 = 0x4f;
pub(crate) const OP_RETURN: u8 = 0x6a;
pub(crate) const OP_CHECKSIG: u8 = 0xac;
pub(crate) const OP_CHECKMULTISIG: u8 = 0xae;

/// One decoded script instruction: the opcode and, for push opcodes, the pushed bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Instruction<'a> {
    pub op: u8,
    pub data: Option<&'a [u8]>,
}

/// Decode a script into instructions.
///
/// Decoding stops at the first incomplete push (reference convention: "Script decoding stops at
/// the first incomplete instruction"). The second value is `true` when every byte was decoded.
/// Non-minimal pushes are accepted, as in the reference.
pub(crate) fn instructions(script: &[u8]) -> (Vec<Instruction<'_>>, bool) {
    let mut out = Vec::new();
    let mut pos = 0usize;
    while pos < script.len() {
        let op = script[pos];
        pos += 1;
        if op <= OP_PUSHDATA4 {
            let mut size = op as usize;
            if op >= OP_PUSHDATA1 {
                let width = match op {
                    OP_PUSHDATA1 => 1,
                    OP_PUSHDATA2 => 2,
                    _ => 4,
                };
                if pos + width > script.len() {
                    return (out, false);
                }
                let mut buf = [0u8; 8];
                buf[..width].copy_from_slice(&script[pos..pos + width]);
                let Ok(len) = usize::try_from(u64::from_le_bytes(buf)) else {
                    return (out, false);
                };
                size = len;
                pos += width;
            }
            if size > script.len() - pos {
                return (out, false);
            }
            out.push(Instruction {
                op,
                data: Some(&script[pos..pos + size]),
            });
            pos += size;
        } else {
            out.push(Instruction { op, data: None });
        }
    }
    (out, true)
}

/// Value of a small-integer opcode: `OP_0` is 0, `OP_1`..`OP_16` are 1..16.
pub(crate) fn small_int(op: u8) -> Option<u8> {
    match op {
        OP_0 => Some(0),
        0x51..=0x60 => Some(op - 0x50),
        _ => None,
    }
}

/// Split a witness program into `(version, program)` (BIP 141 / BIP 350 shape).
pub(crate) fn witness_program(script: &[u8]) -> Option<(u8, &[u8])> {
    if (4..=42).contains(&script.len()) {
        let version = small_int(script[0])?;
        if script[1] as usize == script.len() - 2 {
            return Some((version, &script[2..]));
        }
    }
    None
}

/// Validate an SEC (compressed, uncompressed, hybrid) or BIP 340 x-only encoding and return its
/// x-coordinate. Returns `None` for anything that is not a valid secp256k1 point.
pub(crate) fn key_x(key: &[u8]) -> Option<[u8; 32]> {
    match key.len() {
        32 => XOnlyPublicKey::from_slice(key).ok().map(|k| k.serialize()),
        // libsecp256k1 accepts 02/03 (33 bytes) and 04/06/07 (65 bytes), checks the point is on
        // the curve and, for hybrid keys, that the prefix matches the parity of y.
        33 | 65 => PublicKey::from_slice(key)
            .ok()
            .map(|k| k.x_only_public_key().0.serialize()),
        _ => None,
    }
}

/// A key published as data: SEC encodings always, x-only keys only where the reference counts
/// them (`include_xonly`).
pub(crate) fn published_key_x(data: &[u8], include_xonly: bool) -> Option<[u8; 32]> {
    if data.len() == 33 || data.len() == 65 || (include_xonly && data.len() == 32) {
        key_x(data)
    } else {
        None
    }
}

/// x-coordinates of all valid keys pushed by a script.
pub(crate) fn pushed_key_xs(script: &[u8], include_xonly: bool) -> Vec<[u8; 32]> {
    instructions(script)
        .0
        .iter()
        .filter_map(|i| i.data.and_then(|d| published_key_x(d, include_xonly)))
        .collect()
}

/// Keys published by a revealed script or leaf: the script bytes themselves (they were also a
/// push or witness element) and the keys it pushes. Leaves also publish x-only pushes.
pub(crate) fn revealed_script_key_xs(script: &[u8], leaf: bool) -> Vec<[u8; 32]> {
    let mut xs: Vec<[u8; 32]> = published_key_x(script, false).into_iter().collect();
    xs.extend(pushed_key_xs(script, leaf));
    xs
}

/// The six SEC encodings of the two points with x-coordinate `x`:
/// `02`, `03`, `04` (even y), `04` (odd y), `06` (even y), `07` (odd y).
pub(crate) fn key_encodings(x: &[u8; 32]) -> Option<[Vec<u8>; 6]> {
    let xonly = XOnlyPublicKey::from_slice(x).ok()?;
    let even = xonly.public_key(Parity::Even);
    let odd = xonly.public_key(Parity::Odd);
    let even_u = even.serialize_uncompressed();
    let odd_u = odd.serialize_uncompressed();
    let mut hybrid_even = even_u;
    hybrid_even[0] = 0x06;
    let mut hybrid_odd = odd_u;
    hybrid_odd[0] = 0x07;
    Some([
        even.serialize().to_vec(),
        odd.serialize().to_vec(),
        even_u.to_vec(),
        odd_u.to_vec(),
        hybrid_even.to_vec(),
        hybrid_odd.to_vec(),
    ])
}

/// `RIPEMD160(SHA256(data))`.
pub(crate) fn hash160(data: &[u8]) -> [u8; 20] {
    hash160::Hash::hash(data).to_byte_array()
}

/// `SHA256(data)`.
pub(crate) fn sha256(data: &[u8]) -> [u8; 32] {
    sha256::Hash::hash(data).to_byte_array()
}

/// BIP 340 tagged hash.
pub(crate) fn tagged_hash(tag: &[u8], parts: &[&[u8]]) -> [u8; 32] {
    let tag_hash = sha256::Hash::hash(tag);
    let mut engine = sha256::Hash::engine();
    engine.input(tag_hash.as_ref());
    engine.input(tag_hash.as_ref());
    for part in parts {
        engine.input(part);
    }
    sha256::Hash::from_engine(engine).to_byte_array()
}

/// Bitcoin CompactSize encoding.
pub(crate) fn compact_size(n: u64) -> Vec<u8> {
    match n {
        0..=0xfc => vec![n as u8],
        0xfd..=0xffff => {
            let mut v = vec![0xfd];
            v.extend_from_slice(&(n as u16).to_le_bytes());
            v
        }
        0x1_0000..=0xffff_ffff => {
            let mut v = vec![0xfe];
            v.extend_from_slice(&(n as u32).to_le_bytes());
            v
        }
        _ => {
            let mut v = vec![0xff];
            v.extend_from_slice(&n.to_le_bytes());
            v
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const G: &str = "79be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798";

    fn g() -> [u8; 32] {
        hex::decode(G).unwrap().try_into().unwrap()
    }

    #[test]
    fn six_distinct_valid_encodings() {
        let encs = key_encodings(&g()).unwrap();
        let mut set: Vec<_> = encs.to_vec();
        set.sort();
        set.dedup();
        assert_eq!(set.len(), 6);
        for e in &encs {
            assert_eq!(key_x(e), Some(g()), "{}", hex::encode(e));
        }
        assert_eq!(encs[4][0], 0x06);
        assert_eq!(encs[5][0], 0x07);
    }

    #[test]
    fn rejects_invalid_keys() {
        // x >= p
        let mut bad = vec![0x02];
        bad.extend([0xff; 32]);
        assert_eq!(key_x(&bad), None);
        // x-coordinate with no point on the curve
        let mut nonres = [0u8; 32];
        nonres[31] = 5;
        assert_eq!(key_x(&nonres), None);
        // wrong prefix
        let mut p05 = vec![0x05];
        p05.extend(g());
        assert_eq!(key_x(&p05), None);
        // hybrid prefix with wrong parity: 07 with even y
        let encs = key_encodings(&g()).unwrap();
        let mut wrong = encs[4].clone();
        wrong[0] = 0x07;
        assert_eq!(key_x(&wrong), None);
        // 04 with a y that is not on the curve
        let mut not_on_curve = vec![0x04];
        not_on_curve.extend(g());
        not_on_curve.extend([0u8; 32]);
        assert_eq!(key_x(&not_on_curve), None);
        // wrong length
        assert_eq!(key_x(&[0x02; 34]), None);
    }

    #[test]
    fn instruction_decoding() {
        assert_eq!(
            instructions(&[0x00]),
            (
                vec![Instruction {
                    op: 0,
                    data: Some(&[][..])
                }],
                true
            )
        );
        for broken in [
            &[0x4c][..],
            &[0x4d, 0x01],
            &[0x4e, 0x01, 0x00, 0x00],
            &[0x02, 0x01],
        ] {
            let (ops, complete) = instructions(broken);
            assert!(ops.is_empty());
            assert!(!complete);
        }
        // Non-minimal pushes are decoded.
        let (ops, complete) = instructions(&[0x4c, 0x01, 0xaa, 0x51]);
        assert!(complete);
        assert_eq!(ops.len(), 2);
        assert_eq!(ops[0].data, Some(&[0xaa][..]));
        assert_eq!(ops[1].op, 0x51);
    }

    #[test]
    fn independent_merkle_calculation() {
        // Mirrors the reference runner's independent tagged-hash check.
        let tag = sha256(b"TapLeaf");
        let mut pre = tag.to_vec();
        pre.extend(tag);
        pre.extend([0xc0, 0x01, 0x51]);
        assert_eq!(
            tagged_hash(b"TapLeaf", &[&[0xc0, 0x01, 0x51]]),
            sha256(&pre)
        );
    }

    #[test]
    fn compact_size_boundaries() {
        assert_eq!(compact_size(252), vec![252]);
        assert_eq!(compact_size(253), vec![0xfd, 0xfd, 0x00]);
        assert_eq!(compact_size(0x10000), vec![0xfe, 0, 0, 1, 0]);
    }
}
