//! What was not found out, and why.

use std::fmt;

use oma_code_core::Why;

const NOBODY: &str = "{} is not declared";
const NO_TYPE: &str = "the type {} is not found";
const NARROWED: &str = "what stands in front of {} is tested near by, which can change its type";

/// A reason in parts: most doubts are never shown, so nobody writes their sentence before it is needed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Doubt<'a> {
    pub why: Why,
    /// `{}` stands for the name.
    text: &'static str,
    name: &'a str,
}

impl<'a> Doubt<'a> {
    pub fn new(why: Why, text: &'static str, name: &'a str) -> Self {
        Doubt { why, text, name }
    }

    /// Something that this crate does not find out.
    pub fn undecided(text: &'static str, name: &'a str) -> Self {
        Doubt::new(Why::Undecided, text, name)
    }

    /// Something that is not there, so that nobody can know.
    pub fn missing(text: &'static str, name: &'a str) -> Self {
        Doubt::new(Why::Missing, text, name)
    }

    /// A member of a value that can be anything.
    pub fn untyped(name: &'a str) -> Self {
        Doubt::new(Why::Untyped, "{} stands on a value of type dynamic", name)
    }

    /// Everything is known where this name could be declared, and it is not.
    pub fn nobody(name: &'a str) -> Self {
        Doubt::missing(NOBODY, name)
    }

    /// The same for a name that stands where a type has to stand.
    pub fn no_type(name: &'a str) -> Self {
        Doubt::missing(NO_TYPE, name)
    }

    /// What this name stands on has a type that everybody knows, without such a member. But a test near by can say that
    /// it is one of another type.
    pub fn narrowed(name: &'a str) -> Self {
        Doubt::undecided(NARROWED, name)
    }

    /// Is only this name missing, and nothing on the way to it?
    pub fn says_nobody(&self, name: &str) -> bool {
        self.why == Why::Missing && self.name == name
    }

    /// Does it come from another name that is declared nowhere? The text is wrong then, and the language takes a value
    /// for one without a type.
    pub fn comes_from_nothing(&self, name: &str) -> bool {
        matches!(self.text, NOBODY | NO_TYPE) && self.name != name
    }

    /// Is it a value whose type stands in the text, only nobody knows which one?
    pub fn is_of_a_type(&self) -> bool {
        self.text == NARROWED
    }
}

impl fmt::Display for Doubt<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text.replace("{}", self.name))
    }
}
