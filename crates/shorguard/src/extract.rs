//! Evidence extraction from one raw transaction, following `extract_evidence` in the BIP-362
//! draft's reference implementation. Scripts are not executed and the spend is not validated:
//! the caller must supply only confirmed best-chain transactions and their real prevout scripts.

use std::collections::BTreeSet;

use bitcoin::{ScriptBuf, Transaction};

use crate::evidence::{MatchSet, RevealedLeaf};
use crate::output_type::{recognize, OutputType};
use crate::script::{
    hash160, instructions, published_key_x, pushed_key_xs, sha256, small_int, OP_1NEGATE,
};
use crate::{ChainEvidence, ShorguardError};

/// Maximum Merkle path length in a control block (BIP 341: 128 levels).
const MAX_PATH_LEN: usize = 128;

/// Extract the published keys, revealed scripts and revealed leaves of one confirmed
/// transaction.
///
/// `prevout_scripts` has one entry per input: the `scriptPubKey` of the output it spends.
/// Use `None` for a coinbase input. `None` for a non-coinbase input means "unknown": the input's
/// pushed and witness keys are still collected, but no script or leaf can be attributed to it
/// (fewer disclosures, never more).
///
/// The result has `own_spend_count = None` and `complete = false`: one transaction is partial
/// evidence. `published_keys` lists the x-coordinates (32 bytes) of every key found, including
/// those pushed by the revealed scripts and leaves.
pub fn extract_evidence(
    tx: &Transaction,
    prevout_scripts: &[Option<ScriptBuf>],
    bip360_active: bool,
) -> Result<ChainEvidence, ShorguardError> {
    if prevout_scripts.len() != tx.input.len() {
        return Err(ShorguardError::InvalidInput(format!(
            "one prevout script is required per input ({} inputs, {} prevout scripts)",
            tx.input.len(),
            prevout_scripts.len()
        )));
    }
    let mut keys: BTreeSet<[u8; 32]> = BTreeSet::new();
    let mut scripts: BTreeSet<Vec<u8>> = BTreeSet::new();
    let mut leaves: Vec<RevealedLeaf> = Vec::new();

    for output in &tx.output {
        let script = output.script_pubkey.as_bytes();
        keys.extend(pushed_key_xs(script, false));
        if recognize(script).output_type == OutputType::P2tr {
            keys.extend(published_key_x(&script[2..], true));
        }
    }

    for (input, prevout) in tx.input.iter().zip(prevout_scripts) {
        let script_sig = input.script_sig.as_bytes();
        keys.extend(pushed_key_xs(script_sig, false));
        let witness: Vec<&[u8]> = input.witness.iter().collect();
        for element in &witness {
            keys.extend(published_key_x(element, false));
        }
        if input.previous_output.is_null() {
            continue; // coinbase
        }
        let Some(prevout) = prevout else {
            continue; // spent output unknown: nothing can be attributed
        };
        let spent = recognize(prevout.as_bytes());
        match spent.output_type {
            OutputType::P2sh | OutputType::P2wsh => {
                scripts.extend(revealed_hash_scripts(
                    spent.output_type,
                    spent.commitment,
                    script_sig,
                    &witness,
                ));
            }
            OutputType::P2tr | OutputType::P2mr => {
                let is_tr = spent.output_type == OutputType::P2tr;
                let mut stack: &[&[u8]] = &witness;
                // Strip the annex.
                if stack.len() >= 2 && stack[stack.len() - 1].first() == Some(&0x50) {
                    stack = &stack[..stack.len() - 1];
                }
                if stack.len() < 2 {
                    continue; // key-path spend (or nothing): no leaf
                }
                let script = stack[stack.len() - 2];
                let control = stack[stack.len() - 1];
                let base = if is_tr { 33 } else { 1 };
                if control.len() < base || (control.len() - base) % 32 != 0 {
                    continue; // malformed control block
                }
                if (control.len() - base) / 32 > MAX_PATH_LEN {
                    continue;
                }
                if !is_tr && control[0] & 1 == 0 {
                    continue; // P2MR control byte must have its lowest bit set
                }
                if is_tr {
                    keys.extend(published_key_x(&control[1..33], true));
                }
                let path = control[base..]
                    .chunks_exact(32)
                    .map(|c| c.try_into().expect("32-byte chunk"))
                    .collect();
                leaves.push(RevealedLeaf {
                    version: control[0] & 0xfe,
                    script: script.to_vec(),
                    path,
                });
                for element in &stack[..stack.len() - 2] {
                    if element.len() == 32 {
                        keys.extend(published_key_x(element, true));
                    }
                }
            }
            _ => {}
        }
    }

    let mut evidence = ChainEvidence {
        published_keys: keys.iter().map(|k| k.to_vec()).collect(),
        revealed_scripts: scripts.into_iter().collect(),
        revealed_leaves: leaves,
        own_spend_count: None,
        complete: false,
        bip360_active,
    };
    // Report the full set of x-coordinates, including keys in the revealed scripts and leaves.
    evidence.published_keys = MatchSet::new(&evidence)
        .xs
        .iter()
        .map(|x| x.to_vec())
        .collect();
    Ok(evidence)
}

/// Scripts revealed by a P2SH or P2WSH spend. For P2SH, scriptSig pushes and small-integer items
/// are searched from last to first for one whose HASH160 matches; if that script is itself a
/// P2WSH program (nested), the last witness element is checked against it.
fn revealed_hash_scripts(
    spent_type: OutputType,
    commitment: &[u8],
    script_sig: &[u8],
    witness: &[&[u8]],
) -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    let mut wsh_commitment: Option<Vec<u8>> = None;
    if spent_type == OutputType::P2wsh {
        wsh_commitment = Some(commitment.to_vec());
    } else {
        let (ops, _) = instructions(script_sig);
        for ins in ops.iter().rev() {
            let data: Vec<u8> = match ins.data {
                Some(d) => d.to_vec(),
                None if ins.op == OP_1NEGATE => vec![0x81],
                None => match small_int(ins.op) {
                    Some(n) => vec![n],
                    None => continue,
                },
            };
            if hash160(&data) == commitment {
                let inner = recognize(&data);
                if inner.output_type == OutputType::P2wsh {
                    wsh_commitment = Some(inner.commitment.to_vec());
                }
                out.push(data);
                break;
            }
        }
    }
    if let (Some(c), Some(last)) = (wsh_commitment, witness.last()) {
        if sha256(last) == c.as_slice() {
            out.push(last.to_vec());
        }
    }
    out
}
