//! The search for the match sequence that takes the fewest guesses, ported from zxcvbn-ts.

pub(crate) mod estimate;
pub(crate) mod utils;

use std::fmt::Display;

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

/// A slot per sequence length, like the arrays with holes of zxcvbn-ts
fn set<T>(slots: &mut Vec<Option<T>>, index: usize, value: T) {
    if slots.len() <= index {
        slots.resize_with(index + 1, || None);
    }
    slots[index] = Some(value);
}

struct Search<'a> {
    matches: &'a [Match],
    exclude_additive: bool,
    // best_matches[k][l] holds the final match of the best length-l match sequence covering
    // the password up to k, inclusive. None if no length-l sequence beats a shorter one over
    // the same prefix.
    best_matches: Vec<Vec<Option<Best>>>,
    // the product of the guesses of the matches of that sequence
    guesses_product: Vec<Vec<Option<f64>>>,
    // the overall metric of that sequence
    total_guesses: Vec<Vec<Option<f64>>>,
    // factorials[n] = n!
    factorials: Vec<f64>,
    // additive_penalties[n] = MIN_GUESSES_BEFORE_GROWING_SEQUENCE ^ (n - 1)
    additive_penalties: Vec<f64>,
    // bruteforce_guesses[n]: the guesses of a bruteforce match of n characters
    bruteforce_guesses: Vec<f64>,
    // best_up_to[l]: the fewest total guesses of the sequences ending at end_index with l or
    // fewer matches, infinite if there are none
    best_up_to: Vec<f64>,
    end_index: usize,
    // start_bounds[i]: the lowest log10(l! * product) of the sequences ending at i - 1 that a
    // bruteforce match from i can extend, minus i. Infinite if there are none.
    start_bounds: Vec<f64>,
    // start_lengths[i]: the lengths of those sequences, the ones not ending in bruteforce
    start_lengths: Vec<Vec<usize>>,
}

impl<'a> Search<'a> {
    fn new(length: usize, matches: &'a [Match], exclude_additive: bool) -> Search<'a> {
        let mut factorials = vec![1.0];
        let mut additive_penalties = vec![1.0];
        let mut bruteforce_guesses = vec![estimate::bruteforce_guesses(0)];
        for n in 1..=length + 1 {
            factorials.push(utils::factorial(n));
            additive_penalties.push(MIN_GUESSES_BEFORE_GROWING_SEQUENCE.powf((n - 1) as f64));
            bruteforce_guesses.push(estimate::bruteforce_guesses(n));
        }
        Search {
            matches,
            exclude_additive,
            best_matches: vec![Vec::new(); length],
            guesses_product: vec![Vec::new(); length],
            total_guesses: vec![Vec::new(); length],
            factorials,
            additive_penalties,
            bruteforce_guesses,
            best_up_to: vec![0.0; length + 2],
            end_index: 0,
            start_bounds: vec![0.0; length],
            start_lengths: vec![Vec::new(); length],
        }
    }

    fn start_of(&self, best: Best) -> usize {
        match best {
            Best::Match(index) => self.matches[index].i,
            Best::Bruteforce(i) => i,
        }
    }

    fn is_bruteforce(&self, best: Best) -> bool {
        match best {
            Best::Match(index) => self.matches[index].pattern == MatchPattern::BruteForce,
            Best::Bruteforce(_) => true,
        }
    }

    // An attacker is assumed to try passwords made of fewer matches first. Each extra match
    // multiplies the guesses spent on those by the guesses of a typical match: the geometric
    // mean of the match guesses, pi^(1 / n), capped at MIN_GUESSES_BEFORE_GROWING_SEQUENCE.
    // The penalty is that mean to the power n - 1.
    fn additive_penalty(&self, pi: f64, length: usize) -> f64 {
        if pi >= self.additive_penalties[length + 1] {
            return self.additive_penalties[length];
        }
        pi.powf((length - 1) as f64 / length as f64)
    }

    // considers whether a length-l sequence ending with best is better (fewer guesses) than
    // the sequences found so far, updating the state if so
    fn update(&mut self, best: Best, guesses: f64, length: usize) {
        let end_index = self.end_index;
        let mut pi = guesses;
        if length > 1 {
            // the product of the length-(l-1) sequence ending just before the match
            let i = self.start_of(best);
            pi *= self.guesses_product[i - 1][length - 1].unwrap_or(f64::NAN);
        }
        let mut sequence_guesses = self.factorials[length] * pi;
        if !self.exclude_additive {
            sequence_guesses += self.additive_penalty(pi, length).ceil();
        }
        // skip it if a competing sequence with l or fewer matches fares better
        if sequence_guesses == f64::INFINITY {
            // best_up_to can't tell an infinite sequence from none
            let competing = &self.total_guesses[end_index];
            let max_length = length.min(competing.len().saturating_sub(1));
            if (1..=max_length).any(|l| competing[l].is_some()) {
                return;
            }
        } else if self.best_up_to[length] <= sequence_guesses {
            return;
        }
        // best_up_to doesn't increase with the length, so stop at the first length that
        // already has as few
        let mut l = length;
        while l <= end_index + 1 && self.best_up_to[l] > sequence_guesses {
            self.best_up_to[l] = sequence_guesses;
            l += 1;
        }
        set(&mut self.total_guesses[end_index], length, sequence_guesses);
        set(&mut self.best_matches[end_index], length, best);
        set(&mut self.guesses_product[end_index], length, pi);
    }

    // sets start_bounds[i] once the sequences ending at i - 1 are final
    fn bound_start(&mut self, i: usize) {
        let mut lengths = Vec::new();
        let mut bound = f64::INFINITY;
        for length in 1..self.best_matches[i - 1].len() {
            // an optimal sequence never has two bruteforce matches next to each other: one
            // spanning both has the same product with a lower length
            if let Some(best) = self.best_matches[i - 1][length] {
                if !self.is_bruteforce(best) {
                    lengths.push(length);
                    let product = self.guesses_product[i - 1][length].unwrap_or(f64::NAN);
                    bound = bound.min((self.factorials[length + 1] * product).log10());
                }
            }
        }
        self.start_bounds[i] = bound - i as f64;
        self.start_lengths[i] = lengths;
    }

    // evaluates the bruteforce matches ending at k
    fn bruteforce_update(&mut self, k: usize) {
        // a single bruteforce match spanning the whole prefix
        self.update(Best::Bruteforce(0), self.bruteforce_guesses[k + 1], 1);

        // every candidate below has a length of 2 or more, so update rejects it unless it
        // beats the best length 1 and 2 sequences. A start whose bound doesn't is skipped.
        let skip_from = self.best_up_to[2].log10() - (k + 1) as f64 + BOUND_TOLERANCE;
        for i in 1..=k {
            if self.start_bounds[i] >= skip_from {
                continue;
            }
            let guesses = self.bruteforce_guesses[k - i + 1];
            for index in 0..self.start_lengths[i].len() {
                let length = self.start_lengths[i][index];
                self.update(Best::Bruteforce(i), guesses, length + 1);
            }
        }
    }

    // finds the best sequences ending at k, from the matches ending there
    fn step(&mut self, k: usize, matches_at_end: &[usize]) {
        self.end_index = k;
        for slot in &mut self.best_up_to[0..k + 2] {
            *slot = f64::INFINITY;
        }
        for &index in matches_at_end {
            let m = &self.matches[index];
            let (i, guesses) = (m.i, m.guesses);
            if i > 0 {
                for length in 1..self.best_matches[i - 1].len() {
                    if self.best_matches[i - 1][length].is_some() {
                        self.update(Best::Match(index), guesses, length + 1);
                    }
                }
            } else {
                self.update(Best::Match(index), guesses, 1);
            }
        }
        self.bruteforce_update(k);
        if k + 1 < self.best_matches.len() {
            self.bound_start(k + 1);
        }
    }

    // the sequence length with the fewest total guesses covering the whole password
    fn best_length(&self) -> usize {
        let mut best_length = 0;
        let mut fewest = f64::INFINITY;
        if let Some(totals) = self.total_guesses.last() {
            for (length, total) in totals.iter().enumerate().skip(1) {
                if let Some(total) = *total {
                    if total < fewest {
                        best_length = length;
                        fewest = total;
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
        estimate::estimate_guesses(zxcvbn, m, length);
    }
    // the matches by end index, each sorted by start index, stable for deterministic output
    let mut by_end: Vec<Vec<usize>> = vec![Vec::new(); length];
    for (index, m) in matches.iter().enumerate() {
        by_end[m.j].push(index);
    }
    for indices in &mut by_end {
        crate::sort::sort_indices(indices, &mut |a, b| matches[a].i.cmp(&matches[b].i));
    }

    let mut search = Search::new(length, &matches, exclude_additive);
    for (k, indices) in by_end.iter().enumerate() {
        search.step(k, indices);
    }

    // unwind the best sequence from the end
    let mut sequence = Vec::new();
    let mut length_left = search.best_length();
    let mut k = length as isize - 1;
    while k >= 0 {
        let best = search.best_matches[k as usize][length_left].expect("a best match");
        let m = match best {
            Best::Match(index) => matches[index].clone(),
            Best::Bruteforce(i) => {
                let mut m = Match::new(password, i, k as usize, MatchPattern::BruteForce);
                estimate::estimate_guesses(zxcvbn, &mut m, length);
                m
            }
        };
        k = m.i as isize - 1;
        length_left -= 1;
        sequence.push(m);
    }
    sequence.reverse();

    let guesses = if length == 0 {
        1.0
    } else {
        search.total_guesses[length - 1][sequence.len()].expect("a total")
    };
    GuessCalculation {
        guesses,
        guesses_log10: utils::log10(guesses),
        sequence,
    }
}
