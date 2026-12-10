//! A map from characters. A `HashMap` compiles its table code anew for each value type; every
//! `CharMap` shares the one of a `HashMap<char, usize>`, which keeps the position of each value.

use crate::hasher::FastHashMap;

#[derive(Debug, Clone)]
pub(crate) struct CharMap<V> {
    positions: FastHashMap<char, usize>,
    values: Vec<V>,
}

impl<V> Default for CharMap<V> {
    fn default() -> Self {
        CharMap {
            positions: FastHashMap::default(),
            values: Vec::new(),
        }
    }
}

impl<V> CharMap<V> {
    pub fn with_capacity(capacity: usize) -> Self {
        CharMap {
            positions: FastHashMap::with_capacity_and_hasher(capacity, Default::default()),
            values: Vec::with_capacity(capacity),
        }
    }

    pub fn get(&self, key: char) -> Option<&V> {
        self.positions
            .get(&key)
            .map(|&position| &self.values[position])
    }

    /// The value of `key`, inserted with `make` if there is none
    pub fn get_or_insert_with(&mut self, key: char, make: impl FnOnce() -> V) -> &mut V {
        let position = match self.positions.get(&key) {
            Some(&position) => position,
            None => {
                self.values.push(make());
                self.positions.insert(key, self.values.len() - 1);
                self.values.len() - 1
            }
        };
        &mut self.values[position]
    }

    /// Inserts or replaces the value of `key`
    pub fn insert(&mut self, key: char, value: V) {
        match self.positions.get(&key) {
            Some(&position) => self.values[position] = value,
            None => {
                self.values.push(value);
                self.positions.insert(key, self.values.len() - 1);
            }
        }
    }

    pub fn len(&self) -> usize {
        self.values.len()
    }

    pub fn values(&self) -> &[V] {
        &self.values
    }

    pub fn values_mut(&mut self) -> &mut [V] {
        &mut self.values
    }
}

#[cfg(test)]
mod tests {
    use super::CharMap;

    #[test]
    fn insert_and_get() {
        let mut map: CharMap<Vec<u8>> = CharMap::default();
        map.insert('a', vec![1]);
        map.get_or_insert_with('b', Vec::new).push(2);
        map.get_or_insert_with('a', Vec::new).push(3);
        map.insert('b', vec![4]);
        assert_eq!(map.get('a'), Some(&vec![1, 3]));
        assert_eq!(map.get('b'), Some(&vec![4]));
        assert_eq!(map.get('c'), None);
        assert_eq!(map.len(), 2);
    }
}
