//! The guesses of a match, by its pattern.

use crate::checker::Zxcvbn;
use crate::matchers;
use crate::matching::{Match, MatchPattern};

const BRUTEFORCE_CARDINALITY: f64 = 10.0;
pub(crate) const MIN_SUBMATCH_GUESSES_SINGLE_CHAR: f64 = 10.0;
pub(crate) const MIN_SUBMATCH_GUESSES_MULTI_CHAR: f64 = 50.0;

/// The guesses of a bruteforce match of `length` characters
pub(crate) fn bruteforce_guesses(length: usize) -> f64 {
    let mut guesses = BRUTEFORCE_CARDINALITY.powf(length as f64);
    if guesses == f64::INFINITY {
        guesses = f64::MAX;
    }
    // make bruteforce matches at minimum one guess bigger than the smallest allowed submatch
    // guesses, so other matches over the same characters take precedence
    let min_guesses = if length == 1 {
        MIN_SUBMATCH_GUESSES_SINGLE_CHAR + 1.0
    } else {
        MIN_SUBMATCH_GUESSES_MULTI_CHAR + 1.0
    };
    guesses.max(min_guesses)
}

/// The guesses of the pattern alone. A dictionary match also gets the numbers they are
/// calculated from.
fn pattern_guesses(zxcvbn: &Zxcvbn, m: &mut Match, token: &str) -> f64 {
    if let MatchPattern::Custom(pattern) = &m.pattern {
        let matcher = zxcvbn.options.matchers.get(&pattern.name);
        return matcher.map_or(0.0, |matcher| matcher.guesses(m));
    }
    match &mut m.pattern {
        MatchPattern::BruteForce => bruteforce_guesses(m.j + 1 - m.i),
        MatchPattern::Dictionary(pattern) => matchers::dictionary::guesses(token, pattern),
        MatchPattern::Spatial(pattern) => matchers::spatial::guesses(zxcvbn, token, pattern),
        MatchPattern::Repeat(pattern) => matchers::repeat::guesses(pattern),
        MatchPattern::Sequence(pattern) => matchers::sequence::guesses(token, pattern),
        MatchPattern::Regex(pattern) => matchers::regex::guesses(zxcvbn, pattern),
        MatchPattern::Date(pattern) => matchers::date::guesses(zxcvbn, pattern),
        MatchPattern::Separator => matchers::separator::guesses(),
        MatchPattern::WordSequence(pattern) => matchers::word_sequence::guesses(pattern),
        MatchPattern::Custom(_) => unreachable!(),
    }
}

/// Sets the guesses of a match of a password of `password_length` characters. `token` is the
/// matched part of the password, the token of the match may not be set yet.
///
/// `guesses_log10` is left for the caller to set, only the matches of the result need it.
pub(crate) fn estimate_guesses(
    zxcvbn: &Zxcvbn,
    m: &mut Match,
    token: &str,
    password_length: usize,
) {
    let min_guesses = if m.char_count() < password_length {
        if m.char_count() == 1 {
            MIN_SUBMATCH_GUESSES_SINGLE_CHAR
        } else {
            MIN_SUBMATCH_GUESSES_MULTI_CHAR
        }
    } else {
        1.0
    };
    m.guesses = pattern_guesses(zxcvbn, m, token).max(min_guesses);
}
