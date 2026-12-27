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
        #[serde(flatten)]
        about: About,
    },
    Incomplete {
        partial: T,
        /// Places that may belong to the answer and could not be decided.
        open: Vec<Shown<Open>>,
        /// Items that were found and left out because of `limit`.
        omitted: usize,
        #[serde(flatten)]
        about: About,
    },
    Refused {
        reason: Reason,
        message: String,
        #[serde(skip_serializing_if = "Vec::is_empty")]
        places: Vec<Place>,
    },
}

/// What an answer says beside what was found.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct About {
    /// What it is about, when that is not only what whoever asked can expect.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// The files that the question asked for and the settings of the project leave out. The answer is as complete as
    /// without them, and nobody takes "no finding" in one of them for "looked at and fine".
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub excluded: Vec<ProjectPath>,
    /// About files that nobody asked for, when the question wants to know what is wrong there.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub elsewhere: Option<Elsewhere>,
}

/// About the files that use something of those in the question.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Elsewhere {
    /// So many are known.
    pub files: usize,
    /// What is wrong in them and what nobody knows of them, as whoever made the change can read it. Nothing when all of
    /// them are fine.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

impl<T> Reply<T> {
    /// Each open place gets its line, so that whoever asked can look at it without another question.
    pub fn new(context: &Context, answer: Answer<T>) -> Self {
        match answer {
            Ok(Found::Complete(all)) => Self::Complete {
                result: all.into_items(),
                about: About::default(),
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
                    about: About::default(),
                }
            }
            Err(refusal) => refusal.into(),
        }
    }

    /// The same with what there is to say beside what was found. A refusal says it all by itself.
    pub fn with(mut self, said: About) -> Self {
        if let Some(about) = self.about() {
            *about = said;
        }
        self
    }

    /// The same with one more thing that whoever asked has to know.
    pub fn noting(mut self, said: String) -> Self {
        if let Some(about) = self.about() {
            about.note = Some(match about.note.take() {
                Some(note) => format!("{note}; {said}"),
                None => said,
            });
        }
        self
    }

    fn about(&mut self) -> Option<&mut About> {
        match self {
            Self::Complete { about, .. } | Self::Incomplete { about, .. } => Some(about),
            Self::Refused { .. } => None,
        }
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
