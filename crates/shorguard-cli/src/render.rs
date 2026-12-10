//! Human-readable text report. Lines stay within [`WIDTH`] columns, except a single token that
//! is longer on its own.

use std::fmt::Write;

use serde_json::Value;
use shorguard::{ExposureLevel, LevelTotal, OutputReport, Report};

const WIDTH: usize = 96;
/// Continuation indent for reason and flag lines.
const CONT: &str = "              ";
const CLOSING: &str =
    "Exposure levels, not a risk score. Quantum computers cannot break Bitcoin today.";

/// Render a report as text. `color` adds ANSI colours to level names.
pub fn text(report: &Report, color: bool) -> String {
    let mut s = String::new();
    let w = &mut s;
    let _ = writeln!(
        w,
        "shorguard {}: public-key exposure report (offline)",
        report.tool.version
    );
    let _ = writeln!(
        w,
        "Rules: BIP-362 draft v{} ({})",
        report.rules.bip362_draft_version, report.rules.bip362_status
    );
    let height = report
        .chain
        .evaluated_height
        .map_or_else(|| "not given".to_string(), |h| h.to_string());
    let _ = writeln!(
        w,
        "Network: {}    Evaluated height: {height}",
        report.chain.network.as_str()
    );
    for src in &report.sources {
        wrap(
            w,
            "Source: ",
            &format!("{} ({})", src.kind, src.description),
            "  ",
        );
    }

    let _ = writeln!(w);
    let _ = writeln!(w, "Outputs: {}", report.outputs.len());
    if report.outputs.is_empty() {
        let _ = writeln!(w, "  (the input yielded no outputs to classify)");
    }
    for (i, o) in report.outputs.iter().enumerate() {
        let _ = writeln!(w);
        output_block(w, i + 1, o, color);
    }

    let _ = writeln!(w);
    let _ = writeln!(w, "Summary by level:");
    let b = &report.summary.by_level;
    let rows = [
        (ExposureLevel::ExposedAtRest, b.exposed_at_rest, ""),
        (ExposureLevel::ExposedOnSpend, b.exposed_on_spend, ""),
        (
            ExposureLevel::NotExposed,
            b.not_exposed,
            "  (the draft says no deployed output type qualifies)",
        ),
        (ExposureLevel::Undetermined, b.undetermined, ""),
    ];
    for (level, total, note) in rows {
        let _ = writeln!(
            w,
            "  {}{}{note}",
            paint(&pad(level_name(level), 18), level, color),
            count(total)
        );
    }

    let _ = writeln!(w);
    let _ = writeln!(w, "What was counted:");
    for c in &report.counted {
        wrap(w, "  - ", c, "    ");
    }
    let _ = writeln!(w, "What was not counted:");
    for c in &report.not_counted {
        wrap(w, "  - ", c, "    ");
    }
    let _ = writeln!(w);
    let _ = writeln!(w, "{CLOSING}");
    s
}

fn output_block(w: &mut String, n: usize, o: &OutputReport, color: bool) {
    let what = match (&o.outpoint, &o.address) {
        (Some(p), _) => format!("{}:{}", p.txid, p.vout),
        (None, Some(a)) => a.clone(),
        (None, None) => format!("script {}", short_hex(&o.script_pubkey)),
    };
    let _ = writeln!(w, "[{n}] {what}");
    if o.outpoint.is_some() {
        match &o.address {
            Some(a) => {
                let _ = writeln!(w, "    address:  {a}");
            }
            None => {
                let _ = writeln!(w, "    script:   {}", short_hex(&o.script_pubkey));
            }
        }
    }
    let mut line = format!("    type:     {}", name(&o.output_type));
    if let Some(v) = o.value_sat {
        let _ = write!(line, "    value: {v} sat");
    }
    let _ = writeln!(w, "{line}");
    let _ = writeln!(
        w,
        "    level:    {}    action: {}",
        paint(level_name(o.level), o.level, color),
        name(&o.action_key)
    );
    for r in &o.reasons {
        let key = name(r);
        wrap(
            w,
            "    reason:   ",
            &format!("{key}: {}", explain(&key)),
            CONT,
        );
    }
    for f in &o.flags {
        let key = name(f);
        wrap(
            w,
            "    flag:     ",
            &format!("{key}: {}", explain(&key)),
            CONT,
        );
    }
}

/// The serde name of a value (as in the JSON report).
fn name<T: serde::Serialize>(v: &T) -> String {
    match serde_json::to_value(v) {
        Ok(Value::String(s)) => s,
        _ => "?".into(),
    }
}

fn level_name(level: ExposureLevel) -> &'static str {
    match level {
        ExposureLevel::ExposedAtRest => "EXPOSED_AT_REST",
        ExposureLevel::ExposedOnSpend => "EXPOSED_ON_SPEND",
        ExposureLevel::NotExposed => "NOT_EXPOSED",
        ExposureLevel::Undetermined => "UNDETERMINED",
    }
}

fn explain(key: &str) -> &'static str {
    match key {
        "structural_public_key" => "the scriptPubKey itself contains a public key",
        "own_spend" => "a confirmed spend of this exact script published the key or script",
        "derived_disclosure" => {
            "a public key, script or leaf published in the supplied data matches this output's hash"
        }
        "aggregate_spend_count" => "the evidence file counts confirmed spends of this script",
        "incomplete_history" => {
            "spend history was not supplied, so a disclosure cannot be ruled out"
        }
        "unrecognized_type" => "the output type is not recognized",
        "published_key_index" => "a published-key index was consulted",
        "invalid_public_key" => "the script carries no valid public key",
        "complete_history_not_disclosed" => {
            "no disclosure found in the complete history given (off-chain leaks not covered)"
        }
        "p2mr_pre_activation" => "BIP 360 not active: anyone can spend this output",
        _ => "see SPEC.md",
    }
}

fn count(t: LevelTotal) -> String {
    if t.value_sat > 0 {
        format!("{:>4}   ({} sat known value)", t.count, t.value_sat)
    } else {
        format!("{:>4}", t.count)
    }
}

fn pad(s: &str, width: usize) -> String {
    format!("{s:<width$}")
}

fn paint(s: &str, level: ExposureLevel, color: bool) -> String {
    if !color {
        return s.to_string();
    }
    let code = match level {
        ExposureLevel::ExposedAtRest => "31",
        ExposureLevel::ExposedOnSpend => "33",
        ExposureLevel::NotExposed => "32",
        ExposureLevel::Undetermined => "35",
    };
    format!("\x1b[{code}m{s}\x1b[0m")
}

/// Shorten long hex for display; the JSON report has it in full.
fn short_hex(h: &str) -> String {
    if h.is_empty() {
        "(empty)".into()
    } else if h.len() <= 40 {
        h.to_string()
    } else {
        format!(
            "{}...{} ({} bytes)",
            &h[..16],
            &h[h.len() - 16..],
            h.len() / 2
        )
    }
}

/// Write `prefix` then `text` wrapped at [`WIDTH`], continuing lines with `indent`.
fn wrap(w: &mut String, prefix: &str, text: &str, indent: &str) {
    let mut line = prefix.to_string();
    let mut fresh = true;
    for word in text.split(' ').filter(|x| !x.is_empty()) {
        if !fresh && line.len() + 1 + word.len() > WIDTH {
            let _ = writeln!(w, "{line}");
            line = indent.to_string();
            fresh = true;
        }
        if !fresh {
            line.push(' ');
        }
        line.push_str(word);
        fresh = false;
    }
    let _ = writeln!(w, "{line}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wrap_keeps_width() {
        let mut s = String::new();
        let long = "word ".repeat(60);
        wrap(&mut s, "  - ", &long, "    ");
        assert!(s.starts_with("  - word"));
        assert!(s.lines().count() > 1);
        assert!(s.lines().all(|l| l.len() <= WIDTH));
        assert!(s.lines().skip(1).all(|l| l.starts_with("    word")));
    }

    #[test]
    fn short_hex_forms() {
        assert_eq!(short_hex(""), "(empty)");
        assert_eq!(short_hex("0014ab"), "0014ab");
        let p2pk = "41".to_string() + &"ab".repeat(66);
        assert!(short_hex(&p2pk).ends_with("(67 bytes)"));
    }
}
