//! Projects as the compiler has them loaded for one question, and what it says about them.
//!
//! Each project is given to it as a config that exists only in this conversation: it extends the real one
//! and lists the files that matter. When these do not answer the question, more is loaded. The compiler
//! stays the same and parses no text twice.

use std::cell::{Cell, OnceCell, RefCell};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::hash::{Hash, Hasher};
use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;

use oma_code_core::{Context, ProjectPath, Refusal, Severity, SourceText, own_memory_mb};
use serde::de::{DeserializeOwned, IgnoredAny};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{Map, Value, json};
use tsrs_vfs::bundled;

use crate::api::{Api, Each, Failure, Raw, Request};
use crate::disk::{Disk, folder, is_below, is_installed, join, name};
use crate::given::Files;
use crate::pinned::{Flags, Kind, checks, objects, symbols, types};
use crate::tree::{Node, Tree};
use crate::walk::guards::Guards;

/// How much of a project is loaded.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    /// The files that the question names, and the small library in `src/library`.
    Files,
    /// The same with the real library, but without the part of the browser.
    Library,
    /// The same with that part.
    Browser,
    /// Also what they import, and the real library. Packages are read as empty files.
    Imports,
    /// Everything.
    Everything,
    /// The same with all options that the project has. The others change some that say nothing about names, and
    /// what is wrong in a file depends on each of them.
    Errors,
}

impl Level {
    /// The memory that this process needs as a rule, in MB.
    fn usual_mb(self) -> u32 {
        match self {
            Self::Files => 15,
            Self::Library => 30,
            Self::Browser | Self::Imports => 60,
            Self::Everything => 120,
            Self::Errors => 200,
        }
    }

    fn options(self) -> Value {
        match self {
            Self::Files => json!({ "noResolve": true, "noLib": true, "types": [] }),
            Self::Library => {
                json!({ "noResolve": true, "noLib": false, "lib": ["esnext"], "types": [] })
            }
            Self::Browser => {
                let library = ["esnext", "dom"];
                json!({ "noResolve": true, "noLib": false, "lib": library, "types": [] })
            }
            Self::Imports => json!({ "types": [] }),
            Self::Everything | Self::Errors => json!({}),
        }
    }
}

/// What the compiler needs instead of the real library when it sees only some files. The first part stays
/// also beside the real one, because the browser's is not there.
const LIBRARY: [(&str, &str); 3] = [
    ("oma-browser.d.ts", include_str!("library/browser.d.ts")),
    ("oma-basics.d.ts", include_str!("library/basics.d.ts")),
    (STAND_INS, include_str!("library/names.d.ts")),
];

/// This part of the small library declares names that the real one has with more members.
const STAND_INS: &str = "oma-names.d.ts";

/// So many bytes of trees are kept for those who ask for them again, and as many of answers. In a large project all of
/// them together would take more than the project itself. Tests have less, so that something goes in them, too.
const KEPT: usize = if cfg!(test) { 64 << 10 } else { 32 << 20 };

/// What the compiler has said. When it becomes too much all of it goes, and comes again when somebody asks for it.
struct Kept<K, T> {
    all: HashMap<K, T>,
    bytes: usize,
}

impl<K, T> Default for Kept<K, T> {
    fn default() -> Self {
        Self {
            all: HashMap::new(),
            bytes: 0,
        }
    }
}

impl<K: Eq + Hash, T> Kept<K, T> {
    fn keep(&mut self, key: K, one: T, bytes: usize) {
        let bytes = bytes + size_of::<(K, T)>();
        if self.bytes + bytes > KEPT {
            *self = Self::default();
        }
        self.bytes += bytes;
        self.all.insert(key, one);
    }
}

/// A project as a question needs it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Project {
    /// The real config, when there is one.
    pub config: Option<Rc<str>>,
    /// Is another config nearer to the files that the question is about? Then they are in both projects.
    pub is_elsewhere: bool,
    /// One group of a large project. Drop the previous compiler before loading this one.
    pub separate: bool,
    /// The files that the question is about in this project.
    pub files: BTreeSet<ProjectPath>,
    /// More files without which it cannot be answered.
    pub others: BTreeSet<ProjectPath>,
    /// All of these in the order in which the compiler gets them, see [`crate::graph::Graph::arrange`]. When it is empty, they
    /// come by their names.
    pub order: Vec<ProjectPath>,
    /// Files of packages, by their absolute paths.
    pub outside: BTreeSet<String>,
    /// Options that count more than those of the config.
    pub options: Map<String, Value>,
    /// Import paths of packages that hold for everyone, although none of these files imports them.
    pub packages: Vec<String>,
    /// The configs of the projects that this one builds upon. An import of what they build leads to their source.
    pub references: Vec<String>,
    /// Those of its files whose imports another config explains.
    pub guests: Vec<Guests>,
}

/// Files of other projects by the config that says what their imports mean, see
/// [`Configs::deciding`](crate::config::Configs::deciding).
#[derive(Debug, Clone, PartialEq)]
pub struct Guests {
    pub config: Rc<str>,
    pub files: BTreeSet<ProjectPath>,
    /// Options that count more than those of the config.
    pub options: Map<String, Value>,
}

impl Project {
    /// Its config when that is not the nearest one of its files.
    pub fn elsewhere(&self) -> Option<&Rc<str>> {
        self.config.as_ref().filter(|_| self.is_elsewhere)
    }
}

/// A project that is loaded.
pub struct Program {
    id: u64,
    /// The path of the config that was written for it.
    path: String,
    pub level: Level,
    project: Project,
    /// The keys of its files, each with its place in the order in which the compiler reads them, for those who ask.
    files: OnceCell<HashMap<String, usize>>,
}

impl Program {
    pub fn project(&self) -> &Project {
        &self.project
    }

    /// Does it have only these files, with nothing that they import and no config?
    fn is_only(&self, wanted: &BTreeSet<ProjectPath>) -> bool {
        let Project {
            config,
            files,
            others,
            outside,
            ..
        } = &self.project;
        let is_small = self.level == Level::Files && config.is_none();
        is_small && others.is_empty() && outside.is_empty() && files == wanted
    }
}

/// Why a question has no answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NoAnswer {
    /// The question is over, see [`Compiler::decide`].
    Yet,
    /// The compiler fails at it.
    Failed(String),
}

pub type Reply<T> = Result<T, NoAnswer>;

/// A node by its number in the tree, its kind, and the path of the file. The compiler also names the tree, as in
/// `12.79.#5./shop/cart.ts`. Another project can have another tree of the same text, so we leave that out here, and a
/// question gets it from [`Checker::location`].
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Handle(String);

impl<'de> Deserialize<'de> for Handle {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        let mut text = String::deserialize(from)?;
        if let Some(begin) = text.find(".#")
            && let Some(length) = text[begin + 1..].find('.')
        {
            text.replace_range(begin..=begin + length, "");
        }
        Ok(Self(text))
    }
}

impl Handle {
    pub fn new(file: &File, node: Node) -> Self {
        Self(format!("{}.{}.{}", node.index(), node.kind().0, file.key))
    }

    fn part(&self, which: usize) -> &str {
        self.0.splitn(3, '.').nth(which).unwrap_or_default()
    }

    /// Zero for a word that has no node of its own.
    pub fn index(&self) -> u32 {
        self.part(0).parse().unwrap_or(0)
    }

    pub fn kind(&self) -> Kind {
        Kind(self.part(1).parse().unwrap_or(0))
    }

    /// The path of the file, see [`File`].
    pub fn file(&self) -> &str {
        self.part(2)
    }
}

/// How a question names a symbol. One that a file declares belongs to this file, and all others to what is loaded.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Reference {
    kind: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    file: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    snapshot: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    project: Option<u64>,
    /// No other symbol has it, whatever it belongs to.
    id: u64,
}

/// The same where nobody asks about it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
struct Named {
    id: u64,
}

/// What the compiler knows about a name.
#[derive(Debug, Clone, Deserialize)]
pub struct Symbol {
    reference: Reference,
    pub name: String,
    pub flags: Flags,
    #[serde(rename = "checkFlags", default)]
    checks: Flags,
    #[serde(default, deserialize_with = "or_nothing")]
    pub declarations: Vec<Handle>,
}

impl Symbol {
    /// Is it the same one? Then its type is the same, too.
    pub fn is(&self, other: &Self) -> bool {
        self.reference.id == other.reference.id
    }

    /// Does it only stand for a type that the compiler does not find? That is how it answers at `Cart` in
    /// `let cart: Shop.Cart` and `class Order extends Shop.Cart` as long as nobody knows `Shop`.
    pub fn is_made_up(&self) -> bool {
        let stands_in = self.flags.has(symbols::TYPE_ALIAS) || self.name == "unknown";
        stands_in && self.declarations.is_empty()
    }

    /// Has the compiler made it from members of other types? `Pick<Cart, "total">`, `Cart & Order` and `{ ...cart }`
    /// have such ones. Their declarations are those of all the others, as far as the compiler knows them. What
    /// `Array<Cart>` has is declared for every array.
    pub fn is_combined(&self) -> bool {
        let is_made = self.flags.has(symbols::TRANSIENT) && !self.checks.has(checks::INSTANTIATED);
        is_made || self.declarations.is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Type {
    id: u32,
    pub flags: Flags,
    #[serde(default)]
    pub intrinsic_name: String,
    /// The number of `Promise<T>`, for `Promise<Cart>`.
    #[serde(default)]
    target: Option<u32>,
    /// `Cart`, for `type Cart = { total: number }`.
    #[serde(default)]
    alias_symbol: Option<Named>,
    #[serde(default)]
    symbol: Option<Named>,
    /// Is it a class, an interface, or one of these with types put in, like `Array<Cart>`?
    #[serde(default, rename = "objectFlags", deserialize_with = "has_name")]
    is_named: bool,
}

/// The number says nearly always which one it is.
impl Hash for Type {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.id.hash(state);
    }
}

impl Type {
    /// Is it written down somewhere? The text `"full"` is the same everywhere.
    pub fn has_origin(&self) -> bool {
        self.alias_symbol.is_some() || self.symbol.is_some()
    }

    /// Are both written at the same place, like all types that are made from one object?
    pub fn shares_origin(&self, other: &Self) -> bool {
        self.symbol.is_some() && self.symbol == other.symbol
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Signature {
    id: u64,
    /// The number of the function as it was written, when a call has put types into it.
    #[serde(default)]
    target: Option<u64>,
    /// Where it is written. Nothing for the constructor of a class that has none.
    #[serde(default)]
    pub declaration: Option<Handle>,
}

/// `node is Text`, as the result of a function.
#[derive(Debug, Clone, Deserialize)]
struct Predicate {
    #[serde(rename = "type")]
    type_: Option<Type>,
}

/// `[key: string]: number`
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Index {
    pub key_type: Type,
    pub value_type: Type,
    /// Where it is written. `Record<string, number>` has none.
    #[serde(default)]
    pub declaration: Option<Handle>,
}

impl Index {
    /// Does it say something about this name? `[index: number]: Cart` does so only for numbers.
    pub fn fits(&self, name: &str) -> bool {
        let is_number = name.starts_with(|one: char| one.is_ascii_digit());
        let key = self.key_type.flags;
        is_number || !key.has(types::NUMBER) && !key.has(types::ES_SYMBOL)
    }
}

/// What the compiler's own search found for one meaning of a name.
#[derive(Debug, Clone, Deserialize)]
struct Referenced {
    /// A declaration of it.
    definition: Handle,
    #[serde(default, deserialize_with = "or_nothing")]
    references: Vec<Handle>,
}

/// Something that the compiler says about a file.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Finding {
    /// Where it begins and ends, in UTF-16 units.
    pub pos: u32,
    pub end: u32,
    pub code: u32,
    category: u32,
    #[serde(flatten)]
    pub message: Message,
}

impl Finding {
    pub fn severity(&self) -> Severity {
        match self.category {
            0 => Severity::Warning,
            1 => Severity::Error,
            2 => Severity::Hint,
            _ => Severity::Info,
        }
    }
}

/// A text of the compiler, and the reasons behind it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Message {
    pub text: String,
    #[serde(default, deserialize_with = "or_nothing")]
    message_chain: Vec<Message>,
}

impl Message {
    /// The names of what it says is not there: `React` in `Cannot find name 'React'.`
    pub fn missing(&self) -> Vec<&str> {
        let says = |words: &str| self.text.contains(words);
        let quoted = |number: usize| self.text.split('\'').nth(2 * number + 1);
        let is_missing = [
            "Cannot find",
            "Could not find",
            "does not exist",
            "no interface",
        ];
        let own = if says("no exported member") {
            // `Module '"./cart"' has no exported member 'total'.` No package adds something to a file here.
            let is_near = quoted(0).is_some_and(|module| module.starts_with("\"."));
            quoted(1).filter(|_| !is_near)
        } else if is_missing.into_iter().any(says) {
            quoted(0)
        } else {
            None
        };
        // `Do you need to change your target library? Try changing the 'lib' compiler option`
        let library = self.text.contains("'lib'").then_some("lib");
        let is_apart = |sign: char| !sign.is_alphanumeric() && !matches!(sign, '_' | '$');
        let own = own.into_iter().flat_map(|names| names.split(is_apart));
        let own = own.chain(library).filter(|name| !name.is_empty());
        let reasons = self.message_chain.iter().flat_map(Self::missing);
        own.chain(reasons).collect()
    }

    fn whole(&self) -> String {
        let mut out = self.text.clone();
        let mut open: Vec<_> = self
            .message_chain
            .iter()
            .rev()
            .map(|one| (one, 1))
            .collect();
        while let Some((reason, depth)) = open.pop() {
            out.push('\n');
            out.extend(std::iter::repeat_n("  ", depth));
            out += &reason.text;
            open.extend(
                reason
                    .message_chain
                    .iter()
                    .rev()
                    .map(|one| (one, depth + 1)),
            );
        }
        out
    }
}

fn or_nothing<'de, D: Deserializer<'de>, T: DeserializeOwned>(from: D) -> Result<Vec<T>, D::Error> {
    Ok(Option::deserialize(from)?.unwrap_or_default())
}

/// Reads this from the flags of an object. The others can change while the compiler works.
fn has_name<'de, D: Deserializer<'de>>(from: D) -> Result<bool, D::Error> {
    let flags = Flags::deserialize(from)?;
    let named = [objects::CLASS, objects::INTERFACE, objects::REFERENCE];
    Ok(named.into_iter().any(|one| flags.has(one)))
}

/// A file with its syntax tree.
pub struct File {
    /// Its absolute path. When the disk does not care about upper and lower case, it is in lower case.
    pub key: String,
    /// Nothing for a file that lies elsewhere.
    pub path: Option<ProjectPath>,
    pub tree: Tree,
    /// The number that a compiler has given to its tree, and the [`Compiler::turn`] of that one. It gives another
    /// number when it parses the file again.
    id: Cell<(usize, u64)>,
    guards: OnceCell<Guards>,
}

impl File {
    #[cfg(test)]
    pub fn of(key: &str, tree: Tree) -> Rc<Self> {
        Rc::new(Self {
            key: key.to_owned(),
            path: None,
            id: Cell::new((0, tree.id())),
            tree,
            guards: OnceCell::new(),
        })
    }

    /// Its tests and assignments, read once for all who ask.
    pub fn guards(&self) -> &Guards {
        self.guards.get_or_init(|| Guards::read(&self.tree))
    }
}

pub struct Compiler<'q> {
    context: &'q Context,
    disk: &'q Disk<'q>,
    given: Arc<Files>,
    api: Api<'q>,
    /// So many compilers came before the one that runs now. Each has numbers of its own for everything.
    turn: usize,
    /// Does the disk tell `A.ts` from `a.ts`?
    exact: bool,
    /// The folder with the library of the language, as the compiler calls it.
    library: String,
    /// The files of the project by their keys.
    paths: HashMap<String, ProjectPath>,
    /// The same for the files of packages that were loaded by their paths.
    outside: HashMap<String, String>,
    snapshot: Option<u64>,
    programs: Vec<Program>,
    /// So many projects were loaded. Each has a config with a name of its own.
    count: usize,
    /// The files of which the compiler has another text than the one that it gets next.
    hidden: Vec<String>,
    files: RefCell<Kept<String, Rc<File>>>,
    /// What it said about the projects that are loaded now, by the bytes of the question.
    known: RefCell<Kept<Vec<u8>, Raw>>,
}

impl<'q> Compiler<'q> {
    /// # Errors
    /// The question is over.
    pub fn start(context: &'q Context, disk: &'q Disk<'q>) -> Result<Self, Failure> {
        let given = Arc::new(Files::new(context, disk.folders()));
        Ok(Self {
            context,
            disk,
            api: Api::start(context, &given, Level::Files.usual_mb())?,
            turn: 0,
            exact: given.is_exact(),
            given,
            library: bundled::lib_path(),
            paths: HashMap::new(),
            outside: HashMap::new(),
            snapshot: None,
            programs: Vec::new(),
            count: 0,
            hidden: Vec::new(),
            files: RefCell::default(),
            known: RefCell::default(),
        })
    }

    /// Does the disk tell `A.ts` from `a.ts`?
    pub fn is_exact(&self) -> bool {
        self.exact
    }

    /// Says which files there are, to recognise them by the paths that the compiler writes. It knows those that
    /// a project names without this.
    pub fn know(&mut self, files: &[ProjectPath]) {
        let paths = files.iter().map(|path| (self.key(path), path.clone()));
        self.paths = paths.collect();
    }

    fn key(&self, path: &ProjectPath) -> String {
        self.key_of(&self.disk.full(path))
    }

    fn key_of(&self, path: &str) -> String {
        key_of(path, self.exact)
    }

    /// From the next project on, this file has another text than on the disk.
    pub fn write(&mut self, path: &ProjectPath, text: &str) {
        let path = self.disk.full(path);
        self.given.write(&path, text);
        self.hidden.push(path);
    }

    /// Loads these projects in place of those that were loaded before.
    ///
    /// # Errors
    /// The question is over, or the compiler fails.
    pub fn load(&mut self, level: Level, projects: Vec<Project>) -> Result<(), Failure> {
        let separate = projects.iter().any(|project| project.separate);
        if separate {
            *self.files.get_mut() = Kept::default();
            *self.known.get_mut() = Kept::default();
        }
        if separate || self.is_too_much(level) || !self.api.reserve(level.usual_mb()) {
            self.restart(level)?;
        }
        let gone: Vec<_> = self.programs.drain(..).map(|gone| gone.path).collect();
        for project in &projects {
            for path in project.files.union(&project.others) {
                let key = self.key(path);
                self.paths.entry(key).or_insert_with(|| path.clone());
            }
            for path in &project.outside {
                self.outside.insert(self.key_of(path), path.clone());
            }
        }

        let mut written = HashMap::new();
        let mut configs = Vec::new();
        for project in &projects {
            let (path, text) = self.config(level, project, &mut written);
            self.count += 1;
            written.insert(path.clone(), text);
            configs.push(path);
        }
        self.given.prepare(written, level == Level::Imports);
        let hidden = std::mem::take(&mut self.hidden);
        let mut changes = json!({ "openProjects": configs });
        let answer = match self.snapshot {
            Some(last) => {
                changes["closeProjects"] = json!(gone);
                changes["fileNotifications"] = json!({ "changed": hidden });
                let asked = json!({ "snapshot": last, "changes": changes });
                Request::<Snapshot>::new("updateSnapshot", &asked)
            }
            None => Request::new("createSnapshot", &changes),
        };
        let answer = self.api.need(&answer)?;
        // The next load can have the texts of these.
        self.hidden = self.given.emptied();
        let opened = answer.projects.into_iter();
        let mut ids: HashMap<_, _> = opened
            .map(|one| (one.config_file_name, one.handle))
            .collect();
        for (path, project) in configs.into_iter().zip(projects) {
            let id = ids.remove(&path);
            let id = id.ok_or_else(|| Failure::Unexpected(format!("tsrs has no {path}")))?;
            self.programs.push(Program {
                id,
                path,
                level,
                project,
                files: OnceCell::new(),
            });
        }

        // Its types are of no use any more.
        let snapshot = self.snapshot.replace(answer.snapshot);
        if let Some(snapshot) = snapshot {
            let release = Request::<IgnoredAny>::new("release", &json!({ "snapshot": snapshot }));
            self.api.need(&release)?;
        }
        *self.known.get_mut() = Kept::default();
        // The trees of these files are of another text.
        for path in hidden.iter().chain(&self.hidden) {
            self.files.get_mut().all.remove(&key_of(path, self.exact));
        }
        Ok(())
    }

    /// Two whole projects at a time can be too much, and nobody asks about the first one any more. It goes before the next
    /// one comes, when this process already has a quarter of what the question may use.
    fn is_too_much(&self, next: Level) -> bool {
        let is_whole = |level: Level| level >= Level::Everything;
        let has_whole = self.programs.iter().any(|one| is_whole(one.level));
        is_whole(next) && has_whole && own_memory_mb() > self.context.limits().memory_mb / 4
    }

    /// Ends the compiler and waits for memory for another one. Whoever holds some while waiting for more
    /// keeps others from ending.
    fn restart(&mut self, level: Level) -> Result<(), Failure> {
        self.api.end();
        self.api = Api::start(self.context, &self.given, level.usual_mb())?;
        self.turn += 1;
        self.programs.clear();
        self.snapshot = None;
        Ok(())
    }

    /// Loads these projects as they are, for tests that compare with everything. Each has a config, and perhaps options
    /// and guests.
    #[cfg(test)]
    pub fn open(&mut self, projects: Vec<Project>) -> Result<(), Failure> {
        let mut written = HashMap::new();
        let paths = projects.iter().map(|project| {
            let config = project.config.as_deref().expect("it has one");
            if project.options.is_empty() && project.guests.is_empty() {
                return config.to_owned();
            }
            self.count += 1;
            let told = |options: &Map<String, Value>| json!(options);
            let references = self.invite(&project.guests, told, &mut written);
            let mut text = json!({
                "extends": format!("./{}", name(config)),
                "references": references,
                "compilerOptions": project.options,
            });
            // Nobody asks about the projects of the guests themselves.
            text["compilerOptions"]["disableReferencedProjectLoad"] = true.into();
            let path = format!("{config}.whole.json");
            written.insert(path.clone(), text.to_string());
            path
        });
        let paths: Vec<_> = paths.collect();
        self.given.prepare(written, false);
        let request = json!({ "openProjects": paths });
        let answer = self
            .api
            .need(&Request::<Snapshot>::new("createSnapshot", &request))?;
        self.snapshot = Some(answer.snapshot);
        let opened = answer.projects.into_iter();
        let mut ids: HashMap<_, _> = opened
            .map(|one| (one.config_file_name, one.handle))
            .collect();
        let programs = paths
            .into_iter()
            .zip(projects)
            .map(|(path, project)| Program {
                id: ids.remove(&path).expect(&path),
                path,
                level: Level::Everything,
                project,
                files: OnceCell::new(),
            });
        self.programs = programs.collect();
        Ok(())
    }

    /// Writes configs for guests: the compiler follows the imports of a file by the config of a project to which the
    /// first one refers, when that has the file. `told` are all options that count more than those of a config.
    fn invite(
        &self,
        guests: &[Guests],
        told: impl Fn(&Map<String, Value>) -> Value,
        written: &mut HashMap<String, String>,
    ) -> Vec<Value> {
        let configs = guests.iter().enumerate().map(|(number, guests)| {
            let files = guests.files.iter().map(|path| self.disk.full(path));
            let text = json!({
                "extends": format!("./{}", name(&guests.config)),
                "files": files.collect::<Vec<_>>(),
                "include": [],
                "compilerOptions": told(&guests.options),
            });
            let home = folder(&guests.config).unwrap_or(self.disk.root());
            let path = join(home, &format!("tsconfig.oma{}.{number}.json", self.count));
            written.insert(path.clone(), text.to_string());
            json!({ "path": path })
        });
        configs.collect()
    }

    /// Writes the config of a project: its path, and its text. Other files that it needs are added.
    fn config(
        &self,
        level: Level,
        project: &Project,
        written: &mut HashMap<String, String>,
    ) -> (String, String) {
        let config = project.config.as_deref();
        let home = config.and_then(folder).unwrap_or(self.disk.root());
        let full = |path| self.disk.full(path);
        let mut files: Vec<_> = match project.order.is_empty() {
            true => project.files.union(&project.others).map(full).collect(),
            false => project.order.iter().map(full).collect(),
        };
        files.extend(project.outside.iter().cloned());
        let small = match level {
            Level::Files => &LIBRARY[..],
            Level::Library => &LIBRARY[..1],
            _ => &[],
        };
        for (name, text) in small {
            let path = join(self.disk.root(), name);
            written.insert(path.clone(), (*text).to_owned());
            files.push(path);
        }
        if !project.packages.is_empty() {
            let import = |path: &String| format!("import {};\n", json!(path));
            let path = join(home, &format!("oma-packages{}.d.ts", self.count));
            written.insert(path.clone(), project.packages.iter().map(import).collect());
            files.push(path);
        }
        let told = |options: &Map<String, Value>| {
            let mut all = match level {
                Level::Errors => json!({}),
                _ => json!({
                    "allowJs": true,
                    "composite": false,
                    "disableReferencedProjectLoad": true,
                    "disableSolutionSearching": true,
                    "incremental": false,
                    "noEmit": true,
                    "skipLibCheck": true,
                }),
            };
            let object = all.as_object_mut().expect("it is written above");
            object.extend(options.clone());
            object.extend(level.options().as_object().cloned().unwrap_or_default());
            all
        };
        let mut references = self.invite(&project.guests, told, written);
        let named = project.references.iter();
        references.extend(named.map(|path| json!({ "path": path })));
        let mut text = json!({
            "files": files,
            "include": [],
            "references": references,
            "compilerOptions": told(&project.options),
        });
        if let Some(config) = config {
            text["extends"] = json!(format!("./{}", name(config)));
        }
        let path = join(home, &format!("tsconfig.oma{}.json", self.count));
        (path, text.to_string())
    }

    pub fn programs(&self) -> &[Program] {
        &self.programs
    }

    /// Loads this file and nothing else, unless that is what is loaded.
    ///
    /// # Errors
    /// The question is over, or the compiler fails.
    pub fn load_only(&mut self, file: &ProjectPath) -> Result<(), Failure> {
        self.load_just(&BTreeSet::from([file.clone()]))
    }

    fn load_just(&mut self, files: &BTreeSet<ProjectPath>) -> Result<(), Failure> {
        match self.programs.as_slice() {
            [program] if program.is_only(files) && self.hidden.is_empty() => Ok(()),
            _ => self.load_alone(files.clone()),
        }
    }

    /// Loads some files, and nothing that says what their imports mean.
    ///
    /// # Errors
    /// The question is over, or the compiler fails.
    pub fn load_alone(&mut self, files: BTreeSet<ProjectPath>) -> Result<(), Failure> {
        let project = Project {
            files,
            ..Project::default()
        };
        self.load(Level::Files, vec![project])
    }

    /// The syntax tree of a file.
    ///
    /// # Errors
    /// The question is over, or the compiler fails.
    pub fn tree_of(&mut self, path: &ProjectPath) -> Result<Rc<File>, Failure> {
        self.tree_among(&BTreeSet::from([path.clone()]), path)
    }

    /// The same for somebody who asks for one of these files after the other. They need not have to do with each other.
    /// All are loaded together, and the projects that are loaded stay as long as the trees are known already.
    ///
    /// # Errors
    /// The question is over, or the compiler fails.
    pub fn tree_among(
        &mut self,
        files: &BTreeSet<ProjectPath>,
        path: &ProjectPath,
    ) -> Result<Rc<File>, Failure> {
        if let Some(known) = self.files.borrow().all.get(&self.key(path)) {
            return Ok(known.clone());
        }
        self.load_just(files)?;
        let checker = Checker::new(self, &self.programs[0]);
        let file = checker.find(|| checker.file(path))?;
        file.map_err(Failure::Unexpected)
    }

    /// Looks at many places, one after the other. `look` asks the compiler what it needs to know about one of them,
    /// and stops when the question is over.
    ///
    /// # Errors
    /// The question is over.
    pub fn decide<P, T>(
        &self,
        places: &[P],
        look: impl Fn(&P) -> Reply<T>,
    ) -> Result<Each<T>, Refusal> {
        let looked = places.iter().map(|place| match look(place) {
            Ok(found) => Ok(Ok(found)),
            Err(NoAnswer::Failed(why)) => Ok(Err(why)),
            Err(NoAnswer::Yet) => {
                self.context.check()?;
                Ok(Err("nobody has asked the compiler".to_owned()))
            }
        });
        looked.collect()
    }

    fn ask<T>(&self, request: &Request<T>) -> Reply<Raw> {
        // Whoever looks at a place stops here, and `decide` says why.
        self.api.ask(request).map_err(|_| NoAnswer::Yet)
    }

    fn get<T: DeserializeOwned>(&self, request: &Request<T>) -> Reply<T> {
        if let Some(answer) = self.known.borrow().all.get(request.bytes()) {
            return request.read(answer).map_err(NoAnswer::Failed);
        }
        let answer = self.ask(request)?;
        let read = request.read(&answer).map_err(NoAnswer::Failed);
        let question = request.bytes().to_vec();
        let size = question.len() + answer.as_ref().map_or_else(String::capacity, Vec::capacity);
        self.known.borrow_mut().keep(question, answer, size);
        read
    }

    /// The tree of the file with this key in a project. It is not kept here: whoever has it keeps the tree.
    fn tree(&self, program: &Program, key: &str) -> Reply<Tree> {
        let asked = json!({
            "snapshot": self.snapshot,
            "project": program.id,
            "file": key,
        });
        let request = Request::<IgnoredAny>::new("getSourceFile", &asked);
        let bytes = self.ask(&request)?;
        let tree = bytes.map(Tree::read).map_err(NoAnswer::Failed)?;
        tree.ok_or_else(|| NoAnswer::Failed(format!("{key} is not in the project")))
    }
}

/// The compiler as it sees one of the loaded projects.
#[derive(Clone, Copy)]
pub struct Checker<'c> {
    compiler: &'c Compiler<'c>,
    program: &'c Program,
}

/// A question about a project, with what every one says.
#[derive(Serialize)]
struct Asked {
    snapshot: u64,
    project: u64,
    #[serde(flatten)]
    more: Value,
}

impl<'c> Checker<'c> {
    pub fn new(compiler: &'c Compiler<'c>, program: &'c Program) -> Self {
        Self { compiler, program }
    }

    pub fn project(&self) -> &'c Project {
        &self.program.project
    }

    /// Is the whole project loaded? Then nothing can be found that is not here.
    pub fn has_everything(&self) -> bool {
        self.program.level >= Level::Everything
    }

    /// Is the real library there, and not only the small one?
    pub fn has_library(&self) -> bool {
        self.program.level != Level::Files
    }

    fn asked(&self, more: Value) -> Asked {
        Asked {
            snapshot: self.compiler.snapshot.unwrap_or_default(),
            project: self.program.id,
            more,
        }
    }

    fn ask<T: DeserializeOwned>(&self, method: &'static str, more: Value) -> Reply<T> {
        let request = Request::new(method, &self.asked(more));
        self.compiler.get(&request)
    }

    /// See [`Compiler::decide`].
    ///
    /// # Errors
    /// The question is over.
    pub fn decide<P, T>(
        &self,
        places: &[P],
        look: impl Fn(&P) -> Reply<T>,
    ) -> Result<Each<T>, Refusal> {
        self.compiler.decide(places, look)
    }

    /// The same for one place. A text says why the compiler has no answer.
    ///
    /// # Errors
    /// The question is over.
    pub fn find<T>(&self, look: impl Fn() -> Reply<T>) -> Result<Result<T, String>, Refusal> {
        let found = self.decide(&[()], |()| look())?.pop();
        Ok(found.expect("there is one for each place"))
    }

    /// What the names at all of these places mean, for each file. Places are UTF-16 units.
    ///
    /// # Errors
    /// The question is over.
    pub fn symbols_at(
        &self,
        places: &BTreeMap<ProjectPath, Vec<Range<u32>>>,
    ) -> Result<Each<Vec<Option<Symbol>>>, Refusal> {
        let found = places.iter().map(|(path, places)| {
            let file = self.compiler.disk.full(path);
            let begins: Vec<_> = places.iter().map(|place| place.start).collect();
            let asked = self.asked(json!({ "file": file, "positions": begins }));
            let request = Request::new("getSymbolsAtPositions", &asked);
            Ok(request.read(&self.compiler.api.ask(&request)?))
        });
        found.collect()
    }

    pub fn symbol_at(&self, file: &File, position: u32) -> Reply<Option<Symbol>> {
        let more = json!({ "file": file.key, "position": position });
        self.ask("getSymbolAtPosition", more)
    }

    /// What an import leads to.
    pub fn aliased(&self, symbol: &Symbol) -> Reply<Option<Symbol>> {
        self.ask("getAliasedSymbol", json!({ "symbol": symbol.reference }))
    }

    /// What an import names, and that can be one, too.
    pub fn next(&self, import: &Symbol) -> Reply<Option<Symbol>> {
        let more = json!({ "symbol": import.reference });
        self.ask("getImmediateAliasedSymbol", more)
    }

    /// The variable that `{ total }` puts into an object.
    pub fn shorthand_value(&self, file: &File, node: Node) -> Reply<Option<Symbol>> {
        self.at("getShorthandAssignmentValueSymbol", file, node)
    }

    pub fn type_at(&self, file: &File, node: Node) -> Reply<Option<Type>> {
        self.at("getTypeAtLocation", file, node)
    }

    /// The type that is expected of an expression by what stands around it.
    pub fn expected_at(&self, file: &File, node: Node) -> Reply<Option<Type>> {
        self.at("getContextualType", file, node)
    }

    /// What the compiler proposes to write at this place.
    ///
    /// # Errors
    /// It fails where it wants to propose names that no file has imported yet.
    pub fn proposed_at(&self, file: &File, position: u32) -> Reply<Vec<Symbol>> {
        #[derive(Deserialize)]
        struct Proposals {
            entries: Vec<Proposal>,
        }
        #[derive(Deserialize)]
        struct Proposal {
            symbol: Option<Symbol>,
        }
        let more = json!({ "file": file.key, "position": position, "includeSymbol": true });
        let found: Option<Proposals> = self.ask("getCompletionsAtPosition", more)?;
        let entries = found.map_or(Vec::new(), |found| found.entries);
        Ok(entries
            .into_iter()
            .filter_map(|entry| entry.symbol)
            .collect())
    }

    /// What is wrong in a file: in its syntax, in its types, what could be better, and, when others get to see its
    /// declarations, what cannot be written there.
    pub fn findings(&self, path: &ProjectPath, is_declared: bool) -> Reply<Vec<Finding>> {
        let file = self.compiler.disk.full(path);
        let methods = [
            "getSyntacticDiagnostics",
            "getSemanticDiagnostics",
            "getSuggestionDiagnostics",
            "getDeclarationDiagnostics",
        ];
        let methods = methods.iter().take(if is_declared { 4 } else { 3 });
        let mut found = Vec::new();
        for method in methods {
            let answer: Option<Vec<_>> = self.ask(method, json!({ "files": [file] }))?;
            found.extend(answer.unwrap_or_default());
        }
        Ok(found)
    }

    /// The whole message, with each reason in a line of its own. It names the real config, and not the one that
    /// was written for this conversation.
    pub fn message(&self, finding: &Finding) -> String {
        let message = finding.message.whole();
        match self.program.project.config.as_deref() {
            Some(config) => message.replace(&self.program.path, config),
            None => message,
        }
    }

    /// The function that a call calls.
    pub fn called_at(&self, file: &File, node: Node) -> Reply<Option<Signature>> {
        self.at("getResolvedSignature", file, node)
    }

    /// The functions as which a value of this type can be called, or with `new`.
    pub fn signatures(&self, of: &Type, with_new: bool) -> Reply<Vec<Signature>> {
        let more = json!({ "type": of.id, "kind": u8::from(with_new) });
        let found = self.ask::<Option<_>>("getSignaturesOfType", more);
        Ok(found?.unwrap_or_default())
    }

    /// The type that a function finds in what it is given: `Text` for `node is Text`.
    pub fn tested(&self, by: &Signature) -> Reply<Option<Type>> {
        let more = json!({ "signature": by.id });
        let found = self.ask::<Option<Predicate>>("getTypePredicateOfSignature", more)?;
        Ok(found.and_then(|found| found.type_))
    }

    /// The type that a class or another type declares.
    pub fn declared(&self, by: &Symbol) -> Reply<Option<Type>> {
        self.ask("getDeclaredTypeOfSymbol", json!({ "symbol": by.reference }))
    }

    fn at<T: DeserializeOwned>(&self, method: &'static str, file: &File, node: Node) -> Reply<T> {
        self.about(file, node, |location| {
            self.ask(method, json!({ "location": location }))
        })
    }

    /// Asks something about a node of this file.
    fn about<T>(&self, file: &File, node: Node, ask: impl Fn(String) -> Reply<T>) -> Reply<T> {
        let ask = |id| ask(format!("{}.#{id}", node.index()));
        let (turn, id) = file.id.get();
        if turn != self.compiler.turn {
            return ask(self.number(file)?);
        }
        match ask(id) {
            // It has parsed the file again, for a project with other options.
            Err(NoAnswer::Failed(why)) if why.contains("handle may be stale") => {
                match self.number(file)? {
                    new if new == id => Err(NoAnswer::Failed(why)),
                    new => ask(new),
                }
            }
            answer => answer,
        }
    }

    /// The number that this compiler gives to the tree of a file in this project.
    fn number(&self, file: &File) -> Reply<u64> {
        let id = self.compiler.tree(self.program, &file.key)?.id();
        file.id.set((self.compiler.turn, id));
        Ok(id)
    }

    /// The property with this name. A module can only hand it on, with `export { total } from "./cart"`. Then this
    /// is what it leads to, or that line as long as nobody knows more.
    pub fn property(&self, of: &Type, name: &str) -> Reply<Option<Symbol>> {
        let found = self.passed(of, name)?;
        let target = match &found {
            Some(found) if found.flags.has(symbols::ALIAS) => self.aliased(found)?,
            _ => None,
        };
        let target = target.filter(|target| !target.declarations.is_empty());
        Ok(target.or(found))
    }

    /// The same, but with the line of a module that hands it on.
    pub fn passed(&self, of: &Type, name: &str) -> Reply<Option<Symbol>> {
        self.ask("getPropertyOfType", json!({ "type": of.id, "name": name }))
    }

    /// All properties of a type. A union has those that all of its parts have.
    pub fn properties(&self, of: &Type) -> Reply<Vec<Symbol>> {
        let found = self.ask::<Option<_>>("getPropertiesOfType", json!({ "type": of.id }));
        Ok(found?.unwrap_or_default())
    }

    /// Has it any property of its own? `{}` and `object` have none.
    pub fn has_properties(&self, of: &Type) -> Reply<bool> {
        let found = self.ask::<Option<_>>("getPropertiesOfType", json!({ "type": of.id }));
        Ok(found?.is_some_and(|found: Vec<IgnoredAny>| !found.is_empty()))
    }

    pub fn indexes(&self, of: &Type) -> Reply<Vec<Index>> {
        let found = self.ask::<Option<_>>("getIndexInfosOfType", json!({ "type": of.id }));
        Ok(found?.unwrap_or_default())
    }

    /// The parts of a union or an intersection.
    pub fn parts(&self, of: &Type) -> Reply<Vec<Type>> {
        let found = self.ask::<Option<_>>("getTypesOfType", json!({ "objectId": of.id }));
        Ok(found?.unwrap_or_default())
    }

    /// What `look` finds in a type. Where it finds nothing in a union it looks at the parts. There can be
    /// hundreds, so all of them are asked at once.
    pub fn each<T>(&self, of: &Type, look: impl Fn(&Type) -> Reply<Option<T>>) -> Reply<Vec<T>> {
        let (mut found, mut layer) = (Vec::new(), vec![of.clone()]);
        while !layer.is_empty() {
            let looked: Vec<_> = layer.iter().map(&look).collect();
            let mut next = Vec::new();
            for (part, looked) in layer.iter().zip(looked) {
                match looked? {
                    Some(one) => found.push(one),
                    None if part.flags.has(types::UNION) => next.extend(self.parts(part)?),
                    None => {}
                }
            }
            layer = next;
        }
        Ok(found)
    }

    /// The cart in `Promise<Cart>`.
    pub fn arguments(&self, of: &Type) -> Reply<Vec<Type>> {
        if of.target.is_none() {
            return Ok(Vec::new());
        }
        let found = self.ask::<Option<_>>("getTypeArguments", json!({ "type": of.id }));
        Ok(found?.unwrap_or_default())
    }

    /// What comes back from a function.
    pub fn result(&self, of: &Signature) -> Reply<Option<Type>> {
        self.ask("getReturnTypeOfSignature", json!({ "objectId": of.id }))
    }

    /// Does the first type go with the other one?
    pub fn is_assignable(&self, one: &Type, other: &Type) -> Reply<bool> {
        let both = json!({ "source": one.id, "target": other.id });
        self.ask("isTypeAssignableTo", both)
    }

    pub fn type_of(&self, symbol: &Symbol) -> Reply<Option<Type>> {
        self.ask("getTypeOfSymbol", json!({ "symbol": symbol.reference }))
    }

    /// The class, the interface or the object that a type comes from.
    pub fn symbol_of(&self, of: &Type) -> Reply<Option<Symbol>> {
        if of.symbol.is_none() {
            return Ok(None);
        }
        self.ask("getSymbolOfType", json!({ "objectId": of.id }))
    }

    /// The name that somebody gave to a type, with `type Cart = …`.
    pub fn alias_of(&self, of: &Type) -> Reply<Option<Symbol>> {
        if of.alias_symbol.is_none() {
            return Ok(None);
        }
        self.ask("getAliasSymbolOfType", json!({ "objectId": of.id }))
    }

    /// The name by which the compiler sorts a type. `{ total: number }` and `typeof cart` have none.
    pub fn name_of(&self, of: &Type) -> Reply<Option<String>> {
        let named = match of.alias_symbol.is_some() {
            true => self.alias_of(of)?,
            false if of.is_named => self.symbol_of(of)?,
            false => None,
        };
        Ok(named.map(|named| named.name))
    }

    /// What an interface or a class extends. For `Shelf<Cart>` that is what `Shelf<T>` extends.
    pub fn bases(&self, of: &Type) -> Reply<Vec<Type>> {
        let mut written = of.id;
        if of.target.is_some() {
            // The compiler knows it by its number only after it has been asked for it.
            let target = self.ask::<Type>("getTargetOfType", json!({ "objectId": of.id }));
            written = target?.id;
        }
        let found = self.ask::<Option<_>>("getBaseTypes", json!({ "type": written }));
        Ok(found?.unwrap_or_default())
    }

    /// What stands behind that name, as for `Record<string, Cart>`.
    pub fn alias_arguments(&self, of: &Type) -> Reply<Vec<Type>> {
        let more = json!({ "objectId": of.id });
        let found = self.ask::<Option<_>>("getAliasTypeArgumentsOfType", more);
        Ok(found?.unwrap_or_default())
    }

    /// What `T extends Action` says about `T`.
    pub fn constraint(&self, of: &Type) -> Reply<Option<Type>> {
        self.ask("getConstraintOfTypeParameter", json!({ "objectId": of.id }))
    }

    /// What a function takes.
    pub fn parameters(&self, of: &Signature) -> Reply<Vec<Symbol>> {
        let more = json!({ "objectId": of.id });
        let found = self.ask::<Option<_>>("getParametersOfSignature", more);
        Ok(found?.unwrap_or_default())
    }

    /// The parameters as the function was written, before a call put types into it.
    pub fn written_parameters(&self, of: &Signature) -> Reply<Vec<Symbol>> {
        let mut written = of.id;
        if of.target.is_some() {
            // The compiler knows it by its number only after it has been asked for it.
            let target =
                self.ask::<Signature>("getTargetOfSignature", json!({ "objectId": of.id }));
            written = target?.id;
        }
        let found =
            self.ask::<Option<_>>("getParametersOfSignature", json!({ "objectId": written }));
        Ok(found?.unwrap_or_default())
    }

    /// Everything that the compiler's own search finds for the name at a node.
    pub fn references(&self, file: &File, node: Node, position: u32) -> Reply<Vec<Handle>> {
        let found = self.searched(file, node, position)?.into_iter();
        Ok(found.flat_map(|meaning| meaning.references).collect())
    }

    /// One declaration of each thing that the name at a node means, by that search.
    pub fn meant(&self, file: &File, node: Node) -> Reply<Vec<Handle>> {
        let found = self.searched(file, node, node.end() - 1)?.into_iter();
        Ok(found.map(|meaning| meaning.definition).collect())
    }

    fn searched(&self, file: &File, node: Node, position: u32) -> Reply<Vec<Referenced>> {
        let found: Option<_> = self.about(file, node, |node| {
            let more = json!({ "node": node, "position": position });
            self.ask("getReferencedSymbolsForNode", more)
        })?;
        Ok(found.unwrap_or_default())
    }

    /// An absolute path as it is in a [`Handle`].
    pub fn key(&self, path: &str) -> String {
        self.compiler.key_of(path)
    }

    /// Is the file with this key a part of the library, as the compiler has it?
    pub fn is_library(&self, key: &str) -> bool {
        is_below(key, &self.compiler.library)
    }

    /// Is it one of the small library that takes its place?
    pub fn is_small_library(&self, key: &str) -> bool {
        LIBRARY.iter().any(|(file, _)| name(key) == *file)
    }

    /// Is it one of either?
    pub fn is_built_in(&self, key: &str) -> bool {
        self.is_library(key) || self.is_small_library(key)
    }

    /// Does the file with this key only stand in for a part of the library?
    pub fn stands_in(&self, key: &str) -> bool {
        name(key) == STAND_INS
    }

    /// The absolute path of a file as it is written on the disk. For one of a package that nobody named it is
    /// the key.
    pub fn full(&self, file: &File) -> String {
        match (&file.path, self.compiler.outside.get(&file.key)) {
            (Some(path), _) => self.compiler.disk.full(path),
            (None, Some(path)) => path.clone(),
            (None, None) => file.key.clone(),
        }
    }

    /// The same with the spelling of the disk, also for a file that only the compiler has found.
    pub fn spelled(&self, file: &File) -> Reply<String> {
        let full = self.full(file);
        if self.compiler.exact || file.path.is_some() || full != file.key {
            return Ok(full);
        }
        let mut names = self.names()?.into_iter();
        let name = names.find(|name| self.key(name) == full);
        Ok(name.unwrap_or(full))
    }

    /// The file of the repository with this key.
    pub fn path(&self, key: &str) -> Option<&'c ProjectPath> {
        self.compiler.paths.get(key)
    }

    /// Is this a file of the repository that a program has made? Git ignores it then. Only those with nothing but
    /// declarations are listed all the same; the compiler has found all others by itself.
    pub fn is_made(&self, key: &str) -> bool {
        let disk = self.compiler.disk;
        if let Some(path) = self.path(key) {
            return disk.is_ignored(path) || !disk.is_listed(path);
        }
        let is_ours = !is_installed(key) && !self.is_library(key);
        is_ours && is_below(key, &self.key(disk.root()))
    }

    /// The text of a file, as the compiler has got it. One that nobody can read counts as empty.
    pub fn text(&self, file: &ProjectPath) -> Arc<SourceText> {
        let text = self.compiler.context.read(file);
        text.unwrap_or_else(|_| Arc::new(SourceText::new("")))
    }

    /// The paths of all files that the project has.
    pub fn names(&self) -> Reply<Vec<String>> {
        self.ask("getSourceFileNames", json!({}))
    }

    /// Does the project have the file with this absolute path?
    pub fn has(&self, path: &str) -> Reply<bool> {
        let project = self.project();
        let file = self.compiler.disk.inside(path);
        let files = || project.files.iter().chain(&project.others);
        if project.outside.contains(path)
            || file.is_some_and(|file| files().any(|one| *one == file))
        {
            return Ok(true);
        }
        if self.program.level < Level::Imports {
            return Ok(false);
        }
        // From there on the compiler finds files by itself.
        Ok(self.files_before(&self.key(path))?.is_some())
    }

    /// So many files the compiler reads before the one with this key. Nothing when the project does not have it.
    pub fn files_before(&self, key: &str) -> Reply<Option<usize>> {
        let files = &self.program.files;
        if files.get().is_none() {
            let names = self.names()?.into_iter().map(|name| self.key(&name));
            files.set(names.zip(0..).collect()).ok();
        }
        Ok(files.get().and_then(|files| files.get(key)).copied())
    }

    /// Does the project have this file of the repository?
    pub fn has_own(&self, file: &ProjectPath) -> Reply<bool> {
        self.has(&self.compiler.disk.full(file))
    }

    /// The tree of a file of the project.
    pub fn file(&self, path: &ProjectPath) -> Reply<Rc<File>> {
        self.file_by(&self.compiler.key(path))
    }

    /// The tree of the file with this key.
    pub fn file_by(&self, key: &str) -> Reply<Rc<File>> {
        let compiler = self.compiler;
        if let Some(known) = compiler.files.borrow().all.get(key) {
            return Ok(known.clone());
        }
        let tree = compiler.tree(self.program, key)?;
        let file = Rc::new(File {
            id: Cell::new((compiler.turn, tree.id())),
            tree,
            key: key.to_owned(),
            path: compiler.paths.get(key).cloned(),
            guards: OnceCell::new(),
        });
        let mut files = compiler.files.borrow_mut();
        files.keep(key.to_owned(), file.clone(), file.tree.size());
        Ok(file)
    }
}

/// How the compiler writes the path of a file. When the disk does not care about upper and lower case it is in
/// lower case.
pub fn key_of(path: &str, exact: bool) -> String {
    if exact {
        return path.to_owned();
    }
    if path.is_ascii() {
        return path.to_ascii_lowercase();
    }
    let one = |sign: char| {
        let mut lower = sign.to_lowercase();
        match (lower.next(), lower.next()) {
            (Some(lower), None) => lower,
            // Only `İ` has a longer one, and the compiler leaves it as it is.
            _ => sign,
        }
    };
    path.chars().map(one).collect()
}

#[derive(Deserialize)]
struct Snapshot {
    snapshot: u64,
    projects: Vec<Opened>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Opened {
    /// Its number, as long as it is open.
    handle: u64,
    config_file_name: String,
}

#[cfg(test)]
mod tests {
    use oma_code_core::Limits;
    use oma_code_core::testing::Project as Folder;

    use super::*;
    use crate::pinned::Part;
    use crate::testing::tree;

    fn path(text: &str) -> ProjectPath {
        ProjectPath::new(text).unwrap()
    }

    /// When the small library has fewer forms of a function than the real one, or one without its guard
    /// (`value is S`), the compiler takes another form and does not say so.
    #[test]
    fn the_small_library_has_every_form() {
        let mut probe = String::from("export {};\n");
        let mut names = Vec::new();
        let mut places = Vec::new();
        for (_, text) in LIBRARY {
            let tree = tree("a.d.ts", text);
            for member in tree.root().below() {
                let owner = member.parent();
                let is_named = [Kind::METHOD_SIGNATURE, Kind::PROPERTY_SIGNATURE];
                let (of, name) = (owner.child(Part::Name), member.child(Part::Name));
                if !is_named.contains(&member.kind()) || of.is_missing() {
                    continue;
                }
                let (of, name) = (of.text(), name.text());
                let types = owner
                    .below()
                    .filter(|node| node.kind() == Kind::TYPE_PARAMETER && node.parent() == owner);
                let types = vec!["any"; types.count()].join(", ");
                let types = if types.is_empty() {
                    types
                } else {
                    format!("<{types}>")
                };
                let number = names.len();
                probe += &format!("declare const a{number}: {of}{types}; a{number}.");
                let begin = u32::try_from(probe.len()).unwrap();
                places.push(begin..begin + u32::try_from(name.len()).unwrap());
                probe += &format!("{name};\n");
                names.push(format!("{of}/{name}"));
            }
        }
        let folder = Folder::new(&[("a.ts", &probe)]);
        let context = folder.context();
        let disk = Disk::new(&context);
        let mut compiler = Compiler::start(&context, &disk).unwrap();
        let mut forms = |level, options: Value| {
            let project = Project {
                files: BTreeSet::from([path("a.ts")]),
                options: options.as_object().unwrap().clone(),
                ..Project::default()
            };
            compiler.load(level, vec![project]).unwrap();
            let checker = Checker::new(&compiler, &compiler.programs()[0]);
            let places = BTreeMap::from([(path("a.ts"), places.clone())]);
            let found = checker.symbols_at(&places).unwrap().remove(0).unwrap();
            let count = |symbol: &Option<Symbol>| {
                let symbol = symbol.as_ref();
                let forms = symbol.map_or(&[][..], |symbol| &symbol.declarations);
                let mut guards = 0;
                for form in forms {
                    let file = checker.file_by(form.file())?;
                    let node = file.tree.node(form.index());
                    let text = file.tree.root().text();
                    // Not the comment in front of it.
                    let begin = node.child(Part::Name).end();
                    let text = &text[begin as usize..node.end() as usize];
                    guards += usize::from(text.contains(" is "));
                }
                Ok((forms.len(), guards))
            };
            let found = compiler.decide(&found, count).unwrap();
            found.into_iter().map(Result::unwrap).collect::<Vec<_>>()
        };
        let small = forms(Level::Files, json!({}));
        let real = forms(Level::Imports, json!({ "lib": ["esnext"] }));
        let all = names.iter().zip(small.iter().zip(&real));
        for (name, (small, real)) in all {
            // The other form takes an `Iterable`, which is no name of the small library. Such a call has the
            // type `unknown` there, and then the question goes on.
            let less = usize::from(name == "PromiseConstructor/all");
            assert_eq!(
                (small.0 + less, small.1),
                *real,
                "forms and guards of {name}"
            );
        }
    }

    /// The compiler gets every text as the question has read it.
    #[test]
    fn a_file_that_changes_during_the_question() {
        let text = "export const total: string = 1;";
        let folder = Folder::new(&[("a.ts", text)]);
        let context = folder.context();
        context.read(&path("a.ts")).unwrap();
        folder.write("a.ts", &format!("\n\n{text}"));
        let disk = Disk::new(&context);
        let mut compiler = Compiler::start(&context, &disk).unwrap();
        let file = compiler.tree_of(&path("a.ts")).unwrap();
        assert_eq!(file.tree.root().text(), text);
        drop(compiler);

        let mut compiler = Compiler::start(&context, &disk).unwrap();
        let project = Project {
            files: BTreeSet::from([path("a.ts")]),
            ..Project::default()
        };
        compiler.load(Level::Errors, vec![project]).unwrap();
        let checker = Checker::new(&compiler, &compiler.programs()[0]);
        let said = checker.find(|| checker.findings(&path("a.ts"), false));
        let said = said.unwrap().unwrap();
        assert_eq!(said[0].pos as usize, text.find("total").unwrap());
    }

    /// Packages are empty files until everything is loaded, and nothing of that stays. In between another
    /// compiler can take over.
    #[test]
    fn a_package_from_level_to_level() {
        let folder = Folder::new(&[
            ("a.ts", "import { cart } from 'kit';\ncart.total;"),
            (
                "node_modules/kit/index.d.ts",
                "export declare const cart: { total: 1 };",
            ),
        ]);
        let context = folder.context();
        let disk = Disk::new(&context);
        let mut compiler = Compiler::start(&context, &disk).unwrap();
        let mut total = |(level, restart)| {
            if restart {
                compiler.restart(level).unwrap();
            }
            let project = Project {
                files: BTreeSet::from([path("a.ts")]),
                options: json!({ "moduleResolution": "bundler" })
                    .as_object()
                    .unwrap()
                    .clone(),
                ..Project::default()
            };
            compiler.load(level, vec![project]).unwrap();
            let checker = Checker::new(&compiler, &compiler.programs()[0]);
            let place = 33..38;
            let places = BTreeMap::from([(path("a.ts"), vec![place])]);
            let found = checker.symbols_at(&places).unwrap().remove(0);
            found.unwrap()[0].is_some()
        };
        let steps = [
            (Level::Imports, false),
            (Level::Everything, false),
            (Level::Imports, true),
            (Level::Files, false),
            (Level::Everything, true),
        ];
        assert_eq!(steps.map(&mut total), [false, true, false, false, true]);
    }

    /// The names in these files have the type that the name of the file says.
    fn typed_files(count: usize) -> Vec<(String, String)> {
        let files = (0..count).map(|number| {
            let type_ = ["string", "number"][number % 2];
            let rows = (0..100).map(|row| format!("export declare let name{row}: {type_};\n"));
            (format!("{type_}{number}.ts"), rows.collect())
        });
        files.collect()
    }

    /// Which of these files has strings, by one of its names?
    fn has_strings(compiler: &Compiler, files: &[ProjectPath], row: usize) -> Vec<bool> {
        let checker = Checker::new(compiler, &compiler.programs()[0]);
        let is_string = |path: &ProjectPath| {
            let file = checker.file(path)?;
            let names = file.tree.root().below();
            let mut names = names.filter(|node| node.kind() == Kind::IDENTIFIER);
            let type_ = checker.type_at(&file, names.nth(row).expect("it has so many"))?;
            Ok(type_.is_some_and(|type_| type_.flags.has(types::STRING)))
        };
        let found = compiler.decide(files, is_string).unwrap();
        found.into_iter().map(Result::unwrap).collect()
    }

    /// Nobody can keep all trees and answers of a large project.
    #[test]
    fn what_went_comes_again() {
        let files = typed_files(12);
        let texts: Vec<_> = files
            .iter()
            .map(|(name, text)| (&**name, &**text))
            .collect();
        let folder = Folder::new(&texts);
        let context = folder.context();
        let disk = Disk::new(&context);
        let mut compiler = Compiler::start(&context, &disk).unwrap();
        let files: Vec<_> = texts.iter().map(|(name, _)| path(name)).collect();
        compiler
            .load_alone(files.iter().cloned().collect())
            .unwrap();
        let expected: Vec<_> = (0..files.len()).map(|number| number % 2 == 0).collect();
        for row in [0, 1, 0, 99] {
            assert_eq!(has_strings(&compiler, &files, row), expected);
            let trees = compiler.files.borrow();
            assert!(trees.bytes <= KEPT && trees.all.len() < files.len());
        }
    }

    /// Two whole projects do not stay beside each other when one of them already takes much.
    #[test]
    fn one_whole_project_after_the_other() {
        let files = typed_files(2);
        let texts: Vec<_> = files
            .iter()
            .map(|(name, text)| (&**name, &**text))
            .collect();
        let folder = Folder::new(&texts);
        for (memory_mb, is_full) in [(0, true), (u32::MAX, false)] {
            let context = folder.context_with(Limits {
                memory_mb,
                ..Limits::default()
            });
            let disk = Disk::new(&context);
            let mut compiler = Compiler::start(&context, &disk).unwrap();
            for (step, number) in [0, 1, 0].into_iter().enumerate() {
                assert!(!compiler.is_too_much(Level::Library));
                let goes = compiler.is_too_much(Level::Everything);
                assert_eq!(goes, is_full && step > 0);
                let turn = compiler.turn;
                let files = [path(texts[number].0)];
                let project = Project {
                    files: BTreeSet::from(files.clone()),
                    ..Project::default()
                };
                compiler.load(Level::Everything, vec![project]).unwrap();
                // Without it one can go as well, when others wait for memory.
                assert!(!goes || compiler.turn > turn);
                assert_eq!(has_strings(&compiler, &files, 7), [number == 0]);
            }
        }
    }

    /// A compiler that takes over has other numbers for the same files.
    #[test]
    fn trees_from_compiler_to_compiler() {
        let folder = Folder::new(&[
            ("a.ts", "export const total: number = 1;"),
            ("b.ts", "export const total: string = '';"),
        ]);
        let context = folder.context();
        let disk = Disk::new(&context);
        let mut compiler = Compiler::start(&context, &disk).unwrap();
        // They are counted in the order in which they are read.
        let mut trees = ["a.ts", "b.ts"].map(|file| compiler.tree_of(&path(file)).unwrap());
        let known = |compiler: &Compiler| {
            let checker = Checker::new(compiler, &compiler.programs()[0]);
            let kind = |file: &Rc<File>| {
                let found = checker.type_at(file, file.tree.name_at(18))?;
                Ok(found.map(|one| one.flags.has(types::STRING)))
            };
            let found = compiler.decide(&trees, kind).unwrap();
            found.into_iter().map(Result::unwrap).collect::<Vec<_>>()
        };
        let both = BTreeSet::from(["a.ts", "b.ts"].map(path));
        compiler.load_alone(both.clone()).unwrap();
        assert_eq!(known(&compiler), [Some(false), Some(true)]);
        compiler.restart(Level::Files).unwrap();
        compiler.load_alone(BTreeSet::from([path("b.ts")])).unwrap();
        compiler.load_alone(both).unwrap();
        assert_eq!(known(&compiler), [Some(false), Some(true)]);

        // And a text that was written before it came is there.
        compiler.write(&path("a.ts"), "export const other = 1;");
        compiler.restart(Level::Files).unwrap();
        trees[0] = compiler.tree_of(&path("b.ts")).unwrap();
        compiler.load_only(&path("a.ts")).unwrap();
        let written = compiler.tree_of(&path("a.ts")).unwrap();
        assert_eq!(written.tree.root().text(), "export const other = 1;");
    }
}
