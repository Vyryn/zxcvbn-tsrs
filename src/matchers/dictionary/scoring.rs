//! The guesses of a dictionary match.

use crate::matchers::dictionary::is_dictionary_named;
use crate::matchers::sequence::{is_lower, is_upper};
use crate::matching::patterns::DictionaryPattern;
use crate::scoring::utils::{js_to_lower_case, n_ck};

/// `[A-Za-z\xbf-\xdf]` with the `i` flag: the letters capitalization is counted on. The flag
/// adds the lowercase forms of \xc0-\xde, which are \xe0-\xfe without the division sign.
fn is_alpha(c: char) -> bool {
    c.is_ascii_alphabetic() || ('\u{bf}'..='\u{fe}').contains(&c) && c != '\u{f7}'
}

/// How many ways the word can be capitalized like it is
pub(crate) fn uppercase_variations(word: &str) -> f64 {
    // Only the letters used by the upstream capitalization regex count. Count them
    // directly instead of allocating a filtered character vector and its String.
    let mut n = 0;
    let mut upper = 0;
    let mut lower = 0;
    let mut first_upper = false;
    let mut last_upper = false;
    let mut changes_case = false;
    for c in word.chars().filter(|&c| is_alpha(c)) {
        let uppercase = is_upper(c);
        if n == 0 {
            first_upper = uppercase;
        }
        last_upper = uppercase;
        n += 1;
        upper += usize::from(uppercase);
        lower += usize::from(is_lower(c));
        // Some characters in the regex's uppercase range, such as 'ß' and '×',
        // have no lowercase mapping. The upstream lowercase equality test wins.
        changes_case |= c.is_ascii_uppercase() || ('À'..='Þ').contains(&c) && c != '×';
    }
    if upper == 0 || !changes_case {
        return 1.0;
    }
    // First-letter, last-letter and all-uppercase forms only double the guesses.
    if n >= 2 && upper == 1 && (first_upper || last_upper) || lower == 0 {
        return 2.0;
    }
    let mut variations = 0.0;
    for i in 1..=upper.min(lower) {
        variations += n_ck(upper + lower, i);
    }
    variations
}

/// How many non-overlapping times `part` is in `text`
fn count_substring(text: &str, part: &str) -> usize {
    if part.is_empty() {
        return 0;
    }
    text.matches(part).count()
}

/// How many ways the word can have l33t substitutions like it has
pub(crate) fn l33t_variations(token: &str, pattern: &DictionaryPattern) -> f64 {
    if !pattern.l33t {
        return 1.0;
    }
    // capitalization doesn't change the l33t variations
    let token_lower = js_to_lower_case(token);
    let mut variations = 1.0;
    for sub in &pattern.subs {
        let subbed = count_substring(&token_lower, &sub.substitution);
        let unsubbed = count_substring(&token_lower, &sub.letter);
        if subbed == 0 || unsubbed == 0 {
            // fully subbed (444) or fully unsubbed (aaa): the attacker tries both
            variations *= 2.0;
        } else {
            // like capitalization: with aa44a, U = 3 and S = 2, the attacker tries unsubbed,
            // one sub and two subs
            let mut possibilities = 0.0;
            for i in 1..=subbed.min(unsubbed) {
                possibilities += n_ck(unsubbed + subbed, i);
            }
            variations *= possibilities;
        }
    }
    variations
}

pub(crate) fn guesses(token: &str, pattern: &mut DictionaryPattern) -> f64 {
    pattern.base_guesses = pattern.rank as f64;
    pattern.uppercase_variations = uppercase_variations(token);
    pattern.l33t_variations = l33t_variations(token, pattern);
    let reversed_variations = if pattern.reversed { 2.0 } else { 1.0 };
    if is_dictionary_named(&pattern.dictionary_name, "diceware") {
        // every diceware word is as likely: half of 6^5, five dice of 6 faces
        return 6f64.powi(5) / 2.0;
    }
    pattern.base_guesses
        * pattern.uppercase_variations
        * pattern.l33t_variations
        * reversed_variations
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_uppercase_variations() {
        for (word, variations) in [
            ("", 1.0),
            ("a", 1.0),
            ("A", 2.0),
            ("abcdef", 1.0),
            ("Abcdef", 2.0),
            ("abcdeF", 2.0),
            ("ABCDEF", 2.0),
            ("aBcdef", n_ck(6, 1)),
            ("aBcDef", n_ck(6, 1) + n_ck(6, 2)),
            ("ABCDEf", n_ck(6, 1)),
            ("aBCDEf", n_ck(6, 1) + n_ck(6, 2)),
            ("ABCdef", n_ck(6, 1) + n_ck(6, 2) + n_ck(6, 3)),
            ("1Password", 2.0),
            ("¿×ß", 1.0),
            ("Àbc", 2.0),
            ("abÞ", 2.0),
            ("aÀb", 3.0),
            ("ßA", 3.0),
            ("¿A", 2.0),
            ("a¿A", 3.0),
            ("a×A", 3.0),
            ("ſKİΣ", 1.0),
        ] {
            assert_eq!(uppercase_variations(word), variations, "{word}");
        }
    }
}
