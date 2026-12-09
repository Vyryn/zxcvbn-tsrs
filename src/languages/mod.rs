//! The language data built into the crate: the common data and English.
//!
//! The other languages of zxcvbn-ts are crates of their own, `zxcvbn-tsrs-lang-<code>` (e.g.
//! `zxcvbn-tsrs-lang-de`), see the README.

pub mod common;
pub mod en;

use crate::feedback::{Suggestion, Warning};
use crate::time_estimates::TimeEstimation;
use crate::translations::{TimeText, Translations};

/// The words of an embedded dictionary, one per line
#[doc(hidden)]
pub fn words(text: &'static str) -> Vec<String> {
    text.lines().map(str::to_string).collect()
}

fn lookup<T: Copy>(table: &[(&str, T)], key: &str) -> T {
    table
        .iter()
        .find(|(k, _)| *k == key)
        .map(|(_, text)| *text)
        .unwrap_or_else(|| panic!("no translation for {key}"))
}

/// Translations from generated tables. A time estimation without text is a plural function,
/// `plural` gives it.
#[doc(hidden)]
pub fn translations_from_tables(
    warnings: &'static [(&'static str, &'static str)],
    suggestions: &'static [(&'static str, &'static str)],
    time_estimation: &'static [(&'static str, Option<&'static str>)],
    plural: impl Fn(TimeEstimation) -> TimeText,
) -> Translations {
    Translations::new(
        |warning: Warning| lookup(warnings, warning.key()).into(),
        |suggestion: Suggestion| lookup(suggestions, suggestion.key()).into(),
        |time: TimeEstimation| match lookup(time_estimation, time.key()) {
            Some(text) => text.into(),
            None => plural(time),
        },
    )
}
