//! Performance harness for the default setup (core + common + English).
//!
//! `cargo run --release --example perf` prints the median time of building the default checker
//! and of checking every password of the default parity corpus with it.
use std::hint::black_box;
use std::time::{Duration, Instant};

use zxcvbn_tsrs::{Options, Zxcvbn};

fn median(mut times: Vec<Duration>) -> Duration {
    times.sort();
    times[times.len() / 2]
}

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

    let cold = Instant::now();
    let zxcvbn = Zxcvbn::new(Options::english());
    let first = zxcvbn.check(&cases[1].0, &[]);
    let cold = cold.elapsed();
    black_box(first);

    let new_times = (0..15)
        .map(|_| {
            let start = Instant::now();
            black_box(Zxcvbn::new(black_box(Options::english())));
            start.elapsed()
        })
        .collect();

    let check_times = (0..15)
        .map(|_| {
            let start = Instant::now();
            for (password, inputs) in &cases {
                let inputs: Vec<&str> = inputs.iter().map(String::as_str).collect();
                black_box(zxcvbn.check(black_box(password), &inputs));
            }
            start.elapsed()
        })
        .collect();

    println!("cold_first_check_ms {:.3}", cold.as_secs_f64() * 1e3);
    println!(
        "new_english_ms {:.3}",
        median(new_times).as_secs_f64() * 1e3
    );
    println!(
        "corpus_check_ms {:.3} ({} passwords)",
        median(check_times).as_secs_f64() * 1e3,
        cases.len()
    );
}
