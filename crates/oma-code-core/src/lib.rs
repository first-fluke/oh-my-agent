//! What all parts of `oma-code` share.
//!
//! A [`Question`] goes to the [`Engine`] of its language. The engine works with a [`Context`], which has
//! the files as they were read for this question, its limits, and starts programs that end with it. What
//! comes back is an [`Answer`]: complete, or incomplete with every open place, or refused with a reason.
//! [`Reply`] is its JSON form.

mod answer;
mod attributes;
mod context;
pub mod dependents;
mod engine;
mod files;
mod git;
mod gitignore;
mod guard;
mod item;
mod limits;
mod memory;
mod named;
mod packs;
mod place;
mod process;
pub mod question;
mod reply;
mod root;
pub mod search;
mod server;
mod settings;
mod states;
mod system;
#[cfg(any(test, feature = "testing"))]
pub mod testing;
mod text;
mod threads;
pub mod uri;
mod word;

pub use answer::{Answer, Complete, Found, Incomplete, Open, Reason, Refusal, Why};
pub use context::{Context, Reader, Tool, Tools, Unread};
pub use engine::{Before, Change, Checked, Engine, Language, Look, Next};
pub use item::{
    Body, Declaration, Diagnostic, EngineStatus, Flag, Location, Match, MemoryStatus, Problem,
    Severity, Shown, Status, Symbol, SymbolKind, Use, UseKind,
};
pub use limits::Limits;
pub use named::Index;
pub use place::{InvalidPath, Place, Position, ProjectPath, Span};
pub use process::{OwnWork, Process, Started, spawn};
pub use question::{Operation, Question};
pub use reply::{About, Elsewhere, Reply};
pub use root::Root;
pub use server::{Asked, Notice, Protocol, Server};
pub use system::{clone_file, own_folder, own_memory_mb};
pub use text::{Line, SourceText};
pub use threads::{
    both, in_parts, parallel, parallel_from, parallel_quick, parallel_while, with_room,
};
pub use word::{Word, name_at};
