//! Separators: a special character used several times between other characters, e.g. the "-"
//! of "one-two-three".

use crate::checker::Context;
use crate::matching::{Match, MatchPattern, Password};

/// The characters a password is split at. Their number is the guesses of a separator match.
pub(crate) const SEPARATOR_CHARS: [char; 10] = [' ', ',', ';', ':', '|', '/', '\\', '_', '.', '-'];

/// The separator character used most, if more than once. Of characters used as often, the
/// first one used.
fn most_used_separator(chars: &[char]) -> Option<char> {
    let mut counts: Vec<(char, usize)> = Vec::new();
    for &c in chars {
        if SEPARATOR_CHARS.contains(&c) {
            match counts.iter_mut().find(|(s, _)| *s == c) {
                Some(entry) => entry.1 += 1,
                None => counts.push((c, 1)),
            }
        }
    }
    let mut best: Option<(char, usize)> = None;
    for (c, count) in counts {
        if best.map_or(true, |(_, best_count)| count > best_count) {
            best = Some((c, count));
        }
    }
    best.filter(|&(_, count)| count >= 2).map(|(c, _)| c)
}

/// Each use of the most used separator between two other characters, the
/// `([^s\n])(s)(?!s)` of zxcvbn-ts: not after another one or a line feed, and not before
/// another one
pub(crate) fn matches(password: &Password, _context: &Context) -> Vec<Match> {
    let chars = &password.chars;
    let mut matches = Vec::new();
    let Some(separator) = most_used_separator(chars) else {
        return matches;
    };
    let mut k = 0;
    while k + 1 < chars.len() {
        let before = chars[k];
        let next = chars.get(k + 2);
        if before != separator
            && before != '\n'
            && chars[k + 1] == separator
            && next != Some(&separator)
        {
            matches.push(Match::new(password, k + 1, k + 1, MatchPattern::Separator));
            k += 2;
        } else {
            k += 1;
        }
    }
    matches
}

/// One of the separator characters
pub(crate) fn guesses() -> f64 {
    SEPARATOR_CHARS.len() as f64
}
