//! What is worked out once for a question.

use std::sync::{PoisonError, RwLock};

use rustc_hash::FxHashMap as HashMap;

/// What was found for each text. Several threads can ask. Two that ask for the same at the same time can both look for it,
/// and they find the same, because nothing changes during a question.
pub struct Known<T>(RwLock<HashMap<String, T>>);

impl<T> Default for Known<T> {
    fn default() -> Self {
        Self(RwLock::default())
    }
}

impl<T: Clone> Known<T> {
    /// What is known about a text. Else `find` says it, and that can ask here for other ones.
    pub fn get(&self, text: &str, find: impl FnOnce() -> T) -> T {
        let known = self.0.read().unwrap_or_else(PoisonError::into_inner);
        if let Some(known) = known.get(text) {
            return known.clone();
        }
        drop(known);
        let found = find();
        let mut known = self.0.write().unwrap_or_else(PoisonError::into_inner);
        known.entry(text.to_owned()).or_insert(found).clone()
    }

    /// Adds what somebody has found for several texts.
    pub fn extend(&self, found: Vec<(String, T)>) {
        let mut known = self.0.write().unwrap_or_else(PoisonError::into_inner);
        known.extend(found);
    }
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
    }
}
