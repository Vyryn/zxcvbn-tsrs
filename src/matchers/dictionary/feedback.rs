//! The feedback for a dictionary match.

use crate::feedback::{Feedback, Suggestion, Warning};
use crate::matchers::dictionary::USER_INPUTS;
use crate::matchers::sequence::{is_lower, is_upper};
use crate::matching::patterns::DictionaryPattern;
use crate::matching::Match;
use crate::scoring::utils::js_to_lower_case;

fn warning(m: &Match, pattern: &DictionaryPattern, is_sole_match: bool) -> Option<Warning> {
    let name = &pattern.dictionary_name;
    let name_lower = name.to_lowercase();
    let is_a_name = name_lower.contains("lastnames")
        || name_lower.contains("firstnames")
        || name_lower.contains("names");
    if name.contains("passwords") {
        if is_sole_match && !pattern.l33t && !pattern.reversed {
            Some(if pattern.rank <= 10 {
                Warning::TopTen
            } else if pattern.rank <= 100 {
                Warning::TopHundred
            } else {
                Warning::Common
            })
        } else if m.guesses_log10 <= 4.0 {
            Some(Warning::SimilarToCommon)
        } else {
            None
        }
    } else if name.contains("wikipedia") {
        is_sole_match.then_some(Warning::WordByItself)
    } else if is_a_name {
        Some(if is_sole_match {
            Warning::NamesByThemselves
        } else {
            Warning::CommonNames
        })
    } else if name.contains(USER_INPUTS) {
        Some(Warning::UserInputs)
    } else {
        None
    }
}

pub(crate) fn feedback(m: &Match, pattern: &DictionaryPattern, is_sole_match: bool) -> Feedback {
    let mut suggestions = Vec::new();
    let word: Vec<char> = m.token.chars().collect();
    let start_upper =
        word.len() >= 2 && is_upper(word[0]) && !word[1..].iter().any(|&c| is_upper(c));
    let all_upper_inverted = !word.is_empty() && !word.iter().any(|&c| is_lower(c));
    if start_upper {
        suggestions.push(Suggestion::Capitalization);
    } else if all_upper_inverted && js_to_lower_case(&m.token) != m.token {
        suggestions.push(Suggestion::AllUppercase);
    }
    if pattern.reversed && word.len() >= 4 {
        suggestions.push(Suggestion::ReverseWords);
    }
    if pattern.l33t {
        suggestions.push(Suggestion::L33t);
    }
    Feedback::new(warning(m, pattern, is_sole_match), suggestions)
}
