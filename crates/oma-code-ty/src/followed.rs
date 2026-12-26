//! In which files `ty` has followed imports.
//!
//! It asks for the settings of a file before it does that. When these are not the settings of all files, it writes a
//! line into its log. So [`everywhere`] gives settings to every file that say the same as without them, and the log
//! comes here.

use std::collections::BTreeMap;
use std::fmt::{self, Write as _};
use std::sync::{Mutex, MutexGuard, PoisonError};

use serde_json::{Value, json};
use tracing::field::{Field, Visit};
use tracing::span::{Attributes, Id, Record};
use tracing::subscriber::{Interest, Subscriber, set_global_default};
use tracing::{Event, Level, Metadata, level_filters::LevelFilter};

/// The part of `ty` that writes these lines.
const WRITER: &str = "ty_project::metadata::settings";

/// What stands before and behind the name of the file.
const NAMING: [(&str, &str); 2] = [
    ("Applying override for file `", "`: include=["),
    ("Applying multiple overrides for file `", "`: (include=["),
];

/// The log of `ty` is one for the whole process, for whatever project it looks at.
static NOTED: Mutex<Noted> = Mutex::new(Noted {
    lines: 0,
    files: BTreeMap::new(),
});

struct Noted {
    lines: usize,
    /// Each file, and the number of the last line about it.
    files: BTreeMap<String, usize>,
}

fn noted() -> MutexGuard<'static, Noted> {
    NOTED.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The settings for every file. They do not say so: `ty` builds a filter from what they say, and that takes longer.
pub fn everywhere() -> Value {
    json!([{ "analysis": { "allowed-unresolved-imports": [] } }])
}

/// From now on the files are noted. This says how many lines there are already.
pub fn listen() -> usize {
    // It fails when somebody listens already, and then that is this one.
    let _ = set_global_default(Listener);
    noted().lines
}

/// The files in the lines behind so many, by their paths. When somebody looks at another project meanwhile, its files
/// are among them.
pub fn files(lines: usize) -> Vec<String> {
    let noted = noted();
    let files = noted.files.iter().filter(|(_, line)| **line > lines);
    files.map(|(file, _)| file.clone()).collect()
}

struct Listener;

impl Subscriber for Listener {
    fn register_callsite(&self, metadata: &'static Metadata<'static>) -> Interest {
        if self.enabled(metadata) {
            Interest::always()
        } else {
            // Nobody asks again, so the rest of the log costs nothing.
            Interest::never()
        }
    }

    fn enabled(&self, metadata: &Metadata<'_>) -> bool {
        metadata.target() == WRITER && *metadata.level() <= Level::DEBUG
    }

    /// `ty` can write far more at the level below, and does not even look for a listener then.
    fn max_level_hint(&self) -> Option<LevelFilter> {
        Some(LevelFilter::DEBUG)
    }

    fn event(&self, event: &Event<'_>) {
        let mut line = Line::default();
        event.record(&mut line);
        let named = NAMING.iter().find_map(|(before, behind)| {
            let (file, _) = line.0.strip_prefix(before)?.split_once(behind)?;
            Some(file.to_owned())
        });
        if let Some(file) = named {
            let mut noted = noted();
            noted.lines += 1;
            let line = noted.lines;
            noted.files.insert(file, line);
        }
    }

    fn new_span(&self, _: &Attributes<'_>) -> Id {
        Id::from_u64(1)
    }

    fn record(&self, _: &Id, _: &Record<'_>) {}
    fn record_follows_from(&self, _: &Id, _: &Id) {}
    fn enter(&self, _: &Id) {}
    fn exit(&self, _: &Id) {}
}

/// The text of a line.
#[derive(Default)]
struct Line(String);

impl Visit for Line {
    fn record_debug(&mut self, field: &Field, value: &dyn fmt::Debug) {
        if field.name() == "message" {
            let _ = write!(self.0, "{value:?}");
        }
    }
}
