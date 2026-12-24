//! The JSON form of an answer, for the command line and the MCP server.

use serde::Serialize;

use crate::{Answer, Context, Found, Open, Place, Reason, Refusal, Shown};

/// An answer as other programs get it.
///
/// A complete answer has a `result`. One that is not complete has none: what was found is called
/// `partial`, so nobody can take it for the whole by mistake.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "status", rename_all = "camelCase")]
pub enum Reply<T> {
    Complete {
        result: T,
    },
    Incomplete {
        partial: T,
        /// Places that may belong to the answer and could not be decided.
        open: Vec<Shown<Open>>,
        /// Items that were found and left out because of `limit`.
        omitted: usize,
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
                }
            }
            Err(refusal) => refusal.into(),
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
