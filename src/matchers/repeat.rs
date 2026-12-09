//! Repeats: a string repeated, e.g. "aaa" or "abcabcabc".

use std::collections::HashMap;

use fancy_regex::Regex;

use crate::checker::Context;
use crate::feedback::{Feedback, Suggestion, Warning};
use crate::matching::patterns::RepeatPattern;
use crate::matching::{omnimatch, Match, MatchPattern, Password};
use crate::scoring::most_guessable_match_sequence;

// '.' of JavaScript: any character but a line terminator
lazy_static! {
    static ref GREEDY: Regex = Regex::new(r"([^\n\r\u{2028}\u{2029}]+)\1+").unwrap();
    static ref LAZY: Regex = Regex::new(r"([^\n\r\u{2028}\u{2029}]+?)\1+").unwrap();
    static ref LAZY_ANCHORED: Regex = Regex::new(r"^([^\n\r\u{2028}\u{2029}]+?)\1+$").unwrap();
}

/// (start in bytes, the match, the repeated string) of a regex from a byte position
fn find(regex: &Regex, text: &str, position: usize) -> Option<(usize, String, String)> {
    let captures = regex.captures_from_pos(text, position).ok()??;
    let whole = captures.get(0)?;
    let base = captures.get(1)?;
    Some((
        whole.start(),
        whole.as_str().to_string(),
        base.as_str().to_string(),
    ))
}

pub(crate) fn matches(password: &Password, context: &Context) -> Vec<Match> {
    let text: String = password.chars.iter().collect();
    let mut matches = Vec::new();
    // the guesses of each repeated string, it is matched like a password of its own
    let mut base_guesses_cache: HashMap<String, f64> = HashMap::new();
    let mut last_index = 0;
    while last_index < password.len() {
        let position = byte_offset(&text, last_index);
        let Some(greedy) = find(&GREEDY, &text, position) else {
            break;
        };
        let lazy = find(&LAZY, &text, position);
        let (start, token, base_token) = match lazy {
            // greedy beats lazy for 'aabaab'
            //   greedy: [aabaab, aab]
            //   lazy:   [aa,     a]
            Some(ref lazy) if greedy.1.chars().count() > lazy.1.chars().count() => {
                // greedy's repeated string might itself be repeated, e.g. aabaab in
                // aabaabaabaab: an anchored lazy match finds the shortest repeated string
                let base = find(&LAZY_ANCHORED, &greedy.1, 0).map_or(String::new(), |m| m.2);
                (greedy.0, greedy.1, base)
            }
            // lazy beats greedy for 'aaaaa'
            //   greedy: [aaaa,  aa]
            //   lazy:   [aaaaa, a]
            Some(lazy) => lazy,
            None => break,
        };
        let i = text[..start].chars().count();
        let j = i + token.chars().count() - 1;
        let base_guesses = *base_guesses_cache
            .entry(base_token.clone())
            .or_insert_with(|| base_guesses(&base_token, context));
        let pattern = RepeatPattern {
            repeat_count: token.chars().count() / base_token.chars().count().max(1),
            base_token,
            base_guesses,
        };
        matches.push(Match::new(password, i, j, MatchPattern::Repeat(pattern)));
        last_index = j + 1;
    }
    matches
}

fn byte_offset(text: &str, char_index: usize) -> usize {
    text.char_indices()
        .nth(char_index)
        .map_or(text.len(), |(offset, _)| offset)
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
