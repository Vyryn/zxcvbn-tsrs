//! The text of the feedback and the crack times, in English or another language.

use std::borrow::Cow;
use std::fmt;
use std::sync::Arc;
use std::sync::LazyLock;

use crate::feedback::{Suggestion, Warning};
use crate::time_estimates::TimeEstimation;

/// A time estimation text: either with a `{base}` placeholder for the number, or a function of
/// the number for languages whose plurals need one.
#[derive(Clone)]
pub enum TimeText {
    /// A text where `{base}` is replaced with the number
    Text(Cow<'static, str>),
    /// A function that gives the text for the number
    Plural(Arc<dyn Fn(u64) -> String + Send + Sync>),
}

impl fmt::Debug for TimeText {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TimeText::Text(text) => f.debug_tuple("Text").field(text).finish(),
            TimeText::Plural(_) => f.write_str("Plural(..)"),
        }
    }
}

impl From<&'static str> for TimeText {
    fn from(text: &'static str) -> TimeText {
        TimeText::Text(Cow::Borrowed(text))
    }
}

impl From<String> for TimeText {
    fn from(text: String) -> TimeText {
        TimeText::Text(Cow::Owned(text))
    }
}

/// The texts of the warnings, suggestions and crack times of one language
#[derive(Debug, Clone)]
pub struct Translations {
    warnings: Vec<Cow<'static, str>>,
    suggestions: Vec<Cow<'static, str>>,
    time_estimation: Vec<TimeText>,
}

static ENGLISH: LazyLock<Translations> = LazyLock::new(crate::languages::en::translations);
static KEYS: LazyLock<Translations> = LazyLock::new(|| {
    Translations::new(
        |warning| warning.key().into(),
        |suggestion| suggestion.key().into(),
        |time| time.key().into(),
    )
});

impl Translations {
    /// Translations with a text for each warning, suggestion and time estimation
    pub fn new(
        warning: impl Fn(Warning) -> Cow<'static, str>,
        suggestion: impl Fn(Suggestion) -> Cow<'static, str>,
        time_estimation: impl Fn(TimeEstimation) -> TimeText,
    ) -> Translations {
        Translations {
            warnings: Warning::ALL.iter().map(|w| warning(*w)).collect(),
            suggestions: Suggestion::ALL.iter().map(|s| suggestion(*s)).collect(),
            time_estimation: TimeEstimation::ALL
                .iter()
                .map(|t| time_estimation(*t))
                .collect(),
        }
    }

    /// The English texts
    pub fn english() -> &'static Translations {
        &ENGLISH
    }

    /// The keys themselves as texts, e.g. "topTen", like zxcvbn-ts without translations
    pub fn keys() -> &'static Translations {
        &KEYS
    }

    /// The text of a warning
    pub fn warning(&self, warning: Warning) -> &str {
        &self.warnings[Warning::ALL.iter().position(|w| *w == warning).unwrap()]
    }

    /// The text of a suggestion
    pub fn suggestion(&self, suggestion: Suggestion) -> &str {
        &self.suggestions[Suggestion::ALL
            .iter()
            .position(|s| *s == suggestion)
            .unwrap()]
    }

    /// The text of a time, with `base` for the number in it
    pub fn time_estimation(&self, time: TimeEstimation, base: Option<u64>) -> String {
        let index = TimeEstimation::ALL.iter().position(|t| *t == time).unwrap();
        match &self.time_estimation[index] {
            TimeText::Plural(function) => function(base.unwrap_or(0)),
            TimeText::Text(text) => match base {
                Some(base) => text.replace("{base}", &base.to_string()),
                None => text.replace("{base}", "null"),
            },
        }
    }
}
