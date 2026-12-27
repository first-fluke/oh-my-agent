//! What a question leads to.
//!
//! An answer is complete, or it says what is missing, or it is a refusal with a reason. [`Found`] has no
//! way to its items that passes by this: whoever wants them matches on it and handles both cases. And
//! only [`Found::new`] makes one, which asks for the places that are open.

use std::fmt;

use serde::Serialize;

use crate::{InvalidPath, Place, Position, ProjectPath};

/// Something was found, completely or not; or there is no answer, and the reason why.
pub type Answer<T> = Result<Found<T>, Refusal>;

/// What was found, and whether that is everything.
#[must_use]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Found<T> {
    /// Everything there is. When it is empty there is none, and that was proven like any other answer.
    Complete(Complete<T>),
    /// There can be more: every place that could not be decided is named.
    Incomplete(Incomplete<T>),
}

/// The items of a complete answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Complete<T> {
    items: T,
}

/// The items of an answer that is not complete, and what is missing. At least one of `open` and `omitted`
/// says something.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Incomplete<T> {
    items: T,
    open: Vec<Open>,
    omitted: usize,
}

impl<T> Found<T> {
    /// `open` names every place that may belong to the answer and could not be decided. With none of them
    /// the answer is complete: who passes an empty list claims that nothing is missing.
    pub fn new(items: T, open: Vec<Open>) -> Self {
        Self::of(items, open, 0)
    }

    /// The same, when `omitted` items were found and are not in `items`.
    pub(crate) fn of(items: T, open: Vec<Open>, omitted: usize) -> Self {
        if open.is_empty() && omitted == 0 {
            Self::Complete(Complete { items })
        } else {
            Self::Incomplete(Incomplete {
                items,
                open,
                omitted,
            })
        }
    }

    fn into_parts(self) -> (T, Vec<Open>, usize) {
        match self {
            Self::Complete(all) => (all.items, Vec::new(), 0),
            Self::Incomplete(some) => (some.items, some.open, some.omitted),
        }
    }

    /// Changes the items. What is open stays open.
    pub fn map<U>(self, change: impl FnOnce(T) -> U) -> Found<U> {
        let (items, open, omitted) = self.into_parts();
        Found::of(change(items), open, omitted)
    }

    /// Goes on with the items, for a step that can fail or leave places open itself. What was open before
    /// stays open.
    ///
    /// # Errors
    /// The next step has no answer.
    pub fn and_then<U>(self, next: impl FnOnce(T) -> Answer<U>) -> Answer<U> {
        let (items, mut open, omitted) = self.into_parts();
        let (items, more, further) = next(items)?.into_parts();
        open.extend(more);
        Ok(Found::of(items, open, omitted + further))
    }

    /// The same answer with more open places.
    pub fn with_open(self, more: impl IntoIterator<Item = Open>) -> Self {
        let (items, mut open, omitted) = self.into_parts();
        open.extend(more);
        Self::of(items, open, omitted)
    }
}

impl<T> Found<Vec<T>> {
    /// Both lists in one. What is open in either is open in it.
    pub fn join(self, other: Self) -> Self {
        let (mut items, mut open, omitted) = self.into_parts();
        let (more, others, further) = other.into_parts();
        items.extend(more);
        open.extend(others);
        Self::of(items, open, omitted + further)
    }

    /// At most `limit` items. An answer that is cut is not complete, and says how many are missing.
    pub fn cut(self, limit: usize) -> Self {
        let (mut items, open, omitted) = self.into_parts();
        let over = items.len().saturating_sub(limit);
        items.truncate(limit);
        Self::of(items, open, omitted + over)
    }
}

impl<T> Complete<T> {
    pub fn items(&self) -> &T {
        &self.items
    }

    pub fn into_items(self) -> T {
        self.items
    }
}

impl<T> Incomplete<T> {
    /// What was found. It is never the answer without what [`open`](Self::open) and
    /// [`omitted`](Self::omitted) say.
    pub fn items(&self) -> &T {
        &self.items
    }

    pub fn into_items(self) -> T {
        self.items
    }

    /// The places that could not be decided.
    pub fn open(&self) -> &[Open] {
        &self.open
    }

    /// How many items were found and left out because the question asked for fewer.
    pub fn omitted(&self) -> usize {
        self.omitted
    }
}

/// A place that may belong to the answer, and nobody here can tell; or a file that was not looked at.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Open {
    pub path: ProjectPath,
    /// Nothing: this is about the whole file.
    #[serde(flatten)]
    pub at: Option<Position>,
    pub why: Why,
    /// For people: a sentence about this place.
    pub message: String,
}

/// Why a place is open.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Why {
    /// The engine could not decide it, a better one could.
    Undecided,
    /// One of the places in the question has no name.
    NoName,
    /// The name stands on a value whose type the program does not say, like `any`, `dynamic` or a
    /// parameter without annotation. No engine can know.
    Untyped,
    /// The name is given as text, like `getattr(order, "total")`. No type leads there.
    Text,
    /// The way there leads through a package or a file that is not installed, or the program that would know it is not.
    Missing,
    /// The parser does not understand the text at this place.
    Syntax,
    /// The file could not be read, or not as text.
    Unread,
    /// The file was written while the question was on its way. Asked again, it has an answer.
    Changed,
    /// There was no time left for it. A question that is only about this file has an answer.
    Late,
}

impl Open {
    pub fn at(path: ProjectPath, at: Position, why: Why, message: impl Into<String>) -> Self {
        Self {
            path,
            at: Some(at),
            why,
            message: message.into(),
        }
    }

    pub fn file(path: ProjectPath, why: Why, message: impl Into<String>) -> Self {
        Self {
            path,
            at: None,
            why,
            message: message.into(),
        }
    }
}

/// There is no answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    pub reason: Reason,
    /// For people: what is wrong, and what would help.
    pub message: String,
    /// Places the message is about, like the declarations between which the question has to choose.
    pub places: Vec<Place>,
}

/// Why there is no answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Reason {
    /// The question itself is wrong: a field is missing, unknown or has no meaning.
    InvalidQuestion,
    /// The path leads out of the project.
    OutsideProject,
    NoSuchFile,
    /// The file exists and cannot be read.
    Unreadable,
    /// There is no name at this place, or the file does not declare this one, or nobody can tell what the
    /// name at this place means.
    NoSymbol,
    /// Several declarations fit; `places` names them.
    AmbiguousSymbol,
    /// No engine answers this for files of this kind.
    Unsupported,
    /// A program that the question needs is not there.
    NotInstalled,
    /// Other questions used the memory for the whole time that this one had.
    Busy,
    TimeLimit,
    MemoryLimit,
    /// Nobody waits for the answer any more.
    Cancelled,
    /// A program that was started for the question failed.
    EngineFailed,
    /// A mistake in oma-code.
    Internal,
}

impl Refusal {
    pub fn new(reason: Reason, message: impl Into<String>) -> Self {
        Self {
            reason,
            message: message.into(),
            places: Vec::new(),
        }
    }

    pub fn with_places(mut self, places: Vec<Place>) -> Self {
        self.places = places;
        self
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for Refusal {}

impl From<InvalidPath> for Refusal {
    fn from(invalid: InvalidPath) -> Self {
        Self::new(Reason::OutsideProject, invalid.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn open(line: u32) -> Open {
        Open::at(
            ProjectPath::new("a.py").unwrap(),
            Position::new(line, 1).unwrap(),
            Why::Untyped,
            "the type of `x` is not known",
        )
    }

    fn missing<T>(found: &Found<T>) -> Option<(usize, usize)> {
        match found {
            Found::Complete(_) => None,
            Found::Incomplete(some) => Some((some.open().len(), some.omitted())),
        }
    }

    #[test]
    fn an_open_place_makes_an_answer_incomplete() {
        assert_eq!(missing(&Found::new(vec![1], vec![])), None);
        assert_eq!(missing(&Found::new(Vec::<u8>::new(), vec![])), None);
        assert_eq!(missing(&Found::new(vec![1], vec![open(1)])), Some((1, 0)));
    }

    #[test]
    fn what_is_open_stays_open() {
        let some = Found::new(vec![1, 2], vec![open(1)]);
        assert_eq!(
            missing(&some.clone().map(|items| items.len())),
            Some((1, 0))
        );
        let next = some.and_then(|items| Ok(Found::new(items, vec![open(2)])));
        assert_eq!(missing(&next.unwrap()), Some((2, 0)));
        let all = Found::new(1, vec![]).with_open([open(3)]);
        assert_eq!(missing(&all), Some((1, 0)));
        assert_eq!(missing(&Found::new(1, vec![]).with_open([])), None);
        let both = Found::new(vec![1], vec![]).join(Found::new(vec![2], vec![open(4)]));
        assert_eq!(missing(&both), Some((1, 0)));
        assert_eq!(both.map(|items| items.len()), Found::new(2, vec![open(4)]));
    }

    #[test]
    fn a_cut_answer_is_not_complete() {
        let all = Found::new(vec![1, 2, 3], vec![]);
        assert_eq!(missing(&all.clone().cut(3)), None);
        let Found::Incomplete(some) = all.cut(2).cut(1) else {
            panic!("two of three are missing");
        };
        assert_eq!((some.items().as_slice(), some.omitted()), (&[1][..], 2));
    }
}
