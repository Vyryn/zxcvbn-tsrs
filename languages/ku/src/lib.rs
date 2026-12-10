//! The Kurdish (Kurmanjî dialect) data of zxcvbn-ts for zxcvbn-tsrs: dictionaries, word sequences and
//! translations of the feedback and crack times.
//!
//! ```
//! use zxcvbn_tsrs::{Options, Zxcvbn};
//!
//! let zxcvbn = Zxcvbn::new(Options::common().with_dictionaries(zxcvbn_tsrs_lang_ku::dictionaries()));
//! let entropy = zxcvbn.check("password", &[]);
//! let translations = zxcvbn_tsrs_lang_ku::translations();
//! if let Some(warning) = entropy.feedback().warning() {
//!     println!("{}", translations.warning(warning));
//! }
//! ```

mod generated;

use zxcvbn_tsrs::languages::{translations_from_tables, words};
use zxcvbn_tsrs::translations::Translations;

/// The dictionaries: (name, words from the most common)
pub fn dictionaries() -> Vec<(String, Vec<&'static str>)> {
    generated::DICTIONARIES
        .iter()
        .map(|(name, text)| (name.to_string(), words(text)))
        .collect()
}

/// The Kurdish (Kurmanjî dialect) texts of the feedback and crack times
pub fn translations() -> Translations {
    translations_from_tables(
        generated::WARNINGS,
        generated::SUGGESTIONS,
        generated::TIME_ESTIMATION,
        |time| unreachable!("no plural function for {}", time.key()),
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
}
