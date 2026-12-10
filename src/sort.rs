//! One stable sort for the crate. The sort of std is compiled anew for each element type and
//! comparison, about 4 KB of wasm each time; sorting indices with a `dyn` comparison compiles it
//! once.

use std::cmp::Ordering;

/// Sorts indices stably by `compare`
pub(crate) fn sort_indices(
    indices: &mut [usize],
    compare: &mut dyn FnMut(usize, usize) -> Ordering,
) {
    indices.sort_by(|&a, &b| compare(a, b));
}

/// Sorts `items` stably by `compare`
pub(crate) fn sort_by<T>(items: &mut Vec<T>, mut compare: impl FnMut(&T, &T) -> Ordering) {
    if items.len() < 2 {
        return;
    }
    let mut order: Vec<usize> = (0..items.len()).collect();
    {
        let items = &*items;
        sort_indices(&mut order, &mut |a, b| compare(&items[a], &items[b]));
    }
    let mut slots: Vec<Option<T>> = items.drain(..).map(Some).collect();
    items.extend(
        order
            .into_iter()
            .map(|index| slots[index].take().expect("each index once")),
    );
}

/// Sorts `items` stably by `key`
pub(crate) fn sort_by_key<T, K: Ord>(items: &mut Vec<T>, mut key: impl FnMut(&T) -> K) {
    sort_by(items, |a, b| key(a).cmp(&key(b)));
}

#[cfg(test)]
mod tests {
    use super::{sort_by, sort_by_key, sort_indices};

    #[test]
    fn stable() {
        let mut items = vec![(2, 'a'), (1, 'b'), (2, 'c'), (1, 'd'), (0, 'e')];
        sort_by_key(&mut items, |item| item.0);
        assert_eq!(items, [(0, 'e'), (1, 'b'), (1, 'd'), (2, 'a'), (2, 'c')]);
        sort_by(&mut items, |a, b| b.0.cmp(&a.0));
        assert_eq!(items, [(2, 'a'), (2, 'c'), (1, 'b'), (1, 'd'), (0, 'e')]);
        let keys = [3, 1, 3, 0];
        let mut indices = vec![0, 1, 2, 3];
        sort_indices(&mut indices, &mut |a, b| keys[a].cmp(&keys[b]));
        assert_eq!(indices, [3, 1, 0, 2]);
    }
}
