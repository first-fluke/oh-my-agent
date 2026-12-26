//! What a check needs for certain, made ready by several threads.
//!
//! One thread checks a file, and a good part of its work is to read others: those of the standard library that nearly
//! every check needs, and those that the file takes names from. What `ty` notes about the inside of a file depends on
//! that file alone. So several threads can do it at the same time, and the findings stay the same.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread::{self, Builder};

use ruff_db::STACK_SIZE;
use ruff_db::files::{File, vendored_path_to_file};
use ruff_db::parsed::parsed_module;
use ruff_db::vendored::VendoredPath;
use ruff_python_ast::statement_visitor::{StatementVisitor, walk_stmt};
use ruff_python_ast::{Stmt, StmtImportFrom};
use ty_module_resolver::{ImportingFile, ModuleName, resolve_module};
use ty_project::ProjectDatabase;
use ty_python_core::semantic_index;
use ty_python_semantic::Db as _;

use crate::places::safely;

/// Nearly every check needs these files of the standard library. The longest ones come first.
const USUAL: [&str; 10] = [
    "stdlib/builtins.pyi",
    "stdlib/typing.pyi",
    "stdlib/typing_extensions.pyi",
    "stdlib/types.pyi",
    "stdlib/sys/__init__.pyi",
    "stdlib/enum.pyi",
    "stdlib/_typeshed/__init__.pyi",
    "stdlib/abc.pyi",
    "stdlib/_collections_abc.pyi",
    "stdlib/collections/abc.pyi",
];

/// Makes ready what the check of these files needs, in so many threads. `ty` keeps it for the check.
pub fn read(db: &ProjectDatabase, asked: &[File], threads: usize) {
    let work = Work {
        asked,
        next: AtomicUsize::new(0),
        found: Mutex::default(),
    };
    thread::scope(|scope| {
        for _ in 1..threads {
            let (db, work) = (db.clone(), &work);
            let thread = Builder::new().stack_size(STACK_SIZE);
            // Without it the others only have more to do.
            let _ = thread.spawn_scoped(scope, move || work.all(&db));
        }
        work.all(db);
    });
}

struct Work<'a> {
    asked: &'a [File],
    /// The number of the next file: first the asked ones, and then the usual ones.
    next: AtomicUsize,
    /// Those that the asked ones take names from, and these themselves. They come last, because only then it is known
    /// which ones they are.
    found: Mutex<Vec<File>>,
}

impl Work<'_> {
    /// Does whatever nobody else has begun yet.
    fn all(&self, db: &ProjectDatabase) {
        // What goes wrong here goes wrong in the check as well, and is said there.
        while safely(|| self.one(db)).unwrap_or(true) {}
    }

    /// False when nothing is left.
    fn one(&self, db: &ProjectDatabase) -> bool {
        let number = self.next.fetch_add(1, Ordering::Relaxed);
        if let Some(asked) = self.asked.get(number) {
            let imported = imported(db, *asked);
            let mut found = self.found();
            found.extend(imported);
            // The next one that somebody takes. Mostly it is the longest.
            found.push(*asked);
            return true;
        }
        let file = match USUAL.get(number - self.asked.len()) {
            Some(usual) => vendored_path_to_file(db, VendoredPath::new(usual)).ok(),
            None => {
                let Some(file) = self.found().pop() else {
                    return false;
                };
                Some(file)
            }
        };
        if let Some(file) = file {
            semantic_index(db, db.program_file(file));
        }
        true
    }

    fn found(&self) -> MutexGuard<'_, Vec<File>> {
        self.found.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The files that this one takes names from. `ty` looks for each name there, wherever the statement stands. For a plain
/// `import` it does not, unless somebody uses the module.
fn imported(db: &ProjectDatabase, file: File) -> Vec<File> {
    let program = db.program_file(file);
    let module = parsed_module(db, program.python_file(db)).load(db);
    let mut imports = Imports::default();
    imports.visit_body(module.suite());
    let importing = ImportingFile::ResolverFile(program.resolver_file(db));
    let found = imports.all.into_iter().filter_map(|import| {
        let name = ModuleName::from_import_statement(db, importing, import).ok()?;
        // A project can say that it wants nothing from there.
        let ignored = &db.analysis_settings(file).replace_imports_with_any;
        if ignored.matches(&name).is_include() {
            return None;
        }
        resolve_module(db, importing, &name)?.file(db)
    });
    found.collect()
}

#[derive(Default)]
struct Imports<'a> {
    all: Vec<&'a StmtImportFrom>,
}

impl<'a> StatementVisitor<'a> for Imports<'a> {
    fn visit_stmt(&mut self, statement: &'a Stmt) {
        match statement {
            Stmt::ImportFrom(import) => self.all.push(import),
            _ => walk_stmt(self, statement),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types;

    #[test]
    fn the_usual_files() {
        let lengths = USUAL.map(|file| types(file).unwrap().len());
        assert!(lengths.is_sorted_by(|one, next| one >= next), "{lengths:?}");
    }
}
