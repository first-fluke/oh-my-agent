//! Memory of one question. Trees and types point at each other in circles, so they share one lifetime and go at once.

use std::cell::Cell;

use bumpalo::Bump;

#[derive(Default)]
pub struct Arena {
    bump: Bump,
    nodes: Cell<u32>,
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

    pub fn text(&self, text: &str) -> &str {
        self.bump.alloc_str(text)
    }

    /// A number that no other node of this question has.
    pub(super) fn number(&self) -> u32 {
        let next = self.nodes.get() + 1;
        self.nodes.set(next);
        next
    }
}
