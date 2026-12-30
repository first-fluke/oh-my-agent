//! What is worked out once for a question.

use std::array;
use std::hash::BuildHasher;
use std::sync::{PoisonError, RwLock, RwLockWriteGuard};

use rustc_hash::{FxBuildHasher, FxHashMap as HashMap};

/// So many maps have a lock of their own. Several threads work out ten thousand texts at once, and with one lock they would
/// often wait for each other.
const PARTS: usize = 16;

/// What was found for each text. Several threads can ask. Two that ask for the same at the same time can both look for it,
/// and they find the same, because nothing changes during a question.
pub struct Known<T>([Part<T>; PARTS]);

type Part<T> = RwLock<HashMap<String, T>>;

impl<T> Default for Known<T> {
    fn default() -> Self {
        Self(array::from_fn(|_| Part::default()))
    }
}

impl<T: Clone> Known<T> {
    /// What is known about a text. Else `find` says it, and that can ask here for other ones.
    pub fn get(&self, text: &str, find: impl FnOnce() -> T) -> T {
        let part = self.part(text);
        let known = part.read().unwrap_or_else(PoisonError::into_inner);
        if let Some(known) = known.get(text) {
            return known.clone();
        }
        drop(known);
        let found = find();
        let text = text.to_owned();
        write(part).entry(text).or_insert(found).clone()
    }

    /// Adds what somebody has found for several texts.
    pub fn extend(&self, found: Vec<(String, T)>) {
        for (text, found) in found {
            write(self.part(&text)).insert(text, found);
        }
    }

    /// Forgets everything, and gives its memory back.
    pub fn forget(&self) {
        let parts = self.0.iter();
        parts.for_each(|part| *write(part) = HashMap::default());
    }

    fn part(&self, text: &str) -> &Part<T> {
        // A map goes by the first and the last bits.
        let hash = FxBuildHasher.hash_one(text) >> 32;
        &self.0[hash as usize % PARTS]
    }
}

fn write<T>(part: &Part<T>) -> RwLockWriteGuard<'_, HashMap<String, T>> {
    part.write().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_was_found_once() {
        let known = Known::default();
        // To find one can take another one.
        let count = |text: &str| known.get(text, || text.len() + known.get("", || 1));
        assert_eq!((count("cart"), count("cart"), count("")), (5, 5, 1));
        assert_eq!(known.get("cart", || panic!("nobody looks twice")), 5);
        known.extend(vec![("shop".to_owned(), 7)]);
        assert_eq!(known.get("shop", || 0), 7);
        known.forget();
        assert_eq!(known.get("shop", || 0), 0);
    }
}
