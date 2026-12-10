//! Repeats: a string repeated, e.g. "aaa" or "abcabcabc".

use crate::checker::Context;
use crate::feedback::{Feedback, Suggestion, Warning};
use crate::matching::patterns::RepeatPattern;
use crate::matching::{omnimatch, Match, MatchPattern, Password};
use crate::scoring::most_guessable_match_sequence;

// zxcvbn-ts finds repeats with the regexes /(.+)\1+/g, /(.+?)\1+/g and /^(.+?)\1+$/. The
// searches below give the same matches as a backtracking regex engine does, without one.

/// What '.' of JavaScript does not match
fn is_line_terminator(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

/// How many times `chars` starts with its first `length` characters, back to back
fn repetitions(chars: &[char], length: usize) -> usize {
    let base = &chars[..length];
    let mut count = 1;
    while chars[count * length..].starts_with(base) {
        count += 1;
    }
    count
}

/// The first repeat at or after `from`, as (start, length of the repeated string, count): the
/// leftmost start, and there the longest repeated string (`greedy`, like `(.+)\1+`) or the
/// shortest (like `(.+?)\1+`), repeated as often as it is
fn find(chars: &[char], from: usize, greedy: bool) -> Option<(usize, usize, usize)> {
    // the first line terminator at or after start, or the end
    let mut run_end = 0;
    for start in from..chars.len() {
        if run_end < start || start == from {
            run_end = start
                + chars[start..]
                    .iter()
                    .position(|&c| is_line_terminator(c))
                    .unwrap_or(chars.len() - start);
        }
        let rest = &chars[start..];
        // the repeated string and its repetitions are all '.'
        let run = run_end - start;
        let longest = run / 2;
        let found = |length: usize| {
            // most lengths fail on the first character
            if rest[length] != rest[0] {
                return None;
            }
            let count = repetitions(&rest[..run], length);
            (count > 1).then_some((start, length, count))
        };
        let found = if greedy {
            (1..=longest).rev().find_map(found)
        } else {
            (1..=longest).find_map(found)
        };
        if found.is_some() {
            return found;
        }
    }
    None
}

/// The shortest string that `token`, a repeat, repeats, like `^(.+?)\1+$`
fn shortest_repeated(token: &[char]) -> usize {
    (1..=token.len() / 2)
        .find(|&length| repetitions(token, length) * length == token.len())
        .unwrap_or(token.len())
}

pub(crate) fn matches(password: &Password, context: &Context) -> Vec<Match> {
    let chars = &password.chars;
    let mut matches = Vec::new();
    // the guesses of each repeated string, it is matched like a password of its own
    let mut base_guesses_cache: Vec<(String, f64)> = Vec::new();
    let mut last_index = 0;
    while last_index < chars.len() {
        let (Some(greedy), Some(lazy)) = (
            find(chars, last_index, true),
            find(chars, last_index, false),
        ) else {
            break;
        };
        let (i, token_length, base_length) = if greedy.1 * greedy.2 > lazy.1 * lazy.2 {
            // greedy beats lazy for 'aabaab'
            //   greedy: [aabaab, aab]
            //   lazy:   [aa,     a]
            // greedy's repeated string might itself be repeated, e.g. aabaab in aabaabaabaab
            let length = greedy.1 * greedy.2;
            (
                greedy.0,
                length,
                shortest_repeated(&chars[greedy.0..greedy.0 + length]),
            )
        } else {
            // lazy beats greedy for 'aaaaa'
            //   greedy: [aaaa,  aa]
            //   lazy:   [aaaaa, a]
            (lazy.0, lazy.1 * lazy.2, lazy.1)
        };
        let j = i + token_length - 1;
        let base_token: String = chars[i..i + base_length].iter().collect();
        let base_guesses = match base_guesses_cache
            .iter()
            .find(|(token, _)| *token == base_token)
        {
            Some(&(_, guesses)) => guesses,
            None => {
                let guesses = base_guesses(&base_token, context);
                base_guesses_cache.push((base_token.clone(), guesses));
                guesses
            }
        };
        let pattern = RepeatPattern {
            repeat_count: token_length / base_length,
            base_token,
            base_guesses,
        };
        matches.push(Match::new(password, i, j, MatchPattern::Repeat(pattern)));
        last_index = j + 1;
    }
    matches
}

/// The repeated string is matched with the same matchers and user inputs as the password
fn base_guesses(base_token: &str, context: &Context) -> f64 {
    let password = Password::new(base_token);
    let matches = omnimatch(&password, context);
    most_guessable_match_sequence(context.zxcvbn, &password, matches, false).guesses
}

pub(crate) fn guesses(pattern: &RepeatPattern) -> f64 {
    pattern.base_guesses * pattern.repeat_count as f64
}

pub(crate) fn feedback(pattern: &RepeatPattern) -> Feedback {
    let warning = if pattern.base_token.chars().count() == 1 {
        Warning::SimpleRepeat
    } else {
        Warning::ExtendedRepeat
    };
    Feedback::new(Some(warning), vec![Suggestion::Repeated])
}

#[cfg(test)]
mod tests {
    use super::{find, shortest_repeated};

    fn chars(text: &str) -> Vec<char> {
        text.chars().collect()
    }

    #[test]
    fn greedy_and_lazy_repeats() {
        assert_eq!(find(&chars("aabaab"), 0, true), Some((0, 3, 2)));
        assert_eq!(find(&chars("aabaab"), 0, false), Some((0, 1, 2)));
        assert_eq!(find(&chars("aaaaa"), 0, true), Some((0, 2, 2)));
        assert_eq!(find(&chars("aaaaa"), 0, false), Some((0, 1, 5)));
        assert_eq!(find(&chars("xyzabcabc"), 0, true), Some((3, 3, 2)));
        assert_eq!(find(&chars("abab"), 1, true), None);
        // a line terminator is never part of a repeat
        assert_eq!(find(&chars("a\na\n"), 0, true), None);
        assert_eq!(find(&chars("ab\nabab"), 0, true), Some((3, 2, 2)));
    }

    #[test]
    fn shortest_repeated_string() {
        assert_eq!(shortest_repeated(&chars("aabaabaabaab")), 3);
        assert_eq!(shortest_repeated(&chars("aaaa")), 1);
    }
}
