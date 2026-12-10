//! Compares zxcvbn-tsrs with the original Rust crate (zxcvbn 3.1.2) under default settings.
//!
//! `zxcvbn-compare bench <og|tsrs>` prints the warm timings, `cold <og|tsrs>` the time to
//! the first result of a fresh process, `scores` how both agree with the zxcvbn-ts fixtures.
use std::hint::black_box;
use std::time::{Duration, Instant};

/// A typical password, the one of the criterion benchmark of both crates
const TYPICAL: &str = "r0sebudmaelstrom11/20/91aaaa";

struct Case {
    password: String,
    user_inputs: Vec<String>,
    ts_score: u8,
    ts_log10: f64,
}

fn corpus() -> Vec<Case> {
    include_str!("../../../parity/fixtures/default.jsonl")
        .lines()
        .map(|line| {
            let v: serde_json::Value = serde_json::from_str(line).unwrap();
            Case {
                password: v["password"].as_str().unwrap().to_string(),
                user_inputs: v["userInputs"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|s| s.as_str().unwrap().to_string())
                    .collect(),
                ts_score: v["score"].as_u64().unwrap() as u8,
                ts_log10: v["guessesLog10"].as_f64().unwrap_or(f64::INFINITY),
            }
        })
        .collect()
}

/// (score, log10 of the guesses)
fn check(which: &str, password: &str, inputs: &[&str]) -> (u8, f64) {
    if which == "og" {
        let e = zxcvbn_og::zxcvbn(password, inputs);
        (e.score() as u8, e.guesses_log10())
    } else {
        let e = zxcvbn_tsrs::zxcvbn(password, inputs);
        (u8::from(e.score()), e.guesses_log10())
    }
}

fn median(mut times: Vec<Duration>) -> f64 {
    times.sort();
    times[times.len() / 2].as_secs_f64()
}

fn time<F: FnMut()>(runs: usize, mut f: F) -> f64 {
    f();
    median(
        (0..runs)
            .map(|_| {
                let start = Instant::now();
                f();
                start.elapsed()
            })
            .collect(),
    )
}

fn bench(which: &str) {
    let cases = corpus();
    let inputs: Vec<Vec<&str>> = cases
        .iter()
        .map(|c| c.user_inputs.iter().map(String::as_str).collect())
        .collect();
    let corpus_s = time(21, || {
        for (case, inputs) in cases.iter().zip(&inputs) {
            black_box(check(which, black_box(&case.password), inputs));
        }
    });
    let typical_s = time(21, || {
        for _ in 0..1000 {
            black_box(check(which, black_box(TYPICAL), &[]));
        }
    }) / 1000.0;
    let long = "!".repeat(256);
    let long_s = time(21, || {
        black_box(check(which, black_box(&long), &[]));
    });
    println!(
        "{{\"corpus_ms\": {:.2}, \"typical_us\": {:.2}, \"long_ms\": {:.3}}}",
        corpus_s * 1e3,
        typical_s * 1e6,
        long_s * 1e3
    );
}

fn cold(which: &str) {
    let start = Instant::now();
    black_box(check(which, black_box(TYPICAL), &[]));
    println!("{:.3}", start.elapsed().as_secs_f64() * 1e3);
}

/// Passwords shown in the README, with why they are interesting
const EXAMPLES: &[&str] = &[
    "P@$$w0rd",
    "|-|3ll0w0rld",
    "correcthorsebatterystaple",
    "Tr0ub4dor&3",
    "qwertyuiop",
    "iloveyou2024",
    "1qaz2wsx3edc",
    "abcabcabcabc",
    "1979-05-12",
    "Passw0rd!",
];

fn scores() {
    let cases = corpus();
    let (mut og_same, mut tsrs_same, mut og_higher, mut og_lower, mut checked) = (0, 0, 0, 0, 0);
    for case in &cases {
        let inputs: Vec<&str> = case.user_inputs.iter().map(String::as_str).collect();
        let og = check("og", &case.password, &inputs).0;
        let tsrs = check("tsrs", &case.password, &inputs).0;
        checked += 1;
        og_same += (og == case.ts_score) as usize;
        tsrs_same += (tsrs == case.ts_score) as usize;
        og_higher += (og > case.ts_score) as usize;
        og_lower += (og < case.ts_score) as usize;
    }
    println!("corpus {checked}: tsrs same score as zxcvbn-ts {tsrs_same}, og same {og_same}, og higher {og_higher}, og lower {og_lower}");
    for case in &cases {
        if EXAMPLES.contains(&case.password.as_str()) || std::env::args().any(|a| a == "all") {
            let inputs: Vec<&str> = case.user_inputs.iter().map(String::as_str).collect();
            let og = check("og", &case.password, &inputs);
            let tsrs = check("tsrs", &case.password, &inputs);
            println!(
                "{:?}\tts {} ({:.2})\ttsrs {} ({:.2})\tog {} ({:.2})",
                case.password, case.ts_score, case.ts_log10, tsrs.0, tsrs.1, og.0, og.1
            );
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match (
        args.get(1).map(String::as_str),
        args.get(2).map(String::as_str),
    ) {
        (Some("bench"), Some(which)) => bench(which),
        (Some("cold"), Some(which)) => cold(which),
        (Some("scores"), _) => scores(),
        _ => eprintln!("usage: zxcvbn-compare bench|cold <og|tsrs> | scores [all]"),
    }
}
