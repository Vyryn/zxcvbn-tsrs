//! The words of all dictionaries, sorted, the `WordIndex` of zxcvbn-ts.
//!
//! The words that start with a prefix are next to each other, so dictionary matching can extend
//! a prefix one character at a time and stop as soon as no word starts with it.

use crate::char_map::CharMap;
use std::sync::Arc;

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
    pub dictionary_names: Vec<Arc<str>>,
    // the number of words listed per dictionary, the highest rank each can have
    list_sizes: Vec<usize>,
    // the range of the words that start with each character, narrowing all words by their
    // first character is the widest search
    first_characters: CharMap<Range>,
    // Direct ranges for two ASCII characters, built only for large dictionaries.
    ascii_pairs: Vec<Range>,
}

impl WordIndex {
    /// The index of dictionaries given as (name, words from the most common)
    pub fn new<S: AsRef<str>>(lists: &[(&str, &[S])]) -> WordIndex {
        let size = lists.iter().map(|(_, words)| words.len()).sum();
        let mut entries: Vec<(u64, &str, u32, usize)> = Vec::with_capacity(size);
        let mut bytes = 0;
        for (dictionary, (_, words)) in lists.iter().enumerate() {
            for (index, word) in words.iter().enumerate() {
                let word = word.as_ref();
                bytes += word.len();
                let mut prefix = [0; 8];
                let length = word.len().min(prefix.len());
                prefix[..length].copy_from_slice(&word.as_bytes()[..length]);
                entries.push((
                    u64::from_be_bytes(prefix),
                    word,
                    dictionary as u32,
                    index + 1,
                ));
            }
        }
        // UTF-8 and Unicode scalar values have the same lexicographic order. Sort borrowed
        // strings before decoding, avoiding a temporary character allocation for every word.
        // A cached byte prefix handles most comparisons without following string pointers.
        // The dictionary and rank break ties in input order, including duplicate words.
        if entries.len() < 4096 {
            entries.sort_unstable();
        } else {
            // Four counting passes sort the cached prefixes in linear time. Keep one
            // initialized scratch buffer and alternate it with entries between passes.
            let mut scratch = entries.clone();
            let mut counts = vec![0; 1 << 16];
            for shift in (0..64).step_by(16) {
                counts.fill(0);
                for &(prefix, ..) in &entries {
                    counts[((prefix >> shift) & 0xffff) as usize] += 1;
                }
                let mut offset = 0;
                for count in &mut counts {
                    let size = *count;
                    *count = offset;
                    offset += size;
                }
                for &entry in &entries {
                    let offset = &mut counts[((entry.0 >> shift) & 0xffff) as usize];
                    scratch[*offset] = entry;
                    *offset += 1;
                }
                std::mem::swap(&mut entries, &mut scratch);
            }
            // Equal prefixes still need the full lexical comparison and input-order ties.
            let mut start = 0;
            while start < entries.len() {
                let mut end = start + 1;
                while end < entries.len() && entries[end].0 == entries[start].0 {
                    end += 1;
                }
                entries[start..end].sort_unstable();
                start = end;
            }
        }

        let mut index = WordIndex {
            dictionary_names: lists.iter().map(|(name, _)| Arc::from(*name)).collect(),
            list_sizes: lists.iter().map(|(_, words)| words.len()).collect(),
            chars: Vec::with_capacity(bytes),
            starts: Vec::with_capacity(size + 1),
            hit_start: Vec::with_capacity(size + 1),
            hit_dictionary: Vec::with_capacity(size),
            hit_rank: Vec::with_capacity(size),
            ..WordIndex::default()
        };
        index.starts.push(0);
        let mut previous: Option<&str> = None;
        for (_, word, dictionary, rank) in &entries {
            if previous != Some(word) {
                index.hit_start.push(index.hit_dictionary.len());
                index.chars.extend(word.chars());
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
        let mut first_range = None;
        for w in 0..index.len() {
            if let Some(&first) = index.word(w).first() {
                match first_range {
                    Some((character, start)) if character != first => {
                        index
                            .first_characters
                            .get_or_insert_with(character, || (start, w));
                        first_range = Some((first, w));
                    }
                    None => first_range = Some((first, w)),
                    _ => {}
                }
            }
        }
        if let Some((first, start)) = first_range {
            let end = index.len();
            index
                .first_characters
                .get_or_insert_with(first, || (start, end));
        }
        if index.len() >= 128 {
            index.ascii_pairs.resize(128 * 128, (0, 0));
            for w in 0..index.len() {
                if let [first, second, ..] = index.word(w) {
                    if first.is_ascii() && second.is_ascii() {
                        let pair = *first as usize * 128 + *second as usize;
                        let range = &mut index.ascii_pairs[pair];
                        if range.1 == 0 {
                            range.0 = w;
                        }
                        range.1 = w + 1;
                    }
                }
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
            *range = match self.first_characters.get(c) {
                Some(&found) => found,
                None => (range.1, range.1),
            };
            return;
        }
        if depth == 1 && c.is_ascii() && !self.ascii_pairs.is_empty() && range.0 < range.1 {
            if let Some(&first) = self.word(range.0).first() {
                if first.is_ascii() {
                    let found = self.ascii_pairs[first as usize * 128 + c as usize];
                    let start = range.0.max(found.0);
                    let end = range.1.min(found.1);
                    *range = (start.min(end), end);
                    return;
                }
            }
        }
        if range.1 - range.0 == 1 {
            if self.key(range.0, depth) != Some(c) {
                range.0 = range.1;
            }
            return;
        }
        let first = self.find_first(range.0, range.1, depth, Some(c));
        if first == range.1 || self.key(first, depth) != Some(c) {
            *range = (first, first);
            return;
        }
        if self.key(range.1 - 1, depth) == Some(c) {
            range.0 = first;
            return;
        }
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

    #[test]
    fn construction_preserves_unicode_order_and_duplicate_ranks() {
        use std::collections::BTreeMap;

        // Include prefixes that split a UTF-8 character at byte eight, embedded NULs,
        // empty words, and words whose cached byte prefixes are equal.
        let stems = [
            "",
            "a",
            "a\0",
            "abcdefgh",
            "abcdefg😀",
            "é",
            "😀",
            "\u{e000}",
            "𐀀",
            "字",
        ];
        let mut first: Vec<String> = (0..2500)
            .map(|i| format!("{}{:03}", stems[i % stems.len()], (i * 37) % 300))
            .collect();
        first.extend(["".into(), "a".into(), "a\0".into(), "abcdefgh".into()]);
        let second: Vec<String> = first.iter().rev().cloned().collect();
        let lists = [("first", first.as_slice()), ("second", second.as_slice())];
        let index = WordIndex::new(&lists);
        let mut expected = BTreeMap::<&str, BTreeMap<usize, usize>>::new();
        for (dictionary, (_, words)) in lists.iter().enumerate() {
            for (rank, word) in words.iter().enumerate() {
                expected
                    .entry(word)
                    .or_default()
                    .insert(dictionary, rank + 1);
            }
        }
        assert_eq!(index.len(), expected.len());
        for (w, (word, hits)) in expected.iter().enumerate() {
            assert_eq!(index.word(w), chars(word));
            assert_eq!(index.find(&chars(word)), Some(w));
            assert_eq!(
                index.hits(w).collect::<Vec<_>>(),
                hits.iter().map(|(&d, &r)| (d, r)).collect::<Vec<_>>()
            );
        }
    }

    #[test]
    fn ascii_pair_ranges_keep_all_words() {
        let words: Vec<String> = (0..200)
            .map(|n| format!("{n:03}"))
            .chain(["", "a", "aa", "aé", "éa", "éé"].map(str::to_string))
            .collect();
        let index = WordIndex::new(&[("test", words.as_slice())]);
        assert!(!index.ascii_pairs.is_empty());
        for word in &words {
            assert!(index.find(&chars(word)).is_some(), "{word:?}");
            assert!(index.find(&chars(&format!("{word}."))).is_none());
        }
        for first in ['0', '1', '2', 'a', 'é', 'z'] {
            for second in ['0', '1', '9', 'a', 'é', 'z'] {
                let prefix = [first, second];
                let mut range = (0, index.len());
                index.narrow(&mut range, 0, first);
                if range.0 < range.1 {
                    index.narrow(&mut range, 1, second);
                }
                let found: Vec<_> = (range.0..range.1).collect();
                let expected: Vec<_> = (0..index.len())
                    .filter(|&w| index.word(w).starts_with(&prefix))
                    .collect();
                assert_eq!(found, expected, "{prefix:?}");
            }
        }
    }
}
