//! What a check is going to read, made ready by other threads.
//!
//! One thread checks a file, and a good part of its work is to read others: those of the standard library that nearly
//! every check needs, those where the names of the file come from, and those that say what these names are. What `ty`
//! notes about the inside of a file depends on that file alone. So other threads can do it at the same time, and the
//! findings stay the same.
//!
//! Only the types tell which files a check needs behind the imports. The helpers go by names instead: they look for what
//! stands under a name, and go on with the names in there. The check needs nearly all that they find.

use std::collections::{HashMap, HashSet, VecDeque};
use std::fs;
use std::mem;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::{Builder, JoinHandle};

use ruff_db::files::{File, vendored_path_to_file};
use ruff_db::parsed::parsed_module;
use ruff_db::vendored::VendoredPath;
use ruff_python_ast::name::Name;
use ruff_python_ast::visitor::{Visitor, walk_expr, walk_stmt};
use ruff_python_ast::{Alias, Expr, Stmt, StmtClassDef, StmtFunctionDef, StmtImportFrom};
use ty_module_resolver::{ImportingFile, ModuleName, resolve_module};
use ty_project::ProjectDatabase;
use ty_python_core::definition::DefinitionKind;
use ty_python_core::{FileScopeId, semantic_index};
use ty_python_semantic::Db as _;

use crate::places::safely;
use crate::project::ROOM;
use crate::system::guessing;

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

/// `ty` asks a class for these when somebody calls it.
const MAKING: [&str; 2] = ["__init__", "__new__"];

/// On a guess the helpers read no file that is longer than this, in bytes. Perhaps the check does not need it, and at its
/// end it waits for the one that they are at. Each 100 KB take 3 ms and 3 MB. The longest file that a known question
/// needs has 306 KB.
const LONGEST_GUESS: u64 = 400_000;

/// A name in a file, and what is asked of it: `shop.Cart.total` is `shop`, `Cart` and `total`.
#[derive(Clone, PartialEq, Eq, Hash)]
struct Asked {
    dotted: Vec<Name>,
    /// Does a file that somebody asks about name it itself, or is it a class above such a one? Then the check needs
    /// those of its members that are named there as well, and here is where they [stand](Left::members). Of others it
    /// mostly needs no member.
    near: Option<usize>,
}

/// The threads that help a check. They end with this.
pub struct Ahead {
    work: Arc<Work>,
    threads: Vec<JoinHandle<()>>,
}

impl Ahead {
    /// Begins to help with the check of these files, of which so many are checked `together`. This thread is one of the
    /// `threads`. It helps with what the first files need for certain, and is free for the check then.
    ///
    /// When the check is a single thread, the others go on beside it, with whatever it is probably going to need. They
    /// do so as long as it has room for that.
    pub fn begin(
        db: &ProjectDatabase,
        asked: &[File],
        together: usize,
        threads: usize,
        has_room: impl Fn() -> bool + Send + Sync + 'static,
    ) -> Self {
        let is_alone = together == 1;
        let work = Arc::new(Work::new(db, asked, together, has_room));
        let start = |_| {
            let (db, work) = (db.clone(), work.clone());
            let thread = Builder::new().stack_size(ROOM);
            // Without it the others only have more to do.
            thread.spawn(move || work.all(&db, is_alone)).ok()
        };
        let threads = (1..threads).filter_map(start).collect();
        work.all(db, false);
        Self { work, threads }
    }

    /// Does all of it on this thread, so that it always goes the same way.
    #[cfg(test)]
    pub fn alone(db: &ProjectDatabase, asked: &[File]) {
        Work::new(db, asked, 1, || true).all(db, true);
    }

    /// Lets them do all that they find.
    #[cfg(test)]
    pub fn wait(mut self) {
        for thread in self.threads.drain(..) {
            thread.join().unwrap();
        }
    }
}

impl Drop for Ahead {
    fn drop(&mut self) {
        self.work.left().is_over = true;
        self.work.more.notify_all();
        for thread in self.threads.drain(..) {
            // It has caught whatever went wrong.
            let _ = thread.join();
        }
    }
}

struct Work {
    left: Mutex<Left>,
    /// Somebody has found more, or nobody will any more.
    more: Condvar,
    /// Is there still memory for what the check may not need?
    has_room: Box<dyn Fn() -> bool + Send + Sync>,
}

#[derive(Default)]
struct Left {
    /// The check needs these for certain.
    certain: VecDeque<Task>,
    /// It needs most of these.
    likely: VecDeque<File>,
    /// Somebody asks about these, too, and the check comes to them when it is through with the others.
    later: VecDeque<File>,
    files: HashMap<File, Needed>,
    /// The members that each file names that somebody asks about, of whatever class. They are here before anybody can
    /// look for a name of the file, because nobody goes through a class twice for the same file.
    members: Vec<Arc<HashSet<Name>>>,
    /// So many threads can still find more.
    busy: usize,
    is_over: bool,
}

enum Task {
    /// Somebody asks about this file.
    Ask(File),
    Read(File),
}

/// What somebody needs of a file.
#[derive(Default)]
struct Needed {
    names: HashSet<Asked>,
    /// Those that nobody has looked for yet.
    new: Vec<Asked>,
    is_certain: bool,
}

impl Left {
    fn next(&mut self, may_guess: bool) -> Option<Task> {
        let certain = self.certain.pop_front();
        if !may_guess {
            return certain;
        }
        let likely = certain.or_else(|| self.likely.pop_front().map(Task::Read));
        likely.or_else(|| self.later.pop_front().map(Task::Ask))
    }

    fn need(&mut self, file: File, asked: Asked, is_certain: bool) {
        let needed = self.files.entry(file).or_default();
        let is_first = is_certain && !mem::replace(&mut needed.is_certain, true);
        let is_new = needed.names.insert(asked.clone());
        if is_new {
            needed.new.push(asked);
        }
        if is_first {
            self.certain.push_back(Task::Read(file));
        } else if is_new && needed.new.len() == 1 {
            self.likely.push_back(file);
        }
    }
}

impl Work {
    /// See [`Ahead::begin`].
    fn new(
        db: &ProjectDatabase,
        asked: &[File],
        together: usize,
        has_room: impl Fn() -> bool + Send + Sync + 'static,
    ) -> Self {
        let (first, later) = asked.split_at(asked.len().min(together));
        let mut left = Left::default();
        left.certain.extend(first.iter().copied().map(Task::Ask));
        let usual = USUAL.iter().map(VendoredPath::new);
        let usual = usual.filter_map(|path| vendored_path_to_file(db, path).ok());
        left.certain.extend(usual.map(Task::Read));
        if together == 1 {
            left.later.extend(later);
        }
        Self {
            left: Mutex::new(left),
            more: Condvar::new(),
            has_room: Box::new(has_room),
        }
    }

    fn left(&self) -> MutexGuard<'_, Left> {
        self.left.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Does whatever nobody else has begun yet. Who may guess goes on until nobody can find any more, the others end
    /// when there is nothing certain left.
    fn all(&self, db: &ProjectDatabase, may_guess: bool) {
        loop {
            let may_guess = may_guess && (self.has_room)();
            let mut left = self.left();
            let next = loop {
                let next = left.next(may_guess);
                if left.is_over || next.is_none() && (!may_guess || left.busy == 0) {
                    return;
                }
                if let Some(next) = next {
                    break next;
                }
                left = self.more.wait(left).unwrap_or_else(PoisonError::into_inner);
            };
            left.busy += 1;
            drop(left);
            // What goes wrong here goes wrong in the check as well, and is said there.
            let _ = safely(|| match next {
                Task::Ask(file) => self.ask(db, file),
                Task::Read(file) => self.read(db, file, may_guess),
            });
            guessing(false);
            self.left().busy -= 1;
            self.more.notify_all();
        }
    }

    /// The check needs this file for certain, and those that it takes names from: `ty` looks for each name there,
    /// wherever the statement stands. For a plain `import` it does not, unless somebody uses the module.
    fn ask(&self, db: &ProjectDatabase, file: File) {
        let program = db.program_file(file);
        let module = parsed_module(db, program.python_file(db)).load(db);
        let mut said = Said::default();
        said.visit_body(module.suite());
        let members = said.members.into_iter();
        let members = members.chain(MAKING.map(Name::new_static)).collect();
        let mut left = self.left();
        let number = left.members.len();
        left.members.push(Arc::new(members));
        let near = |dotted| Asked {
            dotted,
            near: Some(number),
        };
        // Mostly it is the longest one, and somebody else can begin with it.
        left.certain.push_front(Task::Read(file));
        drop(left);
        self.more.notify_all();
        // A project can say that it wants nothing from some modules.
        let ignored = &db.analysis_settings(file).replace_imports_with_any;
        for import in said.imports {
            let Some((name, from)) = origin(db, file, import) else {
                continue;
            };
            if ignored.matches(&name).is_include() {
                continue;
            }
            let mut left = self.left();
            for alias in &import.names {
                left.need(from, near(vec![alias.name.id.clone()]), true);
            }
            drop(left);
            self.more.notify_all();
        }
        // The names come last, so that nobody guesses what is certain.
        let mut left = self.left();
        let needed = left.files.entry(file).or_default();
        needed.new.extend(said.names.into_iter().map(near));
        needed.is_certain = true;
        left.likely.push_front(file);
    }

    /// Reads this file, and looks for where the names lead that somebody needs of it.
    fn read(&self, db: &ProjectDatabase, file: File, may_guess: bool) {
        let is_certain = |left: &Left| {
            let needed = left.files.get(&file);
            needed.is_none_or(|needed| needed.is_certain)
        };
        let is_guess = !is_certain(&self.left());
        if is_guess && is_long(db, file) {
            return;
        }
        guessing(is_guess);
        semantic_index(db, db.program_file(file));
        let mut left = self.left();
        let Some(needed) = left.files.get_mut(&file) else {
            return;
        };
        if !may_guess {
            // Somebody else goes on with the names.
            left.likely.push_back(file);
            return;
        }
        let names = mem::take(&mut needed.new);
        let members = left.members.clone();
        drop(left);
        // To see where a name leads, `ty` can read files as well.
        guessing(true);
        let found = behind(db, file, names, &members);
        let mut left = self.left();
        for (file, asked) in found {
            left.need(file, asked, false);
        }
    }
}

/// Is it too long for a guess? Those of the standard library are not.
fn is_long(db: &ProjectDatabase, file: File) -> bool {
    let path = file.path(db).as_system_path();
    let file = path.and_then(|path| fs::metadata(path.as_std_path()).ok());
    file.is_some_and(|file| file.len() > LONGEST_GUESS)
}

/// Where the names lead that somebody needs of a file: other files, and names in there.
fn behind(
    db: &ProjectDatabase,
    file: File,
    mut names: Vec<Asked>,
    members: &[Arc<HashSet<Name>>],
) -> Vec<(File, Asked)> {
    let program = db.program_file(file);
    let index = semantic_index(db, program);
    let module = parsed_module(db, program.python_file(db)).load(db);
    let scope = FileScopeId::global();
    let (places, uses) = (index.place_table(scope), index.use_def_map(db, scope));
    let (mut found, mut seen) = (Vec::new(), HashSet::new());
    while let Some(asked) = names.pop() {
        if !seen.insert(asked.clone()) {
            continue;
        }
        let Some((first, rest)) = asked.dotted.split_first() else {
            continue;
        };
        let near = asked.near;
        let mut lead = |file, dotted| found.push((file, Asked { dotted, near }));
        let Some(symbol) = places.symbol_id(first) else {
            // `from package import module`
            if let Some(module) = inside(db, file, first) {
                lead(module, rest.to_vec());
            }
            continue;
        };
        let bindings = uses.end_of_scope_symbol_bindings(symbol);
        let bindings = bindings.filter_map(|one| one.binding.definition());
        let declarations = uses.end_of_scope_symbol_declarations(symbol);
        let declarations = declarations.filter_map(|one| one.declaration.definition());
        for definition in bindings.chain(declarations) {
            let mut said = Said::default();
            match definition.kind(db) {
                DefinitionKind::Import(import) => {
                    if let Some((file, rest)) = plain(db, file, import.alias(&module), rest) {
                        lead(file, rest);
                    }
                }
                DefinitionKind::ImportFrom(import) => {
                    let name = import.alias(&module).name.id.clone();
                    if let Some((_, from)) = origin(db, file, import.import(&module)) {
                        lead(from, [&[name], rest].concat());
                    }
                }
                DefinitionKind::StarImport(import) => {
                    if let Some((_, from)) = origin(db, file, import.import(&module)) {
                        lead(from, asked.dotted.clone());
                    }
                }
                DefinitionKind::Function(function) => said.function(function.node(&module)),
                DefinitionKind::Class(class) => {
                    let class = class.node(&module);
                    let mut above = Said::default();
                    above.class(class);
                    let above = above.names.into_iter();
                    names.extend(above.map(|dotted| Asked { dotted, near }));
                    said.body(&class.body, &|name| {
                        near.is_some_and(|near| members[near].contains(name))
                            || rest.first() == Some(name)
                    });
                }
                DefinitionKind::TypeAlias(alias) => said.visit_expr(&alias.node(&module).value),
                DefinitionKind::Assignment(one) => said.visit_expr(one.value(&module)),
                DefinitionKind::AnnotatedAssignment(one) => {
                    said.visit_annotation(one.annotation(&module));
                }
                _ => {}
            }
            let others = said.names.into_iter();
            names.extend(others.map(|dotted| Asked { dotted, near: None }));
        }
    }
    found
}

/// The module that such a statement takes its names from.
fn origin(db: &ProjectDatabase, file: File, import: &StmtImportFrom) -> Option<(ModuleName, File)> {
    let importing = ImportingFile::ResolverFile(db.program_file(file).resolver_file(db));
    let name = ModuleName::from_import_statement(db, importing, import).ok()?;
    let from = resolve_module(db, importing, &name)?.file(db)?;
    Some((name, from))
}

/// The module with this name in a package, when the file is that of a package.
fn inside(db: &ProjectDatabase, file: File, name: &str) -> Option<File> {
    let path = file.path(db).as_str();
    if !path.ends_with("__init__.py") && !path.ends_with("__init__.pyi") {
        return None;
    }
    let importing = ImportingFile::ResolverFile(db.program_file(file).resolver_file(db));
    let mut module = ModuleName::package_for_file(db, importing).ok()?;
    module.extend(&ModuleName::new(name)?);
    resolve_module(db, importing, &module)?.file(db)
}

/// The module that a plain `import` stands for when somebody asks for the `rest` behind its first name, and what is asked
/// of the module then.
fn plain(
    db: &ProjectDatabase,
    file: File,
    alias: &Alias,
    mut rest: &[Name],
) -> Option<(File, Vec<Name>)> {
    let importing = ImportingFile::ResolverFile(db.program_file(file).resolver_file(db));
    let first = match alias.asname {
        Some(_) => &alias.name,
        None => alias.name.split('.').next()?,
    };
    let mut name = ModuleName::new(first)?;
    let mut module = resolve_module(db, importing, &name)?;
    while let Some((next, others)) = rest.split_first() {
        name.extend(&ModuleName::new(next)?);
        let Some(inner) = resolve_module(db, importing, &name) else {
            break;
        };
        (module, rest) = (inner, others);
    }
    (!rest.is_empty()).then_some((module.file(db)?, rest.to_vec()))
}

/// What a part of a file says.
#[derive(Default)]
struct Said<'a> {
    names: Vec<Vec<Name>>,
    /// What is asked of whatever, and the functions, because one in a class has to be like that of the class above.
    members: Vec<Name>,
    imports: Vec<&'a StmtImportFrom>,
}

impl<'a> Said<'a> {
    /// What others see of a function.
    fn function(&mut self, function: &'a StmtFunctionDef) {
        for decorator in &function.decorator_list {
            self.visit_decorator(decorator);
        }
        self.visit_parameters(&function.parameters);
        if let Some(returns) = &function.returns {
            self.visit_annotation(returns);
        }
    }

    /// What others see of a class before they ask for a member.
    fn class(&mut self, class: &'a StmtClassDef) {
        for decorator in &class.decorator_list {
            self.visit_decorator(decorator);
        }
        if let Some(arguments) = &class.arguments {
            self.visit_arguments(arguments);
        }
    }

    /// The members of a class that somebody asks for.
    fn body(&mut self, body: &'a [Stmt], is_asked: &dyn Fn(&Name) -> bool) {
        let is_one = |target: &Expr| matches!(target, Expr::Name(name) if is_asked(&name.id));
        for statement in body {
            match statement {
                Stmt::FunctionDef(one) if is_asked(&one.name.id) => self.function(one),
                Stmt::AnnAssign(one) if is_one(&one.target) => {
                    self.visit_annotation(&one.annotation);
                }
                Stmt::Assign(one) if one.targets.iter().any(is_one) => self.visit_expr(&one.value),
                Stmt::If(one) => {
                    self.body(&one.body, is_asked);
                    for clause in &one.elif_else_clauses {
                        self.body(&clause.body, is_asked);
                    }
                }
                _ => {}
            }
        }
    }
}

impl<'a> Visitor<'a> for Said<'a> {
    fn visit_stmt(&mut self, statement: &'a Stmt) {
        match statement {
            Stmt::ImportFrom(import) => self.imports.push(import),
            Stmt::FunctionDef(function) => self.members.push(function.name.id.clone()),
            _ => {}
        }
        walk_stmt(self, statement);
    }

    fn visit_expr(&mut self, expression: &'a Expr) {
        let mut dotted = Vec::new();
        let mut first = expression;
        while let Expr::Attribute(attribute) = first {
            dotted.push(attribute.attr.id.clone());
            first = &attribute.value;
        }
        self.members.extend(dotted.iter().cloned());
        if let Expr::Name(name) = first {
            dotted.push(name.id.clone());
            dotted.reverse();
            self.names.push(dotted);
        } else {
            walk_expr(self, first);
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
