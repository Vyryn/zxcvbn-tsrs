//! The English data of zxcvbn-ts: dictionaries, word sequences and translations.

mod generated;

use crate::translations::Translations;

/// The dictionaries: (name, words from the most common)
pub fn dictionaries() -> Vec<(String, Vec<&'static str>)> {
    generated::DICTIONARIES
        .iter()
        .map(|(name, text)| (name.to_string(), super::words(text)))
        .collect()
}

/// The English texts of the feedback and crack times
pub fn translations() -> Translations {
    super::translations_from_tables(
        generated::WARNINGS,
        generated::SUGGESTIONS,
        generated::TIME_ESTIMATION,
        |time| unreachable!("English has no plural function for {}", time.key()),
    )
}
