//! The password with every possible l33t substitution made, the `getCleanPasswords` of
//! zxcvbn-ts. The l33t matcher compares those with the dictionaries for the Levenshtein option.

use crate::hasher::FastHashMap;
use crate::matchers::l33t::walk::Change;

/// A trie of the substitutions of the l33t table
#[derive(Debug, Default)]
pub(crate) struct Trie {
    nodes: Vec<Node>,
}

#[derive(Debug, Default)]
struct Node {
    children: FastHashMap<char, usize>,
    // the substitution the path to the node spells
    path: String,
    // the letters it stands for, if the path is a substitution
    letters: Option<Vec<String>>,
}

impl Trie {
    pub fn new(table: &[(String, Vec<String>)]) -> Trie {
        let mut trie = Trie {
            nodes: vec![Node::default()],
        };
        for (letter, substitutions) in table {
            for substitution in substitutions {
                trie.add(substitution, letter);
            }
        }
        trie
    }

    fn add(&mut self, substitution: &str, letter: &str) {
        // an empty substitution is never reached from a character
        if substitution.is_empty() {
            return;
        }
        let mut node = 0;
        for c in substitution.chars() {
            node = match self.nodes[node].children.get(&c) {
                Some(&child) => child,
                None => {
                    let path = format!("{}{c}", self.nodes[node].path);
                    self.nodes.push(Node {
                        path,
                        ..Node::default()
                    });
                    let child = self.nodes.len() - 1;
                    self.nodes[node].children.insert(c, child);
                    child
                }
            };
        }
        self.nodes[node]
            .letters
            .get_or_insert_with(Vec::new)
            .push(letter.to_string());
    }
}

/// A password with substitutions made, and the changes
#[derive(Debug, Clone)]
pub(crate) struct PasswordWithSubs<'a> {
    pub password: String,
    pub changes: Vec<Change<'a>>,
}

struct CleanPasswords<'a> {
    chars: &'a [char],
    limit: usize,
    trie: &'a Trie,
    buffer: Vec<String>,
    results: Vec<PasswordWithSubs<'a>>,
}

impl<'a> CleanPasswords<'a> {
    // the trie nodes of the characters from index on, as far as they go
    fn nodes_at(&self, index: usize) -> Vec<usize> {
        let mut nodes = Vec::new();
        let mut node = 0;
        for c in &self.chars[index..] {
            match self.trie.nodes[node].children.get(c) {
                Some(&child) => {
                    node = child;
                    nodes.push(node);
                }
                None => break,
            }
        }
        nodes
    }

    fn helper(
        &mut self,
        index: usize,
        sub_index: usize,
        changes: Vec<Change<'a>>,
        last_sub: Option<&str>,
        consecutive_subs: usize,
    ) {
        if self.results.len() >= self.limit {
            return;
        }
        if index == self.chars.len() {
            self.results.push(PasswordWithSubs {
                password: self.buffer.concat(),
                changes,
            });
            return;
        }
        let mut has_subs = false;
        // the wider substitutions first
        for &node in self.nodes_at(index).iter().rev() {
            let node = &self.trie.nodes[node];
            let Some(letters) = &node.letters else {
                continue;
            };
            let sub = node.path.as_str();
            // skip a 4th or more consecutive substitution of the same letter: no language has
            // the same letter more than four times in a row
            if last_sub == Some(sub) && consecutive_subs >= 3 {
                continue;
            }
            has_subs = true;
            for letter in letters {
                self.buffer.push(letter.clone());
                let mut new_changes = changes.clone();
                new_changes.push(Change {
                    i: sub_index,
                    letter,
                    substitution: sub,
                });
                let consecutive = if last_sub == Some(sub) {
                    consecutive_subs + 1
                } else {
                    1
                };
                let sub_length = sub.chars().count();
                let letter_length = letter.chars().count();
                self.helper(
                    index + sub_length,
                    sub_index + letter_length,
                    new_changes,
                    Some(sub),
                    consecutive,
                );
                self.buffer.pop();
                if self.results.len() >= self.limit {
                    return;
                }
            }
        }
        // keep the character only if there is no substitution at this index
        if !has_subs {
            self.buffer.push(self.chars[index].to_string());
            self.helper(
                index + 1,
                sub_index + 1,
                changes,
                last_sub,
                consecutive_subs,
            );
            self.buffer.pop();
        }
    }
}

/// The passwords with every possible substitution made, up to `limit` of them
pub(crate) fn clean_passwords<'a>(
    chars: &'a [char],
    limit: usize,
    trie: &'a Trie,
) -> Vec<PasswordWithSubs<'a>> {
    let mut clean = CleanPasswords {
        chars,
        limit,
        trie,
        buffer: Vec::new(),
        results: Vec::new(),
    };
    clean.helper(0, 0, Vec::new(), None, 0);
    clean.results
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::options::default_l33t_table;

    #[test]
    fn test_clean_passwords() {
        let trie = Trie::new(&default_l33t_table());
        let chars: Vec<char> = "p4$|_|".chars().collect();
        let passwords: Vec<String> = clean_passwords(&chars, 100, &trie)
            .into_iter()
            .map(|p| p.password)
            .collect();
        assert!(passwords.contains(&"pasu".to_string()));
        assert!(passwords.contains(&"pasi_i".to_string()));
        assert_eq!(clean_passwords(&chars, 3, &trie).len(), 3);
    }
}
