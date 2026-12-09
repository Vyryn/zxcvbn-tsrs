//! Sequences: characters with the same distance between them, e.g. "abcd", "9753" or "zyx".

use crate::checker::Context;
use crate::feedback::{Feedback, Suggestion, Warning};
use crate::matching::patterns::SequencePattern;
use crate::matching::{Match, MatchPattern, Password};

const MAX_DELTA: i64 = 5;

/// Finds runs of the same difference between code points. This allows skipping, as in "9753",
/// and matches some other alphabets, like Greek and Cyrillic.
///
/// ```text
/// password: a   b   c   d   b    9   7   5   z   y
/// index:    0   1   2   3   4    5   6   7   8   9
/// delta:      1   1   1  -2  -41  -2  -2  69   1
/// ```
///
/// gives the sequences (i, j, delta): (0, 3, 1), (5, 7, -2) and (8, 9, 1).
pub(crate) fn matches(password: &Password, _context: &Context) -> Vec<Match> {
    let chars = &password.chars;
    let mut matches = Vec::new();
    if chars.len() <= 1 {
        return matches;
    }
    let mut i = 0;
    let mut last_delta: Option<i64> = None;
    for k in 1..chars.len() {
        let delta = chars[k] as i64 - chars[k - 1] as i64;
        let last = *last_delta.get_or_insert(delta);
        if delta != last {
            let j = k - 1;
            update(password, i, j, last, &mut matches);
            i = j;
            last_delta = Some(delta);
        }
    }
    update(
        password,
        i,
        chars.len() - 1,
        last_delta.unwrap(),
        &mut matches,
    );
    matches
}

fn update(password: &Password, i: usize, j: usize, delta: i64, matches: &mut Vec<Match>) {
    if j - i + 1 > 2 || delta.abs() == 1 {
        let absolute_delta = delta.abs();
        if absolute_delta > 0 && absolute_delta <= MAX_DELTA {
            let token = &password.chars[i..=j];
            let (sequence_name, sequence_space) = if token.iter().all(|&c| is_lower(c)) {
                ("lower", 26)
            } else if token.iter().all(|&c| is_upper(c)) {
                ("upper", 26)
            } else if token.iter().all(char::is_ascii_digit) {
                ("digits", 10)
            } else {
                // conservatively stick with the roman alphabet size
                ("unicode", 26)
            };
            let pattern = SequencePattern {
                sequence_name: sequence_name.to_string(),
                sequence_space,
                ascending: delta > 0,
            };
            matches.push(Match::new(password, i, j, MatchPattern::Sequence(pattern)));
        }
    }
}

/// `[a-z\xdf-\xff]`, the lowercase letters of zxcvbn-ts
pub(crate) fn is_lower(c: char) -> bool {
    c.is_ascii_lowercase() || ('\u{df}'..='\u{ff}').contains(&c)
}

/// `[A-Z\xbf-\xdf]`, the uppercase letters of zxcvbn-ts
pub(crate) fn is_upper(c: char) -> bool {
    c.is_ascii_uppercase() || ('\u{bf}'..='\u{df}').contains(&c)
}

pub(crate) fn guesses(token: &str, pattern: &SequencePattern) -> f64 {
    let first = token.chars().next().unwrap_or_default();
    let mut base_guesses = if ['a', 'A', 'z', 'Z', '0', '1', '9'].contains(&first) {
        // lower guesses for obvious starting points
        4.0
    } else if first.is_ascii_digit() {
        10.0
    } else {
        // could give a higher base for uppercase, 26 for both is more conservative
        26.0
    };
    // a descending sequence has to be tried in addition to every ascending one
    if !pattern.ascending {
        base_guesses *= 2.0;
    }
    base_guesses * token.chars().count() as f64
}

pub(crate) fn feedback() -> Feedback {
    Feedback::new(Some(Warning::Sequences), vec![Suggestion::Sequences])
}
