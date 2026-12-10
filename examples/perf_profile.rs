//! Checks the default parity corpus a few times, for profiling with callgrind:
//! `valgrind --tool=callgrind target/release/examples/perf_profile`.
use std::hint::black_box;

use zxcvbn_tsrs::{Options, Zxcvbn};

fn main() {
    let fixtures = include_str!("../parity/fixtures/default.jsonl");
    let cases: Vec<(String, Vec<String>)> = fixtures
        .lines()
        .map(|line| {
            let value: serde_json::Value = serde_json::from_str(line).unwrap();
            let password = value["password"].as_str().unwrap().to_string();
            let inputs = value["userInputs"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_str().unwrap().to_string())
                .collect();
            (password, inputs)
        })
        .collect();
    let zxcvbn = Zxcvbn::new(Options::english());
    let rounds: usize = std::env::args()
        .nth(1)
        .and_then(|n| n.parse().ok())
        .unwrap_or(3);
    for _ in 0..rounds {
        for (password, inputs) in &cases {
            let inputs: Vec<&str> = inputs.iter().map(String::as_str).collect();
            black_box(zxcvbn.check(black_box(password), &inputs));
        }
    }
}
