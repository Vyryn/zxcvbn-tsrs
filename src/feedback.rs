//! Verbal feedback to help choose better passwords.
//!
//! The warnings and suggestions are keys, the same as the translation keys of zxcvbn-ts. They
//! display as English, [`Translations`](crate::translations::Translations) gives them in other
//! languages.

use crate::custom::Matchers;
use std::fmt;

use crate::matchers;
use crate::matching::{Match, MatchPattern};
use crate::scoring::Score;
use crate::translations::Translations;

/// A warning about the password
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "ser", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "ser", serde(rename_all = "camelCase"))]
#[non_exhaustive]
pub enum Warning {
    /// Straight rows of keys on your keyboard are easy to guess.
    StraightRow,
    /// Short keyboard patterns are easy to guess.
    KeyPattern,
    /// Repeated characters like "aaa" are easy to guess.
    SimpleRepeat,
    /// Repeated character patterns like "abcabcabc" are easy to guess.
    ExtendedRepeat,
    /// Common character sequences like "abc" are easy to guess.
    Sequences,
    /// Recent years are easy to guess.
    RecentYears,
    /// Dates are easy to guess.
    Dates,
    /// This is a heavily used password.
    TopTen,
    /// This is a frequently used password.
    TopHundred,
    /// This is a commonly used password.
    Common,
    /// This is similar to a commonly used password.
    SimilarToCommon,
    /// Single words are easy to guess.
    WordByItself,
    /// Single names or surnames are easy to guess.
    NamesByThemselves,
    /// Common names and surnames are easy to guess.
    CommonNames,
    /// There should not be any personal or page related data.
    UserInputs,
    /// Your password was exposed by a data breach on the Internet.
    Pwned,
}

impl Warning {
    /// Every warning
    pub const ALL: [Warning; 16] = [
        Warning::StraightRow,
        Warning::KeyPattern,
        Warning::SimpleRepeat,
        Warning::ExtendedRepeat,
        Warning::Sequences,
        Warning::RecentYears,
        Warning::Dates,
        Warning::TopTen,
        Warning::TopHundred,
        Warning::Common,
        Warning::SimilarToCommon,
        Warning::WordByItself,
        Warning::NamesByThemselves,
        Warning::CommonNames,
        Warning::UserInputs,
        Warning::Pwned,
    ];

    /// The translation key of zxcvbn-ts, e.g. "straightRow"
    pub fn key(self) -> &'static str {
        match self {
            Warning::StraightRow => "straightRow",
            Warning::KeyPattern => "keyPattern",
            Warning::SimpleRepeat => "simpleRepeat",
            Warning::ExtendedRepeat => "extendedRepeat",
            Warning::Sequences => "sequences",
            Warning::RecentYears => "recentYears",
            Warning::Dates => "dates",
            Warning::TopTen => "topTen",
            Warning::TopHundred => "topHundred",
            Warning::Common => "common",
            Warning::SimilarToCommon => "similarToCommon",
            Warning::WordByItself => "wordByItself",
            Warning::NamesByThemselves => "namesByThemselves",
            Warning::CommonNames => "commonNames",
            Warning::UserInputs => "userInputs",
            Warning::Pwned => "pwned",
        }
    }
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(Translations::english().warning(*self))
    }
}

/// A suggestion to make the password stronger
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "ser", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "ser", serde(rename_all = "camelCase"))]
#[non_exhaustive]
pub enum Suggestion {
    /// Avoid predictable letter substitutions like '@' for 'a'.
    L33t,
    /// Avoid reversed spellings of common words.
    ReverseWords,
    /// Capitalize some, but not all letters.
    AllUppercase,
    /// Capitalize more than the first letter.
    Capitalization,
    /// Avoid dates and years that are associated with you.
    Dates,
    /// Avoid recent years.
    RecentYears,
    /// Avoid years that are associated with you.
    AssociatedYears,
    /// Avoid common character sequences.
    Sequences,
    /// Avoid repeated words and characters.
    Repeated,
    /// Use longer keyboard patterns and change typing direction multiple times.
    LongerKeyboardPattern,
    /// Add more words that are less common.
    AnotherWord,
    /// Use multiple words, but avoid common phrases.
    UseWords,
    /// You can create strong passwords without using symbols, numbers, or uppercase letters.
    NoNeed,
    /// If you use this password elsewhere, you should change it.
    Pwned,
}

impl Suggestion {
    /// Every suggestion
    pub const ALL: [Suggestion; 14] = [
        Suggestion::L33t,
        Suggestion::ReverseWords,
        Suggestion::AllUppercase,
        Suggestion::Capitalization,
        Suggestion::Dates,
        Suggestion::RecentYears,
        Suggestion::AssociatedYears,
        Suggestion::Sequences,
        Suggestion::Repeated,
        Suggestion::LongerKeyboardPattern,
        Suggestion::AnotherWord,
        Suggestion::UseWords,
        Suggestion::NoNeed,
        Suggestion::Pwned,
    ];

    /// The translation key of zxcvbn-ts, e.g. "l33t"
    pub fn key(self) -> &'static str {
        match self {
            Suggestion::L33t => "l33t",
            Suggestion::ReverseWords => "reverseWords",
            Suggestion::AllUppercase => "allUppercase",
            Suggestion::Capitalization => "capitalization",
            Suggestion::Dates => "dates",
            Suggestion::RecentYears => "recentYears",
            Suggestion::AssociatedYears => "associatedYears",
            Suggestion::Sequences => "sequences",
            Suggestion::Repeated => "repeated",
            Suggestion::LongerKeyboardPattern => "longerKeyboardPattern",
            Suggestion::AnotherWord => "anotherWord",
            Suggestion::UseWords => "useWords",
            Suggestion::NoNeed => "noNeed",
            Suggestion::Pwned => "pwned",
        }
    }
}

impl fmt::Display for Suggestion {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(Translations::english().suggestion(*self))
    }
}

/// Verbal feedback to help choose better passwords
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[cfg_attr(feature = "ser", derive(serde::Deserialize, serde::Serialize))]
pub struct Feedback {
    warning: Option<Warning>,
    suggestions: Vec<Suggestion>,
}

impl Feedback {
    /// Feedback with a warning and suggestions, e.g. for a custom matcher
    pub fn new(warning: Option<Warning>, suggestions: Vec<Suggestion>) -> Feedback {
        Feedback {
            warning,
            suggestions,
        }
    }

    /// Explains what's wrong, e.g. "This is a top-10 common password". Not always set.
    pub fn warning(&self) -> Option<Warning> {
        self.warning
    }

    /// A possibly-empty list of suggestions to help choose a less guessable password.
    pub fn suggestions(&self) -> &[Suggestion] {
        &self.suggestions
    }
}

impl fmt::Display for Feedback {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if let Some(warning) = self.warning {
            writeln!(f, "{warning}")?;
        }
        for suggestion in &self.suggestions {
            writeln!(f, "{suggestion}")?;
        }
        Ok(())
    }
}

/// The feedback for a password with `score` whose best match sequence is `sequence`
pub(crate) fn get_feedback(matchers: &Matchers, score: Score, sequence: &[Match]) -> Feedback {
    if sequence.is_empty() {
        return Feedback::new(None, vec![Suggestion::UseWords, Suggestion::NoNeed]);
    }
    if score > Score::Two {
        return Feedback::default();
    }
    // the first of the longest matches
    let mut longest = &sequence[0];
    for m in &sequence[1..] {
        if m.char_count() > longest.char_count() {
            longest = m;
        }
    }
    match match_feedback(matchers, longest, sequence.len() == 1) {
        Some(mut feedback) => {
            feedback.suggestions.insert(0, Suggestion::AnotherWord);
            feedback
        }
        None => Feedback::new(None, vec![Suggestion::AnotherWord]),
    }
}

fn match_feedback(matchers: &Matchers, m: &Match, is_sole_match: bool) -> Option<Feedback> {
    match &m.pattern {
        MatchPattern::Dictionary(pattern) => {
            Some(matchers::dictionary::feedback(m, pattern, is_sole_match))
        }
        MatchPattern::Spatial(pattern) => Some(matchers::spatial::feedback(pattern)),
        MatchPattern::Repeat(pattern) => Some(matchers::repeat::feedback(pattern)),
        MatchPattern::Sequence(_) => Some(matchers::sequence::feedback()),
        MatchPattern::Regex(pattern) => Some(matchers::regex::feedback(pattern)),
        MatchPattern::Date(_) => Some(matchers::date::feedback()),
        MatchPattern::WordSequence(pattern) => Some(matchers::word_sequence::feedback(pattern)),
        MatchPattern::Custom(pattern) => matchers
            .get(&pattern.name)
            .and_then(|matcher| matcher.feedback(m, is_sole_match)),
        MatchPattern::Separator | MatchPattern::BruteForce => None,
    }
}
