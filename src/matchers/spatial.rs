//! Keyboard patterns: keys next to each other, e.g. "qwerty" or "zaq1".

use crate::char_map::CharMap;
use crate::checker::{Context, Zxcvbn};
use crate::feedback::{Feedback, Suggestion, Warning};
use crate::languages::common::parse_graph;
use crate::matching::patterns::SpatialPattern;
use crate::matching::{Match, MatchPattern, Password};
use crate::options::GraphSource;
use crate::scoring::utils::n_ck;

/// A keyboard layout prepared for matching
#[derive(Debug)]
pub(crate) struct Graph {
    name: String,
    // the neighbours of each key, in the order of the directions and then of the characters
    // of each direction
    neighbours: Vec<Vec<Neighbour>>,
    // the position in neighbours of each ASCII key, NO_KEY for none
    ascii_keys: [u32; 128],
    // the position in neighbours of the other keys
    other_keys: CharMap<u32>,
    // keypads have no shift key
    is_keypad: bool,
    starting_positions: f64,
    average_degree: f64,
}

/// A character next to a key
#[derive(Debug, Clone, Copy)]
struct Neighbour {
    character: char,
    // the index of the direction it is in
    direction: u32,
    // typed with shift: the second character of the direction, e.g. '@' of '2@'
    shifted: bool,
}

const NO_KEY: u32 = u32::MAX;

impl Graph {
    pub fn new(name: &str, graph: &GraphSource) -> Graph {
        let graph: Vec<(char, Vec<Option<Vec<char>>>)> = match graph {
            GraphSource::Embedded(text) => parse_graph(text, |n| n.chars().collect()),
            GraphSource::Given(graph) => graph
                .iter()
                .map(|(key, adjacents)| {
                    let adjacents = adjacents
                        .iter()
                        // an empty neighbour is no neighbour, like in JavaScript
                        .map(|a| {
                            a.as_ref()
                                .filter(|a| !a.is_empty())
                                .map(|a| a.chars().collect())
                        })
                        .collect();
                    (*key, adjacents)
                })
                .collect(),
        };
        let mut keys: CharMap<Vec<Option<Vec<char>>>> = CharMap::with_capacity(graph.len());
        let mut order = Vec::with_capacity(graph.len());
        for (key, adjacents) in graph {
            if keys.get(key).is_none() {
                order.push(key);
            }
            keys.insert(key, adjacents);
        }
        let degrees: usize = keys
            .values()
            .iter()
            .map(|a| a.iter().flatten().count())
            .sum();
        let mut neighbours = Vec::with_capacity(order.len());
        let mut ascii_keys = [NO_KEY; 128];
        let mut other_keys = CharMap::default();
        for key in order {
            let adjacents = keys.get(key).map_or(&[][..], Vec::as_slice);
            let mut list = Vec::new();
            for (direction, adjacent) in adjacents.iter().enumerate() {
                for (index, &character) in adjacent.iter().flatten().enumerate() {
                    list.push(Neighbour {
                        character,
                        direction: direction as u32,
                        shifted: index == 1,
                    });
                }
            }
            let position = neighbours.len() as u32;
            match ascii_keys.get_mut(key as usize) {
                Some(slot) => *slot = position,
                None => other_keys.insert(key, position),
            }
            neighbours.push(list);
        }
        Graph {
            name: name.to_string(),
            is_keypad: name.contains("keypad"),
            starting_positions: keys.len() as f64,
            average_degree: degrees as f64 / keys.len() as f64,
            neighbours,
            ascii_keys,
            other_keys,
        }
    }

    /// The neighbours of a key, none if it isn't on the keyboard
    fn neighbours(&self, key: char) -> &[Neighbour] {
        let position = match self.ascii_keys.get(key as usize) {
            Some(&position) => position,
            None => self.other_keys.get(key).copied().unwrap_or(NO_KEY),
        };
        self.neighbours
            .get(position as usize)
            .map_or(&[], Vec::as_slice)
    }
}

/// The characters typed with shift on a qwerty keyboard
const SHIFTED: &[u8] = b"~!@#$%^&*()_+QWERTYUIOP{}|ASDFGHJKL:\"ZXCVBNM<>?";

/// SHIFTED as a bit per ASCII character
const SHIFTED_BITS: u128 = {
    let mut bits = 0;
    let mut index = 0;
    while index < SHIFTED.len() {
        bits |= 1 << SHIFTED[index];
        index += 1;
    }
    bits
};

fn is_shifted(c: char) -> bool {
    (c as u32) < 128 && SHIFTED_BITS & (1 << c as u32) != 0
}

pub(crate) fn matches(password: &Password, context: &Context) -> Vec<Match> {
    let mut matches = Vec::new();
    for graph in &context.zxcvbn.graphs {
        matches.extend(graph_matches(password, graph));
    }
    matches
}

fn graph_matches(password: &Password, graph: &Graph) -> Vec<Match> {
    let chars = &password.chars;
    let length = chars.len();
    let mut matches = Vec::new();
    let mut i = 0;
    while i + 1 < length {
        let mut j = i + 1;
        let mut last_direction = None;
        let mut turns = 0;
        // the first character is shifted
        let mut shifted_count = usize::from(!graph.is_keypad && is_shifted(chars[i]));
        let mut previous_neighbours = graph.neighbours(chars[i]);
        loop {
            let mut found = false;
            // grow the pattern by one character if j isn't past the end
            if j < length {
                let current = chars[j];
                // the first direction that has it
                if let Some(neighbour) = previous_neighbours
                    .iter()
                    .find(|neighbour| neighbour.character == current)
                {
                    found = true;
                    // index 1 in the adjacency means the key is shifted, 0 unshifted:
                    // 'q' is adjacent to '2@', '@' is shifted, '2' isn't
                    if neighbour.shifted {
                        shifted_count += 1;
                    }
                    // every pattern starts with a turn
                    if last_direction != Some(neighbour.direction) {
                        turns += 1;
                        last_direction = Some(neighbour.direction);
                    }
                }
            }
            if found {
                previous_neighbours = graph.neighbours(chars[j]);
                j += 1;
            } else {
                // don't consider length 1 or 2 chains
                if j - i > 2 {
                    let pattern = SpatialPattern {
                        graph: graph.name.clone(),
                        turns,
                        shifted_count,
                    };
                    matches.push(Match::new(
                        password,
                        i,
                        j - 1,
                        MatchPattern::Spatial(pattern),
                    ));
                }
                // start a new search for the rest of the password
                i = j;
                break;
            }
        }
    }
    matches
}

pub(crate) fn guesses(zxcvbn: &Zxcvbn, token: &str, pattern: &SpatialPattern) -> f64 {
    let Some(graph) = zxcvbn.graphs.iter().find(|g| g.name == pattern.graph) else {
        return 0.0;
    };
    let length = token.chars().count();
    // the possible patterns with `length` or fewer keys and `turns` or fewer turns
    let mut guesses = 0.0;
    for i in 2..=length {
        let possible_turns = pattern.turns.min(i - 1);
        for j in 1..=possible_turns {
            guesses +=
                n_ck(i - 1, j - 1) * graph.starting_positions * graph.average_degree.powf(j as f64);
        }
    }
    // extra guesses for shifted keys, like the l33t substitutions of dictionary matches
    let shifted = pattern.shifted_count;
    if shifted > 0 {
        let unshifted = length.saturating_sub(shifted);
        if unshifted == 0 {
            guesses *= 2.0;
        } else {
            let mut variations = 0.0;
            for i in 1..=shifted.min(unshifted) {
                variations += n_ck(shifted + unshifted, i);
            }
            guesses *= variations;
        }
    }
    guesses.round()
}

pub(crate) fn feedback(pattern: &SpatialPattern) -> Feedback {
    let warning = if pattern.turns == 1 {
        Warning::StraightRow
    } else {
        Warning::KeyPattern
    };
    Feedback::new(Some(warning), vec![Suggestion::LongerKeyboardPattern])
}

#[cfg(test)]
mod shifted_tests {
    #[test]
    fn is_shifted() {
        let shifted = "~!@#$%^&*()_+QWERTYUIOP{}|ASDFGHJKL:\"ZXCVBNM<>?";
        for c in (0..0x300).filter_map(char::from_u32) {
            assert_eq!(super::is_shifted(c), shifted.contains(c), "{c:?}");
        }
    }
}
