//! The search for the match sequence that takes the fewest guesses, ported from zxcvbn-ts.

pub(crate) mod estimate;
pub(crate) mod utils;

use std::fmt::Display;
use std::sync::OnceLock;

use crate::checker::Zxcvbn;
use crate::matching::{Match, MatchPattern, Password};

/// The strength of a password, from 0 to 4
#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord)]
#[non_exhaustive]
#[cfg_attr(feature = "ser", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "ser", serde(try_from = "u8", into = "u8"))]
pub enum Score {
    /// Too guessable: risky password (guesses < 10^3 by default)
    Zero = 0,
    /// Very guessable: protection from throttled online attacks (guesses < 10^6)
    One,
    /// Somewhat guessable: protection from unthrottled online attacks (guesses < 10^8)
    Two,
    /// Safely unguessable: moderate protection from offline slow-hash scenarios (guesses < 10^10)
    Three,
    /// Very unguessable: strong protection from offline slow-hash scenarios
    Four,
}

impl From<Score> for u8 {
    fn from(score: Score) -> u8 {
        score as u8
    }
}

impl TryFrom<u8> for Score {
    type Error = &'static str;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Ok(match value {
            0 => Self::Zero,
            1 => Self::One,
            2 => Self::Two,
            3 => Self::Three,
            4 => Self::Four,
            _ => return Err("zxcvbn entropy score must be in the range 0-4"),
        })
    }
}

impl Display for Score {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", u8::from(*self))
    }
}

const MIN_GUESSES_BEFORE_GROWING_SEQUENCE: f64 = 10000.0;

/// In log10 units, far above the rounding error of the bounds, so a skipped bruteforce
/// candidate is always one that would be rejected
const BOUND_TOLERANCE: f64 = 1e-9;

/// `x.ceil()`, without the call to libm that it compiles to on targets without a rounding
/// instruction (e.g. x86-64 without SSE4.1)
fn ceil(x: f64) -> f64 {
    // 2^52: from there on every f64 is an integer
    if x.is_nan() || x.abs() >= 4_503_599_627_370_496.0 {
        return x;
    }
    let truncated = x as i64 as f64;
    if truncated < x {
        truncated + 1.0
    } else {
        // keeps the sign of -0.5 -> -0.0 like ceil
        truncated.copysign(x)
    }
}

/// The best sequence of matches covering a password
#[derive(Debug, Clone)]
pub(crate) struct GuessCalculation {
    pub guesses: f64,
    pub guesses_log10: f64,
    pub sequence: Vec<Match>,
}

/// The last match of a best sequence: one of the matches, or a bruteforce match from a start
/// index, which only becomes a match when the sequence is unwound
#[derive(Debug, Clone, Copy)]
enum Best {
    Match(usize),
    Bruteforce(usize),
}

/// The best length-l sequence ending at some index
#[derive(Debug, Clone, Copy)]
struct Entry {
    // its final match
    best: Best,
    // the product of the guesses of its matches
    product: f64,
    // its overall metric
    total: f64,
}

/// Numbers of the search that depend on a length only
#[derive(Debug)]
struct Tables {
    // factorials[n] = n!
    factorials: Vec<f64>,
    // additive_penalties[n] = MIN_GUESSES_BEFORE_GROWING_SEQUENCE ^ (n - 1)
    additive_penalties: Vec<f64>,
    // bruteforce_guesses[n]: the guesses of a bruteforce match of n characters
    bruteforce_guesses: Vec<f64>,
}

/// The size of the tables made once, enough for passwords of the default maximum length
const SHARED_TABLES_SIZE: usize = 258;

impl Tables {
    /// The tables for 0 to size - 1
    fn new(size: usize) -> Tables {
        let mut factorials = Vec::with_capacity(size);
        let mut additive_penalties = Vec::with_capacity(size);
        let mut bruteforce_guesses = Vec::with_capacity(size);
        factorials.push(1.0);
        additive_penalties.push(1.0);
        bruteforce_guesses.push(estimate::bruteforce_guesses(0));
        for n in 1..size {
            // the same products, in the same order, as utils::factorial
            factorials.push(factorials[n - 1] * n as f64);
            additive_penalties.push(MIN_GUESSES_BEFORE_GROWING_SEQUENCE.powf((n - 1) as f64));
            bruteforce_guesses.push(estimate::bruteforce_guesses(n));
        }
        Tables {
            factorials,
            additive_penalties,
            bruteforce_guesses,
        }
    }
}

struct Search<'a> {
    matches: &'a [Match],
    exclude_additive: bool,
    // The rows of the end indices, one after the other. Row k holds at index l the best
    // length-l match sequence covering the password up to k, inclusive. None if no length-l
    // sequence beats a shorter one over the same prefix. Like the arrays with holes of
    // zxcvbn-ts, a row is as long as its longest sequence.
    entries: Vec<Option<Entry>>,
    // row_starts[k]: where row k starts in entries; it ends where row k + 1 starts
    row_starts: Vec<usize>,
    tables: &'a Tables,
    // best_up_to[l]: the fewest total guesses of the sequences ending at end_index with l or
    // fewer matches, infinite if there are none. Only kept up to best_up_to_top, the longest
    // finite sequence so far (0 for none, best_up_to[0] is infinite): past it, the value is
    // the one there. See best_up_to().
    best_up_to: Vec<f64>,
    best_up_to_top: usize,
    end_index: usize,
    // start_bounds[i]: the lowest log10(l! * product) of the sequences ending at i - 1 that a
    // bruteforce match from i can extend, minus i. Infinite if there are none.
    start_bounds: Vec<f64>,
    // the lengths of those sequences, the ones not ending in bruteforce, for each i one after
    // the other: those of i from start_length_starts[i] to start_length_starts[i + 1]
    start_lengths: Vec<usize>,
    start_length_starts: Vec<usize>,
}

impl<'a> Search<'a> {
    fn new(
        length: usize,
        matches: &'a [Match],
        tables: &'a Tables,
        exclude_additive: bool,
    ) -> Search<'a> {
        let mut row_starts = Vec::with_capacity(length + 1);
        row_starts.push(0);
        let mut start_length_starts = Vec::with_capacity(length + 1);
        start_length_starts.extend([0, 0]);
        Search {
            matches,
            exclude_additive,
            entries: Vec::with_capacity(4 * length),
            row_starts,
            tables,
            best_up_to: vec![f64::INFINITY; length + 2],
            best_up_to_top: 0,
            end_index: 0,
            start_bounds: vec![0.0; length],
            start_lengths: Vec::with_capacity(2 * length),
            start_length_starts,
        }
    }

    /// best_up_to[length], see there
    #[inline(always)]
    fn best_up_to(&self, length: usize) -> f64 {
        self.best_up_to[length.min(self.best_up_to_top)]
    }

    /// The finished row of end index k
    fn row(&self, k: usize) -> &[Option<Entry>] {
        &self.entries[self.row_starts[k]..self.row_starts[k + 1]]
    }

    /// The row of end_index, being filled
    fn current_row(&self) -> &[Option<Entry>] {
        &self.entries[self.row_starts[self.end_index]..]
    }

    fn start_of(&self, best: Best) -> usize {
        match best {
            Best::Match(index) => self.matches[index].i,
            Best::Bruteforce(i) => i,
        }
    }

    fn is_bruteforce(&self, best: Best) -> bool {
        match best {
            Best::Match(index) => matches!(self.matches[index].pattern, MatchPattern::BruteForce),
            Best::Bruteforce(_) => true,
        }
    }

    // An attacker is assumed to try passwords made of fewer matches first. Each extra match
    // multiplies the guesses spent on those by the guesses of a typical match: the geometric
    // mean of the match guesses, pi^(1 / n), capped at MIN_GUESSES_BEFORE_GROWING_SEQUENCE.
    // The penalty is that mean to the power n - 1.
    fn additive_penalty(&self, pi: f64, length: usize) -> f64 {
        if pi >= self.tables.additive_penalties[length + 1] {
            return self.tables.additive_penalties[length];
        }
        pi.powf((length - 1) as f64 / length as f64)
    }

    // considers whether a length-l sequence ending with best is better (fewer guesses) than
    // the sequences found so far, updating the state if so. `pi` is the product of the
    // guesses of the sequence.
    #[inline(always)]
    fn update(&mut self, best: Best, pi: f64, length: usize) {
        let sequence_guesses = self.tables.factorials[length] * pi;
        // the penalty only adds to the guesses, so a sequence that is no better without it is
        // rejected below anyway. An infinite one is left to the check for infinite ones.
        if sequence_guesses < f64::INFINITY && self.best_up_to(length) <= sequence_guesses {
            return;
        }
        self.update_with_penalty(best, pi, length, sequence_guesses);
    }

    // update, for the candidates the guesses without the penalty don't rule out
    #[inline(never)]
    fn update_with_penalty(&mut self, best: Best, pi: f64, length: usize, guesses: f64) {
        let end_index = self.end_index;
        let mut sequence_guesses = guesses;
        if !self.exclude_additive {
            sequence_guesses += ceil(self.additive_penalty(pi, length));
        }
        // skip it if a competing sequence with l or fewer matches fares better
        if sequence_guesses == f64::INFINITY {
            // best_up_to can't tell an infinite sequence from none
            let competing = self.current_row();
            let max_length = length.min(competing.len().saturating_sub(1));
            if (1..=max_length).any(|l| competing[l].is_some()) {
                return;
            }
        } else {
            if self.best_up_to(length) <= sequence_guesses {
                return;
            }
            // best_up_to doesn't increase with the length, so stop at the first length that
            // already has as few
            let top = self.best_up_to_top;
            if length > top {
                let fewest = self.best_up_to[top];
                self.best_up_to[top + 1..=length].fill(fewest);
                self.best_up_to_top = length;
            }
            let mut l = length;
            while l <= self.best_up_to_top && self.best_up_to[l] > sequence_guesses {
                self.best_up_to[l] = sequence_guesses;
                l += 1;
            }
        }
        let index = self.row_starts[end_index] + length;
        if self.entries.len() <= index {
            self.entries.resize(index + 1, None);
        }
        self.entries[index] = Some(Entry {
            best,
            product: pi,
            total: sequence_guesses,
        });
    }

    // the product of the length-l sequence ending at k, which is there
    fn product(&self, k: usize, length: usize) -> f64 {
        self.row(k)[length].map_or(f64::NAN, |entry| entry.product)
    }

    // sets start_bounds[i] once the sequences ending at i - 1 are final
    fn bound_start(&mut self, i: usize) {
        let mut bound = f64::INFINITY;
        let row = self.row_starts[i - 1]..self.row_starts[i];
        for length in 1..row.len() {
            // an optimal sequence never has two bruteforce matches next to each other: one
            // spanning both has the same product with a lower length
            if let Some(entry) = self.entries[row.start + length] {
                if !self.is_bruteforce(entry.best) {
                    self.start_lengths.push(length);
                    bound = bound.min(self.tables.factorials[length + 1] * entry.product);
                }
            }
        }
        // the lowest log10 is the log10 of the lowest
        self.start_bounds[i] = bound.log10() - i as f64;
        self.start_length_starts.push(self.start_lengths.len());
    }

    // evaluates the bruteforce matches ending at k
    fn bruteforce_update(&mut self, k: usize) {
        // a single bruteforce match spanning the whole prefix
        self.update(
            Best::Bruteforce(0),
            self.tables.bruteforce_guesses[k + 1],
            1,
        );

        // every candidate below has a length of 2 or more, so update rejects it unless it
        // beats the best length 1 and 2 sequences. A start whose bound doesn't is skipped.
        let skip_from = self.best_up_to(2).log10() - (k + 1) as f64 + BOUND_TOLERANCE;
        for i in 1..=k {
            if self.start_bounds[i] >= skip_from {
                continue;
            }
            let guesses = self.tables.bruteforce_guesses[k - i + 1];
            for index in self.start_length_starts[i]..self.start_length_starts[i + 1] {
                let length = self.start_lengths[index];
                let pi = guesses * self.product(i - 1, length);
                self.update(Best::Bruteforce(i), pi, length + 1);
            }
        }
    }

    // finds the best sequences ending at k, from the matches ending there
    fn step(&mut self, k: usize, matches_at_end: &[usize]) {
        self.end_index = k;
        self.best_up_to_top = 0;
        for &index in matches_at_end {
            let m = &self.matches[index];
            let (i, guesses) = (m.i, m.guesses);
            if i > 0 {
                let row = self.row_starts[i - 1]..self.row_starts[i];
                for length in 1..row.len() {
                    if let Some(entry) = self.entries[row.start + length] {
                        self.update(Best::Match(index), guesses * entry.product, length + 1);
                    }
                }
            } else {
                self.update(Best::Match(index), guesses, 1);
            }
        }
        self.bruteforce_update(k);
        self.row_starts.push(self.entries.len());
        if k + 1 < self.start_bounds.len() {
            self.bound_start(k + 1);
        }
    }

    // the sequence length with the fewest total guesses covering the whole password
    fn best_length(&self) -> usize {
        let mut best_length = 0;
        let mut fewest = f64::INFINITY;
        if let Some(k) = self.start_bounds.len().checked_sub(1) {
            for (length, entry) in self.row(k).iter().enumerate().skip(1) {
                if let Some(entry) = entry {
                    if entry.total < fewest {
                        best_length = length;
                        fewest = entry.total;
                    }
                }
            }
        }
        best_length
    }
}

/// Takes the overlapping matches of a password and returns the sequence of non-overlapping
/// matches covering it that takes the fewest guesses, with gaps filled by bruteforce matches.
///
/// The best sequence minimizes
///
/// ```text
/// l! * Product(m.guesses for m in sequence) + D^(l - 1)
/// ```
///
/// where l is the length of the sequence. The factorial is the number of ways to order the
/// l patterns, D^(l - 1) approximates the guesses an attacker spends on shorter sequences
/// first (see `additive_penalty`).
pub(crate) fn most_guessable_match_sequence(
    zxcvbn: &Zxcvbn,
    password: &Password,
    mut matches: Vec<Match>,
    exclude_additive: bool,
) -> GuessCalculation {
    let length = password.len();
    for m in &mut matches {
        estimate::estimate_guesses(zxcvbn, m, password.slice(m.i, m.j), length);
    }
    // the matches by end index, each sorted by start index, stable for deterministic output:
    // a counting sort by end index, then an insertion sort of each end index by start
    let mut end_starts = vec![0usize; length + 1];
    for m in &matches {
        end_starts[m.j + 1] += 1;
    }
    for k in 0..length {
        end_starts[k + 1] += end_starts[k];
    }
    let mut by_end = vec![0usize; matches.len()];
    {
        let mut next = end_starts.clone();
        for (index, m) in matches.iter().enumerate() {
            let position = next[m.j];
            next[m.j] += 1;
            // keep the start indices of this end index sorted, after any equal one
            let mut p = position;
            while p > end_starts[m.j] && matches[by_end[p - 1]].i > m.i {
                by_end[p] = by_end[p - 1];
                p -= 1;
            }
            by_end[p] = index;
        }
    }

    // the tables of the usual lengths are made once
    static SHARED: OnceLock<Tables> = OnceLock::new();
    let owned_tables;
    let tables = if length + 2 <= SHARED_TABLES_SIZE {
        SHARED.get_or_init(|| Tables::new(SHARED_TABLES_SIZE))
    } else {
        owned_tables = Tables::new(length + 2);
        &owned_tables
    };
    let mut search = Search::new(length, &matches, tables, exclude_additive);
    for k in 0..length {
        search.step(k, &by_end[end_starts[k]..end_starts[k + 1]]);
    }

    // unwind the best sequence from the end
    let mut bests = Vec::new();
    let mut length_left = search.best_length();
    let mut k = length as isize - 1;
    while k >= 0 {
        let best = search.row(k as usize)[length_left]
            .expect("a best match")
            .best;
        bests.push((best, k as usize));
        k = search.start_of(best) as isize - 1;
        length_left -= 1;
    }
    let guesses = if length == 0 {
        1.0
    } else {
        search.row(length - 1)[bests.len()].expect("a total").total
    };
    drop(search);

    let sequence = bests
        .into_iter()
        .rev()
        .map(|(best, k)| match best {
            // each match is in the sequence once at most
            Best::Match(index) => std::mem::take(&mut matches[index]),
            Best::Bruteforce(i) => {
                let mut m = Match::new(password, i, k, MatchPattern::BruteForce);
                estimate::estimate_guesses(zxcvbn, &mut m, password.slice(i, k), length);
                m
            }
        })
        .map(|mut m| {
            m.set_token(password);
            m.guesses_log10 = utils::log10(m.guesses);
            m
        })
        .collect();
    GuessCalculation {
        guesses,
        guesses_log10: utils::log10(guesses),
        sequence,
    }
}

#[cfg(test)]
mod tests {
    use super::ceil;

    #[test]
    fn ceil_like_std() {
        for x in [
            0.0,
            -0.0,
            0.5,
            -0.5,
            1.0,
            1.000_000_1,
            -1.5,
            123_456.789,
            4_503_599_627_370_495.5,
            4_503_599_627_370_496.0,
            1e300,
            -1e300,
            f64::MAX,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::MIN_POSITIVE,
        ] {
            assert_eq!(ceil(x).to_bits(), x.ceil().to_bits(), "{x}");
        }
        assert!(ceil(f64::NAN).is_nan());
    }
}
