//! The matches found in a password, and the matching step that finds them.

pub mod patterns;

pub use self::patterns::MatchPattern;

use crate::checker::Context;
use crate::matchers;
use crate::scoring::utils::to_lower_case;

/// A match of a predictable pattern in the password.
///
/// `i` and `j` are the indices of its first and last character, counted in characters (Unicode
/// scalar values), not bytes.
#[derive(Debug, Clone, PartialEq, Default)]
#[cfg_attr(feature = "ser", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "ser", serde(rename_all = "camelCase"))]
pub struct Match {
    /// The index of the first character of the match
    pub i: usize,
    /// The index of the last character of the match
    pub j: usize,
    /// The matched part of the password
    pub token: String,
    /// The pattern and the details of what was matched
    #[cfg_attr(feature = "ser", serde(flatten))]
    pub pattern: MatchPattern,
    /// The estimated guesses for the match, 0 until it is estimated
    pub guesses: f64,
    /// The base 10 logarithm of `guesses`
    pub guesses_log10: f64,
}

impl Match {
    /// A match of `pattern` from `i` to `j` of `password`, not estimated yet
    pub(crate) fn new(password: &Password, i: usize, j: usize, pattern: MatchPattern) -> Match {
        Match {
            i,
            j,
            token: password.token(i, j),
            pattern,
            guesses: 0.0,
            guesses_log10: 0.0,
        }
    }

    /// The indices of the characters of the match
    pub fn range_inclusive(&self) -> std::ops::RangeInclusive<usize> {
        self.i..=self.j
    }

    /// How many characters the match has
    pub fn char_count(&self) -> usize {
        self.j + 1 - self.i
    }
}

/// A password as the matchers see it: its characters, and the same lowercased
#[derive(Debug, Clone)]
pub(crate) struct Password {
    pub chars: Vec<char>,
    pub lower: Vec<char>,
}

impl Password {
    pub fn new(text: &str) -> Password {
        let chars: Vec<char> = text.chars().collect();
        let mut lower: Vec<char> = to_lower_case(text).chars().collect();
        if lower.len() != chars.len() {
            // a lowercase form with more characters than zxcvbn-ts knows of, lowercase each
            // character on its own
            lower = chars
                .iter()
                .map(|c| to_lower_case(&c.to_string()).chars().next().unwrap_or(*c))
                .collect();
        }
        Password { chars, lower }
    }

    pub fn len(&self) -> usize {
        self.chars.len()
    }

    pub fn token(&self, i: usize, j: usize) -> String {
        self.chars[i..=j].iter().collect()
    }

    pub fn lower_token(&self, i: usize, j: usize) -> String {
        self.lower[i..=j].iter().collect()
    }
}

/// Every match of every matcher, in the order zxcvbn-ts lists them.
///
/// The order matters: of two match sequences with the same guesses, the search keeps the one
/// it found first.
pub(crate) fn omnimatch(password: &Password, context: &Context) -> Vec<Match> {
    let mut matches = Vec::new();
    matches.extend(matchers::date::matches(password, context));
    matches.extend(matchers::dictionary::matches(password, context));
    matches.extend(matchers::l33t::matches(password, context));
    matches.extend(matchers::reverse::matches(password, context));
    matches.extend(matchers::regex::matches(password, context));
    matches.extend(matchers::repeat::matches(password, context));
    matches.extend(matchers::sequence::matches(password, context));
    matches.extend(matchers::spatial::matches(password, context));
    matches.extend(matchers::separator::matches(password, context));
    for (name, matcher) in &context.zxcvbn.options.matchers.0 {
        matches.extend(custom_matches(password, context, name, matcher.as_ref()));
    }
    // word sequences are made of the matches of the other matchers
    let word_sequences = matchers::word_sequence::matches(password, &matches);
    matches.extend(word_sequences);
    matches
}

/// The matches of a custom matcher
fn custom_matches(
    password: &Password,
    context: &Context,
    name: &str,
    matcher: &dyn crate::custom::Matcher,
) -> Vec<Match> {
    let text: String = password.chars.iter().collect();
    matcher
        .matches(&text, &context.user_inputs.words)
        .into_iter()
        .map(|found| {
            assert!(
                found.i <= found.j && found.j < password.len(),
                "the custom matcher {name} matched {}..={} of a password of {} characters",
                found.i,
                found.j,
                password.len()
            );
            let pattern = patterns::CustomPattern {
                name: name.to_string(),
                data: found.data,
            };
            Match::new(password, found.i, found.j, MatchPattern::Custom(pattern))
        })
        .collect()
}
