//! Merges the JSON reports of parity-check shards and prints the result.
//!
//! ```text
//! parity-merge <report.json>...
//! ```

use serde_json::Value;
use std::collections::BTreeMap;
use std::process::ExitCode;
use zxcvbn_tsrs_parity::Report;

fn main() -> ExitCode {
    // by the name of the run, the config and the corpus
    let mut runs: BTreeMap<String, Report> = BTreeMap::new();
    for path in std::env::args().skip(1) {
        let value: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        let name = value["name"].as_str().unwrap().to_string();
        runs.entry(name)
            .or_default()
            .merge(Report::from_json(&value));
    }
    let mut clean = true;
    for (name, report) in &runs {
        report.print(name);
        clean &= report.is_clean();
    }
    let cases: usize = runs.values().map(|r| r.cases).sum();
    let failed: usize = runs.values().map(|r| r.failed_cases).sum();
    println!(
        "== total: {cases} cases in {} runs, {failed} with mismatches",
        runs.len()
    );
    if clean {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
