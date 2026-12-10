//! Dictionary words, e.g. "password" or "smith".

mod feedback;
pub(crate) mod levenshtein;
mod scoring;
pub(crate) mod word_index;

pub(crate) use self::feedback::feedback;
pub(crate) use self::scoring::guesses;

use std::borrow::Cow;
use std::sync::{Arc, LazyLock, OnceLock};

use self::levenshtein::LevenshteinDictionary;
use self::word_index::{WordIndex, WordRanges};
use crate::checker::Context;
use crate::matching::patterns::DictionaryPattern;
use crate::matching::{Match, MatchPattern, Password};
use crate::scoring::utils::to_lower_case;

pub(crate) const USER_INPUTS: &str = "userInputs";

fn user_inputs_name() -> &'static Arc<str> {
    static NAME: LazyLock<Arc<str>> = LazyLock::new(|| Arc::from(USER_INPUTS));
    &NAME
}

/// A dictionary name is `name` or `name-<suffix>`, e.g. "diceware-common" is a diceware list
#[inline]
pub(crate) fn is_dictionary_named(dictionary_name: &str, name: &str) -> bool {
    dictionary_name.starts_with(name)
        && (dictionary_name.len() == name.len() || dictionary_name.as_bytes()[name.len()] == b'-')
}

/// The dictionaries of the options
#[derive(Debug)]
pub(crate) struct Dictionaries {
    pub index: WordIndex,
    // the longest word of each dictionary, in UTF-16 code units, in the order of the index
    pub max_word_sizes: Vec<usize>,
    // the position of the user inputs among the dictionaries: the one of the dictionary
    // userInputs, or after the last
    pub user_inputs_position: usize,
    // the dictionaries for the Levenshtein option, built on first use
    levenshtein: Vec<OnceLock<LevenshteinDictionary>>,
}

impl Dictionaries {
    pub fn new(dictionaries: &[(String, Vec<Cow<'static, str>>)]) -> Dictionaries {
        let lists: Vec<(&str, &[Cow<'static, str>])> = dictionaries
            .iter()
            .map(|(name, words)| (name.as_str(), words.as_slice()))
            .collect();
        let max_word_sizes = dictionaries
            .iter()
            .map(|(_, words)| {
                words
                    .iter()
                    .map(|w| {
                        if w.is_ascii() {
                            w.len()
                        } else {
                            w.encode_utf16().count()
                        }
                    })
                    .max()
                    .unwrap_or(0)
            })
            .collect();
        Dictionaries {
            index: WordIndex::new(&lists),
            max_word_sizes,
            user_inputs_position: dictionaries
                .iter()
                .position(|(name, _)| name == USER_INPUTS)
                .unwrap_or(dictionaries.len()),
            levenshtein: dictionaries.iter().map(|_| OnceLock::new()).collect(),
        }
    }

    /// The words of a dictionary for the Levenshtein option
    fn levenshtein(&self, dictionary: usize) -> &LevenshteinDictionary {
        self.levenshtein[dictionary].get_or_init(|| {
            LevenshteinDictionary::new(levenshtein_entries(&self.index, dictionary))
        })
    }

    fn rank(&self, word: &[char], dictionary: usize) -> Option<usize> {
        self.index
            .find(word)
            .and_then(|w| self.index.rank(w, dictionary))
    }
}

/// The (word, rank) entries of a dictionary of an index
fn levenshtein_entries(index: &WordIndex, dictionary: usize) -> Vec<(String, usize)> {
    index
        .entries(dictionary)
        .into_iter()
        .map(|(w, rank)| (index.word(w).iter().collect(), rank))
        .collect()
}

/// The user inputs of one check, lowercased, as the dictionary userInputs
#[derive(Debug)]
pub(crate) struct UserInputs {
    pub index: WordIndex,
    // the inputs lowercased, for custom matchers
    pub words: Vec<String>,
    // the longest input, in characters
    max_word_size: usize,
}

impl UserInputs {
    pub fn new(inputs: &[&str]) -> UserInputs {
        let words: Vec<String> = inputs.iter().map(|input| to_lower_case(input)).collect();
        UserInputs {
            max_word_size: words.iter().map(|w| w.chars().count()).max().unwrap_or(0),
            index: WordIndex::new(&[(USER_INPUTS, words.as_slice())]),
            words,
        }
    }
}

/// A dictionary a word is in, and its rank there
#[derive(Debug, Clone)]
pub(crate) struct Hit<'a> {
    pub dictionary_name: &'a Arc<str>,
    // Static entries can be retained by results without copying each matched word.
    borrowed_word: Option<&'static str>,
    pub rank: usize,
    pub levenshtein_distance: Option<usize>,
    pub levenshtein_distance_entry: Option<String>,
}

impl<'a> Hit<'a> {
    fn new(dictionary_name: &'a Arc<str>, rank: usize) -> Hit<'a> {
        Hit {
            dictionary_name,
            borrowed_word: None,
            rank,
            levenshtein_distance: None,
            levenshtein_distance_entry: None,
        }
    }
}

/// The hits of word w of the index and of a user input rank, in the order of the
/// dictionaries. A user input takes the place of the dictionary userInputs, or comes last
/// without it.
pub(crate) fn hits<'a>(
    context: &Context<'a>,
    word: Option<usize>,
    user_input_rank: Option<usize>,
) -> impl Iterator<Item = Hit<'a>> {
    let dictionaries = &context.zxcvbn.dictionaries;
    let options = &context.zxcvbn.options;
    let position = dictionaries.user_inputs_position;
    let mut remaining = user_input_rank;
    let mut indexed = word
        .into_iter()
        .flat_map(move |w| dictionaries.index.hits(w));
    let mut next = indexed.next();
    std::iter::from_fn(move || {
        if remaining.is_some() && next.is_none_or(|(dictionary, _)| dictionary >= position) {
            if next.is_some_and(|(dictionary, _)| dictionary == position) {
                next = indexed.next();
            }
            return remaining
                .take()
                .map(|rank| Hit::new(user_inputs_name(), rank));
        }
        let (dictionary, rank) = next?;
        next = indexed.next();
        let mut hit = Hit::new(&dictionaries.index.dictionary_names[dictionary], rank);
        if let Cow::Borrowed(word) = &options.dictionaries[dictionary].1[rank - 1] {
            hit.borrowed_word = Some(word);
        }
        Some(hit)
    })
}

/// A dictionary match of a hit
pub(crate) fn hit_match(
    password: &Password,
    i: usize,
    j: usize,
    matched_word: &str,
    hit: Hit<'_>,
) -> Match {
    let pattern = DictionaryPattern {
        matched_word: hit
            .borrowed_word
            .map(Cow::Borrowed)
            .unwrap_or_else(|| Cow::Owned(matched_word.to_string())),
        rank: hit.rank,
        dictionary_name: Arc::clone(hit.dictionary_name),
        levenshtein_distance: hit.levenshtein_distance,
        levenshtein_distance_entry: hit.levenshtein_distance_entry,
        reversed: false,
        l33t: false,
        subs: Vec::new(),
        sub_display: None,
        base_guesses: 0.0,
        uppercase_variations: 0.0,
        l33t_variations: 0.0,
    };
    Match::new(password, i, j, MatchPattern::Dictionary(pattern))
}

/// The hits of the whole password with the Levenshtein option, in the order of the
/// dictionaries: the most common entry close to it in each dictionary
pub(crate) fn levenshtein_hits<'a>(context: &Context<'a>, password: &[char]) -> Vec<Hit<'a>> {
    let options = &context.zxcvbn.options;
    let dictionaries = &context.zxcvbn.dictionaries;
    let threshold = options.levenshtein_threshold;
    let mut hits = Vec::new();
    let mut add_hit = |name: &'a Arc<str>,
                       dictionary: &LevenshteinDictionary,
                       rank: Option<usize>,
                       max_word_size: usize| {
        // a password longer than the longest word by more than the threshold is at least that
        // many edits away from every entry
        let found = if password.len() > max_word_size + threshold {
            None
        } else {
            dictionary.find(password, threshold, rank)
        };
        let entry: String = password.iter().collect();
        match found {
            // finding the password itself is an exact match, not a Levenshtein one
            Some(found) if found.entry != entry => hits.push(Hit {
                dictionary_name: name,
                borrowed_word: None,
                rank: found.rank,
                levenshtein_distance: Some(found.distance),
                levenshtein_distance_entry: Some(found.entry),
            }),
            _ => {
                if let Some(rank) = rank {
                    hits.push(Hit::new(name, rank));
                }
            }
        }
    };
    let names = &dictionaries.index.dictionary_names;
    for dictionary in 0..=names.len() {
        if dictionary == dictionaries.user_inputs_position {
            let (levenshtein, rank) = user_inputs_levenshtein(context, password);
            let options_max = names
                .iter()
                .position(|n| n.as_ref() == USER_INPUTS)
                .map_or(0, |d| dictionaries.max_word_sizes[d]);
            let max_word_size = context.user_inputs.max_word_size.max(options_max);
            add_hit(user_inputs_name(), &levenshtein, rank, max_word_size);
        } else if dictionary < names.len() {
            let name = &names[dictionary];
            add_hit(
                name,
                dictionaries.levenshtein(dictionary),
                dictionaries.rank(password, dictionary),
                dictionaries.max_word_sizes[dictionary],
            );
        }
    }
    hits
}

/// The user inputs with the dictionary userInputs of the options, and the rank of the password
/// there. A user input keeps its rank.
fn user_inputs_levenshtein(
    context: &Context,
    password: &[char],
) -> (LevenshteinDictionary, Option<usize>) {
    let user_inputs = &context.user_inputs.index;
    let dictionaries = &context.zxcvbn.dictionaries;
    let mut entries = levenshtein_entries(user_inputs, 0);
    let mut rank = user_inputs
        .find(password)
        .and_then(|w| user_inputs.rank(w, 0));
    let options = dictionaries
        .index
        .dictionary_names
        .iter()
        .position(|n| n.as_ref() == USER_INPUTS);
    if let Some(options) = options {
        let mut seen: Vec<String> = entries.iter().map(|(entry, _)| entry.clone()).collect();
        seen.sort_unstable();
        for (entry, entry_rank) in levenshtein_entries(&dictionaries.index, options) {
            if seen.binary_search(&entry).is_err() {
                entries.push((entry, entry_rank));
            }
        }
        rank = rank.or_else(|| dictionaries.rank(password, options));
    }
    (LevenshteinDictionary::new(entries), rank)
}

pub(crate) fn matches(password: &Password, context: &Context) -> Vec<Match> {
    let use_levenshtein = context.zxcvbn.options.use_levenshtein_distance;
    let index = &context.zxcvbn.dictionaries.index;
    let user_inputs = &context.user_inputs.index;
    let length = password.len();
    let mut matches = Vec::new();
    for i in 0..length {
        // the words that start with password[i..=j], narrowed with each j
        let mut ranges = WordRanges::all(index, user_inputs);
        for j in i..length {
            let depth = j - i;
            ranges.narrow(index, user_inputs, depth, password.lower[j]);
            // no longer word starts with it
            if ranges.is_empty() {
                break;
            }
            // the Levenshtein option only checks the whole password, below: it would find too
            // many false positives in parts of it, and take longer
            if use_levenshtein && i == 0 && j == length - 1 {
                break;
            }
            let word = ranges.word(index, depth + 1);
            let user_input_rank = ranges
                .user_input(user_inputs, depth + 1)
                .and_then(|u| user_inputs.rank(u, 0));
            if word.is_some() || user_input_rank.is_some() {
                let matched_word = password.lower_slice(i, j);
                for hit in hits(context, word, user_input_rank) {
                    matches.push(hit_match(password, i, j, matched_word, hit));
                }
            }
        }
        // the whole password is checked for every dictionary, even if no word starts with it
        if i == 0 && use_levenshtein {
            let matched_word = password.lower_slice(0, length - 1);
            for hit in levenshtein_hits(context, &password.lower) {
                matches.push(hit_match(password, 0, length - 1, matched_word, hit));
            }
        }
    }
    matches
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Options, Zxcvbn};

    #[test]
    fn static_words_are_borrowed_and_dynamic_words_outlive_the_checker() {
        let options = Options::new()
            .with_dictionary("static", ["password"])
            .with_dictionary("dynamic", [String::from("password")]);
        let checker = Zxcvbn::new(options);
        let user_inputs = UserInputs::new(&["password"]);
        let context = Context {
            zxcvbn: &checker,
            user_inputs: &user_inputs,
        };
        let found = matches(&Password::new("password"), &context);
        drop(checker);
        drop(user_inputs);
        let patterns: Vec<_> = found
            .iter()
            .filter_map(|m| match &m.pattern {
                MatchPattern::Dictionary(p) if m.i == 0 && m.j == 7 => Some(p),
                _ => None,
            })
            .collect();
        assert_eq!(patterns.len(), 3);
        assert!(matches!(
            patterns[0].matched_word,
            Cow::Borrowed("password")
        ));
        assert!(matches!(patterns[1].matched_word, Cow::Owned(_)));
        assert!(matches!(patterns[2].matched_word, Cow::Owned(_)));
        assert!(patterns.iter().all(|p| p.matched_word == "password"));
    }
}
