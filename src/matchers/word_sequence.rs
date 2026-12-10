//! Word sequences: words of the same word list, e.g. "oneTwoThree" or "monday-tuesday".

use crate::feedback::{Feedback, Suggestion, Warning};
use crate::matchers::dictionary::USER_INPUTS;
use crate::matching::patterns::{DictionaryPattern, WordSequencePattern};
use crate::matching::{Match, MatchPattern, Password};
use crate::scoring::utils::factorial;

/// The dictionaries whose words make sequences
const WORD_SEQUENCE_NAMES: [&str; 15] = [
    "cardinalNumbers",
    "ordinalNumbers",
    "daysOfWeek",
    "months",
    "seasons",
    "timePeriods",
    "rainbowColors",
    "directions",
    "intermediateDirections",
    "sizeProgression",
    "militaryAlphabet",
    "planets",
    "zodiacSigns",
    "chineseZodiac",
    USER_INPUTS,
];

/// The separators that join words into one name or phrase: "one two", "one-two", "one_two",
/// "one.two". Their number is what each gap of a word sequence is charged.
const WORD_SEQUENCE_SEPARATOR_CHARS: [char; 4] = [' ', '-', '_', '.'];

/// The options of a gap that is an uppercase letter, for camelCase
const WORD_SEQUENCE_LETTER_GAP_OPTIONS: f64 = 26.0;

fn is_word_sequence(dictionary_name: &str) -> bool {
    // none of the names has a '-', so only the part before the first one can be one of them
    let bytes = dictionary_name.as_bytes();
    let base = match bytes.iter().position(|&b| b == b'-') {
        Some(end) => &bytes[..end],
        None => bytes,
    };
    WORD_SEQUENCE_NAMES
        .iter()
        .any(|name| name.as_bytes() == base)
}

#[test]
fn word_sequence_names_without_suffix() {
    assert!(WORD_SEQUENCE_NAMES.iter().all(|name| !name.contains('-')));
    for name in ["months", "months-en", "months-en-us", "userInputs"] {
        assert!(is_word_sequence(name));
    }
    for name in ["monthsx", "x-months", "passwords", ""] {
        assert!(!is_word_sequence(name));
    }
}

/// A gap of only separators. An empty one (plain concatenation) counts too.
fn is_separator_run(text: &[char]) -> bool {
    text.iter()
        .all(|c| WORD_SEQUENCE_SEPARATOR_CHARS.contains(c))
}

/// The sequences of words found by the other matchers. They are added as more candidates
/// next to the matches they are made of, the search picks whichever is cheaper.
pub(crate) fn matches(password: &Password, matches: &[Match]) -> Vec<Match> {
    let mut words: Vec<(&Match, &DictionaryPattern)> = matches
        .iter()
        .filter_map(|m| match &m.pattern {
            MatchPattern::Dictionary(pattern) if is_word_sequence(&pattern.dictionary_name) => {
                Some((m, pattern))
            }
            _ => None,
        })
        .collect();
    // by start, end, forward before reversed, plain before l33t, better rank first
    crate::sort::sort_by(&mut words, |(a, pa), (b, pb)| {
        a.i.cmp(&b.i)
            .then(a.j.cmp(&b.j))
            .then(pa.reversed.cmp(&pb.reversed))
            .then(pa.l33t.cmp(&pb.l33t))
            .then(pa.rank.cmp(&pb.rank))
    });
    // only the matches that don't overlap, favoring earlier ones
    let mut filtered: Vec<(&Match, &DictionaryPattern)> = Vec::new();
    for word in words {
        if filtered.last().is_none_or(|(last, _)| word.0.i > last.j) {
            filtered.push(word);
        }
    }
    let mut sequences = Vec::new();
    for start in 0..filtered.len() {
        sequences.extend(sequences_from(password, &filtered, start));
    }
    sequences
}

fn sequences_from(
    password: &Password,
    words: &[(&Match, &DictionaryPattern)],
    start: usize,
) -> Vec<Match> {
    let mut sequences = Vec::new();
    let mut current = vec![words[start]];
    for &next in &words[start + 1..] {
        if !continues(password, &current, next.0) {
            break;
        }
        // a run of separators can make the longer sequence more expensive than stopping here
        // and matching the run separately (e.g. as a repeat), so keep the sequence so far too
        let last = current.last().unwrap().0;
        if current.len() > 1 && next.0.i - last.j > 2 {
            sequences.push(sequence_match(password, &current));
        }
        current.push(next);
    }
    if current.len() > 1 {
        sequences.push(sequence_match(password, &current));
    }
    sequences
}

/// The next word continues the sequence: only separators between them, or a single uppercase
/// letter for camelCase
fn continues(password: &Password, current: &[(&Match, &DictionaryPattern)], next: &Match) -> bool {
    let last = current.last().unwrap().0;
    let between = &password.chars[last.j + 1..next.i];
    let text: String = between.iter().collect();
    let is_camel_case = text.encode_utf16().count() == 1
        && text.to_uppercase() == text
        && text.to_lowercase() != text;
    is_separator_run(between) || is_camel_case
}

fn sequence_match(password: &Password, sequence: &[(&Match, &DictionaryPattern)]) -> Match {
    let first = sequence[0].0;
    let last = sequence[sequence.len() - 1].0;
    let words: Vec<String> = sequence
        .iter()
        .map(|(_, p)| p.matched_word.to_string())
        .collect();
    // one per gap, so the guesses can tell which words are separated
    let separators: Vec<String> = sequence
        .windows(2)
        .map(|pair| {
            password.chars[pair[0].0.j + 1..pair[1].0.i]
                .iter()
                .collect()
        })
        .collect();
    let ascending = sequence
        .windows(2)
        .all(|pair| pair[1].1.rank >= pair[0].1.rank);
    // the dictionary most of the words are from, the first to get there
    let mut counts: Vec<(&str, usize)> = Vec::new();
    let mut most_common = (sequence[0].1.dictionary_name.as_ref(), 0);
    for (_, pattern) in sequence {
        let name = pattern.dictionary_name.as_ref();
        let count = match counts.iter_mut().find(|(n, _)| *n == name) {
            Some(entry) => {
                entry.1 += 1;
                entry.1
            }
            None => {
                counts.push((name, 1));
                1
            }
        };
        if count > most_common.1 {
            most_common = (name, count);
        }
    }
    let pattern = WordSequencePattern {
        word_count: words.len(),
        words,
        dictionary_name: most_common.0.to_string(),
        ascending,
        separators,
    };
    Match::new(
        password,
        first.i,
        last.j,
        MatchPattern::WordSequence(pattern),
    )
}

/// The options of a gap: a separator or, for camelCase, an uppercase letter
fn gap_options(gap: &str) -> f64 {
    match gap.chars().next() {
        Some(c) if WORD_SEQUENCE_SEPARATOR_CHARS.contains(&c) => {
            WORD_SEQUENCE_SEPARATOR_CHARS.len() as f64
        }
        _ => WORD_SEQUENCE_LETTER_GAP_OPTIONS,
    }
}

fn distinct_chars(text: &str) -> usize {
    let mut seen: Vec<char> = Vec::new();
    for c in text.chars() {
        if !seen.contains(&c) {
            seen.push(c);
        }
    }
    seen.len()
}

/// Picking the gap character, plus how often it is repeated. A mixed run like "._" is
/// charged per character.
fn gap_variations(gap: &str) -> f64 {
    let length = gap.encode_utf16().count();
    if distinct_chars(gap) == 1 {
        gap_options(gap) * length as f64
    } else {
        gap_options(gap).powf(length as f64)
    }
}

fn separator_variations(separators: &[String]) -> f64 {
    let gaps: Vec<&String> = separators.iter().filter(|gap| !gap.is_empty()).collect();
    if gaps.is_empty() {
        return 1.0;
    }
    // when only some words are separated, each gap may or may not hold a separator
    let placements = if gaps.len() == separators.len() {
        1.0
    } else {
        2f64.powf(separators.len() as f64)
    };
    // the same separator between every word only has to be guessed once
    if gaps.iter().all(|gap| *gap == gaps[0]) {
        return placements * gap_variations(gaps[0]);
    }
    // so does a single character, only its run lengths are charged per gap
    let joined: String = gaps.iter().map(|gap| gap.as_str()).collect();
    if distinct_chars(&joined) == 1 {
        let lengths: f64 = gaps
            .iter()
            .map(|gap| gap.encode_utf16().count() as f64)
            .product();
        return placements * gap_options(gaps[0]) * lengths;
    }
    placements * gaps.iter().map(|gap| gap_variations(gap)).product::<f64>()
}

pub(crate) fn guesses(pattern: &WordSequencePattern) -> f64 {
    // the ways to order the words
    let base_guesses = factorial(pattern.word_count);
    // a penalty for longer sequences
    let length_penalty = 2f64.powf(pattern.word_count as f64 - 2.0);
    base_guesses * length_penalty * separator_variations(&pattern.separators)
}

pub(crate) fn feedback(pattern: &WordSequencePattern) -> Feedback {
    if pattern.dictionary_name == USER_INPUTS {
        return Feedback::new(Some(Warning::UserInputs), vec![Suggestion::UseWords]);
    }
    let warning = (pattern.word_count >= 3).then_some(Warning::Sequences);
    let mut suggestions = vec![if pattern.ascending {
        Suggestion::Sequences
    } else {
        Suggestion::AnotherWord
    }];
    if pattern.word_count > 2 {
        suggestions.push(Suggestion::UseWords);
    }
    Feedback::new(warning, suggestions)
}
