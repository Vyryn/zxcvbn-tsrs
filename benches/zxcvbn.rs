use criterion::Criterion;
use criterion::{criterion_group, criterion_main};
use std::hint::black_box;

use zxcvbn_tsrs::{zxcvbn, Options, Zxcvbn};

pub fn bench_zxcvbn(c: &mut Criterion) {
    c.bench_function("zxcvbn", |b| {
        b.iter(|| zxcvbn(black_box("r0sebudmaelstrom11/20/91aaaa"), &[]))
    });
}

/// Building the word index of the English options, once per Zxcvbn
pub fn bench_new(c: &mut Criterion) {
    c.bench_function("new_english", |b| {
        b.iter(|| Zxcvbn::new(black_box(Options::english())))
    });
}

/// A password where every character is a l33t substitution for several letters, the walk
/// branches at each one until the budget stops it
pub fn bench_l33t_budget(c: &mut Criterion) {
    let password = "!".repeat(256);
    c.bench_function("l33t_budget", |b| {
        b.iter(|| zxcvbn(black_box(&password), &[]))
    });
}

pub fn bench_levenshtein(c: &mut Criterion) {
    let zxcvbn = Zxcvbn::new(Options::english().use_levenshtein_distance(true));
    // the dictionaries for Levenshtein are built on first use
    zxcvbn.check("warmup", &[]);
    c.bench_function("levenshtein", |b| {
        b.iter(|| zxcvbn.check(black_box("passwrod1"), &["user"]))
    });
}

criterion_group!(
    benches,
    bench_zxcvbn,
    bench_new,
    bench_l33t_budget,
    bench_levenshtein
);
criterion_main!(benches);
