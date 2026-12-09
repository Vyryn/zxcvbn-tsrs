//! How long an attacker would take to guess a password, for a few attack scenarios.
//!
//! # Example
//! ```rust
//! use zxcvbn_tsrs::zxcvbn;
//!
//! let entropy = zxcvbn("password123", &[]);
//! let crack_times = entropy.crack_times();
//! println!("{}", crack_times.online_throttling_x_per_hour());
//! assert_eq!(crack_times.offline_fast_hashing_x_per_second().to_string(), "less than a second");
//! ```

use std::fmt;

use crate::options::TimeEstimationValues;
use crate::scoring::Score;
use crate::translations::Translations;

/// How the time of a crack time is displayed, the time estimation keys of zxcvbn-ts
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "ser", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "ser", serde(rename_all = "camelCase"))]
#[non_exhaustive]
pub enum TimeEstimation {
    /// less than a second
    LtSecond,
    /// {base} second
    Second,
    /// {base} seconds
    Seconds,
    /// {base} minute
    Minute,
    /// {base} minutes
    Minutes,
    /// {base} hour
    Hour,
    /// {base} hours
    Hours,
    /// {base} day
    Day,
    /// {base} days
    Days,
    /// {base} month
    Month,
    /// {base} months
    Months,
    /// {base} year
    Year,
    /// {base} years
    Years,
    /// centuries
    Centuries,
}

impl TimeEstimation {
    /// Every time estimation
    pub const ALL: [TimeEstimation; 14] = [
        TimeEstimation::LtSecond,
        TimeEstimation::Second,
        TimeEstimation::Seconds,
        TimeEstimation::Minute,
        TimeEstimation::Minutes,
        TimeEstimation::Hour,
        TimeEstimation::Hours,
        TimeEstimation::Day,
        TimeEstimation::Days,
        TimeEstimation::Month,
        TimeEstimation::Months,
        TimeEstimation::Year,
        TimeEstimation::Years,
        TimeEstimation::Centuries,
    ];

    /// The translation key of zxcvbn-ts, e.g. "ltSecond"
    pub fn key(self) -> &'static str {
        match self {
            TimeEstimation::LtSecond => "ltSecond",
            TimeEstimation::Second => "second",
            TimeEstimation::Seconds => "seconds",
            TimeEstimation::Minute => "minute",
            TimeEstimation::Minutes => "minutes",
            TimeEstimation::Hour => "hour",
            TimeEstimation::Hours => "hours",
            TimeEstimation::Day => "day",
            TimeEstimation::Days => "days",
            TimeEstimation::Month => "month",
            TimeEstimation::Months => "months",
            TimeEstimation::Year => "year",
            TimeEstimation::Years => "years",
            TimeEstimation::Centuries => "centuries",
        }
    }
}

/// The time an attack takes to guess a password
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "ser", derive(serde::Deserialize, serde::Serialize))]
pub struct CrackTime {
    seconds: f64,
    base: Option<u64>,
    display: TimeEstimation,
}

impl CrackTime {
    fn new(seconds: f64) -> CrackTime {
        // the units in seconds, the first one the time is less than is displayed
        const UNITS: [(f64, TimeEstimation, TimeEstimation); 7] = [
            (1.0, TimeEstimation::Second, TimeEstimation::Seconds),
            (60.0, TimeEstimation::Minute, TimeEstimation::Minutes),
            (3600.0, TimeEstimation::Hour, TimeEstimation::Hours),
            (86400.0, TimeEstimation::Day, TimeEstimation::Days),
            (2678400.0, TimeEstimation::Month, TimeEstimation::Months),
            (32140800.0, TimeEstimation::Year, TimeEstimation::Years),
            (
                3214080000.0,
                TimeEstimation::Centuries,
                TimeEstimation::Centuries,
            ),
        ];
        let found = UNITS.iter().position(|&(unit, _, _)| seconds < unit);
        let (base, display) = match found {
            None => (None, TimeEstimation::Centuries),
            Some(0) => (None, TimeEstimation::LtSecond),
            Some(index) => {
                let (unit, singular, plural) = UNITS[index - 1];
                let base = (seconds / unit).round() as u64;
                (Some(base), if base == 1 { singular } else { plural })
            }
        };
        CrackTime {
            seconds,
            base,
            display,
        }
    }

    /// The time in seconds
    pub fn seconds(&self) -> f64 {
        self.seconds
    }

    /// The time in the unit it is displayed in, e.g. 5 for "5 hours". None for "less than a
    /// second" and "centuries".
    pub fn base(&self) -> Option<u64> {
        self.base
    }

    /// How the time is displayed
    pub fn display(&self) -> TimeEstimation {
        self.display
    }

    /// The time as text, with the given translations
    pub fn display_with(&self, translations: &Translations) -> String {
        translations.time_estimation(self.display, self.base)
    }
}

impl fmt::Display for CrackTime {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&self.display_with(Translations::english()))
    }
}

impl From<CrackTime> for std::time::Duration {
    fn from(time: CrackTime) -> std::time::Duration {
        std::time::Duration::try_from_secs_f64(time.seconds).unwrap_or(std::time::Duration::MAX)
    }
}

/// How long an attacker would take to guess the password, for a few attack scenarios
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "ser", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "ser", serde(rename_all = "camelCase"))]
pub struct CrackTimes {
    online_throttling_x_per_hour: CrackTime,
    online_no_throttling_x_per_second: CrackTime,
    offline_slow_hashing_x_per_second: CrackTime,
    offline_fast_hashing_x_per_second: CrackTime,
}

impl CrackTimes {
    /// The crack times of a password that takes `guesses`, at the default attack rates
    pub fn new(guesses: f64) -> CrackTimes {
        CrackTimes::with_values(guesses, &TimeEstimationValues::default())
    }

    pub(crate) fn with_values(guesses: f64, values: &TimeEstimationValues) -> CrackTimes {
        let rates = &values.attack_time;
        CrackTimes {
            online_throttling_x_per_hour: CrackTime::new(
                guesses / (rates.online_throttling_x_per_hour / 3600.0),
            ),
            online_no_throttling_x_per_second: CrackTime::new(
                guesses / rates.online_no_throttling_x_per_second,
            ),
            offline_slow_hashing_x_per_second: CrackTime::new(
                guesses / rates.offline_slow_hashing_x_per_second,
            ),
            offline_fast_hashing_x_per_second: CrackTime::new(
                guesses / rates.offline_fast_hashing_x_per_second,
            ),
        }
    }

    /// An online attack on a service that rate-limits, 100 guesses per hour by default
    pub fn online_throttling_x_per_hour(&self) -> CrackTime {
        self.online_throttling_x_per_hour
    }

    /// An online attack on a service that doesn't rate-limit, 10 guesses per second by default
    pub fn online_no_throttling_x_per_second(&self) -> CrackTime {
        self.online_no_throttling_x_per_second
    }

    /// An offline attack on a slow hash like bcrypt, 1e4 guesses per second by default
    pub fn offline_slow_hashing_x_per_second(&self) -> CrackTime {
        self.offline_slow_hashing_x_per_second
    }

    /// An offline attack on a fast hash like SHA-1, 1e10 guesses per second by default
    pub fn offline_fast_hashing_x_per_second(&self) -> CrackTime {
        self.offline_fast_hashing_x_per_second
    }
}

/// The score of a password that takes `guesses`
pub(crate) fn guesses_to_score(guesses: f64, values: &TimeEstimationValues) -> Score {
    const DELTA: f64 = 5.0;
    let thresholds = &values.scoring;
    if guesses < thresholds[0] + DELTA {
        // risky password: "too guessable"
        Score::Zero
    } else if guesses < thresholds[1] + DELTA {
        // modest protection from throttled online attacks: "very guessable"
        Score::One
    } else if guesses < thresholds[2] + DELTA {
        // modest protection from unthrottled online attacks: "somewhat guessable"
        Score::Two
    } else if guesses < thresholds[3] + DELTA {
        // modest protection from offline attacks: "safely unguessable", assuming a salted, slow
        // hash function like bcrypt, scrypt, PBKDF2 or argon
        Score::Three
    } else {
        // strong protection from offline attacks under the same scenario: "very unguessable"
        Score::Four
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_display() {
        let cases = [
            (0.5, "less than a second"),
            (1.0, "1 second"),
            (1.6, "2 seconds"),
            (59.0, "59 seconds"),
            (60.0, "1 minute"),
            (3600.0 * 5.0, "5 hours"),
            (86400.0 * 40.0, "1 month"),
            (32140800.0 * 99.0, "99 years"),
            (32140800.0 * 100.0, "centuries"),
        ];
        for (seconds, text) in cases {
            assert_eq!(CrackTime::new(seconds).to_string(), text, "{seconds}");
        }
    }

    #[test]
    fn test_score() {
        let values = TimeEstimationValues::default();
        assert_eq!(guesses_to_score(1004.0, &values), Score::Zero);
        assert_eq!(guesses_to_score(1005.0, &values), Score::One);
        assert_eq!(guesses_to_score(1e10 + 5.0, &values), Score::Four);
    }
}
