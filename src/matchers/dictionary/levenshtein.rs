//! The dictionary entry closest to a password, for the Levenshtein option.

/// The entries of a dictionary with one length, in characters
#[derive(Debug, Default)]
struct Group {
    length: usize,
    // sorted by rank, the order they are checked in
    entries: Vec<Vec<char>>,
    ranks: Vec<usize>,
    // a bit for each character an entry contains, several characters share a bit
    masks: Vec<u32>,
}

/// A dictionary's entries grouped by length. An entry can only be within the threshold if its
/// length is close to the password's, so only those groups are checked.
#[derive(Debug, Default)]
pub(crate) struct LevenshteinDictionary {
    // in the order their first entry is listed in
    groups: Vec<Group>,
}

/// A bit for each character a string contains. Each character only one of two strings
/// contains takes an edit, so comparing masks rules out most entries without the distance.
fn character_mask(chars: &[char]) -> u32 {
    chars.iter().fold(0, |mask, &c| mask | 1 << (c as u32 % 30))
}

/// More than `limit` bits of value are set
fn has_more_bits(value: u32, limit: u32) -> bool {
    value.count_ones() > limit
}

/// The edit distance between two strings, in characters
fn distance(first: &[char], second: &[char]) -> usize {
    let mut previous: Vec<usize> = (0..=second.len()).collect();
    let mut row = vec![0; second.len() + 1];
    for (i, a) in first.iter().enumerate() {
        row[0] = i + 1;
        for (j, b) in second.iter().enumerate() {
            row[j + 1] = (previous[j + 1] + 1)
                .min(row[j] + 1)
                .min(previous[j] + usize::from(a != b));
        }
        std::mem::swap(&mut previous, &mut row);
    }
    previous[second.len()]
}

/// The entry found for a password
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Found {
    pub rank: usize,
    pub entry: String,
    pub distance: usize,
}

impl LevenshteinDictionary {
    /// From (entry, rank) in any order, every entry once
    pub fn new(entries: impl IntoIterator<Item = (String, usize)>) -> LevenshteinDictionary {
        let mut groups: Vec<Group> = Vec::new();
        for (entry, rank) in entries {
            // an empty entry, e.g. from an empty user input, is never a match
            if entry.is_empty() {
                continue;
            }
            let chars: Vec<char> = entry.chars().collect();
            let length = chars.len();
            let position = match groups.iter().position(|g| g.length == length) {
                Some(position) => position,
                None => {
                    groups.push(Group {
                        length,
                        ..Group::default()
                    });
                    groups.len() - 1
                }
            };
            groups[position].entries.push(chars);
            groups[position].ranks.push(rank);
        }
        for group in &mut groups {
            // stable, the entries of a dictionary may come in any order
            let mut order: Vec<usize> = (0..group.ranks.len()).collect();
            crate::sort::sort_indices(&mut order, &mut |a, b| group.ranks[a].cmp(&group.ranks[b]));
            group.entries = order
                .iter()
                .map(|&index| group.entries[index].clone())
                .collect();
            group.ranks = order.iter().map(|&index| group.ranks[index]).collect();
            group.masks = group.entries.iter().map(|e| character_mask(e)).collect();
        }
        LevenshteinDictionary { groups }
    }

    /// The most common entry within `threshold` edits of the password: the password itself
    /// (with `password_rank`, its rank in the dictionary) unless a more common entry is close
    pub fn find(
        &self,
        password: &[char],
        threshold: usize,
        password_rank: Option<usize>,
    ) -> Option<Found> {
        let mut found = password_rank.map(|rank| Found {
            rank,
            entry: password.iter().collect(),
            distance: 0,
        });
        let password_mask = character_mask(password);
        // a larger threshold than the bits of a mask can't rule out an entry
        let max_different = threshold.min(30) as u32;
        let difference = |length: usize| length.abs_diff(password.len());
        // the closest lengths first, where a typo most likely is
        let mut groups: Vec<&Group> = self
            .groups
            .iter()
            .filter(|g| difference(g.length) <= threshold)
            .collect();
        crate::sort::sort_by_key(&mut groups, |g| difference(g.length));
        for group in groups {
            // only an entry more common than the one found can replace it
            let found_rank = found.as_ref().map_or(usize::MAX, |f| f.rank);
            for (index, entry) in group.entries.iter().enumerate() {
                if group.ranks[index] >= found_rank {
                    break;
                }
                let mask = group.masks[index];
                if has_more_bits(mask & !password_mask, max_different)
                    || has_more_bits(password_mask & !mask, max_different)
                {
                    continue;
                }
                let entry_distance = distance(password, entry);
                if entry_distance <= threshold {
                    found = Some(Found {
                        rank: group.ranks[index],
                        entry: entry.iter().collect(),
                        distance: entry_distance,
                    });
                    break;
                }
            }
        }
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chars(text: &str) -> Vec<char> {
        text.chars().collect()
    }

    #[test]
    fn test_distance() {
        assert_eq!(distance(&chars("kitten"), &chars("sitting")), 3);
        assert_eq!(distance(&chars(""), &chars("abc")), 3);
        assert_eq!(distance(&chars("\u{1F600}a"), &chars("ba")), 1);
    }

    #[test]
    fn test_find() {
        let dictionary = LevenshteinDictionary::new(
            ["password", "passwort", "drowssap"]
                .iter()
                .enumerate()
                .map(|(index, word)| (word.to_string(), index + 1)),
        );
        let found = dictionary.find(&chars("passwod"), 2, None).unwrap();
        assert_eq!(
            (found.rank, found.entry.as_str(), found.distance),
            (1, "password", 1)
        );
        // the password itself unless a more common entry is close
        let found = dictionary.find(&chars("passwort"), 2, Some(2)).unwrap();
        assert_eq!(found.entry, "password");
        assert_eq!(dictionary.find(&chars("qwerty"), 2, None), None);
    }
}
