//! Checks the results against the zxcvbn-ts fixtures, see parity/README.md.
//!
//! Every case of a fixture is checked and every mismatch is reported, with a few
//! examples of each kind, before the test fails.

use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

mod adapter {
    //! The only part that uses the API of the crate.
    use zxcvbn_tsrs::matching::patterns::MatchPattern;
    use zxcvbn_tsrs::zxcvbn;

    pub struct Outcome {
        pub guesses_log10: f64,
        pub score: u8,
        /// (i, j, pattern) of each match of the sequence
        pub sequence: Vec<(usize, usize, String)>,
    }

    pub fn supports(config: &str) -> bool {
        config == "default"
    }

    pub fn check(_config: &str, password: &str, user_inputs: &[&str]) -> Outcome {
        let entropy = zxcvbn(password, user_inputs);
        Outcome {
            guesses_log10: entropy.guesses_log10(),
            score: entropy.score() as u8,
            sequence: entropy
                .sequence()
                .iter()
                .map(|m| {
                    let pattern = match m.pattern {
                        MatchPattern::Dictionary(_) => "dictionary",
                        MatchPattern::Spatial(_) => "spatial",
                        MatchPattern::Repeat(_) => "repeat",
                        MatchPattern::Sequence(_) => "sequence",
                        MatchPattern::Regex(_) => "regex",
                        MatchPattern::Date(_) => "date",
                        MatchPattern::BruteForce => "bruteforce",
                    };
                    (m.i, m.j, pattern.to_string())
                })
                .collect(),
        }
    }
}

const EXAMPLES_PER_KIND: usize = 5;

#[derive(Default)]
struct Report {
    cases: usize,
    mismatches: BTreeMap<&'static str, Vec<String>>,
}

impl Report {
    fn add(&mut self, kind: &'static str, example: String) {
        self.mismatches.entry(kind).or_default().push(example);
    }

    fn print(&self, config: &str) {
        println!("== {config}: {} cases", self.cases);
        for (kind, examples) in &self.mismatches {
            println!("  {kind}: {} mismatches", examples.len());
            for example in examples.iter().take(EXAMPLES_PER_KIND) {
                println!("    {example}");
            }
        }
    }
}

fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("parity/fixtures")
}

fn number(value: &Value) -> f64 {
    match value {
        Value::Number(n) => n.as_f64().unwrap(),
        Value::String(s) if s == "Infinity" => f64::INFINITY,
        other => panic!("not a number: {other}"),
    }
}

fn close(expected: f64, actual: f64) -> bool {
    expected == actual || (expected - actual).abs() <= 1e-9 * expected.abs().max(1.0)
}

fn check_config(config: &str) -> Report {
    let text = fs::read_to_string(fixtures_dir().join(format!("{config}.jsonl"))).unwrap();
    let mut report = Report::default();
    for line in text.lines() {
        let case: Value = serde_json::from_str(line).unwrap();
        let password = case["password"].as_str().unwrap();
        let user_inputs: Vec<&str> = case["userInputs"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect();
        let outcome = adapter::check(config, password, &user_inputs);
        report.cases += 1;

        let expected_log10 = number(&case["guessesLog10"]);
        if !close(expected_log10, outcome.guesses_log10) {
            report.add(
                "guessesLog10",
                format!("{password:?}: expected {expected_log10}, got {}", outcome.guesses_log10),
            );
        }
        let expected_score = case["score"].as_u64().unwrap() as u8;
        if expected_score != outcome.score {
            report.add(
                "score",
                format!("{password:?}: expected {expected_score}, got {}", outcome.score),
            );
        }
        let expected_sequence: Vec<(usize, usize, String)> = case["sequence"]
            .as_array()
            .unwrap()
            .iter()
            .map(|m| {
                (
                    m["i"].as_u64().unwrap() as usize,
                    m["j"].as_u64().unwrap() as usize,
                    m["pattern"].as_str().unwrap().to_string(),
                )
            })
            .collect();
        if expected_sequence != outcome.sequence {
            report.add(
                "sequence",
                format!("{password:?}: expected {expected_sequence:?}, got {:?}", outcome.sequence),
            );
        }
    }
    report
}

#[test]
#[ignore = "the port does not reach parity yet, run with --ignored to see the report"]
fn parity_with_zxcvbn_ts() {
    let configs = ["default", "levenshtein", "custom", "empty"];
    let mut failed = false;
    for config in configs {
        if !adapter::supports(config) {
            println!("== {config}: not supported yet");
            failed = true;
            continue;
        }
        let report = check_config(config);
        report.print(config);
        failed |= !report.mismatches.is_empty();
    }
    assert!(!failed, "results differ from zxcvbn-ts, see the report above");
}
