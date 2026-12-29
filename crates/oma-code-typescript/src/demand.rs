//! What a project still needs whose files come only when its checker asks for them, see [`crate::late`].
//!
//! Those that came are there from the beginning the next time, each at its turn. When no other one comes, the checker has
//! seen all files that it wants, in the right order. It only does not know what packages declare for everyone, because
//! nobody asks for such a file by its path. But the checker says what it does not find, and what does not fit. Then, or when a
//! place has no answer yet, somebody looks at all of these files that the whole project has. Mostly none of them helps.
//!
//! What a file adds to others is lost when it comes late. So at first more can be missing than at the end, and a file too many
//! comes for that. The whole project has it as well.

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::Arc;

use oma_code_core::{Context, Language, Word};
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};

use crate::config::Configs;
use crate::disk::{Disk, bare, folder, join};
use crate::engine::Failure;
use crate::graph::{Graph, Part, fits, is_module, modules_in};
use crate::own::package;
use crate::program::{Came, Checker, Project};
use crate::reach::Tour;
use crate::statements::{Reader, Token};
use crate::ways::Ways;

/// When a project still needs something after so many looks at it, all of it is loaded.
const MOST_LOOKS: usize = 6;

/// What a look at a project has shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Met {
    /// It has all that its checker wants. So it says the same as the whole project.
    All,
    /// It has more files now, and has to be loaded again.
    More,
    /// Only the whole project can answer.
    Never,
}

/// All for which the checkers of a project have asked, one after the other.
pub struct Demand<'q> {
    context: &'q Context,
    disk: &'q Disk<'q>,
    configs: &'q Configs<'q>,
    ways: &'q Ways<'q>,
    graph: &'q Graph<'q>,
    came: Vec<Came>,
    /// The files of packages that declare something for everyone in the whole project, once somebody has looked for them.
    everyone: Option<Vec<Came>>,
    looks: usize,
}

impl<'q> Demand<'q> {
    pub fn new(
        context: &'q Context,
        disk: &'q Disk<'q>,
        configs: &'q Configs<'q>,
        ways: &'q Ways<'q>,
        graph: &'q Graph<'q>,
    ) -> Self {
        Self {
            context,
            disk,
            configs,
            ways,
            graph,
            came: Vec::new(),
            everyone: None,
            looks: 0,
        }
    }

    /// Gives a project the files that its checker wants, and those that say what it has not found. `more`: others that the
    /// question needs. `is_open`: a place has no answer yet.
    ///
    /// # Errors
    /// The question is over, or the compiler fails.
    pub fn meet(
        &mut self,
        project: &mut Project,
        checker: Checker,
        more: Vec<Came>,
        is_open: bool,
    ) -> Result<Met, Failure> {
        self.looks += 1;
        if !checker.keeps_order() {
            return Ok(Met::Never);
        }
        let came = checker.find(|| checker.came())?;
        let came = came.map_err(Failure::Unexpected)?;
        if checker.wants_scripts() {
            return Ok(Met::Never);
        }
        // One that the compiler does not load from the beginning comes again and again. Then the whole project has to answer.
        let has_come = checker.has_come();
        let mut is_new = self.add(came) || has_come;
        is_new |= self.add(more);
        let saying = self.saying(project, checker, is_open)?;
        is_new |= self.add(saying);
        if !is_new {
            return Ok(Met::All);
        }
        let is_on_demand = checker.is_on_demand();
        if is_on_demand && self.looks == MOST_LOOKS {
            return Ok(Met::Never);
        }
        self.graph.bring(project, &self.came, !is_on_demand)?;
        Ok(Met::More)
    }

    /// Notes files that came, and who has asked for them. Is there anything that nobody knew?
    fn add(&mut self, files: Vec<Came>) -> bool {
        let numbers = self.came.iter().map(|one| one.key.clone()).zip(0..);
        let mut numbers: HashMap<_, usize> = numbers.collect();
        let mut is_new = false;
        for mut one in files {
            if let Some(number) = numbers.get(&one.key) {
                let by = &mut self.came[*number].by;
                one.by.retain(|new| by.iter().all(|by| by.key != new.key));
                is_new |= !one.by.is_empty();
                by.append(&mut one.by);
            } else {
                is_new = true;
                numbers.insert(one.key.clone(), self.came.len());
                self.came.push(one);
            }
        }
        is_new
    }

    /// The files of packages that say something for everyone, as far as this checker needs them: they declare what it has not
    /// found. And when something does not fit or is open, they add to what is there.
    fn saying(
        &mut self,
        project: &Project,
        checker: Checker,
        is_open: bool,
    ) -> Result<Vec<Came>, Failure> {
        if !checker.is_on_demand() {
            return Ok(Vec::new());
        }
        let messages = checker.find(|| checker.messages())?;
        let messages = messages.map_err(Failure::Unexpected)?;
        let mut missing = BTreeSet::new();
        let (mut names, mut members) = (HashSet::default(), HashSet::default());
        let mut is_vague = is_open;
        for (text, words) in &messages {
            is_vague |= UNFIT.iter().any(|unfit| text.contains(unfit));
            match Missing::of(text, words) {
                Some(Missing::Module(path)) => {
                    missing.insert(path);
                }
                Some(Missing::Name(name)) => {
                    names.insert(name);
                }
                Some(Missing::Member(name)) => {
                    members.insert(name);
                }
                None => {}
            }
        }
        if !is_vague && missing.is_empty() && names.is_empty() && members.is_empty() {
            return Ok(Vec::new());
        }
        let loaded = checker.find(|| checker.names())?;
        let loaded = loaded.map_err(Failure::Unexpected)?.into_iter();
        let loaded: HashSet<_> = loaded.collect();
        let everyone = match self.everyone.take() {
            Some(everyone) => everyone,
            None => self.for_everyone(project, checker, &loaded)?,
        };
        let mut found = Vec::new();
        let parts = self.ways.parts().borrow();
        for one in everyone.iter().filter(|one| !loaded.contains(&one.full)) {
            let text = self.context.read_outside(Path::new(&one.full))?;
            let text = text.as_str();
            let part = parts.get(&one.full).cloned();
            let part = part.unwrap_or_else(|| Arc::new(Part::new(&one.full, text)));
            let has_library = |name: &str| {
                let file = format!("/lib.{}.d.ts", name.to_lowercase());
                loaded.iter().any(|loaded| loaded.ends_with(&file))
            };
            let is_missing = |module: &String| missing.iter().any(|path| fits(module, path));
            let needs_types = is_vague || !names.is_empty() || !members.is_empty();
            let declared = global_names(&one.full, text);
            let mut is_wanted = part.describes.iter().any(is_missing)
                || declared.iter().any(|name| names.contains(*name))
                || needs_types && part.libraries(text).any(|name| !has_library(name));
            if !is_wanted && (is_vague || declares(text, &members)) {
                let modules = &part.describes;
                is_wanted = adds(checker, &loaded, &one.full, text, &declared, modules)?;
            }
            if is_wanted {
                found.push(one.clone());
            }
        }
        self.everyone = Some(everyone);
        Ok(found)
    }

    /// The files of packages that declare something for everyone in the whole project, and that this one does not have. The whole
    /// project has them, because the compiler comes to them from the same files when it follows all imports.
    fn for_everyone(
        &self,
        project: &Project,
        checker: Checker,
        loaded: &HashSet<String>,
    ) -> Result<Vec<Came>, Failure> {
        let is_wanted =
            |part: &Part, file: &str, _: &str| part.for_everyone && !loaded.contains(file);
        let brought = project.brought.values().flatten();
        let brought: HashSet<_> = brought.map(|file| checker.key(file)).collect();
        // The compiler has followed the imports of the packages with which it began, but not of those that came later.
        let is_followed = |file: &str| {
            let key = checker.key(file);
            checker.files_before(&key).is_some() && !brought.contains(&key)
        };
        let imports = self.graph.foreign_behind(project)?;
        let config = project.config.as_deref();
        let config = config.map(|config| self.configs.read(config));
        let tour = Tour::new(self.context, self.disk, self.ways, config);
        let found = tour.first(self.graph, &imports, is_followed, is_wanted)?;
        let found = found.into_iter();
        Ok(found.map(|(file, by)| checker.led(file, by)).collect())
    }
}

/// Does a file of a package add something to what is there already: to a type that everyone knows, or to a module? It can also
/// describe one that has files, and then it counts in their place. The compiler does not say that this is missing.
/// `names`: what the file declares for everyone. `modules`: those that it describes.
fn adds(
    checker: Checker,
    loaded: &HashSet<String>,
    file: &str,
    text: &str,
    names: &[&str],
    modules: &[String],
) -> Result<bool, Failure> {
    if modules_in(text).any(|path| has_module(loaded, file, path)) {
        return Ok(true);
    }
    let knows = checker.find(|| checker.knows_any(names, modules))?;
    knows.map_err(Failure::Unexpected)
}

/// The names that a file declares for everyone: outside of everything in a script, in `declare global`, and the one that a
/// module has with `export as namespace Shop`.
fn global_names<'t>(path: &str, text: &'t str) -> Vec<&'t str> {
    use Token::{Sign, Word as Name};
    const WORDS: [&str; 11] = [
        "interface",
        "type",
        "class",
        "enum",
        "namespace",
        "module",
        "function",
        "const",
        "let",
        "var",
        "import",
    ];
    let is_script = !is_module(path, text);
    let mut names = Vec::new();
    // How deep the names stand in `declare global {`.
    let (mut depth, mut global) = (0_u32, None);
    let mut read = Reader { text, at: 0 };
    let mut before = Token::End;
    loop {
        let token = read.token();
        match token {
            Token::End => return names,
            Sign('{') => {
                depth += 1;
                if before == Name("global") {
                    global = Some(depth);
                }
            }
            Sign('}') => {
                global = global.filter(|global| *global != depth);
                depth = depth.saturating_sub(1);
            }
            Name(word) if WORDS.contains(&word) => {
                let counts = match global {
                    Some(global) => global == depth,
                    None => depth == 0 && (is_script || before == Name("as")),
                };
                // `const enum Size {`
                if counts
                    && let Name(name) = read.clone().token()
                    && name != "enum"
                {
                    names.push(name);
                }
            }
            _ => {}
        }
        before = token;
    }
}

/// Is a module there to which this file adds something? Of a package any file counts.
fn has_module(loaded: &HashSet<String>, file: &str, path: &str) -> bool {
    let mut loaded = loaded.iter();
    if path.starts_with('.') {
        let near = join(folder(file).unwrap_or_default(), bare(path));
        let rest = |file: &String| file.strip_prefix(&near).map(str::to_owned);
        return loaded.any(|file| rest(file).is_some_and(|rest| rest.starts_with(['.', '/'])));
    }
    let name = package(path);
    let types = name.trim_start_matches('@').replace('/', "__");
    let folders = [
        format!("/node_modules/{name}/"),
        format!("/node_modules/@types/{types}/"),
    ];
    loaded.any(|file| folders.iter().any(|folder| file.contains(folder)))
}

/// How the compiler says that something does not fit. A package can add what makes it fit, like one more form of a function or one
/// more key of an object.
const UNFIT: [&str; 8] = [
    "is not assignable to",
    "does not satisfy the",
    "No overload matches this call",
    "This expression is not callable",
    "This expression is not constructable",
    "Expected {0}",
    "cannot be used to index type",
    "is missing the following properties from type",
];

/// How the compiler says that nobody declares a name, or not as what it is used for: in a package it can also be that.
const NO_NAME: [&str; 8] = [
    "Cannot find name '{0}'",
    "Cannot find namespace '{0}'",
    "Cannot find global type '{0}'",
    "Cannot find global value '{0}'",
    "Cannot use namespace '{0}'",
    "'{0}' only refers to a type",
    "'{0}' refers to a value",
    "because '{0}' is a type, but not a namespace",
];

/// The same when a type or a module does not have it.
const NO_MEMBER: [&str; 6] = [
    "Property '{0}' does not exist on type",
    "Property '{0}' is missing in type",
    "'{0}' does not exist in type",
    "'{0}' does not exist on type",
    "has no exported member '{1}'",
    "has no exported member named '{1}'",
];

/// The same about an import path.
const NO_MODULE: [&str; 4] = [
    "Cannot find module '{0}'",
    "Could not find a declaration file for module '{0}'",
    "side-effect import of '{0}'",
    "requires the module path '{0}'",
];

/// And about what belongs to a tag like `<cart>`.
const NO_TAGS: &str = "no interface 'JSX.{0}' exists";

/// What the compiler does not find.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Missing {
    /// Nobody says what this import path means.
    Module(String),
    /// Nobody declares this name for everyone.
    Name(String),
    /// A type, a module or a namespace does not have it.
    Member(String),
}

impl Missing {
    /// What a message says is not there. `args`: the words that belong into its text, at `{0}` and `{1}`.
    pub fn of(text: &str, args: &[String]) -> Option<Self> {
        let find = |all: &[&str]| {
            let words = all.iter().find(|words| text.contains(**words))?;
            args.get(usize::from(words.contains("{1}"))).cloned()
        };
        if text.contains(NO_TAGS) {
            return Some(Self::Name("JSX".to_owned()));
        }
        if let Some(path) = find(&NO_MODULE) {
            return Some(Self::Module(path));
        }
        if let Some(name) = find(&NO_NAME) {
            return Some(Self::Name(name));
        }
        // `Module '"./cart"' has no exported member 'total'.` No package adds something to a file here.
        let mut near = ["\"./", "\"../"].iter();
        let is_near =
            text.contains("has no exported member") && near.any(|begin| args[0].starts_with(begin));
        find(&NO_MEMBER).filter(|_| !is_near).map(Self::Member)
    }
}

/// So many names are looked for one after the other. For more of them it is faster to look at each word of a text.
const FEW: usize = 40;

/// Can this text declare something with one of these names? Where it only uses one, it looks different: `cart: Total;`.
fn declares(text: &str, names: &HashSet<String>) -> bool {
    use Token::{Sign, Text, Word as Name};
    let mut words = names
        .iter()
        .map(|name| Word::new(name, Language::TypeScript));
    if names.len() <= FEW && !words.any(|word| word.is_in(text)) {
        return false;
    }
    let mut read = Reader { text, at: 0 };
    let mut before = Token::End;
    loop {
        let token = read.token();
        match token {
            Token::End => return false,
            // It is a key, or a type is made of it: `Record<"total", number>`.
            Text(text) if names.contains(text) => return true,
            Name(word) if names.contains(word) => {
                let is_part = before == Sign('.');
                let is_used = is_part
                    || matches!(before, Sign(':' | '|' | '&' | '<' | '=' | '>'))
                    || matches!(before, Name("extends" | "implements" | "typeof" | "keyof"));
                let is_declared = match read.clone().token() {
                    Sign(':' | '?' | '(') => true,
                    // `namespace Shop.Cart {`
                    Sign('{') => is_part,
                    _ => false,
                };
                if is_declared || !is_used {
                    return true;
                }
            }
            _ => {}
        }
        before = token;
    }
}

#[cfg(test)]
pub mod tests;
