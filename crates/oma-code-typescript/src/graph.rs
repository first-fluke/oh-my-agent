//! Who imports whom, read from the texts of all files in one pass.
//!
//! The graph decides which files are looked at. So it may have an edge too many, which costs time, but none
//! too few. An import path that leads to no known file is therefore taken to mean every file with such a
//! name: it can come from the settings of a bundler, or lead through folders that a build puts together.
//! And where it certainly leads into the repository, but nothing is there, it can bring in anything of that
//! package: somebody has moved or renamed a file, or a build makes it and Git ignores it.
//!
//! Files like `cart.vue` are part of it, too. They use what TypeScript declares, and only the compiler of
//! their framework can say what a name in them means.

use std::cell::{OnceCell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;
use std::sync::{Arc, OnceLock};

use memchr::memmem::{self, Finder};
use memchr::{memchr_iter, memchr2_iter, memchr3_iter};
use oma_code_core::{
    Answer, Context, Language, Open, ProjectPath, Refusal, SourceText, Word, both, parallel,
};
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};

use crate::config::{Built, Config, Configs};
use crate::disk::{
    Disk, bare, folder, is_below, is_declaration, is_in_output, is_installed, join, name,
};
use crate::engine::{Parsed, tried};
use crate::mixed::other_names;
use crate::own::{Own, is_output, package, without_file_ending};
use crate::parts;
use crate::statements::{Comments, Reader, Token, in_name, line_end};
use crate::tree::Tree;

mod climb;
mod inside;
mod loaders;
mod made;
mod page;
mod paths;
mod routes;
mod sure;

use climb::{Above, Around, Climb, Guesses};
use inside::{Abroad, Census, Listing, Orders, Projects, Runs, Shared};
pub use inside::{Ambient, Foreign, Rivals, can_count};
use made::Sources;
use page::Page;
use paths::{Importers, Keys, Paths, add};
use routes::Routes;

/// No import path is longer.
const LONGEST: usize = 300;

/// Files of frameworks that have code in them.
const MIXED: [&str; 4] = ["astro", "mdx", "svelte", "vue"];

/// What a pass over the files found.
pub struct Scanned {
    name: Option<String>,
    /// See [`Sought::tools`].
    tools: bool,
    files: Vec<(ProjectPath, Seen)>,
    open: Vec<Open>,
}

impl Scanned {
    /// Include the old path in module resolution so its importers can still be found.
    pub fn add_gone(&mut self, path: &ProjectPath, text: &str) {
        if let Err(at) = self.files.binary_search_by(|(file, _)| file.cmp(path)) {
            let sought = Sought {
                tools: self.tools,
                ..Sought::new(self.name.as_deref())
            };
            let seen = Seen::new(path, text, &sought);
            self.files.insert(at, (path.clone(), seen));
        }
    }
}

struct Seen {
    /// How long its text is.
    length: usize,
    /// In the order in which the compiler follows them. With each comes whether it brings in names.
    imports: Vec<(Written, Sort, bool)>,
    /// What else looks like an import path. Some tool can take it for one, but not the compiler.
    texts: Vec<(Written, Sort)>,
    /// Where the paths of the sort [`Noted`](Sort::Noted) begin.
    noted: Vec<usize>,
    /// What it describes with `declare module "name"`. Who imports that has this file, too.
    describes: Vec<Written>,
    /// It has the name that the scan looked for.
    named: bool,
    /// It says which elements like `<div>` there are.
    elements: bool,
    /// It declares something for files that do not import it.
    for_everyone: bool,
    /// The names of what it declares then, see [`Graph::adding_to`].
    declares: Vec<String>,
    /// One of these can say what another file's type is made from: `interface Row extends Cart {}`.
    extends: bool,
    /// See [`tags_from`].
    tags_from: Option<String>,
    /// It holds in its project without an import.
    ambient: bool,
    /// It is a page through which no type gets, see [`Page::is_open`].
    is_closed: bool,
    /// It has a template in it, or the values of a `host` object.
    has_template: bool,
    /// It says in which file a template is.
    leads_to_template: bool,
    /// It declares a component or a directive.
    is_component: bool,
    /// See [`routes::takes`].
    takes_data: bool,
}

/// What can a text be that looks like an import path?
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Sort {
    /// Punctuation or an unqualified string. It can still name an exact module.
    Literal,
    /// Any text in quotation marks: `text/html`, or what a tool gets to read. It counts only where a file is.
    Quoted,
    /// Some tool can take it for one, but not the compiler.
    Text,
    /// It stands where an import has it, in a line that begins like a comment. But something in front of it can have
    /// ended that, see [`Comments::before`].
    Noted,
    /// It stands where an import has it. But all of that can be part of a longer text or of a comment.
    Likely,
    Import,
}

/// An import path as it stands in a file.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Written {
    /// A relative one, already joined with the folder of the file.
    Relative(String),
    Other(String),
    /// The package in `/// <reference types="node" />`.
    Types(String),
    /// Nobody writes this one. The compiler adds it to files with tags in projects that say so, see
    /// [`Config::runtime`](crate::config::Config::runtime).
    Runtime(String),
}

impl Written {
    fn new(spec: &str, file: &ProjectPath) -> Self {
        match spec.starts_with('.') {
            true => {
                let folder = folder(file.as_str()).unwrap_or_default();
                Self::Relative(key(&join(folder, spec)))
            }
            false => Self::Other(spec.trim_end_matches('/').to_owned()),
        }
    }

    fn text(&self) -> &str {
        match self {
            Self::Relative(text) | Self::Other(text) | Self::Types(text) | Self::Runtime(text) => {
                text
            }
        }
    }

    /// One without a dot in front that is no pattern.
    fn free(&self) -> Option<&str> {
        match self {
            Self::Other(spec) if !spec.contains('*') => Some(spec),
            _ => None,
        }
    }

    /// A glob names files by their full names, including the extension.
    fn pattern(spec: &str, file: &ProjectPath) -> Self {
        match spec.starts_with('.') {
            true => Self::Relative(join(folder(file.as_str()).unwrap_or_default(), spec)),
            false => Self::new(spec, file),
        }
    }
}

/// What the scan looks for in each file.
struct Sought<'n> {
    /// Whatever some tool can take for an import path. No compiler follows it.
    tools: bool,
    called: Option<&'n str>,
    name: Option<Word<'n>>,
    /// The type of all elements that a tag can name.
    elements: Word<'n>,
    template: Finder<'static>,
    leading: Finder<'static>,
}

/// What the words of Angular say about a file.
#[derive(Default)]
struct Said {
    /// It declares a component or a directive in the usual way.
    is_angular: bool,
    has_inputs: bool,
    imports_angular: bool,
}

impl Said {
    fn new(text: &str) -> Self {
        let mut said = Self::default();
        // One pass for all of them. Every file is read, and hardly one has any of them.
        for at in memchr_iter(b'@', text.as_bytes()) {
            let rest = &text.as_bytes()[at + 1..];
            let is = |word: &[u8]| rest.starts_with(word);
            said.is_angular |= is(b"Component(") || is(b"Directive(");
            said.has_inputs |= is(b"Input(") || is(b"Output(");
            said.imports_angular |= is(b"angular/core");
        }
        said
    }
}

impl<'n> Sought<'n> {
    fn new(name: Option<&'n str>) -> Self {
        let word = |name| Word::new(name, Language::TypeScript);
        Self {
            tools: true,
            called: name,
            name: name.map(word),
            elements: word("IntrinsicElements"),
            template: Finder::new("template"),
            leading: Finder::new("templateUrl"),
        }
    }

    /// Has a file the name, in whatever way it writes it?
    fn is_in(&self, path: &ProjectPath, text: &str) -> bool {
        let called = self.called.into_iter();
        let mut others = called.flat_map(|name| other_names(path, name));
        self.name.as_ref().is_some_and(|word| word.is_in(text))
            || others.any(|other| text.contains(&other))
    }
}

impl Seen {
    fn new(path: &ProjectPath, text: &str, sought: &Sought) -> Self {
        // The compiler begins with the tags, goes on with all statements, and ends with calls.
        let (mut imports, mut calls, mut texts) = (Vec::new(), Vec::new(), Vec::new());
        let mut noted = Vec::new();
        let tags: Vec<_> = referred(text).collect();
        for told in tags.iter().flat_map(|tag| told(tag)) {
            let written = match told {
                Told::File(there) => Written::new(&format!("./{there}"), path),
                Told::Types(name) => Written::Types(name.to_owned()),
            };
            imports.push((written, Sort::Import, false));
        }
        // First the files, then the packages.
        imports.sort_by_key(|(written, ..)| matches!(written, Written::Types(_)));
        let mut describes = Vec::new();
        let mut before = Before::new(path.as_str(), text);
        let page = (path.extension() == Some("mdx")).then(|| Page::new(text));
        let is_shown = |spec: &str| {
            let at = spec.as_ptr().addr() - text.as_ptr().addr();
            page.as_ref().is_some_and(|page| page.is_shown(at))
        };
        let other = |rest| sought.tools.then(|| path_until_mark(rest)).flatten();
        for (spec, front) in in_marks(text, other) {
            // An example imports nothing.
            if is_shown(spec) {
                continue;
            }
            if front == Front::Module {
                describes.push(Written::new(spec, path));
            }
            // `declare module "./cart"` does not import it, but it is about this file. The config can give it any name.
            // A name with a `*` is about no file: `declare module "*.svg"`.
            if front != Front::Module || looks_like_path(spec) || !spec.contains('*') {
                let sort = match is_mixed(path) {
                    true if front.is_import() => Some(Sort::Import),
                    true if front == Front::Module => Some(Sort::Text),
                    true => Some(Sort::Quoted),
                    false => before.sort(spec, front),
                };
                // `{ /* none */ "./cart": 1 }`
                let sort = sort.filter(|sort| sought.tools || *sort != Sort::Quoted);
                let has_names = front.is_import() && front != Front::Alone;
                if sort == Some(Sort::Noted) {
                    noted.push(spec.as_ptr().addr() - text.as_ptr().addr());
                }
                if let Some(sort) = sort {
                    let sort = if sort == Sort::Quoted && !loaders::is_path(text, spec) {
                        Sort::Literal
                    } else {
                        sort
                    };
                    match (sort, front) {
                        (Sort::Quoted, _) => texts.push((Written::pattern(spec, path), sort)),
                        (Sort::Literal | Sort::Text, _) => {
                            texts.push((Written::new(spec, path), sort))
                        }
                        (_, Front::Import | Front::Alone) => {
                            imports.push((Written::new(spec, path), sort, has_names));
                        }
                        _ => calls.push((Written::new(spec, path), sort, has_names)),
                    }
                    // In other marks `import("./${name}")` is a part of a text that has code in it.
                    let before = &text[..spec.as_ptr().addr() - text.as_ptr().addr()];
                    let is_computed = sought.tools && front.is_import() && before.ends_with('`');
                    if let Some(spec) = loaders::computed(spec).filter(|_| is_computed) {
                        texts.push((Written::pattern(&spec, path), Sort::Quoted));
                    }
                }
            }
        }
        imports.append(&mut calls);
        let for_everyone =
            !is_mixed(path) && (!describes.is_empty() || is_for_everyone(path.as_str(), text));
        let is_own = !is_mixed(path) && !is_declaration(path.as_str());
        let said = match is_own {
            true => Said::new(text),
            false => Said::default(),
        };
        let says_template = is_own && sought.template.find(text.as_bytes()).is_some();
        let is_component = said.is_angular
            || said.has_inputs
            || (said.imports_angular
                && (text.contains("input(")
                    || text.contains("input.required(")
                    || text.contains("output(")
                    || text.contains("model(")));
        Self {
            length: text.len(),
            imports,
            texts,
            noted,
            describes,
            named: sought.is_in(path, text),
            elements: is_declared(&sought.elements, text),
            declares: match for_everyone && !is_script(path.as_str()) {
                true => declared(text),
                false => Vec::new(),
            },
            extends: for_everyone && text.contains("extends"),
            tags_from: tags_from(text).map(str::to_owned),
            for_everyone,
            ambient: for_everyone || has_only_declarations(path.as_str()) || !tags.is_empty(),
            is_closed: page.is_some_and(|page| !page.is_open()),
            has_template: says_template || said.is_angular && text.contains("host"),
            leads_to_template: says_template && sought.leading.find(text.as_bytes()).is_some(),
            is_component,
            takes_data: routes::takes(path, text),
        }
    }
}

/// Reads all files of the language once, and those that mix it with something else. `name` is the one that
/// the question is about, as far as it is known already.
///
/// # Errors
/// The question is over.
pub fn scan(context: &Context, name: Option<&str>) -> Result<Scanned, Refusal> {
    scan_for(context, &Sought::new(name))
}

/// The same where only the compiler counts. What a bundler or a test tool can take for an import path is left out. In a large
/// repository that is about every third path.
///
/// # Errors
/// The question is over.
pub fn scan_imports(context: &Context) -> Result<Scanned, Refusal> {
    let sought = Sought {
        tools: false,
        ..Sought::new(None)
    };
    scan_for(context, &sought)
}

fn scan_for(context: &Context, sought: &Sought) -> Result<Scanned, Refusal> {
    let look = |path: &ProjectPath, text: &SourceText| Some(Seen::new(path, text.as_str(), sought));
    // Whoever follows the symbol reads the files that have its name, and hardly any others.
    let found = each(context, look, |seen: &Seen| seen.named)?;
    // Mixed files now take part in the same ordered pass.
    let (files, open) = parts(found);
    Ok(Scanned {
        name: sought.called.map(str::to_owned),
        tools: sought.tools,
        files,
        open,
    })
}

/// What `look` finds in source files and in files of frameworks. `keeps` selects the texts to save
/// for later reads, independently of which findings are returned.
///
/// # Errors
/// The question is over.
pub fn each<T: Send>(
    context: &Context,
    look: impl Fn(&ProjectPath, &SourceText) -> Option<T> + Sync,
    keeps: impl Fn(&T) -> bool + Sync,
) -> Answer<Vec<(ProjectPath, T)>> {
    context.files()?.and_then(|mut files| {
        files.retain(is_source);
        context.scan_files(files, look, keeps)
    })
}

fn is_source(path: &ProjectPath) -> bool {
    Language::TypeScript.has(path) || is_mixed(path)
}

/// Is this a file of a framework, with code in it that only the compiler of the framework understands?
pub fn is_mixed(path: &ProjectPath) -> bool {
    path.extension().is_some_and(|end| MIXED.contains(&end))
}

/// A file on its way into the graph.
struct File {
    path: ProjectPath,
    seen: Seen,
    /// What it imports, by the numbers of the paths, see [`Paths`].
    imports: Vec<(usize, Sort, bool)>,
}

impl File {
    fn new(path: ProjectPath, mut seen: Seen, paths: &mut Paths) -> Self {
        let imports = std::mem::take(&mut seen.imports).into_iter();
        let imports = imports.map(|(written, sort, has_names)| {
            let number = paths.number(written);
            (number, sort, has_names)
        });
        let imports = imports.collect();
        Self {
            path,
            seen,
            imports,
        }
    }
}

/// The files of one folder that belong to the same projects.
#[derive(Debug, Clone, Copy)]
struct Group {
    number: usize,
    /// The number of these projects.
    projects: usize,
}

/// The groups of the files that somebody has asked about.
#[derive(Default)]
struct Groups {
    by_file: HashMap<usize, Group>,
    known: HashMap<(ProjectPath, usize), usize>,
    projects: HashMap<Rc<[Rc<str>]>, usize>,
}

impl Groups {
    /// The group of a file. `number`: that of the file.
    fn of(&mut self, number: usize, file: &ProjectPath, configs: &Configs) -> Group {
        *self.by_file.entry(number).or_insert_with(|| {
            let new = self.projects.len();
            let projects = self.projects.entry(configs.projects_of(file));
            let projects = *projects.or_insert(new);
            let new = self.known.len();
            let number = *self.known.entry((file.folder(), projects)).or_insert(new);
            Group { number, projects }
        })
    }
}

/// The importers of one file.
type Near = Rc<[(usize, Edge)]>;

/// What is known about an importer? With each comes whether the compiler can take it for one.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Edge {
    sure: Option<bool>,
    /// The same as long as the import stands in the code, see [`Graph::has_noted`].
    noted: Option<bool>,
}

impl Edge {
    fn join(self, other: Self) -> Self {
        let any = |one: Option<bool>, other: Option<bool>| match (one, other) {
            (Some(one), Some(other)) => Some(one || other),
            (one, other) => one.or(other),
        };
        Self {
            sure: any(self.sure, other.sure),
            noted: any(self.noted, other.noted),
        }
    }
}

/// What an import path means in the files of one folder that belong to the same projects.
struct Meant {
    /// See [`Configs::projects_of`]; none for a relative path.
    projects: Rc<[Rc<str>]>,
    keys: Vec<String>,
    /// See [`Graph::lost`].
    lost: Vec<String>,
    /// See [`Graph::missed`].
    missed: Vec<String>,
}

/// The same by import path. Hardly a folder has files of several projects.
type ByPath = HashMap<String, Vec<Rc<Meant>>>;

/// How can an import path name a file?
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Form {
    /// `./cart` for `cart.ts`, and `./theme.css` for `theme.d.css.ts`.
    File,
    /// `./cart` for `cart/index.ts`.
    Index,
    /// `./cart` for `cart.ios.ts`. That needs `moduleSuffixes` in the config.
    Part,
}

/// The files that an import path can name.
#[derive(Debug, Default)]
struct Named {
    /// Is one of them source? Git ignores all others: scripts and declarations that were made from something else.
    is_written: bool,
    files: Vec<(Form, usize)>,
    /// The number of the relative import path that says the same, if anybody writes it. The files with it have a list by
    /// that already, see [`Graph::lists`].
    path: OnceLock<usize>,
}

/// What is where a relative import path leads? That is the same for all files that have it.
#[derive(Debug, Clone, Copy)]
struct Relative {
    /// Can it name one of the files?
    is_known: bool,
    /// See [`Graph::is_there`].
    is_there: bool,
}

/// Some modules, to ask whether an import path can mean one of them.
#[derive(Debug, Default)]
pub struct Modules {
    files: BTreeSet<ProjectPath>,
    keys: HashSet<String>,
}

impl Modules {
    pub fn files(&self) -> &BTreeSet<ProjectPath> {
        &self.files
    }
}

pub struct Graph<'q> {
    context: &'q Context,
    disk: &'q Disk<'q>,
    own: &'q Own<'q>,
    configs: &'q Configs<'q>,
    /// What an import path without a dot in front can mean, by `paths` or `typeRoots` of any config:
    /// patterns, and the paths from the root that they stand for.
    aliases: Aliases,
    /// The same of one config, once somebody has asked for it.
    own_aliases: RefCell<HashMap<Rc<str>, Rc<Aliases>>>,
    /// The same by what the configs say.
    shared_aliases: RefCell<HashMap<Rules, Rc<Aliases>>>,
    /// Has a config `moduleSuffixes`?
    has_suffixes: bool,
    /// All files, in the order of their paths. The number of a file is its place here.
    files: Vec<ProjectPath>,
    /// How long the text of each file is.
    lengths: Vec<usize>,
    paths: Paths,
    /// What the compiler can find with the imports of each file, by the number of the file, in the order in which it
    /// follows them.
    imports: Vec<Vec<(usize, Sort)>>,
    /// Those that a program has made and nobody has listed, see [`add_made`](Self::add_made).
    made: BTreeSet<ProjectPath>,
    /// All paths, without their endings, by which files can be imported.
    known: HashMap<String, Named>,
    /// What the files are called, without their folders and endings, once somebody has asked for it.
    names: OnceCell<HashSet<String>>,
    /// The other files, like `./logo.svg`, in lower case. The same holds for them.
    plain: OnceCell<HashSet<String>>,
    /// See [`folders`](Self::folders).
    folders: OnceCell<HashSet<String>>,
    /// The folders of the packages of this repository, in lower case.
    homes: HashSet<String>,
    /// What `declare module "*.svg"` fits: the text in front of the star, and behind it.
    patterns: BTreeSet<(String, String)>,
    /// The keys that a file has by what it describes.
    described: HashMap<ProjectPath, Vec<String>>,
    /// See [`passing`](Self::passing).
    passing: OnceCell<HashMap<ProjectPath, Vec<usize>>>,
    /// The files that say something about a package which is no part of the repository.
    adding: BTreeSet<ProjectPath>,
    /// See [`adds_blindly`](Self::adds_blindly).
    adding_blindly: BTreeSet<ProjectPath>,
    /// The files that speak for everyone, by the names of what they declare.
    declared: HashMap<String, Vec<ProjectPath>>,
    /// Those of them that can say what a type is made from, see [`adds_bases`](Self::adds_bases).
    extending: HashSet<ProjectPath>,
    /// Which files import what a key stands for, see [`keys_of`], and other lists of those that can have a file.
    importers: Keys,
    /// The lists of those that can have each file, by its number, once somebody has asked for them.
    aboves: Vec<OnceCell<Above>>,
    /// The same for all files of a folder.
    arounds: RefCell<HashMap<String, Rc<Around>>>,
    /// The same for a file, once somebody has asked for it.
    near: RefCell<HashMap<ProjectPath, Near>>,
    /// Those of these keys that nobody can resolve.
    guesses: Guesses,
    /// Where paths of the sort [`Noted`](Sort::Noted) begin, by the files.
    noted_in: HashMap<usize, Vec<usize>>,
    /// The files that somebody has asked about, see [`has_noted`](Self::has_noted).
    noted: RefCell<HashMap<usize, bool>>,
    /// Files that import a package with many declaration files behind its entry.
    large: OnceCell<Vec<usize>>,
    leads: RefCell<HashMap<String, Rc<Leads>>>,
    /// By folder, see [`meant`](Self::meant).
    meant: RefCell<HashMap<String, ByPath>>,
    /// How the compiler reads the files of a project, once somebody has asked for that project.
    orders: RefCell<Orders>,
    /// The same for all projects, once somebody has asked for many of them.
    census: RefCell<Option<Rc<Census>>>,
    /// Where import paths lead.
    shared: Shared,
    /// Those that lead out of the repository.
    abroad: Abroad,
    /// Where the files of each folder are in `files`, once somebody has asked for it.
    runs: OnceCell<Runs>,
    /// The files that a config lists, by its [`choice`](crate::config::Config::choice).
    listings: RefCell<HashMap<usize, Rc<Listing>>>,
    /// About how many files somebody has asked one by one before, whether these configs list them.
    asked: RefCell<HashMap<usize, usize>>,
    around: Projects<Rc<Ambient>>,
    /// The import paths that the compiler finds in a file, once somebody has doubted one.
    read: RefCell<HashMap<usize, Rc<[Written]>>>,
    /// What a build makes of which source, and others import it with a relative path.
    built: Sources,
    /// Files with an import path that only their config explains, while nobody can read all of the config, and
    /// the keys of all that such a path can mean.
    unsure: BTreeMap<ProjectPath, Vec<String>>,
    /// The lists of these files by such a key.
    unsure_lists: HashMap<String, usize>,
    /// See [`Sought::tools`].
    tools: bool,
    /// The name that was looked for, and the files that have it.
    name: Option<String>,
    named: BTreeSet<ProjectPath>,
    /// Does a file say which elements like `<div>` there are?
    has_elements: bool,
    /// The files with a template in them, or the values of a `host` object.
    templates: Vec<ProjectPath>,
    /// Those of them that say in which file a template is.
    leading: HashSet<ProjectPath>,
    /// The files that declare a component or a directive.
    components: Vec<ProjectPath>,
    for_everyone: BTreeSet<ProjectPath>,
    ambient: BTreeSet<ProjectPath>,
    /// Pages like `cart.mdx` through which no type gets.
    closed: HashSet<ProjectPath>,
    loaders: loaders::Loaders,
    /// Who gets something by the name of the file.
    routes: Routes,
    open: Vec<Open>,
}

impl<'q> Graph<'q> {
    pub fn new(
        context: &'q Context,
        disk: &'q Disk<'q>,
        own: &'q Own<'q>,
        configs: &'q Configs<'q>,
        scanned: Scanned,
    ) -> Self {
        Self::empty(context, disk, own, configs).finish(scanned)
    }

    /// While the texts are read, the list of files already says which names can import each file.
    pub fn prepare(
        context: &'q Context,
        disk: &'q Disk<'q>,
        own: &'q Own<'q>,
        configs: &'q Configs<'q>,
    ) -> impl FnOnce(Scanned) -> Self {
        let all = disk.files();
        let names = || {
            let (mut files, mut known) = (Vec::new(), HashMap::default());
            let sources = all.iter().filter(|file| is_source(file));
            let (made, is_ignored) = (BTreeSet::new(), |path: &_| context.is_ignored(path));
            index(&mut files, &mut known, sources, &made, is_ignored);
            (files, known)
        };
        // No config says anything about these names.
        let (names, mut graph) = both(names, || Self::empty(context, disk, own, configs));
        (graph.files, graph.known) = names;
        move |scanned| graph.finish(scanned)
    }

    fn empty(
        context: &'q Context,
        disk: &'q Disk<'q>,
        own: &'q Own<'q>,
        configs: &'q Configs<'q>,
    ) -> Self {
        let has_suffixes = |config| {
            let config = configs.read(config);
            config.options().contains_key("moduleSuffixes")
        };
        Self {
            context,
            disk,
            own,
            configs,
            aliases: Aliases::new(aliases(disk, configs), disk),
            own_aliases: RefCell::default(),
            shared_aliases: RefCell::default(),
            has_suffixes: configs.all().any(has_suffixes),
            unsure: BTreeMap::new(),
            unsure_lists: HashMap::default(),
            files: Vec::new(),
            lengths: Vec::new(),
            paths: Paths::default(),
            imports: Vec::new(),
            made: BTreeSet::new(),
            known: HashMap::default(),
            names: OnceCell::new(),
            plain: OnceCell::new(),
            folders: OnceCell::new(),
            homes: own.homes().map(|at| at.as_str().to_lowercase()).collect(),
            patterns: BTreeSet::new(),
            described: HashMap::default(),
            passing: OnceCell::new(),
            adding: BTreeSet::new(),
            adding_blindly: BTreeSet::new(),
            declared: HashMap::default(),
            extending: HashSet::default(),
            importers: Keys::default(),
            aboves: Vec::new(),
            arounds: RefCell::default(),
            near: RefCell::default(),
            guesses: Guesses::default(),
            noted: RefCell::default(),
            noted_in: HashMap::default(),
            large: OnceCell::new(),
            leads: RefCell::default(),
            meant: RefCell::default(),
            orders: RefCell::default(),
            census: RefCell::default(),
            shared: Shared::default(),
            abroad: Abroad::default(),
            runs: OnceCell::new(),
            listings: RefCell::default(),
            asked: RefCell::default(),
            around: Projects::default(),
            read: RefCell::default(),
            built: Sources::default(),
            tools: true,
            name: None,
            named: BTreeSet::new(),
            has_elements: false,
            templates: Vec::new(),
            leading: HashSet::default(),
            components: Vec::new(),
            for_everyone: BTreeSet::new(),
            ambient: BTreeSet::new(),
            closed: HashSet::default(),
            loaders: loaders::Loaders::default(),
            routes: Routes::default(),
            open: Vec::new(),
        }
    }

    fn finish(self, scanned: Scanned) -> Self {
        let Scanned {
            name,
            tools,
            files,
            open,
        } = scanned;
        let mut graph = self;
        graph.name = name;
        graph.tools = tools;
        graph.open = open;
        let (own, configs) = (graph.own, graph.configs);
        let mut paths = Paths::default();
        let files = files.into_iter();
        let files = files.map(|(path, seen)| File::new(path, seen, &mut paths));
        let mut files: Vec<_> = files.collect();
        graph.know(&files);
        graph.aliases.prepare(&paths, &graph.known, Batch::Imports);
        let mut relative = Vec::new();
        (graph.made, graph.built) = graph.add_made(&mut files, &mut paths, &mut relative);
        // Somebody has asked already, and nobody knew these files then.
        graph.meant.take();
        if !graph.made.is_empty() {
            graph.aliases.forget_files();
            graph.know(&files);
        }
        if !graph.made.is_empty() || !graph.built.is_empty() {
            relative.clear();
            graph.look_up(&paths, &mut relative);
        }
        // In most repositories nothing is missing from any config.
        let count = if configs.has_gaps() { files.len() } else { 0 };
        for (number, file) in files[..count].iter().enumerate() {
            let Some(keys) = graph.hidden_from(file, &paths) else {
                continue;
            };
            for key in &keys {
                let list = graph.unsure_lists.entry(key.clone());
                let list = *list.or_insert_with(|| graph.importers.add(Importers::new()));
                add(graph.importers.at_mut(list), number, Sort::Import);
            }
            graph.unsure.insert(file.path.clone(), keys);
        }
        graph.has_elements = files.iter().any(|file| file.seen.elements);
        let of = |is: fn(&Seen) -> bool| {
            let files = files.iter().filter(|file| is(&file.seen));
            files.map(|file| file.path.clone()).collect::<Vec<_>>()
        };
        graph.templates = of(|seen| seen.has_template);
        graph.leading = of(|seen| seen.leads_to_template).into_iter().collect();
        graph.components = of(|seen| seen.is_component);
        for file in &files {
            let patterns = file.seen.describes.iter();
            let patterns = patterns.filter_map(|module| match module {
                Written::Other(name) => name.split_once('*'),
                _ => None,
            });
            let patterns = patterns.map(|(begin, end)| (begin.to_owned(), end.to_lowercase()));
            graph.patterns.extend(patterns);
        }
        let runtimes = configs
            .all()
            .filter_map(|config| configs.read(config).runtime());
        let runtimes: BTreeSet<_> = runtimes.collect();
        let runtimes = runtimes.into_iter().map(|spec| {
            let added = paths.number(Written::Runtime(spec.clone()));
            (paths.number(Written::Other(spec)), added)
        });
        let runtimes: Vec<_> = runtimes.collect();
        let mut loaders = loaders::Loaders::default();
        for (number, file) in files.into_iter().enumerate() {
            let File {
                path,
                seen,
                mut imports,
            } = file;
            if seen.takes_data {
                graph.routes.add(number, path.folder().as_str());
            }
            if !seen.noted.is_empty() {
                graph.noted_in.insert(number, seen.noted);
            }
            if !seen.describes.is_empty() {
                let keys = seen.describes.iter().flat_map(|name| graph.keys(name));
                graph.described.insert(path.clone(), keys.collect());
                let is_package = |module: &Written| match module {
                    Written::Other(name) => own.is_elsewhere(name, &path),
                    _ => false,
                };
                if seen.describes.iter().any(is_package) {
                    graph.adding.insert(path.clone());
                }
                let is_blind = |module: &Written| match module {
                    Written::Other(name) => !name.contains('*') && graph.is_hidden(name, &path),
                    _ => false,
                };
                if seen.describes.iter().any(is_blind) {
                    graph.adding_blindly.insert(path.clone());
                }
            }
            let mut found = Vec::new();
            if let Some(from) = seen.tags_from {
                // Whatever the configs say about this counts less.
                let config = configs.of(&path).map(|config| configs.read(&config));
                let spec = config.unwrap_or_default().runtime_from(&from);
                let runtime = paths.number(Written::new(&spec, &path));
                imports.insert(0, (runtime, Sort::Import, false));
            } else if can_have_tags(&path) {
                for (spec, added) in &runtimes {
                    // Not every config adds it.
                    paths.add(*spec, number, Sort::Likely);
                    found.push((*added, Sort::Import));
                }
            }
            for (at, sort, has_names) in imports {
                paths.add(at, number, sort);
                let written = paths.at(at);
                // Nobody has looked up what came after all others.
                let place = relative.get(at).copied();
                if let Some(place) = place.unwrap_or_else(|| graph.relative(written)) {
                    if has_names && (!place.is_there || graph.built.is_more(&path, written)) {
                        for key in graph.lost(written, &path) {
                            add(graph.importers.list(key), number, sort);
                        }
                    }
                    if !place.is_known {
                        continue;
                    }
                }
                found.push((at, sort));
            }
            graph.imports.push(found);
            for (mut written, sort) in seen.texts {
                if sort == Sort::Quoted {
                    loaders.add(&graph, &written, number);
                    if let Written::Relative(path) = &mut written {
                        *path = key(path);
                    }
                }
                let at = paths.number(written);
                paths.add(at, number, sort);
            }
            for name in seen.declares {
                let files = graph.declared.entry(name).or_default();
                files.push(path.clone());
            }
            if seen.for_everyone {
                graph.for_everyone.insert(path.clone());
            }
            if seen.extends {
                graph.extending.insert(path.clone());
            }
            if seen.ambient {
                graph.ambient.insert(path.clone());
            }
            if seen.is_closed {
                graph.closed.insert(path.clone());
            }
            if seen.named {
                graph.named.insert(path);
            }
        }
        // Quoted paths and imports of generated files have now joined the original imports.
        graph.aliases.prepare(&paths, &graph.known, Batch::Lookups);
        graph.look_up(&paths, &mut relative);
        let is_done = graph.done(&paths, &relative);
        let mut groups = Groups::default();
        let mut elsewhere = vec![false; is_done.len()];
        for (at, (written, files)) in paths.all().enumerate() {
            if is_done[at] {
                continue;
            }
            let mut keys = graph.keys(written);
            match written {
                Written::Relative(path) => {
                    if let Some(route) = graph.route_at(path) {
                        for (file, _) in files {
                            graph.routes.add(*file, route);
                        }
                    }
                }
                // A file with the same name has nothing to do with what comes from elsewhere.
                Written::Types(name) if own.folder(package(name)).is_none() => {
                    keys.retain(|key| graph.known.contains_key(key));
                }
                Written::Other(spec) => {
                    elsewhere[at] = !keys.iter().any(|key| graph.known.contains_key(key));
                    if graph.can_be_missed(spec) {
                        // It is the same for all files of a group, and these come one after the other. In nearly all
                        // projects something is there, and then the folder does not matter.
                        let (mut last, mut there) = (None, HashMap::default());
                        for (file, sort) in files.iter().filter(|(_, sort)| *sort > Sort::Text) {
                            let importer = &graph.files[*file];
                            let Group { number, projects } = groups.of(*file, importer, configs);
                            if last.as_ref().is_none_or(|(at, _)| *at != number) {
                                let is_there = !spec.starts_with('#')
                                    && *there
                                        .entry(projects)
                                        .or_insert_with(|| !graph.is_missing(spec, importer));
                                let keys = match is_there {
                                    true => Vec::new(),
                                    false => graph.missed(written, importer),
                                };
                                last = Some((number, keys));
                            }
                            for key in last.iter().flat_map(|(_, keys)| keys) {
                                add(graph.importers.list(key.clone()), *file, *sort);
                            }
                        }
                    }
                }
                Written::Types(_) | Written::Runtime(_) => {}
            }
            graph.import(keys, files);
        }
        // What nobody writes is added where it is there.
        for (spec, added) in runtimes {
            elsewhere[added] |= elsewhere[spec];
        }
        for imports in &mut graph.imports {
            imports.retain(|(at, _)| !elsewhere[*at]);
        }
        graph.guesses = Guesses::new(&graph.importers);
        paths.move_to(&mut graph.importers);
        graph.paths = paths;
        loaders.move_to(&mut graph.importers);
        graph.loaders = loaders;
        graph.aboves.resize_with(graph.files.len(), OnceCell::new);
        graph
    }

    /// These files import something with these keys.
    fn import(&mut self, keys: Vec<String>, files: &Importers) {
        for key in keys {
            let is_guess = is_guess(&key);
            let files = files.iter();
            let files = files.filter(|(_, sort)| *sort > Sort::Quoted || !is_guess);
            let mut files = files.peekable();
            if files.peek().is_some() {
                self.importers.list(key).extend(files);
            }
        }
    }

    /// The files that these keys of an unsure import can mean.
    fn meant_by(&self, keys: &[String]) -> Vec<usize> {
        let meant = keys.iter().flat_map(|key| match is_whole(key) {
            true => {
                let runs = self.runs().of(key.trim_end_matches("/**"));
                runs.iter().cloned().flatten().collect()
            }
            false => {
                let named = self.known.get(key).into_iter();
                let files = named.flat_map(|named| &named.files);
                files.map(|(_, number)| *number).collect::<Vec<_>>()
            }
        });
        meant.collect()
    }

    /// The keys of all that a free import of this file can mean because a config is not there or cannot be read. Nothing
    /// when the configs say enough.
    fn hidden_from(
        &self,
        File {
            path,
            seen,
            imports,
        }: &File,
        paths: &Paths,
    ) -> Option<Vec<String>> {
        let gaps = self.configs.with_gaps(path);
        let folders = gaps.iter().filter_map(|config| config.blind());
        let folders = folders.map(|folder| self.disk.inside(folder).unwrap_or(ProjectPath::root()));
        let mut keys: Vec<_> = folders.map(|folder| within(folder.as_str())).collect();
        // A file can have one config of each kind: that of its project, and another one that was asked before that.
        let others = gaps.iter().filter(|config| config.begins_anywhere());
        let others: Vec<_> = others.collect();
        if keys.is_empty() && others.is_empty() {
            return None;
        }
        // To see which imports are free costs more, and most projects have no gaps.
        let imports = imports.iter();
        let imports = imports.filter_map(|(at, ..)| paths.at(*at).free());
        let described = seen.describes.iter().filter_map(Written::free);
        let free = imports.chain(described.map(without_file_ending));
        let is_there = |lead: &String| {
            let lead = self.disk.inside(lead);
            lead.is_some_and(|lead| self.is_there(&key(lead.as_str())))
        };
        let is_unknown =
            |config: &&Rc<Config>| config.blind().is_some() || config.begins_anywhere();
        let is_usual = |spec: &str| {
            // Each of them can be the one that counts for this file.
            let mut unknown = gaps.iter().filter(is_unknown);
            let explains = |config: &Rc<Config>| {
                config.has_usual_paths() && config.leads(spec).iter().any(is_there)
            };
            unknown.all(explains)
        };
        let free = free.filter(|spec| is_free(self.own, spec, path) && !is_usual(spec));
        let free: Vec<_> = free.collect();
        if free.is_empty() {
            return None;
        }
        for config in others {
            for spec in &free {
                keys.extend(self.ending_with(spec));
                // Its own `paths` begin elsewhere, too, when nothing is where they lead.
                if !config.leads(spec).iter().any(is_there) {
                    let ends = config.ends(spec);
                    let ends = ends.iter().map(|end| without_file_ending(end));
                    keys.extend(ends.flat_map(|end| self.ending_with(end)));
                }
            }
        }
        (!keys.is_empty()).then_some(keys)
    }

    /// The keys of all files with a path that ends with this import path, like `web/src/cart/total` for `cart/total`. It
    /// has no ending of a file.
    fn ending_with(&self, spec: &str) -> Vec<String> {
        let spec = spec.to_lowercase();
        if !self.has_name(&spec) {
            return Vec::new();
        }
        let ends = |path: &&String| {
            let front = path.strip_suffix(&spec);
            front.is_some_and(|front| front.is_empty() || front.ends_with('/'))
        };
        self.known.keys().filter(ends).cloned().collect()
    }

    /// Takes the files, and the names by which they can be imported.
    fn know(&mut self, files: &[File]) {
        self.lengths = files.iter().map(|file| file.seen.length).collect();
        // `add_made` can have asked where a path leads before it had all of these files.
        self.leads.take();
        self.index(files.iter().map(|file| &file.path));
    }

    fn index<'a>(&mut self, paths: impl Iterator<Item = &'a ProjectPath> + Clone) {
        index(
            &mut self.files,
            &mut self.known,
            paths,
            &self.made,
            |path| self.context.is_ignored(path),
        );
    }

    /// A relative import path, but that of the source when it means what a build makes of one.
    fn source_of<'p>(&'p self, path: &'p str) -> &'p str {
        self.built.get(path).map_or(path, |(source, _)| source)
    }

    /// What is known about an import path when it is a relative one.
    fn relative(&self, written: &Written) -> Option<Relative> {
        let Written::Relative(path) = written else {
            return None;
        };
        let source = self.source_of(path);
        Some(Relative {
            is_known: self.known.contains_key(source),
            is_there: self.is_there(source),
        })
    }

    /// The same for all paths that came after those in `relative`. In a large repository these are nearly a hundred
    /// thousand, so several threads look for them.
    fn look_up(&self, paths: &Paths, relative: &mut Vec<Option<Relative>>) {
        let known = &self.known;
        let new = paths.all().map(|(written, _)| written).enumerate();
        let new: Vec<_> = new.skip(relative.len()).collect();
        let found = parallel(&new, |_, (at, written)| {
            let Written::Relative(path) = written else {
                return false;
            };
            let named = known.get(path);
            named.is_some_and(|named| {
                named.path.get_or_init(|| *at);
                named.is_written
            })
        });
        let found = new.iter().zip(found);
        relative.extend(found.map(|((_, written), is_written)| match is_written {
            true => Some(Relative {
                is_known: true,
                is_there: true,
            }),
            // To say more takes the packages and configs. Few paths need that.
            false => self.relative(written),
        }));
    }

    /// By the number of a path: does it lead to a file, and say nothing else? Nearly all relative ones do, and then nothing is
    /// left to do for them: whoever asks for that file finds the list of the path, see [`lists`](Self::lists).
    fn done(&self, paths: &Paths, relative: &[Option<Relative>]) -> Vec<bool> {
        let built: HashSet<_> = self.built.paths().collect();
        let patterns = &self.patterns;
        let all: Vec<_> = paths.all().map(|(written, _)| written).collect();
        parallel(&all, |at, written| {
            let path = written.text();
            relative[at].is_some_and(|place| place.is_known)
                && !built.contains(path)
                && routes::types_of(path).is_none()
                && fitting(patterns, path).next().is_none()
        })
    }

    /// The lists of the files with an import path that has this key.
    fn lists(&self, key: &str) -> impl Iterator<Item = usize> {
        let path = self.known.get(key).and_then(|named| named.path.get());
        // What a build makes has the key of its source.
        let path = path.filter(|_| self.built.get(key).is_none());
        let path = path.map(|number| self.paths.list(*number));
        self.importers.number(key).into_iter().chain(path)
    }

    /// Everything that an import path stands for: paths of files without their endings, patterns that it
    /// fits, and what [`vague`] and [`within`] make.
    fn keys(&self, written: &Written) -> Vec<String> {
        let (mut keys, text) = match written {
            // Where one leads to no known file, a build can make it from one with the same name in the package.
            Written::Relative(path) => {
                let path = self.source_of(path);
                match self.known.contains_key(path) {
                    true => (vec![path.to_owned()], path),
                    false => (vec![vague(self.home(path), path)], path),
                }
            }
            Written::Other(spec) | Written::Types(spec) | Written::Runtime(spec) => {
                (self.leads(spec).keys.clone(), spec.as_str())
            }
        };
        let fitting = fitting(&self.patterns, text);
        keys.extend(fitting.map(|(begin, end)| format!("{begin}*{end}")));
        keys
    }

    /// Does an import path certainly lead into the repository, but to no source that is there?
    pub fn is_lost(&self, spec: &str, importer: &ProjectPath) -> bool {
        !self.meant(spec, importer).lost.is_empty()
    }

    /// What an import path means that is written in this file. Whoever follows a name asks for the same few paths in
    /// every round, and the files of a folder have the same ones.
    fn meant(&self, spec: &str, importer: &ProjectPath) -> Rc<Meant> {
        let here = folder(importer.as_str()).unwrap_or_default();
        // No config says anything about a relative path.
        let projects = match spec.starts_with('.') {
            true => Rc::default(),
            false => self.configs.projects_of(importer),
        };
        // What such a file lacks is its own affair.
        let is_common = !self.built.has_more(importer);
        let known = || {
            let all = self.meant.borrow();
            let mut all = all.get(here)?.get(spec)?.iter();
            all.find(|one| one.projects == projects).cloned()
        };
        if let Some(known) = is_common.then(known).flatten() {
            return known;
        }
        let written = Written::new(spec, importer);
        let meant = Rc::new(Meant {
            projects,
            keys: self.keys(&written),
            lost: self.lost(&written, importer),
            missed: self.missed(&written, importer),
        });
        if is_common {
            let mut all = self.meant.borrow_mut();
            let all = all.entry(here.to_owned()).or_default();
            all.entry(spec.to_owned()).or_default().push(meant.clone());
        }
        meant
    }

    /// The keys of what an import path can bring in that certainly leads into the repository, but to no source that is
    /// there; none for all others. The file was moved or renamed, or a build makes it. So it can have everything in it
    /// that the package around it has, whatever that is called.
    fn lost(&self, written: &Written, importer: &ProjectPath) -> Vec<String> {
        // The routes know what is in there.
        if matches!(written, Written::Relative(path) if self.route_at(path).is_some()) {
            return Vec::new();
        }
        // What a build makes can have more in it than the source.
        let is_more = self.built.is_more(importer, written);
        let paths = match written {
            // Not for a text that has code in it: "import './${name}'".
            Written::Relative(path) if !path.contains("${") => {
                vec![self.source_of(path).to_owned()]
            }
            Written::Other(spec) if self.own.folder(package(spec)).is_some() => {
                // Another package with this name can be installed.
                if !self.is_missing(spec, importer) || self.own.is_elsewhere(spec, importer) {
                    return Vec::new();
                }
                let leads = self.leads(spec);
                let whole = leads.guesses.iter().filter(|key| is_whole(key));
                return whole.cloned().collect();
            }
            Written::Other(spec) => {
                // `*` stands for every package, too.
                let paths = |leads: &[Lead]| -> Vec<_> {
                    let leads = leads.iter().filter(|(length, _)| *length > 0);
                    leads.map(|(_, path)| key(path)).collect()
                };
                let all = paths(&self.aliases.targets(without_file_ending(spec)));
                if all.is_empty() && !spec.starts_with('#') {
                    return all;
                }
                let own = paths(&self.leads_in(spec, importer));
                if own.is_empty() { all } else { own }
            }
            _ => Vec::new(),
        };
        let is_lost = |path: &String| {
            !self.is_there(path) && !is_installed(path) && !share_hidden(path, importer)
        };
        if !is_more && !paths.iter().all(is_lost) {
            return Vec::new();
        }
        // `@acme/*` can stand for the packages of the repository, and others with this scope come from elsewhere.
        if let (Written::Other(spec), false) = (written, paths.is_empty())
            && self.own.is_elsewhere(spec, importer)
        {
            return Vec::new();
        }
        let keys = paths.iter().flat_map(|path| {
            // Where a whole folder is missing, it can be one of those that lie beside it, under another name. When this
            // is a folder itself, the file is missing in there: `from ".."`.
            let mut above = std::iter::successors(Some(path.as_str()), |path| folder(path));
            let beside = above.find(|at| self.folders().contains(*at));
            [all_of(self.home(path)), within(beside.unwrap_or(""))]
        });
        keys.collect()
    }

    /// The folder of the route of which SvelteKit writes the types to this path, see `routes.rs`.
    fn route_at<'p>(&self, path: &'p str) -> Option<&'p str> {
        let route = routes::types_of(path)?;
        let mut parts = routes::PARTS.iter();
        let is_route = parts.any(|part| self.known.contains_key(&format!("{route}/{part}")));
        is_route.then_some(route)
    }

    /// The keys that an import path has in this file beside those that it has in every one: what [`lost`](Self::lost)
    /// says. When it leads to a source, but only in the files of another project, it can mean here what it would mean
    /// without that project.
    fn missed(&self, written: &Written, importer: &ProjectPath) -> Vec<String> {
        let Written::Other(spec) = written else {
            return self.lost(written, importer);
        };
        if !self.is_missing(spec, importer) {
            return Vec::new();
        }
        let mut keys = self.lost(written, importer);
        let leads = self.leads(spec);
        if leads.found == Found::Somewhere && !self.own.is_elsewhere(spec, importer) {
            keys.extend(leads.guesses.iter().cloned());
        }
        keys
    }

    /// Can [`missed`](Self::missed) say anything about this import path in some file? For the name of a package that comes
    /// from elsewhere it says nothing, and most files have such ones.
    fn can_be_missed(&self, spec: &str) -> bool {
        match self.leads(spec).found {
            Found::Everywhere => false,
            Found::Somewhere => true,
            Found::Nowhere => {
                let targets = self.aliases.targets(without_file_ending(spec));
                spec.starts_with('#')
                    || self.own.folder(package(spec)).is_some()
                    || targets.iter().any(|(length, _)| *length > 0)
            }
        }
    }

    /// Does an import path without a dot in front lead to no source in this file? What the config of another project
    /// says about it does not count: in `apps/web` the path `@/cart` means another file than in `apps/shop`.
    fn is_missing(&self, spec: &str, importer: &ProjectPath) -> bool {
        match self.leads(spec).found {
            Found::Everywhere => false,
            Found::Nowhere => true,
            Found::Somewhere => {
                let mut leads = self.leads_in(spec, importer).into_iter();
                !leads.any(|(_, path)| self.is_written(&key(&path)))
            }
        }
    }

    /// Where an import path without a dot in front leads by the config of the project that has this file, and for
    /// `#inner` by the next `package.json`, whether something is there or not. Empty when these say nothing about it.
    fn leads_in(&self, spec: &str, importer: &ProjectPath) -> Vec<Lead> {
        let spec = lookup_name(spec);
        let projects = self.configs.projects_of(importer);
        let by_config = projects.iter();
        let mut leads: Vec<_> = by_config
            .flat_map(|config| self.leads_by(config, spec))
            .collect();
        if spec.starts_with('#') {
            let inner = self.own.inner(spec, importer).into_iter();
            let inner = inner.filter_map(|path| self.disk.inside(&path));
            leads.extend(inner.map(|path| (spec.len(), path.as_str().to_owned())));
        }
        leads
    }

    /// Where one config leads with an import path: by the pattern with the longest text in front of its star, as the
    /// compiler does.
    fn leads_by(&self, config: &Rc<str>, spec: &str) -> Vec<Lead> {
        let known = self.own_aliases.borrow().get(config).cloned();
        let aliases = known.unwrap_or_else(|| {
            let read = self.configs.read(config);
            let roots: Vec<_> = by_roots(self.disk, &read).collect();
            let mut shared = self.shared_aliases.borrow_mut();
            let shared = shared.entry((read.number_of_paths(), roots));
            let aliases = shared.or_insert_with_key(|(_, roots)| {
                let all = by_paths(self.disk, &read).chain(roots.iter().cloned());
                Rc::new(Aliases::new(all.collect(), self.disk))
            });
            let mut own = self.own_aliases.borrow_mut();
            own.insert(config.clone(), aliases.clone());
            aliases.clone()
        });
        let targets = aliases.targets(spec);
        let longest = targets.iter().map(|(length, _)| *length).max();
        let best = targets
            .iter()
            .filter(|(length, _)| Some(*length) == longest);
        best.cloned().collect()
    }

    /// Is there a file with this key that somebody has written?
    fn is_written(&self, key: &str) -> bool {
        self.known.get(key).is_some_and(|named| named.is_written)
    }

    /// All folders in which there is something, in lower case.
    fn folders(&self) -> &HashSet<String> {
        self.folders.get_or_init(|| {
            let folders: HashSet<_> = self.disk.files().iter().map(ProjectPath::folder).collect();
            let mut all = HashSet::default();
            for at in &folders {
                let above = std::iter::successors(Some(at.as_str()), |path| folder(path));
                all.extend(above.map(str::to_lowercase));
            }
            all
        })
    }

    /// Is there a file at this path that says itself what it has, or one without source? What a build has made does not
    /// say what it was made from.
    fn is_there(&self, path: &str) -> bool {
        let is_source = |(_, number): &(Form, usize)| !self.is_product(&self.files[*number]);
        match self.known.get(path) {
            Some(named) => named.is_written || named.files.iter().any(is_source),
            None => self.is_plain(path),
        }
    }

    /// Is it a file without source, like `./logo.svg?url`?
    fn is_plain(&self, path: &str) -> bool {
        let without_query = path.split('?').next().unwrap_or_default();
        self.plain().contains(without_query)
    }

    /// Did a build make this file, which Git ignores? Every script counts, but other programs make declarations, too:
    /// `src/client/index.d.ts` says what a data base has. So these only count where builds put them.
    fn is_product(&self, file: &ProjectPath) -> bool {
        let path = file.as_str();
        let is_output = || is_output(&self.disk.full(file), &self.outputs(file));
        is_script(path) || is_declaration(path) && (is_in_output(path) || is_output())
    }

    /// Where a build puts what it makes of the package around a file, by its `package.json` and by the config of the
    /// file, see [`Own::outputs`].
    pub fn outputs(&self, file: &ProjectPath) -> Vec<String> {
        let mut outputs = self.own.outputs(file);
        if let Some(config) = self.configs.of(file) {
            let config = self.configs.read(&config);
            outputs.extend(config.outputs().map(str::to_owned));
        }
        outputs
    }

    /// The files without source, in lower case.
    fn plain(&self) -> &HashSet<String> {
        self.plain.get_or_init(|| {
            let files = self.disk.files().iter().map(ProjectPath::as_str);
            let files = files.filter(|path| bare(path) == *path);
            files.map(str::to_lowercase).collect()
        })
    }

    /// Is a file called like the last part of this path?
    fn has_name(&self, path: &str) -> bool {
        let names = self.names.get_or_init(|| {
            let files = self.known.keys().chain(self.plain());
            files.map(|path| name(path).to_owned()).collect()
        });
        names.contains(&name(path).to_lowercase())
    }

    /// Can this import path mean something in the repository, also when nothing is there? For a package that nobody
    /// here knows that is so only when a file has its name: then the path can come from the settings of a bundler.
    pub fn is_meant_here(&self, spec: &str, importer: &ProjectPath) -> bool {
        let written = Written::new(spec, importer);
        let is_here = match &written {
            Written::Other(spec) => {
                let is_own = self.own.folder(package(spec)).is_some();
                is_own
                    || !is_package(spec)
                    || self.has_name(bare(spec))
                    || self.is_lost(spec, importer)
            }
            Written::Relative(path) => !share_hidden(path, importer),
            Written::Types(_) | Written::Runtime(_) => true,
        };
        is_here || self.is_known(spec, importer)
    }

    /// The folder of the package around a path, or the root. The folder of a package lies in that one itself.
    fn home<'p>(&self, path: &'p str) -> &'p str {
        let mut above = std::iter::successors(Some(path), |path| folder(path));
        above.find(|at| self.homes.contains(*at)).unwrap_or("")
    }

    /// The folders of the packages to which these files belong, in lower case. The root stands for all files that
    /// belong to none.
    pub fn homes<'f>(&self, files: impl IntoIterator<Item = &'f ProjectPath>) -> HashSet<String> {
        let paths = files.into_iter().map(|file| file.as_str().to_lowercase());
        paths.map(|path| self.home(&path).to_owned()).collect()
    }

    /// Can the file at this absolute path, which Git ignores, be made of what one of these packages has, or a package
    /// below it? See [`is_product`](Self::is_product). `homes`: nothing for any package.
    pub fn is_product_of(&self, full: &str, homes: Option<&HashSet<String>>) -> bool {
        let (full, root) = (full.to_lowercase(), self.disk.root().to_lowercase());
        let Some(path) = full.strip_prefix(&root) else {
            return false;
        };
        let path = path.trim_start_matches('/');
        let home = self.home(path);
        let can_have = |homes: &HashSet<String>| {
            let mut homes = homes.iter();
            homes.any(|at| at == home || home.is_empty() || is_below(at, home))
        };
        (is_script(path) || is_in_output(path)) && homes.is_none_or(can_have)
    }

    /// What an import path without a dot in front stands for, whoever writes it.
    fn leads(&self, spec: &str) -> Rc<Leads> {
        let spec = lookup_name(spec);
        if let Some(known) = self.leads.borrow().get(spec) {
            return known.clone();
        }
        let mut keys = self.aliases.keys(spec, &self.known);
        let own = self.own.leads(spec);
        let own = own.iter().filter_map(|path| self.disk.inside(path));
        let own: Vec<_> = own.map(|path| key(path.as_str())).collect();
        // For `#inner` every package has its own `package.json`.
        let is_for_all = !spec.starts_with('#') && own.iter().any(|key| self.is_written(key));
        keys.extend(own.into_iter().filter(|path| self.known.contains_key(path)));
        let found = match keys.iter().any(|key| self.is_written(key)) {
            _ if is_for_all => Found::Everywhere,
            true => Found::Somewhere,
            false => Found::Nowhere,
        };
        let mut guesses = Vec::new();
        if found < Found::Everywhere {
            let home = self.own.folder(package(spec));
            if let Some(home) = home.and_then(|home| self.disk.inside(&home)) {
                // Nobody knows from what it was made, but that is in the package.
                guesses.push(within(home.as_str()));
            } else {
                let homes = self.own.nameless(package(spec)).iter();
                let homes = homes.filter_map(|home| self.disk.inside(home));
                guesses.extend(homes.map(|home| within(home.as_str())));
                guesses.push(vague("", bare(spec)));
            }
        }
        if found == Found::Nowhere {
            keys.extend(guesses.iter().cloned());
        }
        // It can name several modules, and then only the compiler knows which one an import means.
        let behind = self.own.behind(spec);
        let behind = behind.iter().filter_map(|path| self.disk.inside(path));
        keys.extend(behind.map(|path| key(bare(path.as_str()))));
        for other in self.own.renamed(spec) {
            keys.extend(self.leads(&other).keys.iter().cloned());
        }
        let found = Rc::new(Leads {
            keys,
            found,
            guesses,
        });
        let mut leads = self.leads.borrow_mut();
        leads.insert(spec.to_owned(), found.clone());
        found
    }

    /// Can an import of this file lead to one of these modules because nobody can read all of its config?
    pub fn is_unsure(&self, file: &ProjectPath, modules: &Modules) -> bool {
        let keys = self.unsure.get(file);
        keys.is_some_and(|keys| keys.iter().any(|key| modules.keys.contains(key)))
    }

    /// Tools can hand the whole module to a caller as an object.
    pub fn loaded_by<'a>(&'a self, file: &'a ProjectPath) -> impl Iterator<Item = &'a ProjectPath> {
        let loaders = self.loaders.of(file);
        let loaders = loaders.flat_map(|list| self.importers.at(list));
        let loaders = loaders.map(|(number, _)| &self.files[*number]);
        loaders.filter(move |loaded| *loaded != file)
    }

    /// The files that can import this one directly.
    pub fn importers(&self, file: &ProjectPath) -> impl Iterator<Item = &ProjectPath> {
        let near = self.near(file);
        let near = (0..near.len()).map(move |place| near[place]);
        let near = near.filter(|(number, edge)| self.is_there_for(*number, *edge));
        near.map(|(number, _)| &self.files[number])
    }

    /// The files that import a module which this one describes with `declare module "./cart"`. It says
    /// something about that module only in projects that have this file.
    pub fn users(&self, file: &ProjectPath) -> impl Iterator<Item = &ProjectPath> {
        let keys = self.described.get(file).into_iter().flatten();
        let lists = keys.flat_map(|key| self.lists(key));
        let users = self.in_lists(file, lists.map(|list| (list, true)));
        let users = users
            .into_iter()
            .filter(|(file, edge)| self.is_there_for(*file, *edge));
        users.map(|(file, _)| &self.files[file])
    }

    /// Does this file really import what the edge says?
    fn is_there_for(&self, importer: usize, edge: Edge) -> bool {
        edge.sure.is_some() || edge.noted.is_some() && self.has_noted(importer)
    }

    /// The files of these lists. With each list comes whether the compiler can find the file by it, too.
    fn in_lists(
        &self,
        own: &ProjectPath,
        lists: impl Iterator<Item = (usize, bool)>,
    ) -> Vec<(usize, Edge)> {
        let own = self.files.binary_search(own).ok();
        let mut found = Vec::new();
        for (list, is_exact) in lists {
            let importers = self.importers.at(list).iter();
            for (file, sort) in importers.filter(|(file, _)| Some(*file) != own) {
                let is_real = Some(is_exact && *sort > Sort::Text);
                let edge = match sort {
                    Sort::Noted => Edge {
                        noted: is_real,
                        ..Edge::default()
                    },
                    _ => Edge {
                        sure: is_real,
                        ..Edge::default()
                    },
                };
                found.push((*file, edge));
            }
        }
        joined(found)
    }

    /// Is one of the imports of the sort [`Noted`](Sort::Noted) in the code of this file? The parser of the compiler says
    /// so. That takes longer than to read the text, so nobody asks before the file counts because of such an import.
    fn has_noted(&self, number: usize) -> bool {
        if let Some(known) = self.noted.borrow().get(&number) {
            return *known;
        }
        let file = &self.files[number];
        let has_one = || {
            let text = self.context.read(file).ok()?;
            let parsed = tried("parse", || Parsed::read(file.as_str(), text.as_str())).ok()?;
            let tree = Tree::new(parsed);
            let mut places = self.noted_in.get(&number)?.iter();
            Some(places.any(|at| {
                let at = text.to_utf16(*at);
                let found = tree.text_at(at);
                // In a longer text the path is only a part.
                found.is_quoted() && found.word().start == at
            }))
        };
        // What nobody can parse counts.
        let has_one = has_one().unwrap_or(true);
        self.noted.borrow_mut().insert(number, has_one);
        has_one
    }

    /// The importers of a file. Many ways lead past the same files, and each has many keys.
    fn near(&self, file: &ProjectPath) -> Near {
        let known = self.near.borrow().get(file).cloned();
        known.unwrap_or_else(|| {
            let above = self.above(file);
            let sure = above.sure().map(|list| (list, true));
            let lists = sure.chain(above.unsure().map(|list| (list, false)));
            let near: Near = self.in_lists(file, lists).into();
            self.near.borrow_mut().insert(file.clone(), near.clone());
            near
        })
    }

    /// The keys that a file has in common with import paths of which nobody knows where they lead.
    fn guesses(&self, file: &str, names: &[(Form, String)]) -> Vec<String> {
        let mut keys = vec![all_of(self.home(&file.to_lowercase()))];
        let folders = std::iter::successors(folder(file), |path| folder(path));
        for folder in folders.chain([""]) {
            keys.push(within(folder));
            keys.extend(names.iter().map(|(_, name)| vague(folder, name)));
        }
        keys
    }

    /// Can the compiler find a file by a name of this form?
    fn is_exact(&self, form: Form) -> bool {
        form != Form::Part || self.has_suffixes
    }

    /// Adds a file to these modules, with what it describes.
    pub fn add(&self, file: &ProjectPath, modules: &mut Modules) {
        if modules.files.insert(file.clone()) {
            let names = import_names(file.as_str());
            modules.keys.extend(self.guesses(file.as_str(), &names));
            modules.keys.extend(names.into_iter().map(|(_, name)| name));
            let described = self.described.get(file).into_iter().flatten();
            modules.keys.extend(described.cloned());
        }
    }

    /// Can this import path, written in `importer`, mean one of these modules?
    pub fn means(&self, spec: &str, importer: &ProjectPath, modules: &Modules) -> bool {
        let meant = self.meant(spec, importer);
        let is_one = |key: &String| modules.keys.contains(key);
        let is_blind = |blind: &Vec<String>| {
            let written = Written::new(spec, importer);
            let is_free =
                matches!(&written, Written::Other(spec) if is_free(self.own, spec, importer));
            is_free && blind.iter().any(is_one)
        };
        meant.keys.iter().chain(&meant.missed).any(is_one)
            || self.unsure.get(importer).is_some_and(is_blind)
            || loaders::computed(spec).is_some_and(|spec| self.collects(&spec, importer, modules))
    }

    /// Does a pattern like `./pages/*.ts`, or a folder, have one of these modules in it?
    pub fn collects(&self, spec: &str, importer: &ProjectPath, modules: &Modules) -> bool {
        let mut one = loaders::Loaders::default();
        one.add(self, &Written::pattern(spec, importer), 0);
        modules
            .files
            .iter()
            .any(|file| one.of(file).next().is_some())
    }

    /// The files of the repository to which this import path can lead, as far as it says which.
    pub fn targets(&self, spec: &str, importer: &ProjectPath) -> Vec<&ProjectPath> {
        if let Some(pattern) = loaders::computed(spec) {
            let mut one = loaders::Loaders::default();
            one.add(self, &Written::pattern(&pattern, importer), 0);
            let files = self.files.iter();
            return files.filter(|file| one.of(file).next().is_some()).collect();
        }
        let meant = self.meant(spec, importer);
        let known = meant.keys.iter().filter_map(|key| self.known.get(key));
        let files = known.flat_map(|named| &named.files);
        files.map(|(_, file)| &self.files[*file]).collect()
    }

    /// Does this import path lead to a file of the repository? A config can say so for the name of an installed
    /// package, too.
    pub fn is_known(&self, spec: &str, importer: &ProjectPath) -> bool {
        let meant = self.meant(spec, importer);
        meant.keys.iter().any(|key| self.known.contains_key(key))
    }

    /// Does nothing but a config that nobody can read say where this import path leads?
    pub fn is_hidden(&self, spec: &str, importer: &ProjectPath) -> bool {
        self.unsure.contains_key(importer) && is_free(self.own, spec, importer)
    }

    /// The files with such an import.
    pub fn hiding(&self) -> impl Iterator<Item = &ProjectPath> {
        self.unsure.keys()
    }

    /// Those with one for which `declare module "$kit/*"` stands in as long as nobody finds a file for it. The compiler
    /// loads none for `declare module "*.svg"`.
    pub fn stood_in(&self) -> BTreeSet<&ProjectPath> {
        let is_open = |(_, end): &&(String, String)| end.is_empty() || end.contains('/');
        let patterns: Vec<_> = self.patterns.iter().filter(is_open).collect();
        let fits = |spec: &str| {
            let mut patterns = patterns.iter();
            patterns.any(|(begin, end)| {
                let rest = spec.strip_prefix(begin.as_str());
                rest.is_some_and(|rest| rest.to_lowercase().ends_with(end.as_str()))
            })
        };
        let imports = self.paths.free().filter(|(_, spec, _)| fits(spec));
        let imports = imports.flat_map(|(_, spec, files)| {
            let files = files.iter().map(|(file, _)| &self.files[*file]);
            files.map(move |file| (spec, file))
        });
        let hidden = imports.filter(|(spec, file)| self.is_hidden(spec, file));
        hidden.map(|(_, file)| file).collect()
    }

    /// Does one of these modules say with `declare module` what this import path means, or add to it?
    pub fn is_described(&self, spec: &str, importer: &ProjectPath, modules: &Modules) -> bool {
        let meant = self.meant(spec, importer);
        let described = modules.files.iter();
        let described = described.filter_map(|file| self.described.get(file));
        described.flatten().any(|key| meant.keys.contains(key))
    }

    /// Does one of these modules add something to a package that is no part of the repository?
    pub fn adds_elsewhere(&self, modules: &Modules) -> bool {
        !modules.files.is_disjoint(&self.adding)
    }

    /// Does this file add something to a module of which only a config says which one it is, see
    /// [`is_hidden`](Self::is_hidden)?
    pub fn adds_blindly(&self, file: &ProjectPath) -> bool {
        self.adding_blindly.contains(file)
    }

    /// These files, and all that can have one of them somewhere in their chain of imports.
    ///
    /// # Errors
    /// The question is over.
    pub fn reach(
        &self,
        files: impl IntoIterator<Item = ProjectPath>,
    ) -> Result<BTreeSet<ProjectPath>, Refusal> {
        self.climb(files, false)
    }

    /// Only those that can have one for the compiler, by any config. A project that has none of these has none of
    /// the files either, and what [`has`](Self::has) says about the others is exact.
    ///
    /// # Errors
    /// The question is over.
    pub fn loading(
        &self,
        files: impl IntoIterator<Item = ProjectPath>,
    ) -> Result<BTreeSet<ProjectPath>, Refusal> {
        self.climb(files, true)
    }

    fn climb(
        &self,
        files: impl IntoIterator<Item = ProjectPath>,
        really: bool,
    ) -> Result<BTreeSet<ProjectPath>, Refusal> {
        Climb::new(self, really).from(files.into_iter().collect())
    }

    /// Is there still time?
    ///
    /// # Errors
    /// The question is over.
    pub fn check(&self) -> Result<(), Refusal> {
        self.context.check()
    }

    /// Has a build made this file, and only an import leads to it?
    pub fn is_made(&self, file: &ProjectPath) -> bool {
        self.made.contains(file)
    }

    pub fn own(&self) -> &'q Own<'q> {
        self.own
    }

    /// All files that take part, those that Git ignores, too.
    pub fn files(&self) -> &[ProjectPath] {
        &self.files
    }

    /// Those that have this name, when the scan looked for it.
    pub fn named(&self, name: &str) -> Option<&BTreeSet<ProjectPath>> {
        (self.name.as_deref() == Some(name)).then_some(&self.named)
    }

    /// Does the repository say anywhere which elements like `<div>` there are?
    pub fn has_elements(&self) -> bool {
        self.has_elements
    }

    /// The files with a template, or the values of a `host` object, that can have this name: in themselves, or in the
    /// file to which they lead.
    pub fn templates(&self, name: &str) -> Vec<ProjectPath> {
        let named = self.named(name);
        let files = self.templates.iter().filter(|file| {
            named.is_none_or(|named| named.contains(*file)) || self.leading.contains(*file)
        });
        files.cloned().collect()
    }

    /// The files that declare a component or a directive.
    pub fn components(&self) -> &[ProjectPath] {
        &self.components
    }

    /// The files that speak for everyone and declare something with this name. Where another file has the same, they
    /// can add to it, as with `declare module "./cart" { interface Cart { total: number } }`.
    pub fn adding_to(&self, name: &str) -> &[ProjectPath] {
        self.declared.get(name).map_or(&[], Vec::as_slice)
    }

    /// Can one of these files say that a class or an interface with this name, which another file declares, is made from
    /// something: `declare module "./row" { interface Row extends Cart {} }`?
    pub fn adds_bases(&self, name: &str) -> bool {
        let mut files = self.adding_to(name).iter();
        files.any(|file| self.can_base(file))
    }

    /// Can this file say so of any class or interface?
    fn can_base(&self, file: &ProjectPath) -> bool {
        self.extending.contains(file)
    }

    /// The names of everything for which these files can do that.
    pub fn based_by(&self, files: &BTreeSet<ProjectPath>) -> BTreeSet<String> {
        let is_theirs = |by: &Vec<ProjectPath>| {
            let mut by = by.iter();
            by.any(|file| self.can_base(file) && files.contains(file))
        };
        let names = self.declared.iter().filter(|(_, by)| is_theirs(by));
        names.map(|(name, _)| name.clone()).collect()
    }

    /// Does this file declare something for files that do not import it?
    pub fn speaks_for_everyone(&self, file: &ProjectPath) -> bool {
        self.for_everyone.contains(file)
    }

    /// All files that do.
    pub fn for_everyone(&self) -> &BTreeSet<ProjectPath> {
        &self.for_everyone
    }

    /// The files that could not be read.
    pub fn open(&self) -> &[Open] {
        &self.open
    }

    /// The import paths that begin with a package of the repository, without endings, and the folders with files that have
    /// them.
    pub fn own_paths(&self) -> BTreeMap<String, BTreeSet<ProjectPath>> {
        let own = self.paths.free();
        let own = own.filter(|(_, spec, _)| self.own.folder(package(spec)).is_some());
        own.map(|(_, spec, files)| {
            let files = files.iter().map(|(file, _)| &self.files[*file]);
            let mut files: Vec<_> = files.collect();
            // Those of a folder come one after the other.
            files.dedup_by_key(|file| folder(file.as_str()));
            let folders = files.into_iter().map(ProjectPath::folder);
            (spec.to_owned(), folders.collect())
        })
        .collect()
    }

    /// The sources of which a build makes a file that can have more in it, because somebody takes from it what they do
    /// not have.
    pub fn parts_of_more(&self) -> &BTreeSet<ProjectPath> {
        &self.built.parts
    }

    /// The files with an import of what a build makes, by their numbers, and what is known about the source.
    fn built_by_file(&self) -> impl Iterator<Item = (usize, Rc<Built>)> {
        // Hardly any repository has one.
        let files = if self.built.is_empty() {
            0
        } else {
            self.imports.len()
        };
        (0..files).flat_map(|file| {
            let imports = self.imports[file].iter();
            let built = imports.filter_map(|(at, _)| match &**self.paths.at(*at) {
                Written::Relative(path) => self.built.get(path),
                _ => None,
            });
            built.map(move |(_, built)| (file, built.clone()))
        })
    }

    /// The files with an import of what a build makes, and what is known about the source.
    pub fn built(&self) -> impl Iterator<Item = (ProjectPath, Rc<Built>)> {
        let built = self.built_by_file();
        built.map(|(file, built)| (self.files[file].clone(), built))
    }

    /// The import paths that begin with something else, each with its number, the numbers of the files that import it, and
    /// how certain each import is.
    fn foreign(&self) -> impl Iterator<Item = (usize, &str, impl Iterator<Item = (usize, Sort)>)> {
        let others = self.paths.free();
        let others = others.filter(|(_, spec, _)| self.own.folder(package(spec)).is_none());
        others.map(|(number, spec, files)| {
            let files = files.iter().copied();
            (number, spec, files.filter(|(_, sort)| *sort > Sort::Text))
        })
    }
}

/// The same with one edge for each importer, in their order.
fn joined(mut edges: Vec<(usize, Edge)>) -> Vec<(usize, Edge)> {
    edges.sort_unstable_by_key(|(file, _)| *file);
    edges.dedup_by(|(file, edge), (last, known)| {
        let is_same = file == last;
        if is_same {
            *known = known.join(*edge);
        }
        is_same
    });
    edges
}

/// Those of these patterns, see [`Graph::patterns`], that an import path fits.
fn fitting<'p>(
    patterns: &'p BTreeSet<(String, String)>,
    path: &str,
) -> impl Iterator<Item = &'p (String, String)> {
    patterns.iter().filter(move |(begin, end)| {
        // A pattern fits itself.
        let rest = path.strip_prefix(begin.as_str());
        rest.is_some_and(|rest| ends_with(rest, end))
    })
}

/// What an import path stands for by a pattern of a config, if it fits.
fn target((pattern, target): &(String, String), spec: &str) -> Option<Lead> {
    match pattern.split_once('*') {
        None => (without_file_ending(pattern) == spec).then(|| (usize::MAX, target.clone())),
        Some((begin, end)) => {
            let star = spec.strip_prefix(begin)?.strip_suffix(end)?;
            let path = match target.split_once('*') {
                Some((before, after)) if !after.contains('*') => [before, star, after].concat(),
                Some(_) => target.replace('*', star),
                None => target.clone(),
            };
            Some((begin.len(), path))
        }
    }
}

/// Do the two lie in the same folder with a dot in front, like `.agents`? The compiler takes no file from there by
/// itself. Often they are templates, and what they import is only there where somebody has made something of them.
fn share_hidden(path: &str, importer: &ProjectPath) -> bool {
    let importer = importer.as_str().to_lowercase();
    let mut folders = std::iter::successors(folder(path), |path| folder(path));
    folders.any(|at| name(at).starts_with('.') && is_below(&importer, at))
}

/// Can an import path begin with the name of a package? `@/cart`, `~/cart`, `#cart` and `$lib/cart` do not.
fn is_package(spec: &str) -> bool {
    let name = package(spec);
    match name.strip_prefix('@') {
        Some(scoped) => scoped
            .split_once('/')
            .is_some_and(|(scope, _)| !scope.is_empty()),
        None => name.starts_with(char::is_alphanumeric),
    }
}

/// Can only a config say what this import path means in this file?
fn is_free(own: &Own, spec: &str, file: &ProjectPath) -> bool {
    let is_own = spec.starts_with('.') || own.folder(package(spec)).is_some();
    !is_own && !own.is_elsewhere(spec, file)
}

/// `paths`, `baseUrl` and `typeRoots` of every config that has them. Which of them holds for a file does not
/// matter: a file can be part of several projects.
fn aliases(disk: &Disk, configs: &Configs) -> BTreeSet<(String, String)> {
    let (mut out, mut known) = (BTreeSet::new(), HashSet::default());
    for config in configs.all() {
        let config = configs.read(config);
        // All packages of a repository can share the same ones, and these can be thousands.
        if known.insert(config.number_of_paths()) {
            out.extend(by_paths(disk, &config));
        }
        out.extend(by_roots(disk, &config));
    }
    out
}

fn by_paths(disk: &Disk, config: &Config) -> impl Iterator<Item = (String, String)> {
    config.paths().iter().flat_map(|(pattern, targets)| {
        // `inside` refuses no star: to it a pattern is a path like any other.
        let targets = targets.iter().filter_map(|target| disk.inside(target));
        targets.map(|target| (pattern.clone(), target.as_str().to_owned()))
    })
}

fn by_roots(disk: &Disk, config: &Config) -> impl Iterator<Item = (String, String)> {
    let roots = config.texts("typeRoots");
    let roots = roots.filter(|root| !root.contains("/node_modules/"));
    let roots = roots.filter_map(|root| disk.inside(&join(root, "*")));
    roots.map(|root| ("*".to_owned(), root.as_str().to_owned()))
}

/// What an import path without a dot in front means by all configs and packages of the repository.
struct Leads {
    /// The keys of all that is there, and the guesses when nobody has a source for it.
    keys: Vec<String>,
    found: Found,
    /// The keys of all that it can mean where it leads to no source.
    guesses: Vec<String>,
}

/// In which files does an import path without a dot in front lead to a source?
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Found {
    Nowhere,
    /// That depends on the config or, for `#inner`, on the package of the file with the import.
    Somewhere,
    Everywhere,
}

/// What import paths without a dot in front can mean by the configs. The same few hundred patterns are asked about each
/// path that stands anywhere, so they are found by how they begin.
#[derive(Default)]
struct Aliases {
    patterns: Patterns,
    known: RefCell<HashMap<String, Expansion>>,
}

/// The spelling used by `Graph::leads`. A path can have another ending after `Paths::number`.
fn lookup_name(spec: &str) -> &str {
    without_file_ending(spec.trim_end_matches('/'))
}

enum Batch {
    Imports,
    Lookups,
}

/// Every target counts for generated and missing files. Only those with a matching file have keys.
struct Expansion {
    targets: Targets,
    keys: Option<Vec<String>>,
}

#[derive(Default)]
struct Patterns {
    /// All of them in their order: patterns, and the paths from the root that they stand for.
    all: Vec<(String, String)>,
    /// Those without a star, without their endings, by their places in the list.
    whole: HashMap<String, Vec<usize>>,
    /// The others by the text in front of the star.
    begun: HashMap<String, Vec<usize>>,
    /// For `"*": ["./src/*"]`: how everything begins that lies in `src`, up to the first dot and in lower case. Most
    /// names of packages lead nowhere in there.
    begins: HashMap<usize, HashSet<String>>,
    /// How long these texts are.
    lengths: BTreeSet<usize>,
}

/// How much text stands in front of the star of a pattern, and the path from the root to which it leads. One that
/// begins with its star fits every package, too.
type Lead = (usize, String);
type Targets = Arc<[Lead]>;

/// All that a config says about such paths: the number of its `paths`, see [`Config::number_of_paths`], and the patterns for
/// its `typeRoots`.
type Rules = (usize, Vec<(String, String)>);

impl Aliases {
    fn new(all: BTreeSet<(String, String)>, disk: &Disk) -> Self {
        let names = |at: &str| disk.names(&join(disk.root(), at));
        Self {
            patterns: Patterns::new(all, names),
            ..Self::default()
        }
    }

    /// Each distinct import can have targets in many projects. Expand the new paths in parallel
    /// and look up the targets while the strings are still at hand.
    fn prepare(&mut self, paths: &Paths, files: &HashMap<String, Named>, batch: Batch) {
        let patterns = &self.patterns;
        if patterns.all.is_empty() {
            return;
        }
        let known = self.known.get_mut();
        let specs = paths.free().filter_map(|(_, spec, _)| {
            if known.contains_key(spec) {
                return None;
            }
            // Only leads_beside needs the original targets when the lookup uses another name.
            let lookup = lookup_name(spec) == spec;
            (lookup || matches!(batch, Batch::Imports)).then_some((spec, lookup))
        });
        let specs: Vec<_> = specs.collect();
        let expanded = parallel(&specs, |_, &(spec, lookup)| {
            let targets = patterns.targets(spec);
            let keys = lookup.then(|| matching(&targets, files));
            (spec.to_owned(), Expansion { targets, keys })
        });
        known.extend(expanded);
    }

    /// A generated file can give an existing target a key. Only the expansion of the path is still valid.
    fn forget_files(&mut self) {
        for expansion in self.known.get_mut().values_mut() {
            expansion.keys = None;
        }
    }

    fn keys(&self, spec: &str, files: &HashMap<String, Named>) -> Vec<String> {
        let mut known = self.known.borrow_mut();
        if let Some(expansion) = known.get_mut(spec) {
            return expansion
                .keys
                .take()
                .unwrap_or_else(|| matching(&expansion.targets, files));
        }
        drop(known);
        matching(&self.targets(spec), files)
    }

    fn targets(&self, spec: &str) -> Targets {
        if let Some(known) = self.known.borrow().get(spec) {
            return known.targets.clone();
        }
        let targets = self.patterns.targets(spec);
        let expanded = Expansion {
            targets: targets.clone(),
            keys: None,
        };
        self.known.borrow_mut().insert(spec.to_owned(), expanded);
        targets
    }
}

fn matching(targets: &[Lead], files: &HashMap<String, Named>) -> Vec<String> {
    let keys = targets.iter().map(|(_, path)| key(path));
    keys.filter(|path| files.contains_key(path)).collect()
}

impl Patterns {
    fn new(all: BTreeSet<(String, String)>, names: impl Fn(&str) -> Option<Vec<String>>) -> Self {
        let mut out = Self {
            all: all.into_iter().collect(),
            ..Self::default()
        };
        for (place, (pattern, target)) in out.all.iter().enumerate() {
            let folder = target.strip_suffix('*').filter(|_| pattern == "*");
            let folder =
                folder.filter(|at| !at.contains('*') && (at.is_empty() || at.ends_with('/')));
            let names = folder.and_then(&names);
            if let Some(names) = names {
                let begins = names.iter().map(|name| begin_of(name));
                out.begins.insert(place, begins.collect());
            }
            match pattern.split_once('*') {
                None => out
                    .whole
                    .entry(without_file_ending(pattern).to_owned())
                    .or_default()
                    .push(place),
                Some((begin, _)) => {
                    out.lengths.insert(begin.len());
                    out.begun.entry(begin.to_owned()).or_default().push(place);
                }
            }
        }
        out
    }

    fn targets(&self, spec: &str) -> Targets {
        let begun = self
            .lengths
            .iter()
            .filter_map(|length| self.begun.get(spec.get(..*length)?));
        let places = begun.chain(self.whole.get(spec)).flatten();
        let begin =
            (!self.begins.is_empty()).then(|| begin_of(spec.split('/').next().unwrap_or_default()));
        // Other signs can stand for more than themselves, and a disk can know other letters by several spellings.
        let is_plain = |sign: char| sign.is_ascii_alphanumeric() || "@_-~#$+:".contains(sign);
        let begin = begin
            .filter(|name| !name.is_empty() && name.chars().all(is_plain) && !spec.contains(".."));
        let can_be_there = |place: &&usize| {
            let Some(name) = &begin else { return true };
            self.begins
                .get(*place)
                .is_none_or(|names| names.contains(name))
        };
        // Each rule belongs to exactly one list. Its position restores the order across lists.
        let mut places: Vec<_> = places.filter(can_be_there).copied().collect();
        places.sort_unstable();
        places
            .into_iter()
            .filter_map(|place| target(&self.all[place], spec))
            .collect()
    }
}

/// A name in lower case, up to its first dot.
fn begin_of(name: &str) -> String {
    name.split('.').next().unwrap_or_default().to_lowercase()
}

/// Paths are compared without endings and without regard to upper and lower case, because some disks do not
/// care about it.
fn key(path: &str) -> String {
    bare(path).to_lowercase()
}

/// Does a text end like this, whatever its letters are? `end` has only small ones.
fn ends_with(text: &str, end: &str) -> bool {
    // The last sign alone rules out nearly everything.
    let last = text.bytes().last().filter(u8::is_ascii);
    if last.is_some_and(|last| {
        !end.is_empty() && !end.as_bytes().ends_with(&[last.to_ascii_lowercase()])
    }) {
        return false;
    }
    let at = text.len().checked_sub(end.len());
    // Some letters have another length when they are small.
    match text.is_ascii() && end.is_ascii() {
        true => at.is_some_and(|at| text[at..].eq_ignore_ascii_case(end)),
        false => text.to_lowercase().ends_with(end),
    }
}

/// Stands for every file in this folder with the last part of the path as its name.
fn vague(folder: &str, path: &str) -> String {
    format!("{folder}/*/{}", name(path)).to_lowercase()
}

/// Stands for every file in this folder.
fn within(folder: &str) -> String {
    format!("{}/**", folder.to_lowercase())
}

/// Stands for every file of the package in this folder, without those of the packages inside of it.
fn all_of(home: &str) -> String {
    format!("{home}/*/")
}

/// Does this key stand for files that an import path only can mean, because nobody knows where it leads? [`vague`],
/// [`within`] and [`all_of`] make such ones.
fn is_guess(key: &str) -> bool {
    is_whole(key) || key.contains("/*/")
}

/// Did [`within`] make this key?
fn is_whole(key: &str) -> bool {
    key.ends_with("/**")
}

/// A file can disappear or fail to read, and an import can add a generated file. Reuse the names
/// only when every file still has the same number and no script has been marked as generated.
fn index<'a>(
    files: &mut Vec<ProjectPath>,
    known: &mut HashMap<String, Named>,
    paths: impl Iterator<Item = &'a ProjectPath> + Clone,
    made: &BTreeSet<ProjectPath>,
    is_ignored: impl Fn(&ProjectPath) -> bool,
) {
    if made.is_empty() && files.iter().eq(paths.clone()) {
        return;
    }
    files.clear();
    files.extend(paths.cloned());
    known.clear();
    for (number, path) in files.iter().enumerate() {
        let is_product = is_script(path.as_str()) && made.contains(path);
        let written = !is_product && !is_ignored(path);
        for (form, name) in import_names(path.as_str()) {
            let named = known.entry(name).or_default();
            named.is_written |= written;
            named.files.push((form, number));
        }
    }
}

/// The paths, without an ending, by which a file can be imported.
fn import_names(file: &str) -> Vec<(Form, String)> {
    let path = key(file);
    let (at, stem) = path.rsplit_once('/').unwrap_or(("", &path));
    let begin = &path[..path.len() - stem.len()];
    // `button.ios.tsx` can be `./button`.
    let dots = stem.match_indices('.');
    let mut names: Vec<_> = dots
        .map(|(dot, _)| (Form::Part, format!("{begin}{}", &stem[..dot])))
        .collect();
    if stem == "index" {
        names.push((Form::Index, at.to_owned()));
    } else if stem.starts_with("index.") {
        names.push((Form::Part, at.to_owned()));
    }
    if stem.contains(".d.") {
        // `theme.d.css.ts` says what `./theme.css` is.
        let name = format!("{begin}{}", stem.replacen(".d.", ".", 1));
        names.push((Form::File, name));
    }
    names.push((Form::File, path));
    names
}

/// What stands in front of a text in quotation marks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Front {
    /// `from`, or `import cart = require(`.
    Import,
    /// `import`, and then only the path: it brings in no names.
    Alone,
    /// `import(`.
    Call,
    /// `require(`. Only in JavaScript that is an import.
    Require,
    /// `declare module`.
    Module,
    Other,
}

impl Front {
    fn new(before: &str) -> Self {
        let before = trimmed(before);
        let called = match before.as_bytes().last() {
            Some(b'(') => Some(trimmed(&before[..before.len() - 1])),
            _ => None,
        };
        let words = called.unwrap_or(before);
        // The last sign alone rules out nearly everything.
        match words.as_bytes().last() {
            Some(b'm') if words.ends_with("from") => Self::Import,
            Some(b't') if words.ends_with("import") => match called {
                Some(_) => Self::Call,
                None => Self::Alone,
            },
            Some(b'e') => match words.strip_suffix("require") {
                Some(before) if is_given_a_name(before) => Self::Import,
                Some(_) => Self::Require,
                None if before.strip_suffix("module").is_some_and(ends_with_no_name) => {
                    Self::Module
                }
                None => Self::Other,
            },
            Some(b'/') if words.ends_with("*/") => {
                let comment = words.rfind("/*").unwrap_or_default();
                match Self::new(&words[..comment]) {
                    // Whatever stands there.
                    Self::Other => Self::Import,
                    // `import(/* webpackChunkName: "cart" */ "./cart")`
                    front => front,
                }
            }
            _ => Self::Other,
        }
    }

    fn is_import(self) -> bool {
        matches!(
            self,
            Self::Import | Self::Alone | Self::Call | Self::Require
        )
    }
}

/// A text without the blanks at its end. This is asked in front of every quotation mark, and hardly any blank there is
/// more than a byte.
fn trimmed(text: &str) -> &str {
    let is_plain = |byte: &u8| !matches!(byte, b' ' | b'\n' | b'\t');
    let end = text.as_bytes().iter().rposition(is_plain);
    let text = &text[..end.map_or(0, |last| last + 1)];
    match text.as_bytes().last() {
        Some(last) if last.is_ascii_graphic() => text,
        _ => text.trim_end(),
    }
}

/// Is this the beginning of `import cart = require("./cart")`, up to the `=`?
fn is_given_a_name(before: &str) -> bool {
    let name = before.trim_end().strip_suffix('=').map(str::trim_end);
    let word = name.map(|name| name.trim_end_matches(in_name).trim_end());
    word.is_some_and(|word| {
        let word = word.strip_suffix("type").map_or(word, str::trim_end);
        word.ends_with("import")
    })
}

/// Is this the beginning of `@import { Cart } from "./cart"`, up to the path? It can have several lines.
fn is_tag(before: &str) -> bool {
    let tag = before.rsplit_once('@').map(|(_, tag)| tag);
    let told = tag.and_then(|tag| tag.strip_prefix("import"));
    told.is_some_and(|told| !told.starts_with(in_name) && !told.contains(['\'', '"']))
}

/// Is what follows a word of its own, and not a part of a longer one or the beginning of a text?
fn ends_with_no_name(before: &str) -> bool {
    !before.ends_with(|sign| in_name(sign) || matches!(sign, '\'' | '"' | '`'))
}

/// What stands in front of the import paths of a text. It is read once, from the beginning on.
struct Before<'t> {
    text: &'t str,
    is_script: bool,
    at: usize,
    /// There is a text in it that can have several lines.
    has_long_text: bool,
    /// It ends in a comment of several lines, or in something that looks like one, as `"src/*"` does.
    is_comment: bool,
    comments: Comments<'t>,
}

impl<'t> Before<'t> {
    fn new(path: &str, text: &'t str) -> Self {
        Self {
            text,
            is_script: is_script(path),
            at: 0,
            has_long_text: false,
            is_comment: false,
            comments: Comments::in_module(text),
        }
    }

    /// What is this path, one after the other as [`quoted`] finds them? Nothing for one in a comment, except for
    /// the types that the compiler reads there in a file of JavaScript.
    fn sort(&mut self, spec: &str, front: Front) -> Option<Sort> {
        let at = spec.as_ptr().addr() - self.text.as_ptr().addr();
        self.go(at);
        // Without the quotation mark.
        let before = &self.text[..at - 1];
        let begin = before.rfind('\n').map_or(0, |end| end + 1);
        let line = before[begin..].trim_start();
        // In a file of JavaScript the compiler reads types in comments.
        let can_be_type = self.is_script && self.is_comment && line.starts_with(['*', '/']);
        if can_be_type && (before.ends_with("import(") || is_tag(before)) {
            return Some(Sort::Import);
        }
        if self.comments.before(at - 1).is_some() {
            return None;
        }
        // `/* one */ "accent-color"?: string`
        let is_key = self.text[at + spec.len() + 1..].starts_with([':', '?']);
        if front == Front::Other || is_key {
            return Some(Sort::Quoted);
        }
        if !front.is_import() || front == Front::Require && !self.is_script {
            return Some(Sort::Text);
        }
        if line.starts_with('*') || line.starts_with("//") || line.starts_with("/*") {
            return Some(Sort::Noted);
        }
        let begins = ["import", "export", "}"].iter();
        let is_statement =
            begins.clone().any(|word| line.starts_with(word)) && !line.contains(['\'', '"', '`']);
        let is_alone = !self.has_long_text && !self.is_comment;
        Some(match is_statement && is_alone {
            true => Sort::Import,
            false => Sort::Likely,
        })
    }

    fn go(&mut self, to: usize) {
        let bytes = self.text.as_bytes();
        for at in memchr2_iter(b'*', b'`', &bytes[self.at..to]) {
            let at = self.at + at;
            match bytes[at] {
                b'`' => self.has_long_text |= !self.is_comment,
                _ if self.is_comment => self.is_comment = bytes.get(at + 1) != Some(&b'/'),
                _ => self.is_comment = at > 0 && bytes[at - 1] == b'/',
            }
        }
        self.at = to;
    }
}

/// Every import path in a text, every name behind `declare module`, and whatever else in quotation marks
/// looks like an import path.
fn quoted(text: &str) -> impl Iterator<Item = (&str, Front)> {
    in_marks(text, path_until_mark)
}

/// The same with what `other` takes for a path in the text behind a quotation mark, where no import stands.
fn in_marks<'t>(
    text: &'t str,
    other: impl Fn(&'t str) -> Option<&'t str>,
) -> impl Iterator<Item = (&'t str, Front)> {
    let bytes = text.as_bytes();
    // Nobody knows here which marks are the first of a pair: `'` stands in comments, too.
    let marks = memchr3_iter(b'\'', b'"', b'`', bytes);
    marks.filter_map(move |mark| {
        let (before, rest) = (&text[..mark], &text[mark + 1..]);
        match Front::new(before) {
            Front::Other => other(rest).map(|path| (path, Front::Other)),
            front => {
                // `from "./my file"`
                let mut near = rest.bytes().take(LONGEST);
                let end = near.position(|byte| byte == bytes[mark] || byte == b'\n')?;
                (end > 0 && !rest[end..].starts_with('\n')).then(|| (&rest[..end], front))
            }
        }
    })
}

/// What stands in front of the next quotation mark, if it looks like an import path.
fn path_until_mark(text: &str) -> Option<&str> {
    let bytes = text.as_bytes();
    let first = bytes.first()?;
    if !b"@#~/".contains(first) {
        // Most texts have something in front of the first slash that no path has there.
        let name = bytes.iter().position(|byte| of(*byte) != Byte::Name)?;
        if bytes[name] != b'/' && !(*first == b'.' && name < 3) {
            return None;
        }
    }
    let end = bytes
        .iter()
        .take(LONGEST)
        .position(|byte| of(*byte) == Byte::End)?;
    let path = &text[..end];
    (!bytes[end].is_ascii_whitespace() && looks_like_path(path)).then_some(path)
}

/// What a byte can be in something that looks like an import path.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Byte {
    Name,
    /// A quotation mark or a blank.
    End,
    Other,
}

fn of(byte: u8) -> Byte {
    static ALL: [Byte; 256] = {
        let mut all = [Byte::Other; 256];
        let mut at = 0;
        while at < all.len() {
            all[at] = match at as u8 {
                b'\'' | b'"' | b'`' => Byte::End,
                byte if byte.is_ascii_whitespace() => Byte::End,
                b'_' | b'.' | b'-' | 0x80.. => Byte::Name,
                byte if byte.is_ascii_alphanumeric() => Byte::Name,
                _ => Byte::Other,
            };
            at += 1;
        }
        all
    };
    ALL[usize::from(byte)]
}

fn looks_like_path(text: &str) -> bool {
    if let Some(rest) = text.strip_prefix('/') {
        return !rest.is_empty() && !rest.starts_with('/') && rest.contains('/');
    }
    let relative = text.strip_prefix("..").or(text.strip_prefix('.'));
    if relative.is_some_and(|rest| rest.is_empty() || rest.starts_with('/')) {
        return true;
    }
    match text.strip_prefix(['@', '#', '~']) {
        Some(rest) => !rest.is_empty(),
        None => text.split_once('/').is_some_and(|(head, rest)| {
            let plain = |sign: char| sign.is_alphanumeric() || "_.-".contains(sign);
            !head.is_empty() && !rest.is_empty() && head.chars().all(plain)
        }),
    }
}

/// What follows each place at which this word stands outside of quotation marks: the next two tokens.
fn behind<'t>(text: &'t str, word: &str) -> Vec<(Token<'t>, Token<'t>)> {
    let places = Word::new(word, Language::TypeScript);
    let places = places.places(text);
    let places = places.filter(|at| !text[..*at].ends_with(['"', '\'', '`']));
    let places = places.map(|at| {
        let at = at + word.len();
        let mut read = Reader { text, at };
        (read.token(), read.token())
    });
    places.collect()
}

/// Does this text declare a type with this name? Many only ask for one, as in `keyof JSX.IntrinsicElements`.
fn is_declared(name: &Word, text: &str) -> bool {
    name.places(text).any(|at| {
        let before = text[..at].trim_end();
        let mut words = ["interface", "type", "as"].iter();
        words.any(|word| before.ends_with(word))
    })
}

/// The names of all that a text declares and that several files can declare together: interfaces, classes, lists of
/// constants, namespaces, and forms of a function. A word in a comment can be too many.
fn declared(text: &str) -> Vec<String> {
    let words = [
        "interface",
        "class",
        "enum",
        "namespace",
        "module",
        "function",
    ];
    let mut names = BTreeSet::new();
    for word in words {
        for at in Word::new(word, Language::TypeScript).places(text) {
            let at = at + word.len();
            let mut read = Reader { text, at };
            while let Token::Word(name) = read.token() {
                names.insert(name);
                // `namespace Shop.Parts {}`
                if read.token() != Token::Sign('.') {
                    break;
                }
            }
        }
    }
    names.into_iter().map(str::to_owned).collect()
}

/// A bounded sample of the files a package entry imports or re-exports. Only a hint for dividing the work.
pub fn many_imports(text: &str) -> Option<HashSet<&str>> {
    let mut paths = HashSet::default();
    let mut imports =
        quoted(text).filter(|(path, front)| front.is_import() && path.starts_with('.'));
    let many = imports.any(|(path, _)| paths.insert(bare(path)) && paths.len() >= 256);
    many.then_some(paths)
}

/// The paths in `declare module "./cart"`: the modules that a file describes, or to which it adds something.
pub fn modules_in(text: &str) -> impl Iterator<Item = &str> {
    let modules = quoted(text).filter(|(_, front)| *front == Front::Module);
    modules.map(|(path, _)| path)
}

/// The same with those that it imports.
pub fn paths_in(text: &str) -> impl Iterator<Item = &str> {
    let paths = quoted(text).filter(|(_, front)| *front != Front::Other);
    paths.map(|(path, _)| path)
}

/// All others that a function gets, as in `load("./cart")`.
pub fn given_in(text: &str) -> impl Iterator<Item = &str> {
    let paths = quoted(text).filter(|(_, front)| *front == Front::Other);
    let paths = paths.map(|(path, _)| path);
    paths.filter(|path| loaders::is_given(text, path))
}

/// A file that speaks for everyone, and the names of what it declares, see [`Graph::adding_to`].
pub type Speaking = (ProjectPath, Vec<String>);

/// All of these, for a question that needs no graph. JavaScript has no words for it.
///
/// # Errors
/// The question is over.
pub fn speaking(context: &Context) -> Result<Vec<Speaking>, Refusal> {
    let found = context.scan(Language::TypeScript, |path, text| {
        let (path, text) = (path.as_str(), text.as_str());
        (!is_script(path) && speaks_for_everyone(path, text)).then(|| declared(text))
    })?;
    Ok(parts(found).0)
}

/// With `declare global`, `declare module "name"`, a name for the whole module, or because it is no module.
pub fn speaks_for_everyone(path: &str, text: &str) -> bool {
    // Hardly any file has this word, and to look behind all quotation marks takes longer.
    let has_word = Word::new("module", Language::TypeScript).is_in(text);
    has_word && modules_in(text).next().is_some() || is_for_everyone(path, text)
}

/// The same for a file that describes no module.
fn is_for_everyone(path: &str, text: &str) -> bool {
    let global = |(next, _): &(Token, Token)| *next == Token::Sign('{');
    // `export as namespace Total` counts only here. Many of these files have a lot of exports, and hardly
    // one has this word.
    let namespace = Word::new("namespace", Language::TypeScript);
    let can_be_named = has_only_declarations(path) && namespace.is_in(text);
    let named = |next: &(Token, Token)| *next == (Token::Word("as"), Token::Word("namespace"));
    behind(text, "global").iter().any(global)
        || can_be_named && behind(text, "export").iter().any(named)
        || !is_module(path, text)
}

/// Can a file have tags like `<Cart />`?
fn can_have_tags(file: &ProjectPath) -> bool {
    [Some("tsx"), Some("jsx")].contains(&file.extension())
}

/// Is this a file of JavaScript?
pub fn is_script(path: &str) -> bool {
    let endings = [".js", ".jsx", ".mjs", ".cjs"];
    endings.iter().any(|ending| path.ends_with(ending))
}

/// The import paths of which a file says with `declare module "name"` what they mean. Each can have a `*`. In a
/// module that only adds to what is known already.
pub fn described(path: &str, text: &str) -> Vec<String> {
    let modules: Vec<_> = modules_in(text).map(str::to_owned).collect();
    match modules.is_empty() || is_module(path, text) {
        true => Vec::new(),
        false => modules,
    }
}

/// Is an import path one of those that such a name stands for?
pub fn fits(name: &str, spec: &str) -> bool {
    let Some((begin, end)) = name.split_once('*') else {
        return name == spec;
    };
    let rest = spec.strip_prefix(begin);
    rest.is_some_and(|rest| rest.ends_with(end))
}

/// `cart.d.ts`, and `cart.d.css.ts` with what `cart.css` has.
pub fn has_only_declarations(path: &str) -> bool {
    let name = name(path);
    [".d.mts", ".d.cts"].iter().any(|end| name.ends_with(end))
        || name.ends_with(".ts") && name.contains(".d.")
}

/// Does it have code?
pub fn has_code(path: &str) -> bool {
    let mut endings = [".ts", ".tsx", ".mts", ".cts"].iter();
    let is_source = endings.any(|ending| path.ends_with(ending)) || is_script(path);
    is_source && !has_only_declarations(path)
}

/// The comments at the beginning of a file.
enum Comment<'t> {
    /// `// one line`
    Line(&'t str),
    /// `/* any number of lines */`
    Block(&'t str),
}

fn first_comments(text: &str) -> impl Iterator<Item = Comment<'_>> {
    let mut rest = text.trim_start_matches('\u{feff}');
    if rest.starts_with("#!") {
        rest = rest.split_once('\n').unwrap_or_default().1;
    }
    std::iter::from_fn(move || {
        rest = rest.trim_start();
        let (comment, behind) = if let Some(comment) = rest.strip_prefix("/*") {
            let (comment, behind) = comment.split_once("*/").unwrap_or_default();
            (Comment::Block(comment), behind)
        } else {
            let comment = rest.strip_prefix("//")?;
            let (comment, behind) = comment.split_at(line_end(comment));
            (Comment::Line(comment), behind)
        };
        rest = behind;
        Some(comment)
    })
}

/// What a file asks for with `/// <reference types="node" />`: `types="node" />`. This counts only in the
/// comments at the beginning.
fn referred(text: &str) -> impl Iterator<Item = &str> {
    let tags = first_comments(text).filter_map(|comment| match comment {
        Comment::Line(line) => line
            .strip_prefix('/')?
            .trim_start()
            .strip_prefix("<reference"),
        Comment::Block(_) => None,
    });
    tags.map(str::trim_start)
}

/// Where the types of the tags in a file come from, when it says so itself: `../jsx` in
/// `/** @jsxImportSource ../jsx */`. This counts only in the comments at the beginning, and the last one counts.
pub fn tags_from(text: &str) -> Option<&str> {
    let blocks = first_comments(text).filter_map(|comment| match comment {
        Comment::Block(block) => Some(block),
        Comment::Line(_) => None,
    });
    let said = blocks.flat_map(str::lines).filter_map(|line| {
        let (_, told) = line.split_once('@')?;
        let mut words = told.split_whitespace();
        let is_source = words.next()?.eq_ignore_ascii_case("jsxImportSource");
        is_source.then(|| words.next())?
    });
    said.last()
}

/// What a file gets with `/// <reference`.
enum Told<'t> {
    /// A file, by its path from there.
    File(&'t str),
    /// The types of a package.
    Types(&'t str),
}

/// Reads what [`referred`] finds.
fn told(tag: &str) -> Vec<Told<'_>> {
    let parts: Vec<_> = tag.split(['"', '\'']).collect();
    let pairs = parts.as_chunks().0.iter();
    let told = pairs.filter_map(|[name, value]| match name.trim_matches([' ', '=']) {
        "types" if !value.starts_with('.') => Some(Told::Types(value)),
        "types" | "path" => Some(Told::File(value)),
        _ => None,
    });
    told.collect()
}

/// What a file means for a project that has it.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Part {
    /// The import paths of the files that come with it.
    pub leads: Vec<String>,
    /// The packages whose types it asks for with `/// <reference types="node" />`.
    pub types: Vec<String>,
    /// It declares something for files that do not import it, or asks for others that do.
    pub for_everyone: bool,
    /// The modules to which it adds something without importing them: `declare module "./cart"`. So they do not
    /// come with it.
    pub adds_to: Vec<String>,
    /// The import paths of which it says what they mean, see [`described`].
    pub describes: Vec<String>,
    /// Nothing when nobody has asked for it.
    pub exact: Option<Exact>,
}

/// What somebody has to know of a file who goes the way of the compiler, see [`crate::trail`].
#[derive(Debug, PartialEq, Eq)]
pub struct Exact {
    /// So many of the [`leads`](Part::leads), the first ones, are beyond doubt all that the compiler finds in it. The others only
    /// look like it. Nothing when its text leaves a doubt, or when it declares something for everyone.
    pub sure: Option<usize>,
    /// So long is its text.
    pub length: usize,
    /// It can export what it has from another file.
    pub passes_on: bool,
}

impl Part {
    /// The parts of the library that such a file asks for: `dom` in `/// <reference lib="dom" />`.
    pub fn libraries<'t>(&self, text: &'t str) -> impl Iterator<Item = &'t str> + use<'t> {
        let tags = self.for_everyone.then(|| referred(text));
        tags.into_iter().flatten().flat_map(|tag| {
            let mut parts = tag.split(['"', '\'']);
            let is_library = parts
                .next()
                .is_some_and(|name| name.trim_matches([' ', '=']) == "lib");
            parts.next().filter(|_| is_library)
        })
    }

    /// With all that [`Exact`] has. To find that out takes time, and few need it.
    pub fn exact(path: &str, text: &str) -> Self {
        let mut part = Self::new(path, text);
        let sure = (!part.for_everyone).then(|| sure::imports(path, text, &part.leads));
        part.exact = Some(Exact {
            sure: sure.flatten(),
            length: text.len(),
            passes_on: passes_on(path, text),
        });
        part
    }

    pub fn new(path: &str, text: &str) -> Self {
        let mut part = Self::default();
        let mut before = Before::new(path, text);
        for (spec, front) in quoted(text) {
            part.for_everyone |= front == Front::Module;
            // Many a comment shows how to add something.
            if front == Front::Module && before.sort(spec, front).is_some() {
                part.adds_to.push(spec.to_owned());
            }
            if front.is_import() && before.sort(spec, front) > Some(Sort::Text) {
                part.leads.push(spec.to_owned());
            }
        }
        for tag in referred(text) {
            part.for_everyone = true;
            for told in told(tag) {
                match told {
                    Told::File(path) => part.leads.push(format!("./{path}")),
                    Told::Types(name) => part.types.push(name.to_owned()),
                }
            }
        }
        part.for_everyone |= is_for_everyone(path, text);
        if !part.adds_to.is_empty() && !is_module(path, text) {
            part.describes = std::mem::take(&mut part.adds_to);
        }
        let leads = &part.leads;
        part.adds_to.retain(|path| !leads.contains(path));
        part
    }
}

/// Can a file export something that it has from another one, as `export * from "./cart"` does? Not with
/// `export default function`, and not with `export const`.
fn passes_on(path: &str, text: &str) -> bool {
    let mut places = memmem::find_iter(text.as_bytes(), "export");
    let passes = |at| {
        let at = at + "export".len();
        let mut read = Reader { text, at };
        match read.token() {
            Token::Sign('*' | '{' | '=') | Token::Word("import") => true,
            Token::Word("type") => matches!(read.token(), Token::Sign('*' | '{')),
            Token::Word("default") => {
                const OWN: [&str; 4] = ["abstract", "async", "class", "function"];
                matches!(read.token(), Token::Word(word) if !OWN.contains(&word))
            }
            _ => false,
        }
    };
    places.any(passes) || is_script(path) && text.contains("exports")
}

/// Is there an `import` or `export` outside of everything? What a file without one declares, everyone sees.
/// The compiler takes a JavaScript file that calls `require("x")` or gives something to `exports` for a
/// module of its own kind.
pub fn is_module(path: &str, text: &str) -> bool {
    let is_script = is_script(path);
    let mut read = Reader { text, at: 0 };
    let mut depth = 0_u32;
    // The last two tokens.
    let mut before = (Token::End, Token::End);
    loop {
        let token = read.token();
        let is_member = before.1 == Token::Sign('.');
        let mut ahead = read.clone();
        match token {
            Token::Sign('{') => depth += 1,
            Token::Sign('}') => depth = depth.saturating_sub(1),
            Token::Word("import" | "export") if depth == 0 && !is_member => {
                let is_call = ahead.clone().token() == Token::Sign('(');
                if !is_call && !(token == Token::Word("import") && is_alias(ahead)) {
                    return true;
                }
            }
            Token::Word("require") if is_script && !is_member => {
                let next = [ahead.token(), ahead.token(), ahead.token()];
                if let [Token::Sign('('), Token::Text(_), Token::Sign(')')] = next {
                    return true;
                }
            }
            Token::Word("exports") if is_script => {
                let is_whole = is_member && before.0 == Token::Word("module");
                if (is_whole || !is_member) && is_given(ahead, is_whole) {
                    return true;
                }
            }
            Token::End => return false,
            _ => {}
        }
        before = (before.1, token);
    }
}

/// Does `Row = Shop.Row` come next? Behind `import` that only gives another name to something.
fn is_alias(mut read: Reader) -> bool {
    let mut next = [read.token(), read.token(), read.token()];
    if next[0] == Token::Word("type") && next[1] != Token::Sign('=') {
        next = [next[1], next[2], read.token()];
    }
    let [Token::Word(_), Token::Sign('='), Token::Word(from)] = next else {
        return false;
    };
    from != "require"
}

/// Does `= 1` or `.name = 1` come next? `is_whole`: also the first, as behind `module.exports`.
fn is_given(mut read: Reader, is_whole: bool) -> bool {
    let mut next = read.token();
    let mut can_be = is_whole;
    if next == Token::Sign('.') {
        read.token();
        (next, can_be) = (read.token(), true);
    }
    // Not `==`, and not `=>`.
    can_be && next == Token::Sign('=') && !matches!(read.token(), Token::Sign('=' | '>'))
}

#[cfg(test)]
mod tests {
    use oma_code_core::testing::Project;

    use super::*;

    fn path(text: &str) -> ProjectPath {
        ProjectPath::new(text).unwrap()
    }

    /// Runs with the graph of a project.
    fn with_graph(project: &Project, word: &str, check: impl FnOnce(&Graph)) {
        let context = project.context();
        let scanned = scan(&context, Some(word)).unwrap();
        let disk = Disk::new(&context);
        let own = Own::new(&disk);
        let configs = Configs::new(&disk, &own, true);
        let graph = Graph::new(&context, &disk, &own, &configs, scanned);
        assert_eq!(graph.open(), []);
        check(&graph);
    }

    fn all<'g>(files: impl Iterator<Item = &'g ProjectPath>) -> BTreeSet<ProjectPath> {
        files.cloned().collect()
    }

    fn importers(files: &[(&str, &str)], file: &str) -> Vec<String> {
        let mut out = Vec::new();
        with_graph(&Project::new(files), "", |graph| {
            let files = all(graph.importers(&path(file)));
            out = files.iter().map(ToString::to_string).collect();
        });
        out
    }

    #[test]
    fn import_names_follow_the_numbers_of_the_files_that_were_read() {
        let (mut files, mut known) = (Vec::new(), HashMap::default());
        let made = BTreeSet::new();
        let listed = [path("a.ts"), path("cart/index.ts"), path("last.ts")];
        index(&mut files, &mut known, listed.iter(), &made, |_| false);
        assert_eq!(known["cart"].files, [(Form::Index, 1)]);
        index(&mut files, &mut known, listed.iter(), &made, |_| {
            panic!("already indexed")
        });

        let read = &listed[1..];
        index(&mut files, &mut known, read.iter(), &made, |_| false);
        assert!(!known.contains_key("a"));
        assert_eq!(known["cart"].files, [(Form::Index, 0)]);
        assert_eq!(known["last"].files, [(Form::File, 1)]);

        let more = [path("cart.js"), path("cart/index.ts"), path("last.ts")];
        let made = BTreeSet::from([path("cart.js")]);
        index(&mut files, &mut known, more.iter(), &made, |_| false);
        assert_eq!(known["cart"].files, [(Form::File, 0), (Form::Index, 1)]);
        assert!(known["cart"].is_written);
        assert!(!known.contains_key("a"));
    }

    #[test]
    fn a_generated_script_stops_counting_as_written_even_at_the_same_number() {
        let (mut files, mut known) = (Vec::new(), HashMap::default());
        let paths = [path("cart.js"), path("cart.d.ts")];
        let ignored = |file: &ProjectPath| file == &paths[1];
        index(
            &mut files,
            &mut known,
            paths.iter(),
            &BTreeSet::new(),
            ignored,
        );
        assert!(known["cart"].is_written);
        let made = BTreeSet::from([paths[0].clone()]);
        index(&mut files, &mut known, paths.iter(), &made, ignored);
        assert!(!known["cart"].is_written);
        assert_eq!(known["cart"].files, [(Form::File, 0), (Form::File, 1)]);
    }

    #[test]
    fn source_files_include_declarations_and_frameworks() {
        for file in [
            "app.vue", "a.mdx", "b.astro", "c.svelte", "x.d.ts", "ui.jsx", "m.mts",
        ] {
            assert!(is_source(&path(file)), "{file}");
        }
        for file in ["tsconfig.json", "icon.svg", "script.py"] {
            assert!(!is_source(&path(file)), "{file}");
        }
    }

    #[test]
    fn a_text_without_the_blanks_at_its_end() {
        for text in [
            "",
            " ",
            "from",
            "from ",
            "from\t \n",
            "from\r\n",
            "from\r\n  ",
            "from\u{b} ",
            "from\u{a0} ",
            "from \u{a0}",
            "from \u{3000}\n",
            "\u{2003} ",
            "né ",
            "né",
            "from\0 ",
        ] {
            assert_eq!(trimmed(text), text.trim_end(), "{text:?}");
        }
    }

    #[test]
    fn paths_in_a_text() {
        for (text, paths) in [
            ("import a from './a'; import \"b\"", vec!["./a", "b"]),
            ("export * from \"@scope/c\"", vec!["@scope/c"]),
            (
                "import(/* webpackChunkName: 'x' */ './my file')",
                vec!["./my file"],
            ),
            ("import(/* x */ 'a'); import b from 'c d'", vec!["a", "c d"]),
            ("require ( 'd' ) + 'e'", vec!["d"]),
            ("jest.mock('../f', () => ({ g: 'g' }))", vec!["../f"]),
            ("jest.mock('..'); x('...', '.f')", vec![".."]),
            ("don't './h' it's", vec!["./h"]),
            ("<a href=\"/i\">text/html</a>", vec![]),
            ("fetch('src/j'); x('#k', '~', 'l m/n')", vec!["src/j", "#k"]),
            ("import '.'; import '..'", vec![".", ".."]),
            // The first one is nothing, and must not hide the second.
            (
                "case 'import': return import('./n')",
                vec![": return import(", "./n"],
            ),
            (
                "import a from './from'; import 'o'",
                vec!["./from", "; import ", "o"],
            ),
            ("import o from ''", vec![]),
            ("import p from '", vec![]),
        ] {
            let found: Vec<_> = quoted(text).map(|(path, _)| path).collect();
            assert_eq!(found, paths, "{text}");
        }
    }

    #[test]
    fn what_is_really_an_import() {
        let text = "
            /// <reference path=\"./a.d.ts\" />
            /// <reference types='b/c' />
            import './d'; import('./e'); require('./f');
            build({ entries: ['./g.ts', \"h/i\"] });
            /* <reference path=\"./j\" /> */";
        let real = quoted(text).filter(|(_, front)| front.is_import());
        let real: Vec<_> = real.map(|(path, _)| path).collect();
        assert_eq!(real, ["./d", "./e", "./f"]);
        assert_eq!(quoted(text).count(), 8);
    }

    #[test]
    fn what_a_path_can_be() {
        const IMPORT: Option<Sort> = Some(Sort::Import);
        const LIKELY: Option<Sort> = Some(Sort::Likely);
        const NOTED: Option<Sort> = Some(Sort::Noted);
        const TEXT: Option<Sort> = Some(Sort::Text);
        const QUOTED: Option<Sort> = Some(Sort::Quoted);
        for (file, text, expected) in [
            ("a.ts", "import a from './b'", IMPORT),
            ("a.ts", "export {\n  a\n} from './b'", IMPORT),
            ("a.ts", "import a = require('./b')", IMPORT),
            ("a.ts", "import type a =\n  require('./b')", LIKELY),
            ("a.ts", "const a = import('./b')", LIKELY),
            ("a.ts", "/* a */ import './b'", NOTED),
            // Any of these can stand in a longer text, or in a comment.
            ("a.ts", "f('*/*')\nimport './b'", LIKELY),
            ("a.ts", "`\nimport './b'\n`", LIKELY),
            ("a.ts", "f(\"import './b'\")", LIKELY),
            ("a.ts", "import \"import './b'\"", LIKELY),
            ("a.ts", "// `\nimport './b'", LIKELY),
            ("a.ts", "/* ` */\nimport './b'", IMPORT),
            ("a.ts", "const a = require('./b')", TEXT),
            ("a.ts", "const important = require('./b')", TEXT),
            ("a.js", "const a = require('./b')", LIKELY),
            ("a.ts", "f('./b')", QUOTED),
            ("a.ts", "let a: { /* c */ './b'?: 1 }", QUOTED),
            ("a.ts", "a = { from: 1, /* c */ './b': 1 }", QUOTED),
            ("a.vue", "import './b'", IMPORT),
            ("a.vue", "// import './b'", IMPORT),
            ("a.vue", "f('./b')", QUOTED),
            ("a.ts", "declare module './b' {}", TEXT),
            ("a.vue", "declare module './b' {}", TEXT),
            ("a.mdx", "import a from './b'", IMPORT),
            ("a.mdx", "```ts\nimport a from './b'\n```", None),
            ("a.ts", "// import './b'", None),
            ("a.ts", "/* import './b' */", None),
            ("a.ts", "/*\n * import './b'\n */", None),
            ("a.ts", "/*\n * see './b'\n */", None),
            ("a.ts", "a = `b`;\n// `a` is `import('./b')`, too", None),
            ("a.ts", "/** @type {import('./b').B} */", None),
            ("a.ts", "/**\n * @type {A<import('./b').B>}\n */", None),
            // Without an element a brace in a comment is only a brace.
            ("a.ts", "/**\n * a({ b: () => import('./b') })\n */", None),
            (
                "a.tsx",
                "/**\n * a({ b: () => import('./b') })\n */\n<b></b>",
                NOTED,
            ),
            ("a.js", "/** @type {import('./b').B} */", IMPORT),
            ("a.js", "/**\n * @import { B } from './b'\n */", IMPORT),
            (
                "a.js",
                "/**\n * @import {\n *   B\n * } from './b'\n */",
                IMPORT,
            ),
            ("a.js", "/** import './b' */", None),
            // Something in front of the path can have ended the comment, or what looks like one.
            ("a.ts", "/*\n// a */ import './b'", NOTED),
            ("a.ts", "// a\u{2028}import './b'", NOTED),
            ("a.ts", "class A {\n* b() {} } import './b'", NOTED),
            ("a.js", "`\n// ${require('./b')}`", NOTED),
            ("a.js", "`\n// ` + require('./b')", NOTED),
            ("a.js", "'a \\\n// ' + require('./b')", NOTED),
            ("a.tsx", "<a>\n  // {import('./b')}\n</a>", NOTED),
            ("a.ts", "`\n/* @a ${import('./b')} */`", NOTED),
        ] {
            let found = |tools| {
                let sought = Sought {
                    tools,
                    ..Sought::new(None)
                };
                let seen = Seen::new(&path(file), text, &sought);
                let imports = seen.imports.iter().map(|(path, sort, _)| (path, *sort));
                let texts = seen.texts.iter().map(|(path, sort)| (path, *sort));
                let is_wanted = |(written, _): &(&Written, Sort)| match written {
                    Written::Relative(path) => path == "b",
                    _ => false,
                };
                let found = imports.chain(texts).find(is_wanted);
                found.map(|(_, sort)| sort)
            };
            assert_eq!(found(true), expected, "{file}: {text}");
            let followed = expected.filter(|sort| *sort != Sort::Quoted);
            assert_eq!(found(false), followed, "{file}: {text}");
        }
    }

    #[test]
    fn what_comes_with_a_file() {
        let leads = |text: &str| Part::new("a.ts", text).leads;
        let text = "/// <reference types='node' />\n/// <reference path=\"b.d.ts\" />\n\
            import a from './a';\nexport * from \"c\";\nimport type {\n  D,\n} from 'd/e';\n\
            import f = require('f');\ntype G = import('g').G;\nconst no = 'h/i';\n";
        assert_eq!(leads(text), ["./a", "c", "d/e", "f", "g", "./b.d.ts"]);
        assert_eq!(Part::new("a.ts", text).types, ["node"]);
        let text = "/// <reference lib=\"dom\" />\n///<reference types=\"./b\"/>\n\
            /// <reference resolution-mode='import' types = 'c'/>\n";
        assert_eq!(leads(text), ["././b"]);
        assert_eq!(Part::new("a.ts", text).types, ["c"]);
        let text = "const a = require('a');\nrequire('b');\nimport c = require('c');\n";
        assert_eq!(leads(text), ["c"]);
        assert_eq!(Part::new("a.js", text).leads, ["a", "b", "c"]);
        // These only tell how something is used.
        let text =
            "/**\n * import { a } from 'a';\n */\n// import 'b';\nimport 'c'; // import 'd'\n";
        assert_eq!(leads(text), ["c", "d"]);
        let text = "const a = import(/* b */ 'c');\ntype D = {\n/** e */\n'f'?: 1;\n/** g */\n'h': 1;\n};\n";
        assert_eq!(leads(text), ["c"]);
        let adds_to = |text: &str| Part::new("a.ts", text).adds_to;
        let text = "declare module './a' {}\ndeclare module \"b\" {}\n";
        assert_eq!(adds_to(&format!("export {{}};\n{text}")), ["./a", "b"]);
        assert_eq!(
            adds_to(&format!("{text}import type {{}} from 'b';\n")),
            ["./a"]
        );
        let shown = "// declare module 'c' {}\n/**\n * declare module 'd' {}\n */\n";
        assert_eq!(
            adds_to(&format!("export {{}};\n{shown}{text}")),
            ["./a", "b"]
        );
        assert_eq!(adds_to(text), [""; 0]);
        // In a file that is no module they say all that anybody knows.
        let describes = |text: &str| Part::new("a.d.ts", text).describes;
        assert_eq!(describes(&format!("{shown}{text}")), ["./a", "b"]);
        assert_eq!(describes(&format!("export {{}};\n{text}")), [""; 0]);
        let speaks = |text: &str| Part::new("a.ts", text).for_everyone;
        assert!(speaks("/// <reference types='node' />\nexport {};\n"));
        assert!(speaks("export {};\ndeclare global {}\n") && speaks("declare module '*.svg';\n"));
        assert!(speaks("var a = 1;\n") && !speaks("export const a = 1;\n"));
    }

    #[test]
    fn when_a_text_says_beyond_doubt_what_comes_with_it() {
        let sure = |file: &str, text: &str| Part::exact(file, text).exact.unwrap().sure;
        let is_sure = |text| sure("a.ts", text).is_some();
        for text in [
            "import a, { type B } from './a';",
            "import type {\n  A,\n} from './a'\nimport './b'\n",
            "export * from './a';\nexport type { B } from './b';",
            "'use client'\nimport * as a from './a'\nimport b, * as c from './b'",
            "import {\n  // import './b';\n  a, // }\n} from './a';",
            "// import './a';\n/**\n * import './b';\n */\nexport {}",
            "import { a } from './a';\n// The last import.\nexport { a };",
            "import './a';\nconst hot = import.meta.hot;\nimport A = B.C;",
            "export type A =\n  | '@import'\n  | '@layer';",
            "export declare const a: 1;",
            "export type A = 1;",
            "export = a;",
        ] {
            assert!(is_sure(text), "{text}");
        }
        for text in [
            // Something else stands in front of it.
            "export function a() {}\nimport './a';",
            "const a = 1;\nexport { a };",
            "export const a = <pre>\nb;\nimport './a';\n</pre>;",
            "<<<<<<< a\nimport './a';\n=======\nimport './b';\n>>>>>>> b",
            // A call can stand anywhere.
            "import './a';\nexport const b = () => import('./b');",
            "export type A = import('./a').A;",
            "import './a';\nconst b = import.defer('./b');",
            "/** {@link import('./a').A} */\nimport './b';",
            // The compiler takes it for something else.
            "export {};\nkit.import('./a');",
            "import a from `./a`;",
            "export {};\nnamespace A {\n  import './a';\n}",
            "export {};\n/*\nimport './a';\n*/",
            "export const a = `\nimport './a';\n`;",
            // The compiler needs its syntax tree anyway.
            "const a = 1;",
            "/// <reference types='a' />\nimport './a';",
            "import './a';\ndeclare global { var a: 1 }",
            "import './a';\ndeclare module './b' {}",
            "import './a';\ndeclare module // Why?\n  './b' {}",
            // It looks for the file in another way.
            "import a = require('./a');",
            "import source a from './a';",
            "import defer * as a from './a';",
            "import './\\x61';",
            "import a from './a' with { 'resolution-mode': 'import' };",
            // Somebody is in the middle of writing it.
            "import { A, from './a';",
            "import { A } './a';",
            "import * a from './a';",
            "import*/ { A } from './a';",
            "// Why?\rimport './a';\nimport './b';",
            "// Why?\r/// <reference types='a' />\nexport const b = 1;",
            "import new from './a';",
            "import a from './a",
            "import { A }\nimport './a';",
            "import './a';\nimport { B } './b';",
            "import './a';\nimport b require('./b');",
            "export type A = '@charset | '@import' | '@layer';",
            "import './a';\nexport { b } './b';",
            "export => 1;",
            "export type in = 1;",
        ] {
            assert!(!is_sure(text), "{text}");
        }
        let tags = "/** @jsxImportSource kit */\nexport const a = 1;";
        assert!(is_sure(tags) && sure("a.tsx", tags).is_none());
        assert_eq!(sure("a.js", "import './a';"), None);
        let named = "import './a';\nexport as Shop;";
        assert_eq!(sure("a.d.ts", named), None);
        // Not every path behind a `from` is imported.
        for text in ["Buffer.from('./b');", "export default from './b';"] {
            let text = format!("import './a';\n{text}");
            assert_eq!(Part::new("a.ts", &text).leads.len(), 2, "{text}");
            assert_eq!(sure("a.ts", &text), Some(1), "{text}");
        }
    }

    #[test]
    fn who_can_pass_something_on() {
        for (file, text, expected) in [
            ("a.ts", "export * from './a';", true),
            ("a.ts", "export type { A } from './a';", true),
            ("a.ts", "import { a } from './a';\nexport { a };", true),
            ("a.ts", "import a from './a';\nexport default a;", true),
            ("a.ts", "export import A = B.C;", true),
            ("a.d.ts", "import a = require('./a');\nexport = a;", true),
            ("a.js", "module.exports = require('./a');", true),
            ("a.ts", "export const a = 1;\nexport type A = 1;", false),
            ("a.ts", "export default async function () {}", false),
            ("a.ts", "export default class {}", false),
            ("a.ts", "const exports = 1;", false),
        ] {
            assert_eq!(super::passes_on(file, text), expected, "{text}");
        }
    }

    #[test]
    fn who_says_which_elements_there_are() {
        for (text, expected) in [
            (
                "namespace JSX { interface IntrinsicElements { 'shop-card': {} } }",
                true,
            ),
            ("export type IntrinsicElements = { 'shop-card': {} };", true),
            ("export { type Tags as IntrinsicElements };", true),
            ("export type Name = keyof JSX.IntrinsicElements;", false),
            ("export const one = <shop-card />;", false),
        ] {
            let project = Project::new(&[("a.tsx", text), ("b.ts", "")]);
            with_graph(&project, "", |graph| {
                assert_eq!(graph.has_elements(), expected)
            });
        }
    }

    #[test]
    fn who_declares_for_everyone() {
        for (file, text, expected) in [
            ("a.ts", "import 'x'", false),
            ("a.ts", "// import\nconst a = 'export {}'", true),
            ("a.ts", "namespace A { export const b = 1 }", true),
            ("a.ts", "const a = 1;\nexport { a }", false),
            ("a.ts", "const a = import('x')", true),
            ("a.ts", "import A = B.C;", true),
            ("a.ts", "import type A = B.C;", true),
            ("a.ts", "import A = require('x')", false),
            ("a.ts", "import type A = require('x')", false),
            ("a.ts", "import type A from 'x'", false),
            ("a.ts", "import type from 'x'", false),
            ("a.ts", "export import A = B.C;", false),
            ("a.ts", "export type A = B;", false),
            ("a.ts", "export {}; declare global { }", true),
            ("a.ts", "export {}; declare module 'x' { }", true),
            ("a.ts", "export {}; declare module /* y */ 'x' { }", true),
            ("a.ts", "export {}; declare module X { }", false),
            (
                "a.ts",
                "export const a = ['module', 'b', 'global', {}]",
                false,
            ),
            ("a.d.ts", "declare const a: 1; export = a;", false),
            ("a.d.ts", "export as namespace A; export {}", true),
            ("a.js", "const a = require('x')", false),
            ("a.ts", "const a = require('x')", true),
            ("a.js", "function a() { exports.b = 1 }", false),
            ("a.js", "module.exports = 1", false),
            ("a.js", "module.exports.a = 1", false),
            ("a.js", "var a = 1", true),
            // The compiler takes none of these for a module.
            ("a.js", "// require('x')\nvar a = 1", true),
            ("a.js", "a.require('x'); require('x', 1)", true),
            ("a.js", "exports = 1; exports.a == 1; exports => 1", true),
            ("a.js", "module.exports.a.b = 1; b.exports.a = 1", true),
            ("a.js", "a.import.b; a.export.c", true),
        ] {
            assert_eq!(speaks_for_everyone(file, text), expected, "{text}");
        }
        for (text, expected) in [
            ("/// <reference types='x' />\nexport {}", true),
            (
                "#!/usr/bin/node\r\n/* one */ // two\r\n///<reference path='x' />",
                true,
            ),
            ("\u{feff}\n/* one */ /// <reference path='x' />", true),
            ("// <reference types='x' />\nexport {}", false),
            ("/* /// <reference types='x' /> */ export {}", false),
            // The compiler reads none behind the first statement.
            ("export {}\n/// <reference types='x' />", false),
            ("'use strict'; /// <reference types='x' />", false),
        ] {
            assert_eq!(referred(text).next().is_some(), expected, "{text}");
        }
        assert!(has_only_declarations("a.d.mts"));
        assert!(!has_only_declarations("a.mts"));
    }

    #[test]
    fn importers_by_a_relative_path() {
        let files = [
            ("src/cart.ts", ""),
            ("src/a.ts", "import './cart'"),
            ("src/b.ts", "import './cart.js'"),
            ("src/deep/c.ts", "import '../cart.ts'"),
            ("src/d.ts", "import './Cart'"),
            ("src/other/cart.ts", "import './cart'"),
            ("src/other/e.ts", "import './cart'"),
        ];
        assert_eq!(
            importers(&files, "src/cart.ts"),
            ["src/a.ts", "src/b.ts", "src/d.ts", "src/deep/c.ts"]
        );
    }

    #[test]
    fn a_file_that_says_where_its_tags_come_from() {
        for (text, expected) in [
            ("/** @jsxImportSource ../jsx */\n<p />", Some("../jsx")),
            (
                "#!/usr/bin/env node\n// @jsxImportSource no\n/*\n * @jsx h\n * @JSXImportSource  @acme/jsx, really\n */",
                Some("@acme/jsx,"),
            ),
            (
                "/* @jsxImportSource a */ /* @jsxImportSource b */",
                Some("b"),
            ),
            ("/** @jsxImportSource */ import 'a'", None),
            ("import 'a'; /** @jsxImportSource b */", None),
        ] {
            assert_eq!(tags_from(text), expected, "{text}");
        }
        let page = "/** @jsxImportSource ./jsx */\n<p />";
        let files = [
            (
                "tsconfig.json",
                r#"{"compilerOptions": {"jsx": "react-jsx", "jsxImportSource": "./other"}}"#,
            ),
            ("jsx/jsx-runtime.ts", ""),
            ("jsx/jsx-dev-runtime.ts", ""),
            ("page.tsx", page),
            (
                "test/tsconfig.json",
                r#"{"compilerOptions": {"jsx": "react-jsxdev"}}"#,
            ),
            ("test/jsx/jsx-dev-runtime.ts", ""),
            ("test/page.tsx", page),
        ];
        assert_eq!(importers(&files, "jsx/jsx-runtime.ts"), ["page.tsx"]);
        assert_eq!(
            importers(&files, "jsx/jsx-dev-runtime.ts"),
            Vec::<String>::new()
        );
        assert_eq!(
            importers(&files, "test/jsx/jsx-dev-runtime.ts"),
            ["test/page.tsx"]
        );
    }

    #[test]
    fn a_text_that_only_looks_like_an_import() {
        let project = Project::new(&[
            ("src/index.ts", ""),
            ("src/a.ts", "import '.'"),
            ("src/b.ts", "import './a'"),
            ("build.js", "build({ entries: ['./src/index.ts'] })"),
            ("run.js", "import './build'"),
        ]);
        with_graph(&project, "", |graph| {
            let index = path("src/index.ts");
            let [a, b, build, run] = ["src/a.ts", "src/b.ts", "build.js", "run.js"].map(path);
            let importers = [build.clone(), a.clone()];
            // The second time it is known already.
            for _ in 0..2 {
                assert_eq!(all(graph.importers(&index)), importers.clone().into());
            }
            let reach = [index.clone(), a.clone(), b.clone(), build, run];
            assert_eq!(graph.reach([index.clone()]).unwrap(), reach.into());
            assert_eq!(
                graph.loading([index.clone()]).unwrap(),
                [index, a, b].into()
            );
        });
    }

    #[test]
    fn a_text_that_leads_nowhere() {
        let files = [
            ("src/cart/index.ts", ""),
            ("src/cart/total.ts", ""),
            // It is no import, and nothing is there that a tool could read.
            ("a.ts", "fetch('api/total', { type: 'text/html' })"),
            ("b.ts", "load('./gone/total'); load('src/gone/total')"),
            ("c.vue", "<script>load('./gone/total')</script>"),
            ("d.ts", "a = { 'api/total': 1 }"),
            ("e.ts", "load('./src/cart/total.ts')"),
            ("f.vue", "<script>load('./src/cart/total')</script>"),
            ("g.ts", "import('./gone/total')"),
            ("h.ts", "const { total } = require('./gone/total')"),
            ("i.ts", "declare module 'gone/total' {}"),
        ];
        let expected = ["e.ts", "f.vue", "g.ts", "h.ts", "i.ts"];
        assert_eq!(importers(&files, "src/cart/total.ts"), expected);
        assert_eq!(importers(&files, "src/cart/index.ts"), ["g.ts"]);
    }

    #[test]
    fn what_a_page_brings_in() {
        let files = [
            ("cart.ts", ""),
            ("a.mdx", "import { cart } from './cart'\n\n{cart.total}\n"),
            ("b.mdx", "```ts\nimport { cart } from './cart'\n```\n"),
            (
                "c.mdx",
                "import { cart } from './cart'\n\nexport const total = cart.total\n",
            ),
            ("d.ts", "import A from './a.mdx'"),
            ("e.ts", "import B from './b.mdx'"),
            ("f.ts", "import C, { total } from './c.mdx'"),
        ];
        with_graph(&Project::new(&files), "", |graph| {
            let cart = path("cart.ts");
            assert_eq!(
                all(graph.importers(&cart)),
                ["a.mdx", "c.mdx"].map(path).into()
            );
            let reach = graph.reach([cart.clone()]).unwrap();
            let expected = ["a.mdx", "c.mdx", "cart.ts", "f.ts"];
            assert_eq!(reach, expected.map(path).into());
            // A project with `d.ts` has `cart.ts`, too.
            let loading = graph.loading([cart]).unwrap();
            let expected = ["a.mdx", "c.mdx", "cart.ts", "d.ts", "f.ts"];
            assert_eq!(loading, expected.map(path).into());
        });
    }

    #[test]
    fn what_a_missing_file_can_have() {
        let files = [
            ("package.json", r#"{"name": "shop"}"#),
            ("tools/total.ts", ""),
            ("tools/kit/package.json", r#"{"name": "@acme/kit"}"#),
            ("tools/kit/total.ts", ""),
            ("packages/cart/package.json", r#"{"name": "@acme/cart"}"#),
            ("packages/cart/src/total.ts", ""),
            // Nothing says that this is a package of its own.
            ("packages/plain/package.json", "{}"),
            ("packages/plain/total.ts", ""),
            ("a.ts", "import { sum } from './tools/gone'"),
            ("b.ts", "import { sum } from './Packages/old/src/gone'"),
            ("c.ts", "import { sum } from './gone'"),
            ("d.ts", "import { sum } from './packages/cart/gone'"),
            // There is no `index.ts` in that folder.
            ("tools/kit/e.ts", "import { sum } from '..'"),
        ];
        let all = ["a.ts", "b.ts", "c.ts", "tools/kit/e.ts"];
        for (file, expected) in [
            ("tools/total.ts", &all[..]),
            ("tools/kit/total.ts", &["a.ts", "c.ts", "tools/kit/e.ts"]),
            // It can be the folder `old` under another name.
            ("packages/cart/src/total.ts", &["b.ts", "c.ts", "d.ts"]),
            ("packages/plain/total.ts", &all),
        ] {
            assert_eq!(importers(&files, file), expected, "{file}");
        }
    }

    #[test]
    fn files_that_are_imported_by_another_name() {
        let files = [
            ("src/ui/index.ts", ""),
            ("src/a.ts", "import './ui'"),
            ("src/ui/b.ts", "import '.'"),
            ("src/button.ios.tsx", ""),
            ("src/c.ts", "import './button'"),
            ("src/theme.d.css.ts", ""),
            ("src/d.ts", "import './theme.css'"),
        ];
        assert_eq!(
            importers(&files, "src/ui/index.ts"),
            ["src/a.ts", "src/ui/b.ts"]
        );
        assert_eq!(importers(&files, "src/button.ios.tsx"), ["src/c.ts"]);
        assert_eq!(importers(&files, "src/theme.d.css.ts"), ["src/d.ts"]);
    }

    #[test]
    fn a_path_that_leads_nowhere_can_mean_every_file_of_that_name() {
        let files = [
            ("ui/src/types.ts", ""),
            ("a.ts", "import './types'"),
            ("b.ts", "import '~/generated/types'"),
            ("c.ts", "import './types/deep'"),
            ("App/package.json", r#"{"name": "app"}"#),
            ("App/src/types.ts", ""),
            ("App/d.ts", "import './generated/types'"),
            ("App/e.ts", "import '../ui/types'"),
            ("App/f.ts", "import '~/types'"),
            // This is a package that comes from elsewhere.
            ("App/g.ts", "/// <reference types='types' />"),
        ];
        let expected = ["App/e.ts", "App/f.ts", "a.ts", "b.ts"];
        assert_eq!(importers(&files, "ui/src/types.ts"), expected);
        // What a relative path means is in the package into which it leads.
        let expected = ["App/d.ts", "App/e.ts", "App/f.ts", "a.ts", "b.ts"];
        assert_eq!(importers(&files, "App/src/types.ts"), expected);
    }

    #[test]
    fn a_path_that_leads_nowhere_can_bring_in_everything() {
        let config = r##"{"compilerOptions": {"baseUrl": ".", "paths": {"~/*": ["./src/*"]}}}"##;
        let files = [
            ("tsconfig.json", config),
            ("src/basket.ts", ""),
            ("src/logo.svg", ""),
            ("src/Icon.vue", ""),
            ("a.ts", "import { total } from './src/cart'"),
            ("b.ts", "export * from '~/cart'"),
            ("c.ts", "const cart = await import('./src/cart')"),
            ("d.js", "const { total } = require('./src/cart')"),
            // These bring in nothing that has a name, or they are no imports.
            ("e.ts", "write(\"import { total } from './src/${name}'\")"),
            ("g.ts", "import './src/cart'"),
            ("h.ts", "/// <reference path='./src/cart.ts' />"),
            ("i.ts", "read('./src/cart'); paint('#fff')"),
            // These are there, or nobody says that they should be.
            (
                "j.ts",
                "import logo from './src/logo.svg?url'; import L from '~/Logo.svg'",
            ),
            ("k.ts", "import Icon from './src/icon.vue'"),
            (
                "l.ts",
                "import { total } from 'cart'; import kit from '@acme/kit'",
            ),
            ("m.ts", "import { total } from '@/cart'"),
        ];
        let expected = ["a.ts", "b.ts", "c.ts", "d.js"];
        assert_eq!(importers(&files, "src/basket.ts"), expected);
        with_graph(&Project::new(&files), "", |graph| {
            let mut modules = Modules::default();
            graph.add(&path("src/basket.ts"), &mut modules);
            for (spec, means, meant) in [
                ("./src/cart", true, true),
                ("~/cart", true, true),
                ("@/cart", false, true),
                ("./src/basket", true, true),
                ("@/basket", true, true),
                ("shop/basket", true, true),
                ("cart", false, false),
                ("@acme/kit", false, false),
                ("./src/logo.svg", false, true),
            ] {
                let from = path("a.ts");
                assert_eq!(graph.means(spec, &from, &modules), means, "{spec}");
                assert_eq!(graph.is_meant_here(spec, &from), meant, "{spec}");
            }
            // The compiler cannot take any of them for an importer.
            let loading = graph.loading([path("src/basket.ts")]).unwrap();
            assert_eq!(loading, [path("src/basket.ts")].into());
        });
    }

    #[test]
    fn what_a_path_that_leads_nowhere_cannot_bring_in() {
        let config = r#"{"compilerOptions": {"paths": {
            "@acme/*": ["./packages/*/src"], "~/*": ["./packages/web/src/*"],
            "kit": ["./node_modules/kit-next"]}}}"#;
        let web = r#"{"name": "web", "dependencies": {"@acme/icons": "^1.0.0"}}"#;
        let files = [
            ("tsconfig.json", config),
            ("packages/cart/package.json", r#"{"name": "@acme/cart"}"#),
            ("packages/cart/src/index.ts", ""),
            ("packages/web/package.json", web),
            ("packages/web/src/total.ts", ""),
            // It is something of the package into which the path leads.
            ("packages/web/a.ts", "import { total } from './gone'"),
            ("packages/web/b.ts", "import { total } from '~/gone'"),
            ("packages/web/c.ts", "import { total } from '../cart/gone'"),
            // A package of the repository, one from elsewhere, and one of which nobody says anything.
            (
                "packages/web/d.ts",
                "import { total } from '@acme/cart/gone'",
            ),
            ("packages/web/e.ts", "import { Icon } from '@acme/icons'"),
            ("packages/web/f.ts", "import { total } from '@acme/kit'"),
            (
                "packages/web/j.ts",
                "import { a } from 'kit'; import { b } from '../../node_modules/kit/b'",
            ),
            // A build can make what is in such a folder. But this template is not in use.
            ("packages/web/g.ts", "import { total } from './.made/gone'"),
            (".agents/shop/h.ts", "import { total } from '../gone'"),
            (
                ".agents/shop/i.ts",
                "import { total } from '../../packages/web/gone'",
            ),
        ];
        let of = |names: &str| {
            let at = |name| match name {
                "h" | "i" => format!(".agents/shop/{name}.ts"),
                _ => format!("packages/web/{name}.ts"),
            };
            names.split(' ').map(at).collect::<Vec<_>>()
        };
        let total = "packages/web/src/total.ts";
        assert_eq!(importers(&files, total), of("i a b f g"));
        let cart = "packages/cart/src/index.ts";
        assert_eq!(importers(&files, cart), of("c d f"));
        with_graph(&Project::new(&files), "", |graph| {
            for (spec, file, expected) in [
                ("./gone", "packages/web/a.ts", true),
                ("~/gone", "packages/web/b.ts", true),
                ("@acme/cart/gone", "packages/web/d.ts", true),
                ("@acme/cart", "packages/web/d.ts", false),
                ("@acme/icons", "packages/web/e.ts", false),
                ("@acme/kit", "packages/web/f.ts", true),
                ("kit", "packages/web/j.ts", false),
                ("./.made/gone", "packages/web/g.ts", true),
                ("../gone", ".agents/shop/h.ts", false),
                ("../../packages/web/gone", ".agents/shop/i.ts", true),
            ] {
                assert_eq!(graph.is_lost(spec, &path(file)), expected, "{spec}");
                let is_own = spec == "@acme/cart";
                assert_eq!(
                    graph.is_meant_here(spec, &path(file)),
                    expected || is_own,
                    "{spec}"
                );
            }
        });
    }

    /// Which file `@/cart` means says the config of the file with the import, whatever that of another app says.
    #[test]
    fn a_path_that_leads_somewhere_only_in_other_projects() {
        let own = r#"{"compilerOptions": {"paths": {"@/*": ["./*"], "@/ui/*": ["./parts/*"]}}}"#;
        let files = [
            ("shop/tsconfig.json", own),
            (
                "shop/package.json",
                r##"{"name": "shop", "imports": {"#lib/*": "./lib/*.ts"}}"##,
            ),
            ("shop/cart.ts", ""),
            ("shop/lib/cart.ts", ""),
            ("shop/ui/box.ts", ""),
            (
                "shop/a.ts",
                "import { sum } from '@/cart'; import { rate } from '#lib/cart'",
            ),
            // The compiler takes only the pattern that fits best.
            ("shop/b.ts", "import { Box } from '@/ui/box'"),
            ("web/tsconfig.json", own),
            (
                "web/package.json",
                r##"{"name": "web", "imports": {"#lib/*": "./lib/*.ts"}}"##,
            ),
            ("web/basket.ts", ""),
            ("web/a.ts", "import { sum } from '@/cart'"),
            ("web/b.ts", "import { rate } from '#lib/cart'"),
            ("web/c.ts", "import { sum } from '@/basket'"),
            // Its config says nothing about the path.
            ("plain/tsconfig.json", "{}"),
            ("plain/deep/cart.ts", ""),
            ("plain/a.ts", "import { sum } from '@/cart'"),
            // Only the one to which this config refers does, and nobody lists a file like `b.vue`.
            (
                "parts/tsconfig.json",
                r#"{"files": [], "references": [{"path": "./all.json"}]}"#,
            ),
            ("parts/all.json", own),
            ("parts/cart.ts", ""),
            ("parts/a.ts", "import { sum } from '@/cart'"),
            (
                "parts/b.vue",
                "<script>import { sum } from '@/cart'</script>",
            ),
        ];
        with_graph(&Project::new(&files), "", |graph| {
            for (spec, file, is_lost) in [
                ("@/cart", "shop/a.ts", false),
                ("#lib/cart", "shop/a.ts", false),
                ("@/ui/box", "shop/b.ts", true),
                ("@/cart", "web/a.ts", true),
                ("#lib/cart", "web/b.ts", true),
                ("@/basket", "web/c.ts", false),
                ("@/cart", "plain/a.ts", false),
                ("@/cart", "parts/a.ts", false),
                ("@/cart", "parts/b.vue", false),
            ] {
                let found = graph.is_lost(spec, &path(file));
                assert_eq!(found, is_lost, "{spec} in {file}");
            }
        });
        let lost = ["web/a.ts", "web/b.ts", "web/c.ts"];
        assert_eq!(importers(&files, "web/basket.ts"), lost);
        // What leads to nothing can mean every file of that name, too.
        let named = ["plain/a.ts", "web/a.ts", "web/b.ts"];
        assert_eq!(importers(&files, "plain/deep/cart.ts"), named);
        // Without the app that has files with these names it is the same.
        let others = files.iter().filter(|(path, _)| !path.starts_with("shop/"));
        let others: Vec<_> = others.copied().collect();
        assert_eq!(importers(&others, "web/basket.ts"), lost);
        assert_eq!(importers(&others, "plain/deep/cart.ts"), named);
    }

    /// Most of these paths lead nowhere, so whoever has one in its code can have everything from there.
    #[test]
    fn a_path_in_a_line_that_begins_like_a_comment() {
        let files = [
            (
                "tsconfig.json",
                r#"{ "compilerOptions": { "paths": { "@/*": ["./src/*"] } } }"#,
            ),
            ("src/cart.ts", "export const total = 1;"),
            (
                "src/example.tsx",
                "/**\n * load({ total: () => import('./gone') })\n */\nexport const a = <b></b>;",
            ),
            (
                "src/alias.tsx",
                "/**\n * load({ total: () => import('@/gone') })\n */\nexport const a = <b></b>;",
            ),
            (
                "src/shown.tsx",
                "/**\n * load({ total: () => import('./cart') })\n */\nexport const a = <b></b>;",
            ),
            (
                "src/element.tsx",
                "export const a = <b>\n  // {import('./gone')}\n</b>;",
            ),
            ("src/end.ts", "/*\n// a */ export { a } from './gone';"),
            (
                "src/long.ts",
                "export const a = `\n// ${import('@/gone')}`;",
            ),
            (
                "src/said.ts",
                "export const a = `\n// ${\"import('./gone')\"}`;",
            ),
        ];
        let real = ["src/element.tsx", "src/end.ts", "src/long.ts"];
        assert_eq!(importers(&files, "src/cart.ts"), real);
    }

    /// The config that an editor opens refers to two others, and of each one a part is not there.
    #[test]
    fn a_file_with_two_configs_that_lack_something() {
        let files = [
            (
                "web/tsconfig.json",
                r#"{"files": [], "references": [{"path": "./kit.json"}, {"path": "./own.json"}]}"#,
            ),
            (
                "web/kit.json",
                r#"{"extends": "@kit/base", "include": ["kit"]}"#,
            ),
            (
                "web/own.json",
                r#"{"extends": "./made.json", "include": ["src"], "compilerOptions": {"paths": {"@libs/*": ["libs/*/src"]}}}"#,
            ),
            ("web/package.json", r#"{"name": "web"}"#),
            ("web/src/a.ts", "import { sum } from 'shared/cart'"),
            ("web/src/b.ts", "import { sum } from '@libs/ui'"),
            ("web/other.ts", ""),
            ("packages/shared/cart.ts", ""),
            ("libs/ui/src/index.ts", ""),
        ];
        // The first config can say anything about the files in its folder.
        assert_eq!(
            importers(&files, "web/other.ts"),
            ["web/src/a.ts", "web/src/b.ts"]
        );
        // And the `paths` of the second one can begin anywhere.
        assert_eq!(
            importers(&files, "packages/shared/cart.ts"),
            ["web/src/a.ts"]
        );
        assert_eq!(importers(&files, "libs/ui/src/index.ts"), ["web/src/b.ts"]);
    }

    /// Only a compiler that is told of such endings takes one of these files.
    #[test]
    fn a_file_for_one_platform() {
        let mut files = vec![
            ("a.ts", "import './button'"),
            ("button.ios.ts", ""),
            ("tsconfig.json", "{}"),
        ];
        let loading = |files: &[(&str, &str)]| {
            let mut found = String::new();
            with_graph(&Project::new(files), "", |graph| {
                let loading = graph.loading([path("button.ios.ts")]).unwrap();
                let loading = loading.iter().map(ToString::to_string);
                found = loading.collect::<Vec<_>>().join(" ");
            });
            found
        };
        assert_eq!(importers(&files, "button.ios.ts"), ["a.ts"]);
        assert_eq!(loading(&files), "button.ios.ts");
        files[2].1 = r#"{"compilerOptions": {"moduleSuffixes": [".ios", ""]}}"#;
        assert_eq!(loading(&files), "a.ts button.ios.ts");
    }

    #[test]
    fn mixed_and_plain_files_share_an_ordered_pass() {
        let project = Project::new(&[
            ("c.ts", "export const cart = 1"),
            ("b.vue", "<script>import { cart } from './c'</script>"),
            ("a.js", "import './c'"),
            ("d.md", "cart"),
        ]);
        let context = project.context();
        let scanned = scan(&context, Some("cart")).unwrap();
        let files: Vec<_> = scanned
            .files
            .iter()
            .map(|(file, _)| file.as_str())
            .collect();
        assert_eq!(files, ["a.js", "b.vue", "c.ts"]);
        assert!(!scanned.files[0].1.imports.is_empty());
        for file in files {
            project.write(file, "changed");
            let text = context.read(&path(file)).unwrap();
            assert_eq!(text.as_str() == "changed", file == "a.js", "{file}");
        }
    }

    #[test]
    fn only_imports_need_the_targets_before_a_second_ending_is_removed() {
        let rules = (0..128).map(|n| ("lib/*.js".to_owned(), format!("out{n}/*")));
        let mut rules: BTreeSet<_> = rules.collect();
        rules.insert(("lib/*".into(), "src/*".into()));
        let mut aliases = Aliases {
            patterns: Patterns::new(rules, |_| None),
            ..Aliases::default()
        };
        let mut files = HashMap::default();
        files.insert("out0/item".into(), Named::default());
        files.insert("src/cart".into(), Named::default());
        files.insert("src/shop".into(), Named::default());
        let text = "import 'lib/item.js.js'; const a = 'lib/cart.js.js', b = 'lib/shop.js'";
        let file = path("a.ts");
        let seen = Seen::new(&file, text, &Sought::new(None));
        let mut paths = Paths::default();
        let file = File::new(file, seen, &mut paths);
        aliases.prepare(&paths, &files, Batch::Imports);
        assert_eq!(aliases.known.borrow()["lib/item.js"].targets.len(), 129);
        for (written, _) in file.seen.texts {
            paths.number(written);
        }
        for i in 0..32 {
            paths.number(Written::Other(format!("lib/other{i}.js.js")));
        }
        paths.number(Written::Other("lib/folder/.js".into()));
        aliases.prepare(&paths, &files, Batch::Lookups);
        assert_eq!(aliases.known.borrow().len(), 2);
        assert!(aliases.known.borrow()["lib/item.js"].keys.is_none());
        assert!(aliases.known.borrow()["lib/shop"].keys.is_some());
        assert_eq!(aliases.keys("lib/shop", &files), ["src/shop"]);
        let cart = paths.at(1).text();
        assert_eq!(cart, "lib/cart.js");
        assert_eq!(aliases.keys(lookup_name(cart), &files), ["src/cart"]);
    }

    #[test]
    fn generated_files_change_the_keys_of_prepared_aliases() {
        let rules = [
            ("lib/*", "src/*"),
            ("lib/*", "gen/*"),
            ("lib/cart", "src/cart"),
        ];
        let rules = rules.map(|(from, to)| (from.to_owned(), to.to_owned()));
        let mut aliases = Aliases {
            patterns: Patterns::new(rules.into_iter().collect(), |_| None),
            ..Aliases::default()
        };
        let mut paths = Paths::default();
        paths.number(Written::Other("lib/cart".into()));
        paths.number(Written::Other("lib/shop".into()));
        let mut files = HashMap::default();
        files.insert("src/cart".to_owned(), Named::default());
        aliases.prepare(&paths, &files, Batch::Imports);
        let expected = [(4, "gen/cart"), (4, "src/cart"), (usize::MAX, "src/cart")];
        assert_eq!(
            &*aliases.targets("lib/cart"),
            &expected.map(|(n, path)| (n, path.to_owned()))
        );
        assert_eq!(aliases.keys("lib/cart", &files), ["src/cart", "src/cart"]);
        assert_eq!(aliases.targets("lib/shop").len(), 2);
        files.insert("gen/shop".to_owned(), Named::default());
        aliases.forget_files();
        paths.number(Written::Other("lib/missing".into()));
        aliases.prepare(&paths, &files, Batch::Lookups);
        assert!(aliases.keys("lib/missing", &files).is_empty());
        assert_eq!(aliases.targets("lib/missing").len(), 2);
        assert_eq!(aliases.keys("lib/shop", &files), ["gen/shop"]);
        assert_eq!(aliases.keys("lib/cart", &files), ["src/cart", "src/cart"]);
    }

    #[test]
    fn alias_targets_keep_all_replacements() {
        let lead =
            |output: &str| target(&("ui/*.css".into(), output.into()), "ui/cart.css").unwrap();
        assert_eq!(lead("src/*.ts"), (3, "src/cart.ts".into()));
        assert_eq!(lead("src/*/*"), (3, "src/cart/cart".into()));
        assert_eq!(lead("src/index"), (3, "src/index".into()));
    }

    #[test]
    fn indexed_aliases_match_in_config_order() {
        let patterns = [
            ("*", "root/*"),
            ("@ui/*", "packages/*"),
            ("@ui/*.css", "styles/*"),
            ("@ui/cart.css", "cart"),
            ("@ui/cart.js", "other"),
            ("@ui/cart", "one"),
            ("@ui/cart", "two"),
            ("é/*", "other/*"),
        ];
        let all = patterns.map(|(from, to)| (from.to_owned(), to.to_owned()));
        let project = Project::new(&[
            ("root/Cart.old/index.ts", ""),
            ("root/total.d.ts", ""),
            ("root/node_modules/x/index.d.ts", ""),
        ]);
        let context = project.context();
        let aliases = Aliases::new(all.into_iter().collect(), &Disk::new(&context));
        for (spec, is_there) in [
            ("@ui/cart", false),
            ("@ui/cart.css", false),
            ("é/cart", true),
            ("éé", true),
            ("", true),
            ("cart", true),
            ("cart.old", true),
            ("CART.new/other", true),
            ("total?raw", true),
            ("Total/of", true),
            ("node_modules/x", true),
            ("carts/../cart", true),
            ("carts", false),
            ("shop/cart", false),
            ("@acme/cart", false),
        ] {
            let all = aliases.patterns.all.iter();
            let all = all.filter(|(pattern, _)| is_there || pattern != "*");
            let expected: Vec<_> = all.filter_map(|alias| target(alias, spec)).collect();
            assert_eq!(&*aliases.targets(spec), &expected, "{spec}");
        }
    }

    #[test]
    fn angular_words_can_be_far_apart() {
        let said = Said::new(
            "import { Input } from '@angular/core'; @Directive({}) class Cart { @Input() total = 1 }",
        );
        assert!(said.imports_angular && said.is_angular && said.has_inputs);
        let said = Said::new("mail@example.org @ComponentName @InputType @");
        assert!(!said.imports_angular && !said.is_angular && !said.has_inputs);
    }

    #[test]
    fn paths_of_a_config() {
        let config = r#"{"compilerOptions": {"paths": {
            "~cart": ["./src/shopping.ts"], "@lib/*": ["./libs/*/src/index.ts"]}}}"#;
        let files = [
            ("tsconfig.json", config),
            ("src/shopping.ts", ""),
            ("libs/ui/src/index.ts", ""),
            ("libs/cart/src/index.ts", ""),
            ("src/a.ts", "import '~cart'; import '@lib/ui'"),
            ("src/b.ts", "import './shopping'"),
        ];
        assert_eq!(
            importers(&files, "src/shopping.ts"),
            ["src/a.ts", "src/b.ts"]
        );
        assert_eq!(importers(&files, "libs/ui/src/index.ts"), ["src/a.ts"]);
        assert!(importers(&files, "libs/cart/src/index.ts").is_empty());
    }

    #[test]
    fn paths_of_own_packages() {
        let ui = r##"{"name": "@acme/ui", "main": "./dist/main.js",
            "exports": {".": "./dist/main.js", "./gone": "./dist/gone.js"},
            "imports": {"#inner": "./src/deep/part.ts"}}"##;
        let files = [
            ("ui/package.json", ui),
            ("ui/src/main.ts", "import '#inner'"),
            ("ui/src/deep/part.ts", ""),
            ("app/a.ts", "import '@acme/ui'"),
            ("app/b.ts", "import '@acme/ui/gone'"),
            ("app/main.ts", ""),
        ];
        // Where `gone` leads nobody knows, but it is in the package.
        assert_eq!(
            importers(&files, "ui/src/main.ts"),
            ["app/a.ts", "app/b.ts"]
        );
        assert_eq!(
            importers(&files, "ui/src/deep/part.ts"),
            ["app/b.ts", "ui/src/main.ts"]
        );
        assert!(importers(&files, "app/main.ts").is_empty());
    }

    #[test]
    fn a_package_that_is_built() {
        let ui = r##"{"name": "@acme/ui", "types": "./dist/all.d.ts", "main": "./dist/all.js"}"##;
        let files = [
            (".gitignore", "dist"),
            ("ui/package.json", ui),
            ("ui/dist/all.d.ts", ""),
            ("ui/src/parts.ts", ""),
            ("app/package.json", r##"{"imports": {"#ui": "@acme/ui"}}"##),
            ("app/a.ts", "import '@acme/ui'"),
            ("app/b.ts", "import '#ui'"),
        ];
        // Nothing says that a bundler made `all` from `parts`.
        for file in ["ui/dist/all.d.ts", "ui/src/parts.ts"] {
            assert_eq!(importers(&files, file), ["app/a.ts", "app/b.ts"], "{file}");
        }
    }

    /// Git ignores them, so nobody lists them. Only what somebody imports is read, with what that imports.
    #[test]
    fn files_that_a_build_has_made() {
        let config = r#"{"compilerOptions": {"paths": {"~/*": ["./src/*"]}}}"#;
        let files = [
            (".gitignore", "Made\ndist\nnode_modules\n"),
            ("tsconfig.json", config),
            ("src/cart.ts", ""),
            ("src/a.ts", "import { sum } from './Made/graph.js'"),
            ("src/b.ts", "import { sum } from '~/Made/parts'"),
            ("src/c.ts", "import { sum } from './Made'"),
            ("src/d.ts", "import '../node_modules/kit/index.js'"),
            (
                "src/Made/graph.ts",
                "export * from './Deep/all'; export * from '../cart'",
            ),
            ("src/Made/parts.ts", "export * from '../cart'"),
            ("src/Made/Deep/all.js", "export * from '../../cart'"),
            ("src/Made/alone.ts", "export * from '../cart'"),
            (
                "node_modules/kit/index.js",
                "export * from '../../src/cart'",
            ),
            // Nothing is there but what a build has made.
            (
                "ui/package.json",
                r#"{"name": "@acme/ui", "main": "./dist/all.js"}"#,
            ),
            ("ui/dist/all.js", "export * from '../../src/cart'"),
            ("app/e.ts", "import '@acme/ui'"),
        ];
        let made = [
            "src/Made/Deep/all.js",
            "src/Made/graph.ts",
            "src/Made/parts.ts",
        ];
        // Nobody knows what `./Made` can bring in. The other two say it themselves.
        let expected = [&made[..], &["src/c.ts", "ui/dist/all.js"]].concat();
        assert_eq!(importers(&files, "src/cart.ts"), expected);
        // The same holds for a script that a program has made. But this one is in another package.
        assert_eq!(importers(&files, "ui/dist/all.js"), ["app/e.ts"]);
        with_graph(&Project::new(&files), "", |graph| {
            let mut parts = Modules::default();
            graph.add(&path("src/Made/Deep/all.js"), &mut parts);
            assert!(graph.means("./Deep/all", &path("src/Made/graph.ts"), &parts));
            let read = graph.files().iter().filter(|file| graph.is_made(file));
            let read: Vec<_> = read.map(ProjectPath::as_str).collect();
            assert_eq!(read, [&made[..], &["ui/dist/all.js"]].concat());
            for (spec, file, is_lost) in [
                ("./Made/graph.js", "src/a.ts", false),
                ("./Made/parts", "src/b.ts", false),
                ("./Made", "src/c.ts", true),
                ("./Deep/all", "src/Made/graph.ts", true),
                ("@acme/ui", "app/e.ts", true),
            ] {
                assert_eq!(graph.is_lost(spec, &path(file)), is_lost, "{spec}");
            }
        });
    }

    #[test]
    fn made_file_found_when_another_package_tracks_same_alias() {
        let config = r#"{"compilerOptions": {"paths": {"@/*": ["./src/*"]}}}"#;
        let files = [
            (".gitignore", "pkg-b/src/gen\n"),
            ("pkg-a/tsconfig.json", config),
            ("pkg-a/src/gen/api.ts", "export const a = 1;"),
            ("pkg-b/tsconfig.json", config),
            ("pkg-b/src/cart.ts", "export const total = 1;"),
            ("pkg-b/src/gen/api.ts", "export { total } from '../cart';"),
            ("pkg-b/src/app.ts", "import { total } from '@/gen/api';"),
        ];
        assert_eq!(
            importers(&files, "pkg-b/src/cart.ts"),
            ["pkg-b/src/gen/api.ts"]
        );
        with_graph(&Project::new(&files), "", |graph| {
            assert!(graph.is_made(&path("pkg-b/src/gen/api.ts")));
        });
    }

    #[test]
    fn a_file_that_describes_modules() {
        let text = "declare module 'x' {}\ndeclare module '*.svg' {}\ndeclare module './b' {}";
        let files = [
            ("src/all.d.ts", text),
            ("src/b.ts", ""),
            ("src/logo.svg", ""),
            ("src/c.ts", "import a from 'x'"),
            ("src/d.ts", "import logo from './logo.svg'"),
            ("src/e.ts", "import logo from '~/LOGO.SVG'"),
            ("src/f.ts", "import b from './b'"),
            ("src/g.ts", "import y from 'y'; import './logo.png'"),
        ];
        with_graph(&Project::new(&files), "", |graph| {
            let users = ["src/c.ts", "src/d.ts", "src/e.ts", "src/f.ts"].map(path);
            assert_eq!(all(graph.users(&path("src/all.d.ts"))), users.into());
            assert_eq!(graph.importers(&path("src/all.d.ts")).count(), 0);
            // It sees the names of the module, too.
            let importers = ["src/all.d.ts", "src/f.ts"].map(path);
            assert_eq!(all(graph.importers(&path("src/b.ts"))), importers.into());
        });
    }

    #[test]
    fn what_a_file_describes() {
        let text = "declare module 'kit' {}\ndeclare module \"*.svg\" {}";
        assert_eq!(described("a.d.ts", text), ["kit", "*.svg"]);
        // This adds to a package that is there.
        let module = format!("import 'kit';\n{text}");
        assert_eq!(described("a.d.ts", &module), [""; 0]);
        for (name, spec, expected) in [
            ("kit", "kit", true),
            ("kit", "kit/part", false),
            ("*.svg", "./logo.svg", true),
            ("*.svg", "./logo.svg?url", false),
            ("data-*", "data-cart", true),
        ] {
            assert_eq!(fits(name, spec), expected, "{name} {spec}");
        }
    }

    #[test]
    fn what_several_files_can_declare() {
        for (text, expected) in [
            ("interface A<T> {}\nexport default class B {}", "A B"),
            ("abstract class C {} const enum D {}", "C D"),
            ("declare module './e' { function f(): void }", "f"),
            (
                "declare global { namespace G.H { interface I {} } }",
                "G H I",
            ),
            ("declare module J { }\nmodule /* k */ K { }", "J K"),
            // Two files cannot say anything together about one of these.
            ("type L = 1; const m = class {}; let n = { class: 1 }", ""),
        ] {
            assert_eq!(declared(text).join(" "), expected, "{text}");
        }
        let text = "import './a'; declare module './b' {} declare module \"c\";";
        assert_eq!(modules_in(text).collect::<Vec<_>>(), ["./b", "c"]);
    }

    #[test]
    fn files_that_add_to_a_type() {
        let project = Project::new(&[
            ("cart.ts", "export interface Cart {}"),
            (
                "more.ts",
                "import './cart'; declare module './cart' { interface Cart { total: 1 } }",
            ),
            ("shop.d.ts", "interface Cart {}\ninterface Shop {}"),
            ("old.js", "class Cart {}"),
            ("page.vue", "<script>class Cart {}</script>"),
        ]);
        with_graph(&project, "", |graph| {
            let files = ["more.ts", "shop.d.ts"].map(path);
            assert_eq!(graph.adding_to("Cart"), files);
            assert_eq!(graph.adding_to("Shop"), &files[1..]);
            assert_eq!(graph.adding_to("total"), []);
        });
        let speaking = speaking(&project.context()).unwrap();
        let speaking: Vec<_> = speaking
            .iter()
            .map(|(file, names)| (file.as_str(), names.join(" ")))
            .collect();
        let expected = [("more.ts", "Cart"), ("shop.d.ts", "Cart Shop")];
        assert_eq!(
            speaking,
            expected.map(|(file, names)| (file, names.to_owned()))
        );
    }

    #[test]
    fn files_of_frameworks() {
        let files = [
            ("a.ts", ""),
            (
                "b.vue",
                "<script setup>\nimport { total } from './a'\n</script>",
            ),
            ("c.svelte", "<script>import './a'</script>"),
            ("d.mdx", "import { total } from './a'\n\n# Title"),
            ("e.astro", "---\nimport { total } from './a'\n---\n<p />"),
            ("f.ts", "import b from './b.vue'"),
            ("g.html", "import './a'"),
        ];
        let expected = ["b.vue", "c.svelte", "d.mdx", "e.astro"];
        assert_eq!(importers(&files, "a.ts"), expected);
        assert_eq!(importers(&files, "b.vue"), ["f.ts"]);
        with_graph(&Project::new(&files), "total", |graph| {
            let named = ["b.vue", "d.mdx", "e.astro"].map(path);
            assert_eq!(graph.named("total"), Some(&BTreeSet::from(named)));
            assert!(!graph.speaks_for_everyone(&path("b.vue")));
        });
    }

    #[test]
    fn templates_that_can_have_a_name() {
        let project = Project::new(&[
            ("a.ts", "@Component({ template: '{{ total }}' }) class A {}"),
            ("b.ts", "@Component({ template: '{{ price }}' }) class B {}"),
            // What the other file says is not known here.
            ("c.ts", "@Component({ templateUrl: './c.html' }) class C {}"),
            (
                "d.ts",
                "@Directive({ host: { '(click)': 'add(total)' } }) class D {}",
            ),
            (
                "e.ts",
                "@Directive({ host: { '(click)': 'add(price)' } }) class E {}",
            ),
            ("f.ts", "const total = 1"),
        ]);
        with_graph(&project, "total", |graph| {
            assert_eq!(graph.templates("total"), ["a.ts", "c.ts", "d.ts"].map(path));
            // The scan did not look for this one.
            let all = ["a.ts", "b.ts", "c.ts", "d.ts", "e.ts"].map(path);
            assert_eq!(graph.templates("price"), all);
        });
    }

    #[test]
    fn a_chain_of_imports() {
        let project = Project::new(&[
            ("a.ts", "export const total = 1"),
            ("b.ts", "export * from './a'"),
            ("c.ts", "import './b'; import './d'; total"),
            ("d.ts", "import './c'"),
            ("e.ts", "total"),
            (".gitignore", "f.d.ts"),
            ("f.d.ts", "import './c'; total"),
        ]);
        with_graph(&project, "total", |graph| {
            let reach = graph.reach([path("a.ts")]).unwrap();
            let files = ["a.ts", "b.ts", "c.ts", "d.ts", "f.d.ts"].map(path);
            assert_eq!(reach, BTreeSet::from(files));
            let named = ["a.ts", "c.ts", "e.ts", "f.d.ts"].map(path);
            assert_eq!(graph.named("total"), Some(&BTreeSet::from(named)));
            assert_eq!(graph.named("other"), None);
            assert!(graph.speaks_for_everyone(&path("e.ts")));
            let (mut a, mut b) = (Modules::default(), Modules::default());
            graph.add(&path("a.ts"), &mut a);
            graph.add(&path("b.ts"), &mut b);
            assert!(graph.means("./b", &path("c.ts"), &b));
            assert!(!graph.means("./b", &path("c.ts"), &a));
            // Nothing is there, so it can be anything.
            assert!(graph.means("./b", &path("x/c.ts"), &a));
        });
    }
}
