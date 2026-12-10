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

/// The changes once each, as the match lists them, and their display
fn subs(changes: &[Change]) -> (Vec<L33tSubstitution>, String) {
    let mut subs: Vec<L33tSubstitution> = Vec::new();
    for change in changes {
        let sub = L33tSubstitution {
            letter: change.letter.clone(),
            substitution: change.substitution.clone(),
        };
        if !subs.contains(&sub) {
            subs.push(sub);
        }
    }
    let display = subs
        .iter()
        .map(|sub| format!("{} -> {}", sub.substitution, sub.letter))
        .collect::<Vec<_>>()
        .join(", ");
    (subs, display)
}

/// Collects the matches of the words found, each word and each dictionary once
struct Collector<'a> {
    password: &'a Password,
    matches: Vec<Match>,
    // (i, j, word, dictionary) of the matches so far
    seen: FastHashSet<(usize, usize, String, String)>,
}

impl Collector<'_> {
    /// Adds the matches of a word unless it was found before in `seen_words`: another branch
    /// to the same word has the same hits
    fn add(
        &mut self,
        (i, j): (usize, usize),
        matched_word: &str,
        changes: &[Change],
        hits: impl FnOnce() -> Vec<Hit>,
        seen_words: &mut FastHashSet<(usize, usize, String, String)>,
    ) {
        // the same type of set as `seen`, so its code is compiled once
        if !seen_words.insert((i, j, matched_word.to_string(), String::new())) {
            return;
        }
        let token = self.password.token(i, j);
        // only the matches with an actual substitution, and no single characters: '1' would
        // match 'i' and '4' would match 'a', both very common words with a low rank
        if to_lower_case(&token) == matched_word || j == i {
            return;
        }
        let mut extras = None;
        for hit in hits() {
            let key = (i, j, matched_word.to_string(), hit.dictionary_name.clone());
            if !self.seen.insert(key) {
                continue;
            }
            let (subs, display) = extras.get_or_insert_with(|| subs(changes)).clone();
            let mut m = hit_match(self.password, i, j, matched_word.to_string(), hit);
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
        seen: FastHashSet::default(),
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
            let word: Vec<char> = matched_word.chars().collect();
            collector.add(
                (0, password.len() - 1),
                &matched_word,
                &subbed.changes,
                || levenshtein_hits(context, &word),
                &mut seen_words,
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
    let mut seen_words = FastHashSet::default();
    for word in found {
        collector.add(
            (word.i, word.j),
            &word.matched_word,
            &word.changes,
            || hits(context, word.word, word.user_input_rank),
            &mut seen_words,
        );
    }
    collector.matches
}
