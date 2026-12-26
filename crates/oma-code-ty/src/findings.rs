//! What is wrong in a file.

use std::fmt::Write as _;

use ruff_db::diagnostic::{self, Diagnostic};
use ruff_db::files::system_path_to_file;
use ruff_text_size::TextRange;
use ty_ide::hints;
use ty_project::ProjectDatabase;

use crate::messages::{Finding, Said, Severity};
use crate::places::safely;

/// Everything that `ty` finds in this file, as its server says it.
pub fn of(db: &ProjectDatabase, path: &str) -> Said<Vec<Finding>> {
    let file = system_path_to_file(db, path);
    let file = file.map_err(|_| format!("{path} is not there any more"))?;
    let finding = |range: TextRange, severity, code, message| Finding {
        from: range.start().into(),
        to: range.end().into(),
        severity,
        code,
        message,
    };
    safely(|| {
        let found = db.check_file(file).into_iter().map(|found| {
            let range = found.primary_span().and_then(|span| span.range());
            let severity = match found.severity() {
                diagnostic::Severity::Hint => Severity::Hint,
                diagnostic::Severity::Info => Severity::Info,
                diagnostic::Severity::Warning => Severity::Warning,
                diagnostic::Severity::Error | diagnostic::Severity::Fatal => Severity::Error,
            };
            let code = found.id().to_string();
            finding(
                range.unwrap_or_default(),
                severity,
                Some(code),
                message(&found),
            )
        });
        let mut all: Vec<_> = found.collect();
        let hints = hints(db, file).into_iter();
        all.extend(hints.map(|hint| finding(hint.range, Severity::Hint, None, hint.message())));
        all
    })
}

/// The message with everything behind it that has no place of its own.
fn message(found: &Diagnostic) -> String {
    let mut message = found.concise_message().to_string();
    let more = found.sub_diagnostics().iter();
    let more = more.filter(|more| more.primary_annotation().is_none());
    for (number, more) in more.enumerate() {
        let gap = if number == 0 { "\n\n" } else { "\n" };
        let (severity, text) = (more.severity(), more.concise_message());
        let _ = write!(message, "{gap}{severity}: {text}");
    }
    message
}
