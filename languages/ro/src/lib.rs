//! The Romanian data of zxcvbn-ts for zxcvbn-tsrs: dictionaries, word sequences and
//! translations of the feedback and crack times.
//!
//! ```
//! use zxcvbn_tsrs::{Options, Zxcvbn};
//!
//! let zxcvbn = Zxcvbn::new(Options::common().with_dictionaries(zxcvbn_tsrs_lang_ro::dictionaries()));
//! let entropy = zxcvbn.check("password", &[]);
//! let translations = zxcvbn_tsrs_lang_ro::translations();
//! if let Some(warning) = entropy.feedback().warning() {
//!     println!("{}", translations.warning(warning));
//! }
//! ```

mod generated;

use zxcvbn_tsrs::languages::{translations_from_tables, words};
use zxcvbn_tsrs::time_estimates::TimeEstimation;
use zxcvbn_tsrs::translations::{TimeText, Translations};

/// In Romanian, numbers ending in 00 or in 20 to 99 take "de" before the noun: "15 secunde" but
/// "25 de secunde", "101 ani" but "120 de ani"
fn with_de(value: u64, unit: &str) -> String {
    let last_two_digits = value % 100;
    if value != 0 && (last_two_digits == 0 || last_two_digits >= 20) {
        format!("{value} de {unit}")
    } else {
        format!("{value} {unit}")
    }
}

/// The plural of a time, the functions of zxcvbn-ts
fn plural(time: TimeEstimation) -> TimeText {
    let unit = match time {
        TimeEstimation::Seconds => "secunde",
        TimeEstimation::Minutes => "minute",
        TimeEstimation::Hours => "ore",
        TimeEstimation::Days => "zile",
        TimeEstimation::Months => "luni",
        TimeEstimation::Years => "ani",
        _ => unreachable!("no plural function for {}", time.key()),
    };
    TimeText::Plural(std::sync::Arc::new(move |value| with_de(value, unit)))
}

/// The dictionaries: (name, words from the most common)
pub fn dictionaries() -> Vec<(String, Vec<&'static str>)> {
    generated::DICTIONARIES
        .iter()
        .map(|(name, text)| (name.to_string(), words(text)))
        .collect()
}

/// The Romanian texts of the feedback and crack times
pub fn translations() -> Translations {
    translations_from_tables(
        generated::WARNINGS,
        generated::SUGGESTIONS,
        generated::TIME_ESTIMATION,
        plural,
    )
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_data() {
        assert!(!super::dictionaries().is_empty());
        // every text is there
        super::translations();
    }

    #[test]
    fn test_plural() {
        let translations = super::translations();
        let text = |base| translations.time_estimation(super::TimeEstimation::Seconds, Some(base));
        assert_eq!(text(15), "15 secunde");
        assert_eq!(text(25), "25 de secunde");
        assert_eq!(text(101), "101 secunde");
        assert_eq!(text(120), "120 de secunde");
    }
}
