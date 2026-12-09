//! The l33t table of the options, by the first character of each substitution.

use std::collections::HashMap;

use crate::scoring::utils::to_lower_case;

/// A substitution of the l33t table and the letters it can stand for
#[derive(Debug, Clone)]
pub(crate) struct L33tSubstitution {
    /// e.g. "4" or "|<"
    pub substitution: Vec<char>,
    pub substitution_text: String,
    /// The letters as in the table
    pub letters: Vec<String>,
    /// The same letters lowercased, as the dictionary words are
    pub letters_lower: Vec<Vec<char>>,
}

/// The l33t table prepared for matching
#[derive(Debug, Default)]
pub(crate) struct L33tTable {
    /// The substitutions by their first character, the longest first so wider substitutions
    /// are tried before narrower ones
    pub by_first_character: HashMap<char, Vec<L33tSubstitution>>,
    /// The table itself, for the substitutions with every letter made
    pub table: Vec<(String, Vec<String>)>,
}

impl L33tTable {
    pub fn new(table: &[(String, Vec<String>)]) -> L33tTable {
        // in the order each substitution first appears in
        let mut substitutions: Vec<L33tSubstitution> = Vec::new();
        for (letter, subs) in table {
            for sub in subs {
                // an empty substitution never matches a character
                if sub.is_empty() {
                    continue;
                }
                let position = match substitutions
                    .iter()
                    .position(|s| s.substitution_text == *sub)
                {
                    Some(position) => position,
                    None => {
                        substitutions.push(L33tSubstitution {
                            substitution: sub.chars().collect(),
                            substitution_text: sub.clone(),
                            letters: Vec::new(),
                            letters_lower: Vec::new(),
                        });
                        substitutions.len() - 1
                    }
                };
                let entry = &mut substitutions[position];
                // listed twice for a letter it would be walked twice
                if !entry.letters.contains(letter) {
                    entry.letters.push(letter.clone());
                    entry
                        .letters_lower
                        .push(to_lower_case(letter).chars().collect());
                }
            }
        }
        let mut by_first_character: HashMap<char, Vec<L33tSubstitution>> = HashMap::new();
        for substitution in substitutions {
            by_first_character
                .entry(substitution.substitution[0])
                .or_default()
                .push(substitution);
        }
        for entries in by_first_character.values_mut() {
            // stable, by the length in UTF-16 code units like zxcvbn-ts
            entries.sort_by_key(|e| std::cmp::Reverse(e.substitution_text.encode_utf16().count()));
        }
        L33tTable {
            by_first_character,
            table: table.to_vec(),
        }
    }
}
