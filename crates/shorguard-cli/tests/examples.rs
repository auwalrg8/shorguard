//! Re-runs every example in `examples/` and compares the output with the expected files, so the
//! examples cannot go stale. Run with `SHORGUARD_BLESS=1` to rewrite the expected files after an
//! intended change, then review the diff.

mod common;

use common::*;

/// (name, arguments, expected exit code). Keep in step with `examples/README.md`.
const EXAMPLES: &[(&str, &[&str], i32)] = &[
    (
        "addresses",
        &["check", "--file", "examples/addresses.txt"],
        1,
    ),
    ("request", &["check", "--file", "examples/request.json"], 1),
    (
        "descriptor",
        &["check", "--range", "3", "--file", "examples/descriptor.txt"],
        3,
    ),
    (
        "evidence",
        &[
            "check",
            "--evidence",
            "examples/evidence.json",
            "1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa",
        ],
        1,
    ),
];

#[test]
fn examples_match_expected_output() {
    let bless = std::env::var_os("SHORGUARD_BLESS").is_some();
    let mut failures = Vec::new();
    for (name, args, exit) in EXAMPLES {
        for json in [false, true] {
            let mut a = args.to_vec();
            if json {
                a.push("--json");
            }
            let o = run(&a, None);
            assert_eq!(code(&o), *exit, "{name}: {}", stderr(&o));
            assert!(stderr(&o).is_empty(), "{name}: {}", stderr(&o));
            let out = stdout(&o);
            if json {
                validate_report(&out);
            }
            let ext = if json { "json" } else { "txt" };
            let path = root().join(format!("examples/{name}.expected.{ext}"));
            if bless {
                std::fs::write(&path, &out).unwrap();
            } else {
                let want = std::fs::read_to_string(&path)
                    .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
                if want != out {
                    failures.push(path.display().to_string());
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "output differs from {failures:?}; if the change is intended, rerun with \
         SHORGUARD_BLESS=1 and review the diff"
    );
}

#[test]
fn examples_use_public_data_only() {
    for entry in std::fs::read_dir(root().join("examples")).unwrap() {
        let path = entry.unwrap().path();
        let text = std::fs::read_to_string(&path).unwrap();
        for private in ["xprv", "tprv", "yprv", "zprv", "uprv", "vprv"] {
            assert!(
                !text.contains(private),
                "{} contains {private}",
                path.display()
            );
        }
    }
}
