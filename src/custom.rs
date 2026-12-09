//! Matchers of your own, the custom matchers of zxcvbn-ts.
//!
//! ```
//! use zxcvbn_tsrs::custom::{CustomMatch, Matcher};
//! use zxcvbn_tsrs::feedback::{Feedback, Warning};
//! use zxcvbn_tsrs::{Match, Options, Zxcvbn};
//!
//! /// The name of the company, in any capitalization
//! struct Company;
//!
//! impl Matcher for Company {
//!     fn matches(&self, password: &str, _user_inputs: &[String]) -> Vec<CustomMatch> {
//!         let lower: Vec<char> = password.to_lowercase().chars().collect();
//!         let name: Vec<char> = "acme".chars().collect();
//!         lower
//!             .windows(name.len())
//!             .enumerate()
//!             .filter(|(_, window)| *window == name.as_slice())
//!             .map(|(i, _)| CustomMatch::new(i, i + name.len() - 1))
//!             .collect()
//!     }
//!
//!     fn guesses(&self, _m: &Match) -> f64 {
//!         2.0
//!     }
//!
//!     fn feedback(&self, _m: &Match, _is_sole_match: bool) -> Option<Feedback> {
//!         Some(Feedback::new(Some(Warning::UserInputs), vec![]))
//!     }
//! }
//!
//! let zxcvbn = Zxcvbn::new(Options::english().with_matcher("company", Company));
//! let entropy = zxcvbn.check("ACME2024", &[]);
//! assert_eq!(entropy.sequence()[0].pattern.name(), "company");
//! ```

use std::collections::BTreeMap;
use std::fmt;
use std::sync::Arc;

use crate::feedback::Feedback;
use crate::matching::Match;

/// A matcher of your own: it finds its pattern in a password and estimates the guesses for
/// what it found.
///
/// The search picks the matches with the fewest guesses that cover the password, among the
/// matches of the built-in matchers and of every custom matcher. It runs on every check, and
/// for the base of each repetition the repeat matcher finds.
pub trait Matcher: Send + Sync {
    /// The matches in the password, which is lowercased only if the matcher lowercases it.
    /// `user_inputs` are the user inputs of the check, lowercased.
    fn matches(&self, password: &str, user_inputs: &[String]) -> Vec<CustomMatch>;

    /// The guesses an attacker needs for a match. A match of part of the password gets at
    /// least 10 (one character) or 50 guesses, like every match.
    fn guesses(&self, m: &Match) -> f64;

    /// The feedback for a match, when it is the longest match of a weak password. None gives
    /// the default feedback.
    fn feedback(&self, _m: &Match, _is_sole_match: bool) -> Option<Feedback> {
        None
    }
}

/// A match of a custom matcher: the characters from `i` to `j` (inclusive, counted in
/// characters), and any details to keep with it
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CustomMatch {
    /// The index of the first character
    pub i: usize,
    /// The index of the last character
    pub j: usize,
    /// Details of the match, they are serialized with it
    pub data: BTreeMap<String, String>,
}

impl CustomMatch {
    /// A match from `i` to `j`, inclusive
    pub fn new(i: usize, j: usize) -> CustomMatch {
        CustomMatch {
            i,
            j,
            data: BTreeMap::new(),
        }
    }

    /// Keeps a detail with the match
    pub fn with(mut self, key: impl Into<String>, value: impl Into<String>) -> CustomMatch {
        self.data.insert(key.into(), value.into());
        self
    }
}

/// The custom matchers of the options, in the order they were added
#[derive(Clone, Default)]
pub(crate) struct Matchers(pub Vec<(String, Arc<dyn Matcher>)>);

impl Matchers {
    pub fn get(&self, name: &str) -> Option<&dyn Matcher> {
        self.0
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, matcher)| matcher.as_ref())
    }
}

impl fmt::Debug for Matchers {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.debug_list()
            .entries(self.0.iter().map(|(name, _)| name))
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::feedback::{Suggestion, Warning};
    use crate::{Options, Zxcvbn};

    /// Matches "zq" pairs, which no built-in matcher finds, with the position kept as a detail
    struct Pairs;

    impl Matcher for Pairs {
        fn matches(&self, password: &str, user_inputs: &[String]) -> Vec<CustomMatch> {
            assert!(user_inputs
                .iter()
                .all(|input| input.to_lowercase() == *input));
            let chars: Vec<char> = password.chars().collect();
            (0..chars.len().saturating_sub(1))
                .filter(|&i| chars[i] == 'z' && chars[i + 1] == 'q')
                .map(|i| CustomMatch::new(i, i + 1).with("at", i.to_string()))
                .collect()
        }

        fn guesses(&self, _m: &Match) -> f64 {
            1.0
        }

        fn feedback(&self, _m: &Match, is_sole_match: bool) -> Option<Feedback> {
            Some(Feedback::new(
                is_sole_match.then_some(Warning::SimpleRepeat),
                vec![Suggestion::Repeated],
            ))
        }
    }

    #[test]
    fn test_custom_matcher() {
        let zxcvbn = Zxcvbn::new(Options::new().with_matcher("pairs", Pairs));
        let entropy = zxcvbn.check("zq", &["Name"]);
        let sequence = entropy.sequence();
        assert_eq!(sequence.len(), 1);
        let crate::matching::MatchPattern::Custom(pattern) = &sequence[0].pattern else {
            panic!("not a custom match: {:?}", sequence[0]);
        };
        assert_eq!(pattern.name, "pairs");
        assert_eq!(pattern.data["at"], "0");
        assert_eq!(sequence[0].guesses, 1.0);
        // one match, plus the additive term of the search
        assert_eq!(entropy.guesses(), 2.0);
        assert_eq!(entropy.feedback().warning(), Some(Warning::SimpleRepeat));
        // part of the password, the minimum of a match of several characters
        let entropy = zxcvbn.check("abczq", &[]);
        let pair = entropy
            .sequence()
            .iter()
            .find(|m| m.pattern.name() == "pairs");
        assert_eq!(pair.unwrap().guesses, 50.0);
    }

    #[test]
    #[should_panic(expected = "built-in pattern")]
    fn test_built_in_name() {
        let _ = Options::new().with_matcher("dictionary", Pairs);
    }

    #[cfg(feature = "ser")]
    #[test]
    fn test_serialization() {
        let zxcvbn = Zxcvbn::new(Options::new().with_matcher("pairs", Pairs));
        let entropy = zxcvbn.check("zq", &[]);
        let json = serde_json::to_value(&entropy.sequence()[0]).unwrap();
        assert_eq!(json["pattern"], "pairs");
        assert_eq!(json["at"], "0");
        let back: Match = serde_json::from_value(json).unwrap();
        assert_eq!(&back, &entropy.sequence()[0]);
    }
}
