//! The JSON form of an answer, for the command line and the MCP server.

use serde::Serialize;

use crate::{Answer, Context, Found, Open, Place, ProjectPath, Reason, Refusal, Shown};

/// An answer as other programs get it.
///
/// A complete answer has a `result`. One that is not complete has none: what was found is called
/// `partial`, so nobody can take it for the whole by mistake.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "status", rename_all = "camelCase")]
pub enum Reply<T> {
    Complete {
        result: T,
        /// See [`Reply::noting`].
        #[serde(skip_serializing_if = "Option::is_none")]
        note: Option<String>,
        /// See [`Reply::excluding`].
        #[serde(skip_serializing_if = "Vec::is_empty")]
        excluded: Vec<ProjectPath>,
    },
    Incomplete {
        partial: T,
        /// Places that may belong to the answer and could not be decided.
        open: Vec<Shown<Open>>,
        /// Items that were found and left out because of `limit`.
        omitted: usize,
        /// See [`Reply::noting`].
        #[serde(skip_serializing_if = "Option::is_none")]
        note: Option<String>,
        /// See [`Reply::excluding`].
        #[serde(skip_serializing_if = "Vec::is_empty")]
        excluded: Vec<ProjectPath>,
    },
    Refused {
        reason: Reason,
        message: String,
        #[serde(skip_serializing_if = "Vec::is_empty")]
        places: Vec<Place>,
    },
}

impl<T> Reply<T> {
    /// Each open place gets its line, so that whoever asked can look at it without another question.
    pub fn new(context: &Context, answer: Answer<T>) -> Self {
        match answer {
            Ok(Found::Complete(all)) => Self::Complete {
                result: all.into_items(),
                note: None,
                excluded: Vec::new(),
            },
            Ok(Found::Incomplete(some)) => {
                let show = |open: &Open| Shown {
                    text: open.at.and_then(|at| context.line(&open.path, at)),
                    item: open.clone(),
                };
                Self::Incomplete {
                    open: some.open().iter().map(show).collect(),
                    omitted: some.omitted(),
                    partial: some.into_items(),
                    note: None,
                    excluded: Vec::new(),
                }
            }
            Err(refusal) => refusal.into(),
        }
    }

    /// Says what the answer is about, when it is not only what whoever asked can expect.
    pub fn noting(mut self, said: Option<String>) -> Self {
        match &mut self {
            Self::Complete { note, .. } | Self::Incomplete { note, .. } => *note = said,
            Self::Refused { .. } => {}
        }
        self
    }

    /// Names the files that the question asked for and the settings of the project leave out. The answer is
    /// as complete as before, and nobody takes "no finding" in one of them for "looked at and fine".
    pub fn excluding(mut self, files: Vec<ProjectPath>) -> Self {
        match &mut self {
            Self::Complete { excluded, .. } | Self::Incomplete { excluded, .. } => {
                *excluded = files
            }
            Self::Refused { .. } => {}
        }
        self
    }
}

impl<T> From<Refusal> for Reply<T> {
    fn from(refusal: Refusal) -> Self {
        Self::Refused {
            reason: refusal.reason,
            message: refusal.message,
            places: refusal.places,
        }
    }
}
