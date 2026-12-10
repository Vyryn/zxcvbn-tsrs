//! Dictionary words with l33t substitutions, e.g. "p4ssw0rd" or "|_|ser".

mod substitutions;
mod unmunger;
mod walk;

pub(crate) use self::substitutions::L33tTable;
pub(crate) use self::unmunger::Trie;

use self::unmunger::clean_passwords;
use self::walk::{Change, L33tWalk, L33T_NARROW_BUDGET};
use crate::checker::Context;
use crate::hasher::FastHashSet;
use crate::matchers::dictionary::{hit_match, hits, levenshtein_hits, Hit};
use crate::matching::patterns::{L33tSubstitution, MatchPattern};
use crate::matching::{Match, Password};
use crate::scoring::utils::to_lower_case;
use std::fmt::Write;

/// The changes once each, as the match lists them, and their display
fn subs(changes: &[Change]) -> (Vec<L33tSubstitution>, String) {
    let mut subs: Vec<L33tSubstitution> = Vec::new();
    for change in changes {
        if !subs
            .iter()
            .any(|sub| sub.letter == change.letter && sub.substitution == change.substitution)
        {
            subs.push(L33tSubstitution {
                letter: change.letter.to_string(),
                substitution: change.substitution.to_string(),
            });
        }
    }
    let mut display = String::new();
    for sub in &subs {
        if !display.is_empty() {
            display.push_str(", ");
        }
        write!(display, "{} -> {}", sub.substitution, sub.letter).unwrap();
    }
    (subs, display)
}

/// Collects the matches of the words found, each word and each dictionary once
struct Collector<'a> {
    password: &'a Password,
    matches: Vec<Match>,
    // (i, j, word, dictionary) of the matches so far
    seen: Option<FastHashSet<(usize, usize, String, String)>>,
}

impl Collector<'_> {
    /// Adds the matches of a word, keeping the first hit of each dictionary when the
    /// Levenshtein and exact paths both find it.
    fn add<'a, I: IntoIterator<Item = Hit<'a>>>(
        &mut self,
        (i, j): (usize, usize),
        matched_word: &str,
        changes: &[Change],
        hits: impl FnOnce() -> I,
    ) {
        if j == i {
            return;
        }
        let token = self.password.slice(i, j);
        // only the matches with an actual substitution, and no single characters: '1' would
        // match 'i' and '4' would match 'a', both very common words with a low rank
        let unchanged = if token.is_ascii() {
            token.eq_ignore_ascii_case(matched_word)
        } else {
            to_lower_case(token) == matched_word
        };
        if unchanged {
            return;
        }
        let mut extras = None;
        let mut hits = hits().into_iter().peekable();
        while let Some(hit) = hits.next() {
            if let Some(seen) = &mut self.seen {
                let key = (
                    i,
                    j,
                    matched_word.to_string(),
                    hit.dictionary_name.to_string(),
                );
                if !seen.insert(key) {
                    continue;
                }
            }
            let (subs, display) = if hits.peek().is_none() {
                extras.take().unwrap_or_else(|| subs(changes))
            } else {
                extras.get_or_insert_with(|| subs(changes)).clone()
            };
            let mut m = hit_match(self.password, i, j, matched_word, hit);
            if let MatchPattern::Dictionary(pattern) = &mut m.pattern {
                pattern.l33t = true;
                pattern.subs = subs;
                pattern.sub_display = Some(display);
            }
            self.matches.push(m);
        }
    }
}

pub(crate) fn matches(password: &Password, context: &Context) -> Vec<Match> {
    let zxcvbn = context.zxcvbn;
    let mut collector = Collector {
        password,
        matches: Vec::new(),
        seen: zxcvbn
            .options
            .use_levenshtein_distance
            .then(FastHashSet::default),
    };
    if zxcvbn.options.use_levenshtein_distance && password.len() > 0 {
        // Levenshtein only checks the whole password, so the l33t words close to it are only
        // found with every possible substitution made
        let mut seen_words = FastHashSet::default();
        let limit = zxcvbn.options.l33t_max_substitutions;
        for subbed in clean_passwords(&password.chars, limit, &zxcvbn.l33t_trie) {
            if subbed.changes.is_empty() {
                continue;
            }
            let matched_word = to_lower_case(&subbed.password);
            if !seen_words.insert(matched_word.clone()) {
                continue;
            }
            let word: Vec<char> = matched_word.chars().collect();
            collector.add(
                (0, password.len() - 1),
                &matched_word,
                &subbed.changes,
                || levenshtein_hits(context, &word),
            );
        }
    }
    let found = L33tWalk::new(
        password,
        &zxcvbn.l33t_table,
        &zxcvbn.dictionaries.index,
        &context.user_inputs.index,
        L33T_NARROW_BUDGET,
    )
    .run();
    for word in found {
        // The index retains the original ranks, so the dictionary text is already
        // available in the options or the user inputs. No character-to-String copy.
        let matched_word = if let Some(w) = word.word {
            let (dictionary, rank) = zxcvbn.dictionaries.index.hits(w).next().unwrap();
            zxcvbn.options.dictionaries[dictionary].1[rank - 1].as_ref()
        } else {
            context.user_inputs.words[word.user_input_rank.unwrap() - 1].as_str()
        };
        collector.add((word.i, word.j), matched_word, &word.changes, || {
            hits(context, word.word, word.user_input_rank)
        });
    }
    collector.matches
}
