//! Dictionary words, e.g. "password" or "smith".

use std::collections::HashMap;

use crate::checker::Context;
use crate::feedback::{Feedback, Suggestion, Warning};
use crate::matching::patterns::DictionaryPattern;
use crate::matching::{Match, MatchPattern, Password};
use crate::scoring::utils::{js_to_lower_case, n_ck, to_lower_case};

pub(crate) const USER_INPUTS: &str = "userInputs";

/// A dictionary name is `name` or `name-<suffix>`, e.g. "diceware-common" is a diceware list
pub(crate) fn is_dictionary_named(dictionary_name: &str, name: &str) -> bool {
    dictionary_name.starts_with(name)
        && (dictionary_name.len() == name.len() || dictionary_name.as_bytes()[name.len()] == b'-')
}

/// The rank of each word, from 1. A word listed twice keeps its last rank.
fn ranks(words: &[String]) -> HashMap<String, usize> {
    words
        .iter()
        .enumerate()
        .map(|(index, word)| (word.clone(), index + 1))
        .collect()
}

#[derive(Debug)]
struct Dictionary {
    name: String,
    ranks: HashMap<String, usize>,
}

/// The dictionaries of the options
#[derive(Debug)]
pub(crate) struct Dictionaries {
    list: Vec<Dictionary>,
    // the longest word of all dictionaries, in characters
    max_word_size: usize,
}

impl Dictionaries {
    pub fn new(dictionaries: &[(String, Vec<String>)]) -> Dictionaries {
        let list = dictionaries
            .iter()
            .map(|(name, words)| Dictionary {
                name: name.clone(),
                ranks: ranks(words),
            })
            .collect();
        let max_word_size = dictionaries
            .iter()
            .flat_map(|(_, words)| words.iter().map(|w| w.chars().count()))
            .max()
            .unwrap_or(0);
        Dictionaries {
            list,
            max_word_size,
        }
    }

    /// The position of the user inputs among the dictionaries: the one of the dictionary
    /// userInputs, or after the last
    fn user_inputs_position(&self) -> usize {
        self.list
            .iter()
            .position(|d| d.name == USER_INPUTS)
            .unwrap_or(self.list.len())
    }
}

/// The user inputs of one check, lowercased
#[derive(Debug)]
pub(crate) struct UserInputs {
    ranks: HashMap<String, usize>,
    max_word_size: usize,
}

impl UserInputs {
    pub fn new(inputs: &[&str]) -> UserInputs {
        let words: Vec<String> = inputs.iter().map(|input| to_lower_case(input)).collect();
        UserInputs {
            max_word_size: words.iter().map(|w| w.chars().count()).max().unwrap_or(0),
            ranks: ranks(&words),
        }
    }
}

/// A dictionary a word is in, and its rank there
pub(crate) struct Hit {
    pub dictionary_name: String,
    pub rank: usize,
}

/// The dictionaries `word` is in, in the order of the dictionaries. A user input takes the
/// place of the dictionary userInputs, or comes last without it.
pub(crate) fn hits(context: &Context, word: &str) -> Vec<Hit> {
    let dictionaries = &context.zxcvbn.dictionaries;
    let user_inputs_position = dictionaries.user_inputs_position();
    let mut user_inputs_rank = context.user_inputs.ranks.get(word).copied();
    let mut hits = Vec::new();
    for (position, dictionary) in dictionaries.list.iter().enumerate() {
        let Some(&rank) = dictionary.ranks.get(word) else {
            continue;
        };
        if position >= user_inputs_position {
            if let Some(rank) = user_inputs_rank.take() {
                hits.push(Hit {
                    dictionary_name: USER_INPUTS.to_string(),
                    rank,
                });
                if position == user_inputs_position {
                    continue;
                }
            }
        }
        hits.push(Hit {
            dictionary_name: dictionary.name.clone(),
            rank,
        });
    }
    if let Some(rank) = user_inputs_rank {
        hits.push(Hit {
            dictionary_name: USER_INPUTS.to_string(),
            rank,
        });
    }
    hits
}

pub(crate) fn matches(password: &Password, context: &Context) -> Vec<Match> {
    let max_word_size = context
        .zxcvbn
        .dictionaries
        .max_word_size
        .max(context.user_inputs.max_word_size);
    let length = password.len();
    let mut matches = Vec::new();
    for i in 0..length {
        for j in i..length.min(i + max_word_size) {
            let word = password.lower_token(i, j);
            for hit in hits(context, &word) {
                let pattern = DictionaryPattern {
                    matched_word: word.clone(),
                    rank: hit.rank,
                    dictionary_name: hit.dictionary_name,
                    ..DictionaryPattern::default()
                };
                matches.push(Match::new(
                    password,
                    i,
                    j,
                    MatchPattern::Dictionary(pattern),
                ));
            }
        }
    }
    matches
}

/// `[A-Za-z\xbf-\xdf]` with the `i` flag: the letters capitalization is counted on. The flag
/// adds the lowercase forms of \xc0-\xde, which are \xe0-\xfe without the division sign.
fn is_alpha(c: char) -> bool {
    c.is_ascii_alphabetic() || ('\u{bf}'..='\u{fe}').contains(&c) && c != '\u{f7}'
}

/// `[A-Z\xbf-\xdf]`
fn is_upper(c: char) -> bool {
    crate::matchers::sequence::is_upper(c)
}

/// `[a-z\xdf-\xff]`
fn is_lower(c: char) -> bool {
    crate::matchers::sequence::is_lower(c)
}

/// How many ways the word can be capitalized like it is
pub(crate) fn uppercase_variations(word: &str) -> f64 {
    // only letters count, so capitalizing the first letter of "1password" isn't rewarded
    let cleaned: Vec<char> = word.chars().filter(|&c| is_alpha(c)).collect();
    let cleaned_text: String = cleaned.iter().collect();
    let all_lower_inverted = !cleaned.is_empty() && !cleaned.iter().any(|&c| is_upper(c));
    if all_lower_inverted || js_to_lower_case(&cleaned_text) == cleaned_text {
        return 1.0;
    }
    // a capitalized word is the most common capitalization, so it only doubles the guesses.
    // All caps and the last letter capitalized are common enough too.
    let n = cleaned.len();
    let start_upper = n >= 2 && is_upper(cleaned[0]) && !cleaned[1..].iter().any(|&c| is_upper(c));
    let end_upper =
        n >= 2 && is_upper(cleaned[n - 1]) && !cleaned[..n - 1].iter().any(|&c| is_upper(c));
    let all_upper_inverted = n >= 1 && !cleaned.iter().any(|&c| is_lower(c));
    if start_upper || end_upper || all_upper_inverted {
        return 2.0;
    }
    // otherwise the ways to capitalize U+L letters with U or fewer uppercase ones, or with L
    // or fewer lowercase ones if there are more uppercase letters (e.g. PASSwORD)
    let upper = cleaned.iter().filter(|&&c| is_upper(c)).count();
    let lower = cleaned.iter().filter(|&&c| is_lower(c)).count();
    let mut variations = 0.0;
    for i in 1..=upper.min(lower) {
        variations += n_ck(upper + lower, i);
    }
    variations
}

/// How many non-overlapping times `part` is in `text`
fn count_substring(text: &str, part: &str) -> usize {
    if part.is_empty() {
        return 0;
    }
    text.matches(part).count()
}

/// How many ways the word can have l33t substitutions like it has
pub(crate) fn l33t_variations(token: &str, pattern: &DictionaryPattern) -> f64 {
    if !pattern.l33t {
        return 1.0;
    }
    // capitalization doesn't change the l33t variations
    let token_lower = js_to_lower_case(token);
    let mut variations = 1.0;
    for sub in &pattern.subs {
        let subbed = count_substring(&token_lower, &sub.substitution);
        let unsubbed = count_substring(&token_lower, &sub.letter);
        if subbed == 0 || unsubbed == 0 {
            // fully subbed (444) or fully unsubbed (aaa): the attacker tries both
            variations *= 2.0;
        } else {
            // like capitalization: with aa44a, U = 3 and S = 2, the attacker tries unsubbed,
            // one sub and two subs
            let mut possibilities = 0.0;
            for i in 1..=subbed.min(unsubbed) {
                possibilities += n_ck(unsubbed + subbed, i);
            }
            variations *= possibilities;
        }
    }
    variations
}

pub(crate) fn guesses(token: &str, pattern: &mut DictionaryPattern) -> f64 {
    pattern.base_guesses = pattern.rank as f64;
    pattern.uppercase_variations = uppercase_variations(token);
    pattern.l33t_variations = l33t_variations(token, pattern);
    let reversed_variations = if pattern.reversed { 2.0 } else { 1.0 };
    if is_dictionary_named(&pattern.dictionary_name, "diceware") {
        // every diceware word is as likely: half of 6^5, five dice of 6 faces
        return 6f64.powi(5) / 2.0;
    }
    pattern.base_guesses
        * pattern.uppercase_variations
        * pattern.l33t_variations
        * reversed_variations
}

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_uppercase_variations() {
        for (word, variations) in [
            ("", 1.0),
            ("a", 1.0),
            ("A", 2.0),
            ("abcdef", 1.0),
            ("Abcdef", 2.0),
            ("abcdeF", 2.0),
            ("ABCDEF", 2.0),
            ("aBcdef", n_ck(6, 1)),
            ("aBcDef", n_ck(6, 1) + n_ck(6, 2)),
            ("ABCDEf", n_ck(6, 1)),
            ("aBCDEf", n_ck(6, 1) + n_ck(6, 2)),
            ("ABCdef", n_ck(6, 1) + n_ck(6, 2) + n_ck(6, 3)),
            ("1Password", 2.0),
        ] {
            assert_eq!(uppercase_variations(word), variations, "{word}");
        }
    }
}
