//! The hash maps of the crate use the multiply-rotate hash of rustc (`FxHasher`) instead of
//! SipHash. Their keys are characters and short strings from a password of at most 256
//! characters and from the options, so SipHash's resistance to chosen collisions buys nothing;
//! leaving it and the random keys of `RandomState` out makes the build smaller and hashing
//! faster.

use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasherDefault, Hasher};

pub(crate) type FastHashMap<K, V> = HashMap<K, V, BuildHasherDefault<FxHasher>>;
pub(crate) type FastHashSet<T> = HashSet<T, BuildHasherDefault<FxHasher>>;

const SEED: u64 = 0xf135_7aea_2e62_a9c5;

#[derive(Default, Clone, Copy)]
pub(crate) struct FxHasher {
    hash: u64,
}

impl FxHasher {
    #[inline]
    fn add(&mut self, word: u64) {
        self.hash = self.hash.wrapping_add(word).wrapping_mul(SEED);
    }
}

impl Hasher for FxHasher {
    #[inline]
    fn write(&mut self, bytes: &[u8]) {
        let mut chunks = bytes.chunks_exact(8);
        for chunk in &mut chunks {
            self.add(u64::from_le_bytes(chunk.try_into().unwrap()));
        }
        let rest = chunks.remainder();
        if !rest.is_empty() {
            let mut word = [0; 8];
            word[..rest.len()].copy_from_slice(rest);
            self.add(u64::from_le_bytes(word));
        }
    }

    #[inline]
    fn write_u8(&mut self, n: u8) {
        self.add(u64::from(n));
    }

    #[inline]
    fn write_u32(&mut self, n: u32) {
        self.add(u64::from(n));
    }

    #[inline]
    fn write_u64(&mut self, n: u64) {
        self.add(n);
    }

    #[inline]
    fn write_usize(&mut self, n: usize) {
        self.add(n as u64);
    }

    #[inline]
    fn finish(&self) -> u64 {
        // the multiplication leaves the best bits at the top, hashbrown takes the bucket from
        // the bottom
        self.hash.rotate_left(26)
    }
}

#[cfg(test)]
mod tests {
    use super::{FastHashMap, FastHashSet};

    #[test]
    fn maps_and_sets() {
        let mut map: FastHashMap<char, usize> = FastHashMap::default();
        for (i, c) in "abcdefghijklmnopqrstuvwxyz".chars().enumerate() {
            map.insert(c, i);
        }
        assert_eq!(map[&'q'], 16);
        let mut set: FastHashSet<(usize, usize, String, String)> = FastHashSet::default();
        assert!(set.insert((0, 1, "ab".into(), String::new())));
        assert!(set.insert((0, 1, "ab".into(), "x".into())));
        assert!(!set.insert((0, 1, "ab".into(), String::new())));
    }
}
