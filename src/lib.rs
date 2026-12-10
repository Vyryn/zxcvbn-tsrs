#![doc = include_str!("../README.md")]
#![recursion_limit = "128"]
#![warn(missing_docs)]

#[macro_use]
extern crate lazy_static;

#[cfg(test)]
#[macro_use]
extern crate quickcheck;

mod char_map;
mod checker;
pub mod custom;
mod entropy;
pub mod feedback;
mod hasher;
pub mod languages;
mod matchers;
/// The matches found in a password
pub mod matching;
pub mod options;
mod scoring;
mod sort;
pub mod time_estimates;
pub mod translations;

pub use crate::checker::Zxcvbn;
pub use crate::entropy::Entropy;
pub use crate::matching::Match;
pub use crate::options::Options;
pub use crate::scoring::Score;

lazy_static! {
    static ref DEFAULT: Zxcvbn = Zxcvbn::new(Options::english());
}

/// Estimates the strength of a password with the common and English data.
///
/// `user_inputs` are words the password shouldn't contain, e.g. the user name, email address or
/// the name of the site. For other languages or options, build a [`Zxcvbn`].
pub fn zxcvbn(password: &str, user_inputs: &[&str]) -> Entropy {
    DEFAULT.check(password, user_inputs)
}

#[cfg(test)]
mod tests {
    use super::*;

    use quickcheck::TestResult;

    #[cfg(target_arch = "wasm32")]
    use wasm_bindgen_test::wasm_bindgen_test;

    #[test]
    fn test_zxcvbn_long_match_sequence_doesnt_panic() {
        let password = "baa".repeat(28);
        assert!(zxcvbn(&password, &[]).guesses_log10().is_finite());
    }

    #[test]
    fn test_zxcvbn_long_spatial_match_doesnt_panic() {
        for repeats in [17, 50, 128] {
            let password = "aZ".repeat(repeats);
            assert!(zxcvbn(&password, &[]).guesses_log10().is_finite());
        }
    }

    #[test]
    fn test_zxcvbn_long_dictionary_match_doesnt_panic() {
        let cases = [
            ("aZ".repeat(50), "az".repeat(50)),
            ("a4".repeat(50), "a".repeat(100)),
        ];
        for (password, user_input) in &cases {
            let entropy = zxcvbn(password, &[user_input.as_str()]);
            assert!(entropy.guesses_log10().is_finite());
        }
    }

    quickcheck! {
        fn test_zxcvbn_doesnt_panic(password: String, user_inputs: Vec<String>) -> TestResult {
            let inputs = user_inputs.iter().map(|s| s.as_ref()).collect::<Vec<&str>>();
            zxcvbn(&password, &inputs);
            TestResult::from_bool(true)
        }

        #[cfg(feature = "ser")]
        fn test_zxcvbn_serialization_roundtrip(password: String, user_inputs: Vec<String>) -> TestResult {
            let inputs = user_inputs.iter().map(|s| s.as_ref()).collect::<Vec<&str>>();
            let entropy = zxcvbn(&password, &inputs);
            let serialized = serde_json::to_string(&entropy).expect("serialized entropy");
            let deserialized: Entropy = serde_json::from_str(&serialized).expect("deserialized entropy");
            TestResult::from_bool(deserialized == entropy)
        }
    }

    #[cfg_attr(not(target_arch = "wasm32"), test)]
    #[cfg_attr(target_arch = "wasm32", wasm_bindgen_test)]
    fn test_zxcvbn_empty() {
        let entropy = zxcvbn("", &[]);
        assert_eq!(entropy.score(), Score::Zero);
        assert_eq!(entropy.guesses(), 1.0);
        assert_eq!(entropy.guesses_log10(), 0.0);
        assert!(entropy.sequence().is_empty());
        assert_eq!(
            entropy.feedback().suggestions(),
            [feedback::Suggestion::UseWords, feedback::Suggestion::NoNeed]
        );
    }

    #[cfg_attr(not(target_arch = "wasm32"), test)]
    #[cfg_attr(target_arch = "wasm32", wasm_bindgen_test)]
    fn test_zxcvbn_max_length() {
        // counted in UTF-16 code units, an emoji that doesn't fit whole is dropped
        let checker = Zxcvbn::new(Options::new().max_length(5));
        assert_eq!(
            checker.check("\u{1F600}abcdefgh", &[]).password(),
            "\u{1F600}abc"
        );
        assert_eq!(checker.check("abcd\u{1F600}", &[]).password(), "abcd");
    }
}
