//! Checks the results against the zxcvbn-ts fixtures, see parity/README.md.
//!
//! Every case of a fixture is checked and every mismatch is reported, with a few examples of
//! each kind, before the test fails. Set PARITY_EXAMPLES to see more examples, and
//! PARITY_CONFIG to check one option set.

use serde_json::Value;
use std::fs;
use std::path::PathBuf;
use zxcvbn_tsrs::Zxcvbn;
use zxcvbn_tsrs_parity::{check_case, options, translations, Report};

fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixtures")
}

fn reference_year() -> i32 {
    let meta: Value =
        serde_json::from_str(&fs::read_to_string(fixtures_dir().join("meta.json")).unwrap())
            .unwrap();
    meta["referenceYear"].as_i64().unwrap() as i32
}

fn check_config(config: &str) -> Report {
    let zxcvbn = Zxcvbn::new(options(config, reference_year()));
    let translations = translations(config);
    let text = fs::read_to_string(fixtures_dir().join(format!("{config}.jsonl"))).unwrap();
    let mut report = Report::default();
    for line in text.lines() {
        check_case(
            &mut report,
            &zxcvbn,
            &translations,
            &serde_json::from_str(line).unwrap(),
        );
    }
    report
}

#[test]
fn parity_with_zxcvbn_ts() {
    let only = std::env::var("PARITY_CONFIG").ok();
    let mut failed = false;
    for config in ["default", "levenshtein", "custom", "empty"] {
        if only.as_deref().is_some_and(|only| only != config) {
            continue;
        }
        let report = check_config(config);
        report.print(config);
        failed |= !report.is_clean();
    }
    assert!(
        !failed,
        "results differ from zxcvbn-ts, see the report above"
    );
}
