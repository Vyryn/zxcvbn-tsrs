//! The walk of the word index with l33t substitutions, the `L33tWalk` of zxcvbn-ts.
//!
//! From every start of the password, at each character it continues with every substitution
//! that starts there, for each letter it stands for, and with the character itself. A branch
//! ends as soon as no word starts with it, so only prefixes of words are explored.

use crate::hasher::FastHashSet;
use crate::matchers::dictionary::word_index::{WordIndex, WordRanges};
use crate::matchers::l33t::substitutions::{L33tSubstitution, L33tTable};
use crate::matching::Password;

/// The narrow calls one password may take. A password made of substitutions that each stand
/// for several letters (e.g. 256 '!') branches at every character, the walk of a start then
/// stops early and keeps the matches found so far. Every start gets a share of it, what is
/// left afterwards goes to the starts that were stopped.
pub(crate) const L33T_NARROW_BUDGET: usize = 100_000;

/// A substitution made in the password: `substitution` at position `i` for `letter`
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Change<'a> {
    pub i: usize,
    pub letter: &'a str,
    pub substitution: &'a str,
}

/// A word found with substitutions
#[derive(Debug, Clone)]
pub(crate) struct L33tWord<'a> {
    pub i: usize,
    pub j: usize,
    /// The word password[i..=j] stands for with the changes
    pub matched_word: String,
    /// Its index in the word index
    pub word: Option<usize>,
    /// Its rank among the user inputs
    pub user_input_rank: Option<usize>,
    pub changes: Vec<Change<'a>>,
}

pub(crate) struct L33tWalk<'a> {
    password: &'a Password,
    index: &'a WordIndex,
    user_inputs: &'a WordIndex,
    budget: usize,
    // the substitutions made so far
    changes: Vec<Change<'a>>,
    // the words per depth, they share their first depth characters
    ranges_by_depth: Vec<WordRanges>,
    start: usize,
    // the substitutions that match at each position
    substitutions_at: Vec<Vec<&'a L33tSubstitution>>,
    // the last position a substitution matches at. A branch without changes past it can't
    // make one anymore, so it never matches.
    last_substitution: Option<usize>,
    narrow_count: usize,
    // the narrow_count at which the walk of the current start stops
    narrow_limit: usize,
    // the limit stopped the walk of the current start
    stopped: bool,
    largest_share: usize,
    found: Vec<L33tWord<'a>>,
    seen: FastHashSet<(usize, usize, Option<usize>, Option<usize>)>,
}

fn starts_with(text: &[char], position: usize, part: &[char]) -> bool {
    text.len() >= position + part.len() && text[position..position + part.len()] == *part
}

impl<'a> L33tWalk<'a> {
    pub fn new(
        password: &'a Password,
        table: &'a L33tTable,
        index: &'a WordIndex,
        user_inputs: &'a WordIndex,
        budget: usize,
    ) -> L33tWalk<'a> {
        let substitutions_at: Vec<Vec<&L33tSubstitution>> = (0..password.len())
            .map(|position| substitutions_at(password, table, position))
            .collect();
        let last_substitution = substitutions_at.iter().rposition(|s| !s.is_empty());
        L33tWalk {
            password,
            index,
            user_inputs,
            budget,
            changes: Vec::new(),
            ranges_by_depth: Vec::new(),
            start: 0,
            substitutions_at,
            last_substitution,
            narrow_count: 0,
            narrow_limit: 0,
            stopped: false,
            largest_share: 0,
            found: Vec::new(),
            seen: FastHashSet::default(),
        }
    }

    /// The words found, in the order they were found
    pub fn run(mut self) -> Vec<L33tWord<'a>> {
        self.ensure_ranges(0);
        let mut stopped_starts = self.walk_every_start();
        // a stopped start walks again from its beginning, so it needs more than it had to get
        // further. The cheapest ones finish first.
        while !stopped_starts.is_empty() && self.narrow_count < self.budget {
            self.largest_share *= 2;
            let share = self.largest_share;
            stopped_starts.retain(|&start| self.walk_start(start, share));
        }
        self.found
    }

    // the starts their share wasn't enough for
    fn walk_every_start(&mut self) -> Vec<usize> {
        let mut stopped_starts = Vec::new();
        let Some(last) = self.last_substitution else {
            return stopped_starts;
        };
        for start in 0..=last {
            // an equal share of what is left, what a start doesn't use goes to the next ones
            let starts_left = last - start + 1;
            let budget_left = self.budget.saturating_sub(self.narrow_count);
            let share = budget_left.div_ceil(starts_left);
            self.largest_share = self.largest_share.max(share);
            if self.walk_start(start, share) {
                stopped_starts.push(start);
            }
        }
        stopped_starts
    }

    // true if the share wasn't enough to finish the walk of start
    fn walk_start(&mut self, start: usize, share: usize) -> bool {
        self.start = start;
        self.ranges_by_depth[0] = WordRanges::all(self.index, self.user_inputs);
        self.narrow_limit = (self.narrow_count + share).min(self.budget);
        self.stopped = false;
        self.walk(start, 0);
        self.stopped
    }

    fn has_budget(&mut self) -> bool {
        if self.narrow_count >= self.narrow_limit {
            self.stopped = true;
            return false;
        }
        true
    }

    fn ensure_ranges(&mut self, depth: usize) {
        while self.ranges_by_depth.len() <= depth {
            self.ranges_by_depth
                .push(WordRanges::all(self.index, self.user_inputs));
        }
    }

    // the words of depth narrowed by characters, into the words of the depth after them.
    // False if no word starts with them.
    fn narrow(&mut self, depth: usize, characters: &[char]) -> bool {
        let target = depth + characters.len();
        self.ensure_ranges(target);
        let mut ranges = self.ranges_by_depth[depth];
        let mut result = true;
        for (offset, &c) in characters.iter().enumerate() {
            self.narrow_count += ranges.narrow(self.index, self.user_inputs, depth + offset, c);
            if ranges.is_empty() {
                result = false;
                break;
            }
        }
        self.ranges_by_depth[target] = ranges;
        result
    }

    // the word of exactly depth characters in the words of depth, if any
    fn emit(&mut self, position: usize, depth: usize) {
        // Single-character matches are excluded by the collector. Still walk their
        // prefixes, but do not allocate words or changes for them.
        if position == self.start + 1 {
            return;
        }
        let ranges = self.ranges_by_depth[depth];
        let word = ranges.word(self.index, depth);
        let user_input = ranges.user_input(self.user_inputs, depth);
        let user_input_rank = user_input.and_then(|u| self.user_inputs.rank(u, 0));
        if word.is_some() || user_input_rank.is_some() {
            if !self.seen.insert((self.start, position, word, user_input)) {
                return;
            }
            let matched_word = match word {
                Some(w) => self.index.word(w).iter().collect(),
                None => self.user_inputs.word(user_input.unwrap()).iter().collect(),
            };
            self.found.push(L33tWord {
                i: self.start,
                j: position - 1,
                matched_word,
                word,
                user_input_rank,
                changes: self.changes.clone(),
            });
        }
    }

    fn walk(&mut self, position: usize, depth: usize) {
        if depth > 0 && !self.changes.is_empty() {
            self.emit(position, depth);
        }
        let past_last = self.last_substitution.is_none_or(|last| position > last);
        if position == self.password.len() || (self.changes.is_empty() && past_last) {
            return;
        }
        for sub_index in 0..self.substitutions_at[position].len() {
            let substitution = self.substitutions_at[position][sub_index];
            for (letter, letter_lower) in
                substitution.letters.iter().zip(&substitution.letters_lower)
            {
                if self.has_budget() && self.narrow(depth, letter_lower) {
                    self.changes.push(Change {
                        i: position,
                        letter,
                        substitution: &substitution.substitution_text,
                    });
                    self.walk(
                        position + substitution.substitution.len(),
                        depth + letter_lower.len(),
                    );
                    self.changes.pop();
                }
            }
        }
        let c = self.password.lower[position];
        if self.has_budget() && self.narrow(depth, &[c]) {
            self.walk(position + 1, depth + 1);
        }
    }
}

/// The substitutions that start at position, of the password lowercased or as it is. One with
/// an uppercase character after a lowercase first one (e.g. 'nN') only matches the password as
/// it is.
fn substitutions_at<'a>(
    password: &Password,
    table: &'a L33tTable,
    position: usize,
) -> Vec<&'a L33tSubstitution> {
    let lower = password.lower[position];
    let character = password.chars[position];
    let mut matching: Vec<&L33tSubstitution> = table
        .by_first_character
        .get(lower)
        .map(|entries| {
            entries
                .iter()
                .filter(|e| {
                    starts_with(&password.lower, position, &e.substitution)
                        || starts_with(&password.chars, position, &e.substitution)
                })
                .collect()
        })
        .unwrap_or_default();
    if character != lower {
        if let Some(entries) = table.by_first_character.get(character) {
            for entry in entries {
                if starts_with(&password.chars, position, &entry.substitution) {
                    matching.push(entry);
                }
            }
        }
    }
    matching
}
