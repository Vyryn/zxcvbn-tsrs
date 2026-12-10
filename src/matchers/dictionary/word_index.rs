//! The words of all dictionaries, sorted, the `WordIndex` of zxcvbn-ts.
//!
//! The words that start with a prefix are next to each other, so dictionary matching can extend
//! a prefix one character at a time and stop as soon as no word starts with it.

use std::collections::HashMap;

/// A range of word indices, `[start, end)`
pub(crate) type Range = (usize, usize);

#[derive(Debug, Default)]
pub(crate) struct WordIndex {
    // the characters of all words, word w is chars[starts[w]..starts[w + 1]]
    chars: Vec<char>,
    starts: Vec<usize>,
    // the hits of word w are at [hit_start[w], hit_start[w + 1])
    hit_start: Vec<usize>,
    // index into dictionary_names, ascending within the hits of a word
    hit_dictionary: Vec<u32>,
    hit_rank: Vec<usize>,
    pub dictionary_names: Vec<String>,
    // the number of words listed per dictionary, the highest rank each can have
    list_sizes: Vec<usize>,
    // the range of the words that start with each character, narrowing all words by their
    // first character is the widest search
    first_characters: HashMap<char, Range>,
}

impl WordIndex {
    /// The index of dictionaries given as (name, words from the most common)
    pub fn new<S: AsRef<str>>(lists: &[(&str, &[S])]) -> WordIndex {
        let mut entries: Vec<(Vec<char>, u32, usize)> = Vec::new();
        for (dictionary, (_, words)) in lists.iter().enumerate() {
            for (index, word) in words.iter().enumerate() {
                entries.push((
                    word.as_ref().chars().collect(),
                    dictionary as u32,
                    index + 1,
                ));
            }
        }
        // stable: entries with the same word keep the order of the lists. The sort of std, not
        // crate::sort: sorting every word through indices was 30% slower.
        entries.sort_by(|a, b| a.0.cmp(&b.0));

        let mut index = WordIndex {
            dictionary_names: lists.iter().map(|(name, _)| name.to_string()).collect(),
            list_sizes: lists.iter().map(|(_, words)| words.len()).collect(),
            starts: vec![0],
            ..WordIndex::default()
        };
        let mut previous: Option<&[char]> = None;
        for (word, dictionary, rank) in &entries {
            if previous != Some(word.as_slice()) {
                index.hit_start.push(index.hit_dictionary.len());
                index.chars.extend_from_slice(word);
                index.starts.push(index.chars.len());
                previous = Some(word);
            } else if index.hit_dictionary.last() == Some(dictionary) {
                // listed twice in one dictionary, the last rank wins
                *index.hit_rank.last_mut().unwrap() = *rank;
                continue;
            }
            index.hit_dictionary.push(*dictionary);
            index.hit_rank.push(*rank);
        }
        index.hit_start.push(index.hit_dictionary.len());
        for w in 0..index.len() {
            if let Some(&first) = index.word(w).first() {
                let range = index.first_characters.entry(first).or_insert((w, w));
                range.1 = w + 1;
            }
        }
        index
    }

    /// How many different words there are
    pub fn len(&self) -> usize {
        self.starts.len() - 1
    }

    /// The characters of word w
    pub fn word(&self, w: usize) -> &[char] {
        &self.chars[self.starts[w]..self.starts[w + 1]]
    }

    /// The character of word w at depth, None if it is shorter. A word that ends sorts first.
    fn key(&self, w: usize, depth: usize) -> Option<char> {
        let start = self.starts[w] + depth;
        if start < self.starts[w + 1] {
            Some(self.chars[start])
        } else {
            None
        }
    }

    /// The first index in [start, end) whose character at depth is at least `key`. The words
    /// of [start, end) share their first depth characters.
    fn find_first(&self, start: usize, end: usize, depth: usize, key: Option<char>) -> usize {
        let (mut low, mut high) = (start, end);
        while low < high {
            let middle = (low + high) / 2;
            if self.key(middle, depth) < key {
                low = middle + 1;
            } else {
                high = middle;
            }
        }
        low
    }

    /// Narrows a range of words that share their first depth characters to the ones with `c`
    /// at depth
    pub fn narrow(&self, range: &mut Range, depth: usize, c: char) {
        if depth == 0 && range.0 == 0 && range.1 == self.len() {
            *range = match self.first_characters.get(&c) {
                Some(&found) => found,
                None => (range.1, range.1),
            };
            return;
        }
        let first = self.find_first(range.0, range.1, depth, Some(c));
        // the first word with a higher character, the characters are consecutive
        let end = match char::from_u32(c as u32 + 1) {
            Some(next) => self.find_first(first, range.1, depth, Some(next)),
            None => {
                let mut end = first;
                while end < range.1 && self.key(end, depth) == Some(c) {
                    end += 1;
                }
                end
            }
        };
        *range = (first, end);
    }

    /// The index of a word, if it is in a dictionary
    pub fn find(&self, word: &[char]) -> Option<usize> {
        let mut range = (0, self.len());
        for (depth, &c) in word.iter().enumerate() {
            if range.0 >= range.1 {
                break;
            }
            self.narrow(&mut range, depth, c);
        }
        (range.0 < range.1 && self.word(range.0).len() == word.len()).then_some(range.0)
    }

    /// The (dictionary, rank) hits of word w, in the order of the dictionaries
    pub fn hits(&self, w: usize) -> impl Iterator<Item = (usize, usize)> + '_ {
        (self.hit_start[w]..self.hit_start[w + 1])
            .map(move |hit| (self.hit_dictionary[hit] as usize, self.hit_rank[hit]))
    }

    /// The rank of word w in a dictionary
    pub fn rank(&self, w: usize, dictionary: usize) -> Option<usize> {
        self.hits(w)
            .find(|&(d, _)| d == dictionary)
            .map(|(_, rank)| rank)
    }

    /// The words of a dictionary with their ranks, in rank order. A word listed twice only has
    /// its last rank.
    pub fn entries(&self, dictionary: usize) -> Vec<(usize, usize)> {
        let mut by_rank = vec![None; self.list_sizes[dictionary]];
        for w in 0..self.len() {
            if let Some(rank) = self.rank(w, dictionary) {
                by_rank[rank - 1] = Some(w);
            }
        }
        by_rank
            .into_iter()
            .enumerate()
            .filter_map(|(index, w)| w.map(|w| (w, index + 1)))
            .collect()
    }
}

/// The words that start with a prefix, in the word index and in the user inputs. Dictionary
/// and l33t matching extend a prefix with it one character at a time.
#[derive(Debug, Clone, Copy)]
pub(crate) struct WordRanges {
    range: Range,
    user_inputs_range: Range,
}

impl WordRanges {
    /// All words, the empty prefix
    pub fn all(index: &WordIndex, user_inputs: &WordIndex) -> WordRanges {
        WordRanges {
            range: (0, index.len()),
            user_inputs_range: (0, user_inputs.len()),
        }
    }

    /// Extends the prefix of depth characters by `c`, returns the searches it took
    pub fn narrow(
        &mut self,
        index: &WordIndex,
        user_inputs: &WordIndex,
        depth: usize,
        c: char,
    ) -> usize {
        let mut searches = 0;
        if self.range.0 < self.range.1 {
            index.narrow(&mut self.range, depth, c);
            searches += 1;
        }
        if self.user_inputs_range.0 < self.user_inputs_range.1 {
            user_inputs.narrow(&mut self.user_inputs_range, depth, c);
            searches += 1;
        }
        searches
    }

    /// No word starts with the prefix
    pub fn is_empty(&self) -> bool {
        self.range.0 >= self.range.1 && self.user_inputs_range.0 >= self.user_inputs_range.1
    }

    /// The word of the index that is the prefix of `length` characters. The shortest word of a
    /// range comes first.
    pub fn word(&self, index: &WordIndex, length: usize) -> Option<usize> {
        (self.range.0 < self.range.1 && index.word(self.range.0).len() == length)
            .then_some(self.range.0)
    }

    /// The user input that is the prefix of `length` characters
    pub fn user_input(&self, user_inputs: &WordIndex, length: usize) -> Option<usize> {
        let (start, end) = self.user_inputs_range;
        (start < end && user_inputs.word(start).len() == length).then_some(start)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chars(word: &str) -> Vec<char> {
        word.chars().collect()
    }

    #[test]
    fn test_word_index() {
        let first = ["pass", "password", "word", "pass"];
        let second = ["word", "sword", "p"];
        let index = WordIndex::new(&[("first", &first[..]), ("second", &second[..])]);
        assert_eq!(index.len(), 5);
        let pass = index.find(&chars("pass")).unwrap();
        // listed twice, the last rank wins
        assert_eq!(index.hits(pass).collect::<Vec<_>>(), [(0, 4)]);
        let word = index.find(&chars("word")).unwrap();
        assert_eq!(index.hits(word).collect::<Vec<_>>(), [(0, 3), (1, 1)]);
        assert_eq!(index.find(&chars("pas")), None);
        assert_eq!(index.find(&chars("passwords")), None);
        assert_eq!(index.entries(0).len(), 3);

        let mut range = (0, index.len());
        for (depth, c) in "pass".chars().enumerate() {
            index.narrow(&mut range, depth, c);
        }
        // pass and password
        assert_eq!(range.1 - range.0, 2);
    }
}
