//! What was not found out, and why.

use std::fmt;

use oma_code_core::Why;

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

    /// Is only this name missing, and nothing on the way to it?
    pub fn says_nobody(&self, name: &str) -> bool {
        self.why == Why::Missing && self.name == name
    }
}

impl fmt::Display for Doubt<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text.replace("{}", self.name))
    }
}
