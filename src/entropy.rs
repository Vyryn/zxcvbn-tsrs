//! The result of a password check.

use std::time::Duration;

use crate::feedback::Feedback;
use crate::matching::Match;
use crate::scoring::Score;
use crate::time_estimates::CrackTimes;

/// The strength of a password, the `ZxcvbnResult` of zxcvbn-ts
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "ser", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "ser", serde(rename_all = "camelCase"))]
pub struct Entropy {
    pub(crate) password: String,
    pub(crate) guesses: f64,
    pub(crate) guesses_log10: f64,
    pub(crate) crack_times: CrackTimes,
    pub(crate) score: Score,
    pub(crate) feedback: Feedback,
    pub(crate) sequence: Vec<Match>,
    pub(crate) calc_time: Duration,
}

impl Entropy {
    /// The part of the password that was checked, the first `max_length` characters
    pub fn password(&self) -> &str {
        &self.password
    }

    /// The estimated guesses needed to find the password.
    ///
    /// An estimate, so beyond 2^53 only its order of magnitude is meaningful.
    pub fn guesses(&self) -> f64 {
        self.guesses
    }

    /// The base 10 logarithm of [`guesses`](Entropy::guesses)
    pub fn guesses_log10(&self) -> f64 {
        self.guesses_log10
    }

    /// How long an attacker would take to guess the password, for a few attack scenarios
    pub fn crack_times(&self) -> &CrackTimes {
        &self.crack_times
    }

    /// The strength of the password, from 0 to 4. Below 3 it is too weak for most uses.
    pub fn score(&self) -> Score {
        self.score
    }

    /// Feedback to help choose a better password. Empty for a score above 2.
    pub fn feedback(&self) -> &Feedback {
        &self.feedback
    }

    /// The match sequence the guesses were calculated from
    pub fn sequence(&self) -> &[Match] {
        &self.sequence
    }

    /// How long the check took
    pub fn calc_time(&self) -> Duration {
        self.calc_time
    }
}
