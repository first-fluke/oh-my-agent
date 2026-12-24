//! Memory of one question. Trees and types point at each other in circles, so they share one lifetime and go at once.

use std::cell::{Cell, OnceCell};
use std::sync::Arc;

use bumpalo::Bump;
use oma_code_core::SourceText;

#[derive(Default)]
pub struct Arena {
    bump: Bump,
    nodes: Cell<u32>,
    texts: Texts,
}

impl Arena {
    /// Nothing in here is ever dropped one by one, so nothing in here may own memory of its own.
    pub fn alloc<T>(&self, value: T) -> &T {
        const { assert!(!std::mem::needs_drop::<T>()) };
        self.bump.alloc(value)
    }

    pub fn list<T: Copy>(&self, items: &[T]) -> &[T] {
        if items.is_empty() {
            &[]
        } else {
            self.bump.alloc_slice_copy(items)
        }
    }

    /// The same for values that cannot be copied.
    pub fn row<T>(&self, items: impl ExactSizeIterator<Item = T>) -> &[T] {
        const { assert!(!std::mem::needs_drop::<T>()) };
        self.bump.alloc_slice_fill_iter(items)
    }

    pub fn text(&self, text: &str) -> &str {
        self.bump.alloc_str(text)
    }

    /// The text of a file, for as long as the trees that point into it.
    pub fn keep(&self, text: Arc<SourceText>) -> &SourceText {
        self.texts.add(text)
    }

    /// A number that no other node of this question has.
    pub(super) fn number(&self) -> u32 {
        let next = self.nodes.get() + 1;
        self.nodes.set(next);
        next
    }
}

/// Texts that stay where they are while more are added: rows of 64, 128, 256 and so on.
#[derive(Default)]
struct Texts {
    rows: [OnceCell<Vec<OnceCell<Arc<SourceText>>>>; 26],
    count: Cell<usize>,
}

impl Texts {
    fn add(&self, text: Arc<SourceText>) -> &SourceText {
        const FIRST: usize = 64;
        let number = self.count.get();
        self.count.set(number + 1);
        let row = (number / FIRST + 1).ilog2() as usize;
        let before = FIRST * ((1 << row) - 1);
        let texts =
            self.rows[row].get_or_init(|| (0..FIRST << row).map(|_| OnceCell::new()).collect());
        texts[number - before].get_or_init(|| text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_stays_while_others_come() {
        let arena = Arena::default();
        let texts: Vec<&SourceText> = (0..1000)
            .map(|n| arena.keep(Arc::new(SourceText::new(n.to_string()))))
            .collect();
        for (n, text) in texts.iter().enumerate() {
            assert_eq!(text.as_str(), n.to_string());
        }
    }
}
