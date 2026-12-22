//! Optional wallet-UX display mapping on top of the BIP-362 levels.
//!
//! The mapping follows the Bitcoin Design guide, "Quantum-ready wallet", section "Show exposure
//! per coin"
//! (<https://deploy-preview-1256--bitcoin-design-site.netlify.app/guide/quantum-ready-wallet/today/#show-exposure-per-coin>).
//! It is **additive**: it never changes a level, a reason, an action key or the report
//! ([`build_report`](crate::build_report) output is unchanged). A display level is not a
//! BIP-362 level and not a risk score; it only suggests how a wallet could label a coin.
//!
//! Rules, applied in order:
//!
//! 1. BIP-362 `UNDETERMINED` is always [`DisplayLevel::Undetermined`], whatever the type
//!    (unrecognized types, invalid public keys, incomplete history). It is never shown as
//!    [`DisplayLevel::None`].
//! 2. `NOT_EXPOSED` is [`DisplayLevel::None`].
//! 3. P2PK and bare multisig at `EXPOSED_AT_REST` are [`DisplayLevel::NeedsAttention`].
//! 4. P2TR at `EXPOSED_AT_REST` is [`DisplayLevel::NeedsAttention`] when the supplied data shows
//!    the output was spent or its key/script reused, and [`DisplayLevel::Informational`]
//!    (a neutral note, no warning) otherwise. See [`taproot_spent_or_reused`](DisplayOutput::taproot_spent_or_reused)
//!    for what counts as evidence.
//! 5. Hash-committed types (P2PKH, P2WPKH, P2SH, P2WSH, P2MR): `EXPOSED_AT_REST` is
//!    [`DisplayLevel::NeedsAttention`] and `EXPOSED_ON_SPEND` is [`DisplayLevel::None`].
//! 6. Any other combination is [`DisplayLevel::Undetermined`] (fail closed).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::report::build_report_with_signals;
use crate::{ExposureLevel, OutPoint, OutputType, ReportRequest, ShorguardError, VERSION};

/// Name of the mapping, recorded in every display report.
pub const DISPLAY_MAPPING: &str = "bitcoin-design-quantum-ready-wallet";

/// Source of the mapping, recorded in every display report.
pub const DISPLAY_SOURCE: &str = "Bitcoin Design guide, \"Quantum-ready wallet\", section \"Show \
exposure per coin\" (https://deploy-preview-1256--bitcoin-design-site.netlify.app/guide/\
quantum-ready-wallet/today/#show-exposure-per-coin)";

/// Statement recorded in every display report: what the mapping is and is not.
pub const DISPLAY_DISCLAIMER: &str = "Optional wallet-UX display mapping. Display labels are \
not BIP-362 levels and not a risk score; the BIP-362 level stays the classification.";

/// Neutral note for a Taproot output with no sign of a spend or reuse, adapted from the Bitcoin
/// Design guide.
pub const TAPROOT_NOTE: &str = "Taproot addresses show their public key on the blockchain. A \
future bitcoin upgrade may make it possible to protect coins like this one without moving them. \
There's nothing you need to do right now.";

/// Wallet-UX display level (Bitcoin Design "Quantum-ready wallet" guide). Not a BIP-362 level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DisplayLevel {
    /// A public key of this coin is already on the blockchain in a way the holder can act on:
    /// P2PK, bare multisig, a spent or reused Taproot output, or a hash-committed output whose
    /// key or script an earlier spend or reuse revealed.
    NeedsAttention,
    /// An unspent, unreused Taproot output: its key is in the output itself, shown with a
    /// neutral note and no warning.
    Informational,
    /// Nothing to show: no key on the blockchain yet (complete history), or `NOT_EXPOSED`.
    None,
    /// The BIP-362 level is `UNDETERMINED`, or the combination is not covered by the mapping.
    Undetermined,
}

impl DisplayLevel {
    /// All display levels, in display order.
    pub const ALL: [DisplayLevel; 4] = [
        DisplayLevel::NeedsAttention,
        DisplayLevel::Informational,
        DisplayLevel::None,
        DisplayLevel::Undetermined,
    ];

    /// The JSON code, for example `"NEEDS_ATTENTION"`.
    pub fn code(self) -> &'static str {
        match self {
            DisplayLevel::NeedsAttention => "NEEDS_ATTENTION",
            DisplayLevel::Informational => "INFORMATIONAL",
            DisplayLevel::None => "NONE",
            DisplayLevel::Undetermined => "UNDETERMINED",
        }
    }

    /// Short label for a wallet UI.
    pub fn label(self) -> &'static str {
        match self {
            DisplayLevel::NeedsAttention => "Needs attention",
            DisplayLevel::Informational => "Informational",
            DisplayLevel::None => "None",
            DisplayLevel::Undetermined => "Undetermined",
        }
    }

    /// One-sentence note for a wallet UI. [`DisplayLevel::Informational`] returns
    /// [`TAPROOT_NOTE`].
    pub fn note(self) -> &'static str {
        match self {
            DisplayLevel::NeedsAttention => {
                "The public key of this coin is already visible on the blockchain. Consider \
                 moving it to a new address you have never used."
            }
            DisplayLevel::Informational => TAPROOT_NOTE,
            DisplayLevel::None => {
                "No public key of this coin is visible on the blockchain yet. Spending it will \
                 show the key, so avoid reusing the address."
            }
            DisplayLevel::Undetermined => {
                "The supplied data is not enough to tell whether a public key of this coin is \
                 visible on the blockchain."
            }
        }
    }
}

/// Map an output type and its BIP-362 level to a display level.
///
/// `taproot_spent_or_reused` is only read for [`OutputType::P2tr`]: true when the supplied
/// data shows the output was spent or its key/script reused. Pure; see the module
/// documentation for the rules.
pub fn display_level(
    output_type: OutputType,
    level: ExposureLevel,
    taproot_spent_or_reused: bool,
) -> DisplayLevel {
    use OutputType as T;
    match level {
        ExposureLevel::Undetermined => DisplayLevel::Undetermined,
        ExposureLevel::NotExposed => DisplayLevel::None,
        ExposureLevel::ExposedAtRest => match output_type {
            T::P2pk | T::P2ms => DisplayLevel::NeedsAttention,
            T::P2tr if taproot_spent_or_reused => DisplayLevel::NeedsAttention,
            T::P2tr => DisplayLevel::Informational,
            T::P2pkh | T::P2wpkh | T::P2sh | T::P2wsh | T::P2mr => DisplayLevel::NeedsAttention,
            T::OpReturn | T::Unknown => DisplayLevel::Undetermined,
        },
        ExposureLevel::ExposedOnSpend => match output_type {
            T::P2pkh | T::P2wpkh | T::P2sh | T::P2wsh | T::P2mr => DisplayLevel::None,
            _ => DisplayLevel::Undetermined,
        },
    }
}

/// One output of a [`DisplayReport`], at the same index as in `Report::outputs`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DisplayOutput {
    /// Index of the output in the report's `outputs`.
    pub index: usize,
    /// Outpoint, if known (as in the report).
    pub outpoint: Option<OutPoint>,
    /// `scriptPubKey` in hex (as in the report).
    pub script_pubkey: String,
    /// Address, if any (as in the report).
    pub address: Option<String>,
    /// Recognized output type (as in the report).
    pub output_type: OutputType,
    /// The unchanged BIP-362 level.
    pub level: ExposureLevel,
    /// Display level.
    pub display_level: DisplayLevel,
    /// [`DisplayLevel::label`].
    pub label: String,
    /// [`DisplayLevel::note`]. For [`DisplayLevel::Informational`] this is [`TAPROOT_NOTE`].
    pub note: String,
    /// P2TR only (`null` for other types): true when the supplied data shows the output was
    /// spent or its key/script reused. Evidence counted: a positive `own_spend_counts` entry
    /// for the exact `scriptPubKey`; a supplied raw transaction with an input whose prevout
    /// script equals the `scriptPubKey`; a revealed leaf whose leaf or branch hash equals the
    /// 32-byte witness program. A P2TR *output* in a supplied transaction is not evidence.
    pub taproot_spent_or_reused: Option<bool>,
}

/// Number of outputs per display level. All four are always present.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DisplaySummary {
    /// `NEEDS_ATTENTION`.
    #[serde(rename = "NEEDS_ATTENTION")]
    pub needs_attention: u64,
    /// `INFORMATIONAL`.
    #[serde(rename = "INFORMATIONAL")]
    pub informational: u64,
    /// `NONE`.
    #[serde(rename = "NONE")]
    pub none: u64,
    /// `UNDETERMINED`.
    #[serde(rename = "UNDETERMINED")]
    pub undetermined: u64,
}

impl DisplaySummary {
    fn add(&mut self, d: DisplayLevel) {
        match d {
            DisplayLevel::NeedsAttention => self.needs_attention += 1,
            DisplayLevel::Informational => self.informational += 1,
            DisplayLevel::None => self.none += 1,
            DisplayLevel::Undetermined => self.undetermined += 1,
        }
    }
}

/// Display report: the optional wallet-UX labels for every output of the report built from the
/// same request. Separate from the BIP-362 report, whose shape is unchanged.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DisplayReport {
    /// Always [`DISPLAY_MAPPING`].
    pub mapping: String,
    /// Always [`DISPLAY_SOURCE`].
    pub source: String,
    /// Always [`DISPLAY_DISCLAIMER`].
    pub disclaimer: String,
    /// Crate version.
    pub tool_version: String,
    /// Label and note for each display level, keyed by code.
    pub labels: BTreeMap<DisplayLevel, DisplayLabel>,
    /// One entry per report output, in the same order.
    pub outputs: Vec<DisplayOutput>,
    /// Count per display level.
    pub summary: DisplaySummary,
}

/// Label and note of one display level.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DisplayLabel {
    /// [`DisplayLevel::label`].
    pub label: String,
    /// [`DisplayLevel::note`].
    pub note: String,
}

impl DisplayReport {
    /// Pretty JSON.
    pub fn to_json_pretty(&self) -> String {
        serde_json::to_string_pretty(self).expect("display report serializes")
    }
}

/// Build the display report for a request: runs the same classification as
/// [`build_report`](crate::build_report) and maps each output. Offline.
pub fn build_display(request: &ReportRequest) -> Result<DisplayReport, ShorguardError> {
    let (report, signals) = build_report_with_signals(request)?;
    let mut summary = DisplaySummary::default();
    let outputs = report
        .outputs
        .into_iter()
        .zip(signals)
        .enumerate()
        .map(|(index, (o, spent))| {
            let is_tr = o.output_type == OutputType::P2tr;
            let d = display_level(o.output_type, o.level, spent);
            summary.add(d);
            DisplayOutput {
                index,
                outpoint: o.outpoint,
                script_pubkey: o.script_pubkey,
                address: o.address,
                output_type: o.output_type,
                level: o.level,
                display_level: d,
                label: d.label().into(),
                note: d.note().into(),
                taproot_spent_or_reused: is_tr.then_some(spent),
            }
        })
        .collect();
    Ok(DisplayReport {
        mapping: DISPLAY_MAPPING.into(),
        source: DISPLAY_SOURCE.into(),
        disclaimer: DISPLAY_DISCLAIMER.into(),
        tool_version: VERSION.into(),
        labels: DisplayLevel::ALL
            .iter()
            .map(|d| {
                (
                    *d,
                    DisplayLabel {
                        label: d.label().into(),
                        note: d.note().into(),
                    },
                )
            })
            .collect(),
        outputs,
        summary,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ExposureLevel::*;
    use OutputType as T;

    #[test]
    fn undetermined_is_never_collapsed() {
        for t in [
            T::P2pk,
            T::P2ms,
            T::P2pkh,
            T::P2sh,
            T::P2wpkh,
            T::P2wsh,
            T::P2tr,
            T::P2mr,
            T::OpReturn,
            T::Unknown,
        ] {
            for b in [false, true] {
                assert_eq!(
                    display_level(t, Undetermined, b),
                    DisplayLevel::Undetermined
                );
            }
        }
    }

    #[test]
    fn table() {
        use DisplayLevel as D;
        let cases = [
            (T::P2pk, ExposedAtRest, false, D::NeedsAttention),
            (T::P2ms, ExposedAtRest, false, D::NeedsAttention),
            (T::P2tr, ExposedAtRest, false, D::Informational),
            (T::P2tr, ExposedAtRest, true, D::NeedsAttention),
            (T::P2pkh, ExposedAtRest, false, D::NeedsAttention),
            (T::P2wpkh, ExposedAtRest, false, D::NeedsAttention),
            (T::P2sh, ExposedAtRest, false, D::NeedsAttention),
            (T::P2wsh, ExposedAtRest, false, D::NeedsAttention),
            (T::P2mr, ExposedAtRest, false, D::NeedsAttention),
            (T::P2pkh, ExposedOnSpend, false, D::None),
            (T::P2wpkh, ExposedOnSpend, true, D::None),
            (T::P2sh, ExposedOnSpend, false, D::None),
            (T::P2wsh, ExposedOnSpend, false, D::None),
            (T::P2mr, ExposedOnSpend, false, D::None),
            (T::P2mr, NotExposed, false, D::None),
            // The bool is ignored for non-Taproot types.
            (T::P2pk, ExposedAtRest, true, D::NeedsAttention),
            // Not covered: fail closed.
            (T::P2pk, ExposedOnSpend, false, D::Undetermined),
            (T::P2tr, ExposedOnSpend, false, D::Undetermined),
            (T::Unknown, ExposedAtRest, false, D::Undetermined),
            (T::OpReturn, ExposedOnSpend, false, D::Undetermined),
        ];
        for (t, l, b, want) in cases {
            assert_eq!(display_level(t, l, b), want, "{t:?} {l:?} {b}");
        }
    }

    #[test]
    fn codes_and_labels() {
        for d in DisplayLevel::ALL {
            assert_eq!(
                serde_json::to_value(d).unwrap(),
                serde_json::Value::String(d.code().into())
            );
            assert!(!d.label().is_empty() && !d.note().is_empty());
        }
        assert_eq!(DisplayLevel::NeedsAttention.label(), "Needs attention");
        assert_eq!(DisplayLevel::Informational.note(), TAPROOT_NOTE);
    }
}
