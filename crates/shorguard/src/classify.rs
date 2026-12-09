//! Classification: structural condition, derived condition, partial-history rules and the
//! fail-closed rule of the BIP-362 draft v0.8.0.

use serde::{Deserialize, Serialize};

use crate::evidence::MatchSet;
use crate::output_type::{recognize, OutputType};
use crate::script::key_x;
use crate::{ChainEvidence, ExposureLevel, Reason};

/// A separate signal reported next to the level. Flags never change the level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Flag {
    /// A witness v2, 32-byte output evaluated at a block where BIP 360 is not active: it can be
    /// spent by anyone, which is not exposure to a quantum adversary. The draft says
    /// implementations SHOULD flag this case in addition to the level.
    P2mrPreActivation,
}

/// The full result of classifying one output.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Classification {
    /// Recognized output type.
    pub output_type: OutputType,
    /// Assigned level.
    pub level: ExposureLevel,
    /// Reasons that established the level.
    pub reasons: Vec<Reason>,
    /// Separate signals; they never change the level.
    pub flags: Vec<Flag>,
}

/// Classify one `scriptPubKey`, returning the type, level, reasons and flags.
pub fn classify_output(
    script_pubkey: &bitcoin::Script,
    evidence: &ChainEvidence,
) -> Classification {
    classify_with(script_pubkey.as_bytes(), &MatchSet::new(evidence), evidence)
}

/// Classification against precomputed match sets. Only `own_spend_count`, `complete` and
/// `bip360_active` are read from `evidence`; the disclosures come from `matches`.
pub(crate) fn classify_with(
    script: &[u8],
    matches: &MatchSet,
    evidence: &ChainEvidence,
) -> Classification {
    let recognized = recognize(script);
    let output_type = recognized.output_type;
    let mut flags = Vec::new();
    if output_type == OutputType::P2mr && !evidence.bip360_active {
        flags.push(Flag::P2mrPreActivation);
    }
    let result = |level, reasons| Classification {
        output_type,
        level,
        reasons,
        flags: flags.clone(),
    };

    match output_type {
        // OP_RETURN, unassigned witness versions/programs, non-standard or unparsable scripts:
        // UNDETERMINED whatever the history (draft, "Classification by Output Type").
        OutputType::Unknown | OutputType::OpReturn => {
            result(ExposureLevel::Undetermined, vec![Reason::UnrecognizedType])
        }
        // Structural condition. Reference convention: a P2PK with an invalid key or a P2TR with
        // an invalid x-only key is UNDETERMINED; bare multisig is EXPOSED_AT_REST with any valid
        // key, regardless of m, and UNDETERMINED with none.
        OutputType::P2pk | OutputType::P2ms | OutputType::P2tr => {
            if recognized.keys.iter().any(|k| key_x(k).is_some()) {
                result(
                    ExposureLevel::ExposedAtRest,
                    vec![Reason::StructuralPublicKey],
                )
            } else {
                result(ExposureLevel::Undetermined, vec![Reason::InvalidPublicKey])
            }
        }
        OutputType::P2pkh
        | OutputType::P2wpkh
        | OutputType::P2sh
        | OutputType::P2wsh
        | OutputType::P2mr => {
            let c = recognized.commitment;
            let derived = match output_type {
                OutputType::P2pkh | OutputType::P2wpkh => {
                    as20(c).is_some_and(|h| matches.key_hashes.contains(&h))
                }
                OutputType::P2sh => as20(c).is_some_and(|h| {
                    matches.p2sh.contains(&h) || matches.wrapped_key_hashes.contains(&h)
                }),
                OutputType::P2wsh => as32(c).is_some_and(|h| matches.p2wsh.contains(&h)),
                OutputType::P2mr => as32(c).is_some_and(|h| matches.p2mr.contains(&h)),
                _ => false,
            };
            // Partial history: a positive count of confirmed spends of the exact scriptPubKey
            // establishes EXPOSED_AT_REST, except for P2MR ("MUST NOT assign EXPOSED_AT_REST to
            // a P2MR output from the count alone").
            let counted =
                output_type != OutputType::P2mr && evidence.own_spend_count.is_some_and(|n| n > 0);
            if derived || counted {
                let mut reasons = Vec::new();
                if derived {
                    reasons.push(Reason::DerivedDisclosure);
                }
                if counted {
                    reasons.push(Reason::AggregateSpendCount);
                }
                result(ExposureLevel::ExposedAtRest, reasons)
            } else if evidence.complete {
                // The derived condition was checked against every confirmed transaction and is
                // not met. A zero count alone never gets here: it needs `complete`.
                result(
                    ExposureLevel::ExposedOnSpend,
                    vec![Reason::CompleteHistoryNotDisclosed],
                )
            } else {
                // Fail-closed rule.
                result(ExposureLevel::Undetermined, vec![Reason::IncompleteHistory])
            }
        }
    }
}

fn as20(b: &[u8]) -> Option<[u8; 20]> {
    b.try_into().ok()
}

fn as32(b: &[u8]) -> Option<[u8; 32]> {
    b.try_into().ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::script::{hash160, sha256};
    use crate::RevealedLeaf;
    use ExposureLevel::*;

    const K: &str = "0279be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798";

    fn key() -> Vec<u8> {
        hex::decode(K).unwrap()
    }

    fn p2pkh(k: &[u8]) -> Vec<u8> {
        let mut s = vec![0x76, 0xa9, 0x14];
        s.extend(hash160(k));
        s.extend([0x88, 0xac]);
        s
    }

    fn run(script: &[u8], ev: &ChainEvidence) -> Classification {
        classify_output(bitcoin::Script::from_bytes(script), ev)
    }

    fn partial(count: Option<u64>) -> ChainEvidence {
        ChainEvidence {
            own_spend_count: count,
            ..Default::default()
        }
    }

    fn complete() -> ChainEvidence {
        ChainEvidence {
            complete: true,
            ..Default::default()
        }
    }

    #[test]
    fn structural_types_need_no_history() {
        let mut p2pk = vec![0x21];
        p2pk.extend(key());
        p2pk.push(0xac);
        let mut p2tr = vec![0x51, 0x20];
        p2tr.extend(&key()[1..]);
        for s in [p2pk, p2tr] {
            let c = run(&s, &ChainEvidence::default());
            assert_eq!(c.level, ExposedAtRest);
            assert_eq!(c.reasons, vec![Reason::StructuralPublicKey]);
        }
    }

    #[test]
    fn invalid_structural_keys_fail_closed() {
        let mut bad = vec![0x21, 0x02];
        bad.extend([0xff; 32]);
        bad.push(0xac);
        let c = run(&bad, &complete());
        assert_eq!(
            (c.level, c.reasons),
            (Undetermined, vec![Reason::InvalidPublicKey])
        );
        let mut p2tr = vec![0x51, 0x20];
        p2tr.extend([0xff; 32]);
        assert_eq!(run(&p2tr, &complete()).level, Undetermined);
        // 0-of-0 bare multisig has no key at all.
        assert_eq!(run(&[0x00, 0x00, 0xae], &complete()).level, Undetermined);
    }

    #[test]
    fn unrecognized_types_are_undetermined_whatever_the_evidence() {
        let ev = ChainEvidence {
            own_spend_count: Some(5),
            complete: true,
            ..Default::default()
        };
        for s in [&b""[..], &[0x6a], &[0x51, 0x02, 0x4e, 0x73], &[0x01]] {
            let c = run(s, &ev);
            assert_eq!(
                (c.level, c.reasons),
                (Undetermined, vec![Reason::UnrecognizedType])
            );
        }
    }

    #[test]
    fn hash_committed_partial_history_rules() {
        let s = p2pkh(&key());
        // No evidence, or zero count with incomplete history: UNDETERMINED.
        assert_eq!(run(&s, &ChainEvidence::default()).level, Undetermined);
        let c = run(&s, &partial(Some(0)));
        assert_eq!(
            (c.level, c.reasons),
            (Undetermined, vec![Reason::IncompleteHistory])
        );
        // Positive count alone: EXPOSED_AT_REST.
        let c = run(&s, &partial(Some(1)));
        assert_eq!(
            (c.level, c.reasons),
            (ExposedAtRest, vec![Reason::AggregateSpendCount])
        );
        // Complete history, nothing disclosed: EXPOSED_ON_SPEND.
        assert_eq!(run(&s, &complete()).level, ExposedOnSpend);
        // Partial evidence with the key published: EXPOSED_AT_REST.
        let ev = ChainEvidence {
            published_keys: vec![key()],
            ..Default::default()
        };
        assert_eq!(run(&s, &ev).level, ExposedAtRest);
    }

    #[test]
    fn p2mr_spend_count_is_not_enough() {
        let mut s = vec![0x52, 0x20];
        s.extend([0x11; 32]);
        assert_eq!(run(&s, &partial(Some(3))).level, Undetermined);
        let ev = ChainEvidence {
            own_spend_count: Some(3),
            complete: true,
            ..Default::default()
        };
        assert_eq!(run(&s, &ev).level, ExposedOnSpend);
        // A published key from one of its leaves alone does not disclose it either.
        let ev = ChainEvidence {
            published_keys: vec![key()],
            ..Default::default()
        };
        assert_eq!(run(&s, &ev).level, Undetermined);
    }

    #[test]
    fn revealed_leaf_discloses_p2mr_root_and_branch() {
        let leaf = RevealedLeaf::new(0xc0, vec![0x51], vec![[0x22; 32]]).unwrap();
        let hashes = leaf.leaf_hashes();
        let ev = ChainEvidence {
            revealed_leaves: vec![leaf],
            bip360_active: true,
            ..Default::default()
        };
        for h in &hashes {
            let mut s = vec![0x52, 0x20];
            s.extend(h);
            let c = run(&s, &ev);
            assert_eq!(c.level, ExposedAtRest);
            assert!(c.flags.is_empty());
        }
        // The sibling is not revealed by the spend.
        let mut s = vec![0x52, 0x20];
        s.extend([0x22; 32]);
        assert_eq!(run(&s, &ev).level, Undetermined);
    }

    #[test]
    fn revealed_script_discloses_p2sh_nested_and_p2wsh() {
        let script = vec![0x51];
        let ev = ChainEvidence {
            revealed_scripts: vec![script.clone()],
            ..Default::default()
        };
        let mut p2sh = vec![0xa9, 0x14];
        p2sh.extend(hash160(&script));
        p2sh.push(0x87);
        let mut wsh = vec![0x00, 0x20];
        wsh.extend(sha256(&script));
        let mut nested = vec![0xa9, 0x14];
        nested.extend(hash160(&wsh));
        nested.push(0x87);
        for s in [p2sh, wsh, nested] {
            let c = run(&s, &ev);
            assert_eq!(
                (c.level, c.reasons),
                (ExposedAtRest, vec![Reason::DerivedDisclosure])
            );
        }
    }

    #[test]
    fn not_exposed_is_never_assigned() {
        let ev = ChainEvidence {
            complete: true,
            own_spend_count: Some(0),
            ..Default::default()
        };
        let mut p2mr = vec![0x52, 0x20];
        p2mr.extend([0x33; 32]);
        for s in [p2pkh(&key()), p2mr] {
            assert_ne!(run(&s, &ev).level, NotExposed);
        }
    }

    #[test]
    fn classify_api_matches_classify_output() {
        let s = p2pkh(&key());
        let (level, reasons) =
            crate::classify(bitcoin::Script::from_bytes(&s), &partial(Some(1))).unwrap();
        assert_eq!(level, ExposedAtRest);
        assert_eq!(reasons, vec![Reason::AggregateSpendCount]);
        assert_eq!(
            crate::recognize_output_type(bitcoin::Script::from_bytes(&s)),
            OutputType::P2pkh
        );
    }
}
