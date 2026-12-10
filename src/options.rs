//! What a [`Zxcvbn`](crate::Zxcvbn) checks passwords against.

use std::borrow::Cow;
use std::sync::Arc;

use crate::custom::{Matcher, Matchers};
use crate::matching::patterns::BUILT_IN_NAMES;

/// A keyboard layout: for each key, its neighbours in a fixed order of directions.
///
/// Each neighbour is the characters of a key, unshifted first, e.g. `"2@"`, or `None` where
/// there is no key. The position of a neighbour in the list is its direction. A key listed twice
/// has the neighbours of its last entry.
pub type AdjacencyGraph = Vec<(char, Vec<Option<String>>)>;

/// A keyboard layout of the options
#[derive(Debug, Clone)]
pub(crate) enum GraphSource {
    /// Embedded in the crate, parsed by `Zxcvbn::new` without an `AdjacencyGraph` in between
    Embedded(&'static str),
    Given(AdjacencyGraph),
}

/// The guesses each score starts at, and the guesses per second of each attack scenario.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "ser", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "ser", serde(rename_all = "camelCase"))]
pub struct TimeEstimationValues {
    /// A password scores more than `n` with at least `scoring[n]` guesses (plus a small delta)
    pub scoring: [f64; 4],
    /// The attack rates the crack times are estimated for
    pub attack_time: AttackTimes,
}

/// The guesses per hour or second of each attack scenario
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "ser", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "ser", serde(rename_all = "camelCase"))]
pub struct AttackTimes {
    /// Guesses per hour of an online attack against a service that rate-limits
    pub online_throttling_x_per_hour: f64,
    /// Guesses per second of an online attack against a service that doesn't rate-limit
    pub online_no_throttling_x_per_second: f64,
    /// Guesses per second of an offline attack against a slow hash, e.g. bcrypt
    pub offline_slow_hashing_x_per_second: f64,
    /// Guesses per second of an offline attack against a fast hash, e.g. SHA-1
    pub offline_fast_hashing_x_per_second: f64,
}

impl Default for TimeEstimationValues {
    fn default() -> Self {
        TimeEstimationValues {
            scoring: [1e3, 1e6, 1e8, 1e10],
            attack_time: AttackTimes {
                online_throttling_x_per_hour: 100.0,
                online_no_throttling_x_per_second: 10.0,
                offline_slow_hashing_x_per_second: 1e4,
                offline_fast_hashing_x_per_second: 1e10,
            },
        }
    }
}

/// The default l33t table: the substitutions each letter can have
pub fn default_l33t_table() -> Vec<(String, Vec<String>)> {
    let table: &[(&str, &[&str])] = &[
        ("a", &["4", "@"]),
        ("b", &["8"]),
        ("c", &["(", "{", "[", "<"]),
        ("d", &["6", "|)"]),
        ("e", &["3"]),
        ("f", &["#"]),
        ("g", &["6", "9", "&"]),
        ("h", &["#", "|-|"]),
        ("i", &["1", "!", "|"]),
        ("k", &["<", "|<"]),
        ("l", &["!", "1", "|", "7"]),
        ("m", &["^^", "nn", "2n", "/\\\\/\\\\"]),
        ("n", &["//"]),
        ("o", &["0", "()"]),
        ("q", &["9"]),
        ("u", &["|_|"]),
        ("s", &["$", "5"]),
        ("t", &["+", "7"]),
        ("v", &["<", ">", "/"]),
        ("w", &["^/", "uu", "vv", "2u", "2v", "\\\\/\\\\/"]),
        ("x", &["%", "><"]),
        ("z", &["2"]),
    ];
    table
        .iter()
        .map(|(letter, subs)| {
            (
                letter.to_string(),
                subs.iter().map(|s| s.to_string()).collect(),
            )
        })
        .collect()
}

/// The options of a [`Zxcvbn`](crate::Zxcvbn), the same as the ones of zxcvbn-ts.
///
/// `Options::new()` has no dictionaries and no keyboard layouts, like zxcvbn-ts without language
/// packages. [`Options::english()`] has the common and English data most uses want.
#[derive(Debug, Clone)]
pub struct Options {
    pub(crate) matchers: Matchers,
    pub(crate) dictionaries: Vec<(String, Vec<Cow<'static, str>>)>,
    pub(crate) graphs: Vec<(String, GraphSource)>,
    pub(crate) l33t_table: Vec<(String, Vec<String>)>,
    pub(crate) use_levenshtein_distance: bool,
    pub(crate) levenshtein_threshold: usize,
    pub(crate) l33t_max_substitutions: usize,
    pub(crate) max_length: usize,
    pub(crate) time_estimation_values: TimeEstimationValues,
    pub(crate) reference_year: Option<i32>,
}

impl Default for Options {
    fn default() -> Self {
        Options::new()
    }
}

impl Options {
    /// Options without dictionaries or keyboard layouts
    pub fn new() -> Self {
        Options {
            matchers: Matchers::default(),
            dictionaries: Vec::new(),
            graphs: Vec::new(),
            l33t_table: default_l33t_table(),
            use_levenshtein_distance: false,
            levenshtein_threshold: 2,
            l33t_max_substitutions: 100,
            max_length: 256,
            time_estimation_values: TimeEstimationValues::default(),
            reference_year: None,
        }
    }

    /// Options with the common and English dictionaries and the common keyboard layouts
    pub fn english() -> Self {
        Options::common().with_dictionaries(crate::languages::en::dictionaries())
    }

    /// The options with the data of zxcvbn-ts for every language: common passwords, diceware
    /// words and keyboard layouts. Add the dictionaries of a language crate to it, e.g.
    /// `Options::common().with_dictionaries(zxcvbn_tsrs_lang_de::dictionaries())`.
    pub fn common() -> Self {
        let mut options =
            Options::new().with_dictionaries(crate::languages::common::dictionaries());
        for &(name, text) in crate::languages::common::embedded_graphs() {
            options = options.with_graph_source(name, GraphSource::Embedded(text));
        }
        options
    }

    /// Adds several dictionaries, see [`with_dictionary`](Self::with_dictionary)
    pub fn with_dictionaries<I, S>(mut self, dictionaries: impl IntoIterator<Item = (S, I)>) -> Self
    where
        S: Into<String>,
        I: IntoIterator,
        I::Item: Into<Cow<'static, str>>,
    {
        for (name, words) in dictionaries {
            self = self.with_dictionary(name, words);
        }
        self
    }

    /// Adds a custom matcher, see [`custom`](crate::custom). Its matches have the pattern
    /// `name`. A matcher with the same name is replaced and keeps its place, the matchers run
    /// in the order they were added.
    ///
    /// # Panics
    ///
    /// If `name` is the name of a built-in pattern, e.g. "dictionary". zxcvbn-ts would replace
    /// the built-in matcher with it.
    pub fn with_matcher(
        mut self,
        name: impl Into<String>,
        matcher: impl Matcher + 'static,
    ) -> Self {
        let name = name.into();
        assert!(
            !BUILT_IN_NAMES.contains(&name.as_str()),
            "a custom matcher can't be named {name}, that is a built-in pattern"
        );
        let matcher: Arc<dyn Matcher> = Arc::new(matcher);
        match self.matchers.0.iter_mut().find(|(n, _)| *n == name) {
            Some(entry) => entry.1 = matcher,
            None => self.matchers.0.push((name, matcher)),
        }
        self
    }

    /// Adds a dictionary, the most common word first.
    ///
    /// Static words are borrowed; pass an owned `String` for a word built at runtime.
    ///
    /// A dictionary with the same name is replaced and keeps its place, the order of the
    /// dictionaries is the order in which their matches are listed. A dictionary named
    /// "userInputs" holds words that are matched like the user inputs of a check.
    pub fn with_dictionary<I, S>(mut self, name: impl Into<String>, words: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<Cow<'static, str>>,
    {
        let name = name.into();
        let words: Vec<Cow<'static, str>> = words.into_iter().map(Into::into).collect();
        match self.dictionaries.iter_mut().find(|(n, _)| *n == name) {
            Some(entry) => entry.1 = words,
            None => self.dictionaries.push((name, words)),
        }
        self
    }

    /// Removes all dictionaries
    pub fn without_dictionaries(mut self) -> Self {
        self.dictionaries.clear();
        self
    }

    /// Adds a keyboard layout: each key with its neighbours, an [`AdjacencyGraph`] or e.g. a
    /// `HashMap<char, Vec<Option<String>>>`. A layout with the same name is replaced and keeps
    /// its place.
    pub fn with_graph(
        self,
        name: impl Into<String>,
        graph: impl IntoIterator<Item = (char, Vec<Option<String>>)>,
    ) -> Self {
        self.with_graph_source(name, GraphSource::Given(graph.into_iter().collect()))
    }

    fn with_graph_source(mut self, name: impl Into<String>, graph: GraphSource) -> Self {
        let name = name.into();
        match self.graphs.iter_mut().find(|(n, _)| *n == name) {
            Some(entry) => entry.1 = graph,
            None => self.graphs.push((name, graph)),
        }
        self
    }

    /// Removes all keyboard layouts
    pub fn without_graphs(mut self) -> Self {
        self.graphs.clear();
        self
    }

    /// Replaces the l33t table: for each letter, the substitutions it can have
    pub fn with_l33t_table<I, L, S>(mut self, table: I) -> Self
    where
        I: IntoIterator<Item = (L, Vec<S>)>,
        L: Into<String>,
        S: Into<String>,
    {
        self.l33t_table = table
            .into_iter()
            .map(|(letter, subs)| (letter.into(), subs.into_iter().map(Into::into).collect()))
            .collect();
        self
    }

    /// Also matches the whole password against dictionary words a few edits away from it.
    /// Off by default.
    pub fn use_levenshtein_distance(mut self, enabled: bool) -> Self {
        self.use_levenshtein_distance = enabled;
        self
    }

    /// How many edits a dictionary word can be from the password with the Levenshtein option,
    /// 2 by default. An emoji counts as one character.
    pub fn levenshtein_threshold(mut self, threshold: usize) -> Self {
        self.levenshtein_threshold = threshold;
        self
    }

    /// With the Levenshtein option: how many passwords with l33t substitutions made are
    /// compared with the dictionaries, 100 by default
    pub fn l33t_max_substitutions(mut self, max: usize) -> Self {
        self.l33t_max_substitutions = max;
        self
    }

    /// How many characters of a password are checked, 256 by default. A longer password is
    /// strong anyway, and checking more characters takes longer. Counted in UTF-16 code units
    /// like zxcvbn-ts: an emoji counts as two.
    pub fn max_length(mut self, max_length: usize) -> Self {
        self.max_length = max_length;
        self
    }

    /// The thresholds of the scores and the attack rates of the crack times
    pub fn time_estimation_values(mut self, values: TimeEstimationValues) -> Self {
        self.time_estimation_values = values;
        self
    }

    /// The year dates and recent years are compared with, the current year by default.
    /// For tests that need results that don't change with the year.
    #[doc(hidden)]
    pub fn reference_year(mut self, year: i32) -> Self {
        self.reference_year = Some(year);
        self
    }
}
