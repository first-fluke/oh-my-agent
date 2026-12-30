//! Which project does a file belong to, and what do its imports mean there? Read from `tsconfig.json`.
//!
//! The compiler reads a config itself when it gets one. But to tell which files belong to a project it lists
//! all folders of it, and a question can touch every project of a repository. So the patterns are matched
//! here, by the rules of the compiler (`tsconfigparsing.go`, `vfsmatch.go`); a test compares both.

use std::cell::{OnceCell, Ref, RefCell};
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::hash::{Hash, Hasher};
use std::rc::Rc;
use std::str::Chars;
use std::sync::Arc;

use oma_code_core::{Open, Position, ProjectPath, Reason, Why, parallel_quick};
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};
use serde_json::{Map, Value, from_value};
use tsrs_core::collections::OrderedMap;

use crate::defaults::OF_NODE;
use crate::disk::{self, Disk, folder, join, upward};
use crate::graph::is_mixed;
use crate::own::{self, Own, package};
use crate::program::TOLD;

mod built;
mod settings;
mod usual;

pub use built::Built;

/// Options with a word as value, for which upper and lower case are the same.
const WORDS: [&str; 5] = [
    "jsx",
    "module",
    "moduleDetection",
    "moduleResolution",
    "target",
];

/// All other options that decide where an import leads and how a file is read.
const VALUES: [&str; 18] = [
    "allowArbitraryExtensions",
    "allowImportingTsExtensions",
    "allowJs",
    "allowSyntheticDefaultImports",
    "checkJs",
    "customConditions",
    "esModuleInterop",
    "experimentalDecorators",
    "jsxFactory",
    "jsxImportSource",
    "moduleSuffixes",
    "preserveSymlinks",
    "resolveJsonModule",
    "resolvePackageJsonExports",
    "resolvePackageJsonImports",
    "rootDirs",
    "strict",
    "strictNullChecks",
];

/// Options by which an import like `./cart` leads to a file that is called or lies otherwise.
const FINDING: [&str; 2] = ["moduleSuffixes", "rootDirs"];

/// So begins the name of every config, whether an editor opens it or not.
const CALLED: [&str; 2] = ["tsconfig", "jsconfig"];

/// What the config of a folder is called for an editor. The first one counts more.
const OPENED: [&str; 2] = ["tsconfig.json", "jsconfig.json"];

/// Of files that lie side by side and differ only in their endings, the patterns of a config do not find all.
/// These are the endings that give way, and those that they give way to. `.d.cts` is none of them.
const BETTER: [(&str, &[&str]); 7] = [
    (".tsx", &[".ts"]),
    (".d.ts", &[".ts", ".tsx"]),
    (".js", &[".ts", ".tsx"]),
    (".jsx", &[".ts", ".tsx", ".js"]),
    (".d.mts", &[".mts"]),
    (".mjs", &[".mts", ".d.mts"]),
    (".cjs", &[".cts", ".d.cts"]),
];

/// With one of these options the compiler wants to have all files of a project in one folder.
const WITH_ROOT: [&str; 5] = [
    "outDir",
    "rootDir",
    "declarationDir",
    "sourceRoot",
    "mapRoot",
];

/// In a config it stands for the folder of the project, also when another config is extended.
const CONFIG_DIR: &str = "${configDir}";

/// What says where an import leads that does not begin with a dot.
const LEADING: [&str; 2] = ["paths", "baseUrl"];

/// An import path or a pattern of them, and the absolute paths it stands for.
pub type Paths = BTreeMap<String, Vec<String>>;

/// The same as the compiler has them. In a large repository these can be thousands, and hundreds of projects share them.
pub type Leads = Arc<OrderedMap<String, Option<Vec<String>>>>;

/// What the compiler is told about a project. It counts more than what the config of that one says.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Options {
    /// All but `paths`.
    pub others: Map<String, Value>,
    pub paths: Option<Leads>,
}

impl Options {
    /// Adds some that count more than those that are there.
    pub fn add(&mut self, mut options: Map<String, Value>) {
        if let Some(paths) = options.remove("paths") {
            self.paths = Some(leads(from_value(paths).unwrap_or_default()));
        }
        self.others.extend(options);
    }
}

impl From<Map<String, Value>> for Options {
    fn from(options: Map<String, Value>) -> Self {
        let mut all = Self::default();
        all.add(options);
        all
    }
}

fn leads(paths: Paths) -> Leads {
    let paths = paths.into_iter().map(|(path, leads)| (path, Some(leads)));
    Arc::new(paths.collect())
}

/// What the compiler is told about import paths of packages of the repository.
#[derive(Default)]
pub struct Told {
    /// See [`files`](Self::files).
    files: BTreeMap<String, String>,
    /// The same as entries of `paths`.
    own: Paths,
    /// All paths that hold together with those of a config, by the number of these, see [`Config::number_of_paths`].
    known: RefCell<HashMap<Option<usize>, Option<Leads>>>,
}

impl Told {
    pub fn new(files: BTreeMap<String, String>) -> Self {
        Self {
            own: own::paths(&files),
            files,
            known: RefCell::default(),
        }
    }

    /// The import paths without their endings, each with the file that it means.
    pub fn files(&self) -> &BTreeMap<String, String> {
        &self.files
    }

    /// The same with more of them.
    pub fn with(&self, more: BTreeMap<String, String>) -> Self {
        let mut files = self.files.clone();
        files.extend(more);
        Self::new(files)
    }
}

/// What a config says together with those that it extends.
#[derive(Debug, Default)]
pub struct Config {
    /// The folder it lies in.
    home: String,
    /// Files that belong to it whatever the patterns say, each with its place in the list.
    files: HashMap<String, usize>,
    /// The same as somebody has written them.
    named: Vec<String>,
    include: Vec<Pattern>,
    exclude: Vec<Pattern>,
    /// What these say about the folder for which somebody has asked last.
    here: RefCell<Here>,
    choice: usize,
    /// Does it say itself which files belong to it, and not one that it extends?
    names_files: bool,
    references: Vec<String>,
    scripts: bool,
    options: Map<String, Value>,
    paths: Rc<Shared>,
    meaning: String,
    /// Why nobody knows everything that it says: it cannot be read, or one that it extends.
    open: Vec<Open>,
    blind: Option<String>,
    /// The folder at which `paths` begin.
    begin: String,
    begins_anywhere: bool,
    has_usual_paths: bool,
    is_vague: bool,
    is_pieced: bool,
    /// Is it called `jsconfig.json`, or one that it extends? To each of these the compiler adds options, and they count more
    /// than those that this one extends.
    is_jsconfig: bool,
}

impl Config {
    /// One that says nothing but these options.
    pub fn of(options: Map<String, Value>) -> Self {
        Self {
            options,
            ..Self::default()
        }
    }

    /// The folder it lies in.
    pub fn home(&self) -> &str {
        &self.home
    }

    /// Where `paths` and `baseUrl` lead.
    pub fn paths(&self) -> &Paths {
        &self.paths.all
    }

    /// The same number for all configs whose [`paths`](Self::paths) say the same. In a repository with many packages these
    /// can be thousands, and every package takes them from one config.
    pub fn number_of_paths(&self) -> usize {
        self.paths.number
    }

    /// The same number for all configs that say the same about which files belong to them. In a repository with many
    /// packages most of them take that from one config.
    pub fn choice(&self) -> usize {
        self.choice
    }

    /// The same text for projects in which an import leads to the same file. They can be looked at as one.
    pub fn meaning(&self) -> &str {
        &self.meaning
    }

    /// Does another config say the same to the compiler, wherever the two lie? Of what it is told for every question nothing
    /// counts. Nobody can say it of one that is not known completely, or to which the compiler adds options itself.
    pub fn says_like(&self, other: &Self) -> bool {
        let is_told = |option: &String| TOLD.iter().any(|(told, _)| told == option);
        let is_clear = |config: &Self| !config.has_gaps() && !config.is_jsconfig;
        let [this, that] = [self, other].map(|config| {
            let options = config.options.iter();
            options.filter(|(option, _)| !is_told(option))
        });
        [self, other].into_iter().all(is_clear)
            && self.choice == other.choice
            && self.number_of_paths() == other.number_of_paths()
            && self.is_pieced == other.is_pieced
            && self.root() == other.root()
            && self.references == other.references
            && self.types().all(|name| !name.starts_with('.'))
            && this.eq(that)
    }

    /// All options but [`paths`](Self::paths), with the paths in them absolute.
    pub fn options(&self) -> &Map<String, Value> {
        &self.options
    }

    /// The folder in which all files of the project have to lie, when something is said about that.
    pub fn root(&self) -> Option<&str> {
        let is_said = WITH_ROOT
            .iter()
            .any(|name| self.options.contains_key(*name));
        let root = self.options.get("rootDir").and_then(Value::as_str);
        is_said.then_some(root.unwrap_or(&self.home))
    }

    /// The configs of the projects that this one builds upon.
    pub fn references(&self) -> &[String] {
        &self.references
    }

    /// Does it extend a config that the compiler does not find? It lies in a package of the repository that
    /// is not installed. So the compiler has to be told the options.
    pub fn is_pieced(&self) -> bool {
        self.is_pieced
    }

    /// Could nobody read all of it?
    pub fn has_gaps(&self) -> bool {
        !self.open.is_empty()
    }

    /// What nobody could read: itself, or one that it extends.
    pub fn gaps(&self) -> &[Open] {
        &self.open
    }

    /// The folder in which imports can lead somewhere without anybody knowing it, because of what is open.
    /// Whoever writes a config for a package knows nothing of what lies around a project that extends it, so
    /// one that is missing concerns only the project itself. All others can say anything.
    ///
    /// Nothing when the `paths` are known: those of the config that counts more replace all that the others say.
    pub fn blind(&self) -> Option<&str> {
        self.blind.as_deref()
    }

    /// Are the `paths` known, but not whether there is a `baseUrl`? Then `cart/total` can begin anywhere, and nothing
    /// else is open: somebody wrote the `paths` for the files of this project.
    pub fn begins_anywhere(&self) -> bool {
        self.begins_anywhere
    }

    /// The ends of what an import path stands for, which hold wherever `paths` begin: `src/cart` for `@/cart` by
    /// `"@/*": ["./src/*"]`.
    pub fn ends(&self, path: &str) -> Vec<String> {
        let leads = self.leads(path).into_iter();
        let end = |lead: String| {
            let mut above = upward(&self.begin);
            let folder = above.find(|folder| disk::is_below(&lead, folder))?;
            Some(lead[folder.len()..].trim_start_matches('/').to_owned())
        };
        leads.filter_map(end).collect()
    }

    /// Are the `paths` those that a tool has in every project? The config that it makes can be missing, and then nobody
    /// knows what else is in it. But an import that they explain leads where they say.
    pub fn has_usual_paths(&self) -> bool {
        self.has_usual_paths
    }

    /// Does nobody know which files belong to it?
    pub fn is_vague(&self) -> bool {
        self.is_vague
    }

    /// What its patterns say about the files in a folder. Whoever asks goes through one folder after the other.
    fn here(&self, folder: &str, exact: bool) -> Ref<'_, Here> {
        if self.here.borrow().folder != folder {
            let mut here = self.here.borrow_mut();
            let here = &mut *here;
            folder.clone_into(&mut here.folder);
            for (patterns, found) in [
                (&self.include, &mut here.include),
                (&self.exclude, &mut here.exclude),
            ] {
                found.clear();
                for (number, pattern) in patterns.iter().enumerate() {
                    pattern.follow(folder, exact, |rest| {
                        // Several ways through the folders often end with the same.
                        if found.last() != Some(&(number, rest)) {
                            found.push((number, rest));
                        }
                    });
                }
            }
        }
        self.here.borrow()
    }

    /// The packages of which it says that their types hold for everyone in the project.
    pub fn types(&self) -> impl Iterator<Item = &str> {
        self.texts("types")
    }

    /// The texts in an option with several.
    pub fn texts(&self, option: &str) -> impl Iterator<Item = &str> {
        let texts = self.options.get(option).and_then(Value::as_array);
        texts.into_iter().flatten().filter_map(Value::as_str)
    }

    /// The folders into which the compiler writes what it makes of the project.
    pub fn outputs(&self) -> impl Iterator<Item = &str> {
        let options = ["outDir", "declarationDir"].into_iter();
        options.filter_map(|option| self.options.get(option)?.as_str())
    }

    /// Does it have files of JavaScript, also those that only an import brings?
    pub fn has_scripts(&self) -> bool {
        self.scripts
    }

    /// The absolute paths that `paths` and `baseUrl` give an import path.
    pub fn leads(&self, path: &str) -> Vec<String> {
        self.paths.leads(path)
    }

    /// Does the compiler look for modules like Node does? Then an import in an ES module has to name the ending of the
    /// file.
    fn is_of_node(&self) -> bool {
        let mut options = ["moduleResolution", "module"].into_iter();
        let way = options.find_map(|option| self.options.get(option)?.as_str());
        way.is_some_and(|way| OF_NODE.contains(&way.to_lowercase().as_str()))
    }

    /// Does an import like `./cart` that is written for another config lead to the same file here?
    pub fn finds_like(&self, other: &Self) -> bool {
        let is_same = |option: &&str| self.options.get(*option) == other.options.get(*option);
        FINDING.iter().all(is_same) && (other.is_of_node() || !self.is_of_node())
    }

    /// The import that the compiler adds to every file with tags like `<Cart />`, when the config says from where
    /// these come.
    pub fn runtime(&self) -> Option<String> {
        let from = self.options.get("jsxImportSource")?.as_str()?;
        Some(self.runtime_from(from))
    }

    /// The same for a file that says itself from where they come.
    pub fn runtime_from(&self, from: &str) -> String {
        let jsx = self.options.get("jsx").and_then(Value::as_str);
        match jsx.is_some_and(|jsx| jsx.eq_ignore_ascii_case("react-jsxdev")) {
            true => format!("{from}/jsx-dev-runtime"),
            false => format!("{from}/jsx-runtime"),
        }
    }

    /// Does its library have the part of the browser? So it is when it says nothing about that.
    pub fn has_browser(&self) -> bool {
        let library = self.options.get("lib").and_then(Value::as_array);
        library.is_none_or(|library| {
            let mut names = library.iter().filter_map(Value::as_str);
            names.any(|name| name.eq_ignore_ascii_case("dom"))
        })
    }
}

/// What is written in a config, and in those that it extends. Its paths are absolute already, except for
/// those that begin with `${configDir}`.
#[derive(Debug, Clone, Default)]
struct Written {
    files: Option<Vec<String>>,
    include: Option<Vec<String>>,
    exclude: Option<Vec<String>>,
    /// Only of the config itself: nobody takes them over.
    references: Vec<String>,
    /// The same for this: has it `files` or `include`?
    names_files: bool,
    /// All but `paths`.
    options: Map<String, Value>,
    paths: Option<OwnPaths>,
    /// The folder of the config that wrote it.
    paths_in: String,
    /// What could not be read of it, and whether that can have listed files. What a package says about
    /// files is about its own.
    open: Vec<Open>,
    is_vague: bool,
    /// The options of [`LEADING`] that can stand in what could not be read, as far as nothing that counts more has them.
    hidden: BTreeSet<&'static str>,
    /// See [`Config::has_usual_paths`].
    has_usual_paths: bool,
    is_pieced: bool,
    /// The same for this: see [`Config::is_jsconfig`].
    is_jsconfig: bool,
}

impl Written {
    /// Takes the `paths` that a tool has in every project.
    fn take_usual(&mut self, paths: Option<Map<String, Value>>) {
        self.has_usual_paths = paths.is_some();
        if let Some(paths) = paths {
            self.paths = Some(OwnPaths::new(paths.into()));
        }
    }

    /// Does it say something about this option?
    fn has(&self, option: &str) -> bool {
        match option {
            "paths" => self.paths.is_some(),
            _ => self.options.contains_key(option),
        }
    }
}

/// The option `paths` as it is written. In a repository with many packages it can be long, and all of them take it from one
/// config. So two are the same only when they lie at the same place in memory.
#[derive(Debug, Clone)]
struct OwnPaths {
    written: Rc<Value>,
    /// Does it say `${configDir}`? Then it means something else for each config that takes it.
    by_home: bool,
}

impl OwnPaths {
    fn new(written: Value) -> Self {
        let mut paths = Self {
            written: Rc::new(written),
            by_home: false,
        };
        let by_home = paths
            .all()
            .any(|(_, mut targets)| targets.any(is_config_dir));
        paths.by_home = by_home;
        paths
    }

    /// The import paths, each with all to which it leads.
    fn all(&self) -> impl Iterator<Item = (&String, impl Iterator<Item = &str>)> {
        let all = self.written.as_object().into_iter().flatten();
        all.map(|(spec, targets)| {
            let targets = targets.as_array().into_iter().flatten();
            (spec, targets.filter_map(Value::as_str))
        })
    }
}

impl PartialEq for OwnPaths {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.written, &other.written)
    }
}

impl Eq for OwnPaths {}

impl Hash for OwnPaths {
    fn hash<H: Hasher>(&self, hasher: &mut H) {
        Rc::as_ptr(&self.written).hash(hasher);
    }
}

/// The finished `paths` of all configs that say the same with them.
#[derive(Debug, Default)]
struct Shared {
    all: Arc<Paths>,
    /// See [`Config::number_of_paths`].
    number: usize,
    /// The patterns with a star: by the text in front of it all that can stand behind it.
    begun: HashMap<String, Vec<String>>,
    /// How long the texts in front are, the longest first.
    lengths: Vec<usize>,
}

impl Shared {
    fn new(all: Arc<Paths>, number: usize) -> Self {
        let mut begun: HashMap<String, Vec<String>> = HashMap::default();
        for (begin, end) in all.keys().filter_map(|pattern| pattern.split_once('*')) {
            let ends = begun.entry(begin.to_owned()).or_default();
            ends.push(end.to_owned());
        }
        let lengths: BTreeSet<_> = begun.keys().map(String::len).collect();
        Self {
            all,
            number,
            begun,
            lengths: lengths.into_iter().rev().collect(),
        }
    }

    /// The targets of the pattern that counts for an import path, and what the star in it stands for. Nobody goes through
    /// all patterns for that: there can be thousands, and as many imports.
    fn fitting<'p>(&self, path: &'p str) -> Option<(&[String], &'p str)> {
        let whole = self.all.get(path).filter(|_| !path.contains('*'));
        let whole = whole.map(|targets| (targets.as_slice(), ""));
        whole.or_else(|| {
            self.lengths.iter().find_map(|length| {
                let (begin, rest) = path.split_at_checked(*length)?;
                let mut ends = self.begun.get(begin)?.iter();
                ends.find_map(|end| {
                    let star = rest.strip_suffix(end.as_str())?;
                    let targets = self.all.get(&format!("{begin}*{end}"))?;
                    Some((targets.as_slice(), star))
                })
            })
        })
    }

    /// Where they lead with an import path. Of the patterns that it fits only the one with the longest text in front of its
    /// star counts, also when nothing lies where that leads.
    fn leads(&self, path: &str) -> Vec<String> {
        let (targets, star) = self.fitting(path).unwrap_or_default();
        let leads = targets.iter().map(|target| target.replace('*', star));
        leads.collect()
    }
}

/// Where a config leads with import paths. Several threads can ask that.
struct Leading<'d, 'c> {
    disk: &'d Disk<'d>,
    own: &'d Own<'d>,
    paths: &'c Shared,
}

impl Leading<'_, '_> {
    /// See [`Configs::leads`].
    fn leads(&self, path: &str) -> Vec<String> {
        let name = package(path);
        let source = |lead: &str| {
            let inside = lead.strip_prefix(self.disk.root()).unwrap_or(lead);
            let is_package = || self.disk.is_file(&join(lead, "package.json"));
            // Nearly every path is another one, and to know all packages costs more than this.
            if !disk::is_in_output(&join(inside, "*")) && !(name == path && is_package()) {
                return None;
            }
            let home = self.own.folder(name)?;
            let source = self.own.is_made(lead, &home).then(|| self.own.file(path));
            source.flatten().map(|source| source.file)
        };
        let leads = self.paths.leads(path).into_iter();
        let leads = leads.flat_map(|lead| source(&lead).into_iter().chain([lead]));
        leads.collect()
    }
}

/// What the finished [`Paths`] depend on: the option as it is written, the folder at which it begins, `baseUrl`, and the
/// folder of the config when it says `${configDir}`.
type PathsOf = (Option<OwnPaths>, String, Option<String>, Option<String>);

/// The config of a file, and whether no project has the file.
type Nearest = (Option<Rc<str>>, bool);

/// The configs that an editor asks about the files in one folder, one after the other until one lists the file: those
/// above it, the nearest first, each with the ones to which it refers. Hardly any file needs all of them, so this can go on
/// where the last one has stopped. A folder without a config has the same ones as the folder above it.
struct Asked {
    known: Vec<(Rc<str>, Rc<Config>)>,
    /// What the last ones of them refer to.
    referred: VecDeque<String>,
    /// The nearest folder in which nobody has looked for a config yet.
    above: Option<String>,
}

/// What a config says about which files belong to it, with absolute paths.
#[derive(Debug, PartialEq, Eq, Hash)]
struct Choice {
    files: Vec<String>,
    include: Vec<String>,
    exclude: Vec<String>,
    scripts: bool,
}

/// Where the files of a config can lie: below these folders, or they have one of these paths. All of them begin at the root
/// of the repository, and their names are written as in the config.
#[derive(Debug, Default)]
pub struct Area {
    pub folders: Vec<String>,
    pub files: Vec<String>,
}

/// The configs that a question came across.
pub struct Configs<'d> {
    disk: &'d Disk<'d>,
    own: &'d Own<'d>,
    /// Everything in the list of files that is called like a config.
    called: OnceCell<Vec<ProjectPath>>,
    /// The folders of the project with a config that an editor opens for the files in them, and which. This is
    /// for questions that need a list of all files anyway.
    opened: OnceCell<HashMap<String, String>>,
    /// See [`all`](Self::all).
    all: OnceCell<BTreeSet<String>>,
    /// Does the disk tell `A.ts` from `a.ts`?
    exact: bool,
    written: RefCell<HashMap<String, Written>>,
    configs: RefCell<HashMap<String, Rc<Config>>>,
    paths: RefCell<HashMap<PathsOf, Rc<Shared>>>,
    /// By what they say.
    different: RefCell<HashMap<Arc<Paths>, Rc<Shared>>>,
    /// See [`Config::choice`].
    choices: RefCell<HashMap<Choice, usize>>,
    /// By the folder, see [`Asked`].
    asked: RefCell<HashMap<String, Rc<RefCell<Asked>>>>,
    owners: RefCell<HashMap<ProjectPath, Option<Rc<str>>>>,
    /// Those of these files that no project has.
    strays: RefCell<HashSet<ProjectPath>>,
    /// See [`projects_of`](Self::projects_of). Hardly two files of a folder differ in this.
    together: RefCell<HashMap<Nearest, Rc<[Rc<str>]>>>,
    /// By a config, all to which it refers, also by way of others.
    referred: RefCell<HashMap<String, Rc<BTreeSet<String>>>>,
    /// By the number of `paths` and the folder of a package, whether they lead to the source of that.
    sources: RefCell<HashMap<(usize, Arc<str>), bool>>,
    /// Folders, and whether a config for the files in them could not be read completely.
    near_gaps: RefCell<HashMap<String, bool>>,
    /// The folders into which builds write, each with the one that they read, where a config says that.
    outputs: OnceCell<Vec<(String, Option<String>)>>,
    /// By an absolute path, see [`behind`](Self::behind).
    built: RefCell<HashMap<String, Option<Rc<Built>>>>,
}

impl<'d> Configs<'d> {
    pub fn new(disk: &'d Disk<'d>, own: &'d Own<'d>, exact: bool) -> Self {
        Self {
            disk,
            own,
            called: OnceCell::new(),
            opened: OnceCell::new(),
            all: OnceCell::new(),
            exact,
            written: RefCell::default(),
            configs: RefCell::default(),
            paths: RefCell::default(),
            different: RefCell::default(),
            choices: RefCell::default(),
            asked: RefCell::default(),
            owners: RefCell::default(),
            strays: RefCell::default(),
            together: RefCell::default(),
            referred: RefCell::default(),
            sources: RefCell::default(),
            near_gaps: RefCell::default(),
            outputs: OnceCell::new(),
            built: RefCell::default(),
        }
    }

    /// Every config of the repository, whether a file belongs to it or not, those above it, and those that they refer
    /// to, which can have any name.
    pub fn all(&self) -> impl Iterator<Item = &str> {
        let all = || self.with_referred(self.usual().collect());
        self.all.get_or_init(all).iter().map(String::as_str)
    }

    /// The same without those that only another one names.
    fn usual(&self) -> impl Iterator<Item = String> {
        let is_config = |path: &&ProjectPath| {
            let name = path.name();
            let begins = name.starts_with("tsconfig") || name.starts_with("jsconfig");
            begins && path.extension() == Some("json")
        };
        let all = self.called_like_one(self.disk.files());
        let all = all.iter().filter(is_config);
        // Those that Git ignores are for the files around them, and no projects that somebody opens.
        let all = all.filter(|path| !self.disk.is_ignored(path));
        let above = upward(self.disk.root()).skip(1);
        let above = above.filter_map(|folder| self.config_in(folder));
        all.map(|path| self.disk.full(path)).chain(above)
    }

    /// The configs of all projects that an editor opens: the one in a folder, and those that it refers to.
    /// Others, like `tsconfig.eslint.json`, are for single programs.
    pub fn projects(&self) -> BTreeSet<String> {
        let is_opened = |path: &String| {
            let opened = folder(path).and_then(|folder| self.config_in(folder));
            opened.as_ref() == Some(path)
        };
        self.with_referred(self.usual().filter(is_opened).collect())
    }

    /// The same with others like `tsconfig.test.json` that say which files they have. One that says nothing about that
    /// is there for others to extend.
    pub fn with_files(&self) -> BTreeSet<String> {
        let mut all = self.projects();
        let others = self.all().filter(|config| self.read(config).names_files);
        all.extend(others.map(str::to_owned));
        all
    }

    fn with_referred(&self, mut queue: Vec<String>) -> BTreeSet<String> {
        let mut all = BTreeSet::new();
        while let Some(path) = queue.pop() {
            if self.disk.is_file(&path) && all.insert(path.clone()) {
                queue.extend(self.read(&path).references.iter().cloned());
            }
        }
        all
    }

    /// The config that an editor opens for the files in a folder, when it lies there.
    fn config_in(&self, folder: &str) -> Option<String> {
        if let Some(files) = self.disk.listing(folder) {
            let opened = self.opened.get_or_init(|| self.opened_among(files));
            return opened.get(folder).cloned();
        }
        let configs = OPENED.map(|name| join(folder, name));
        configs.into_iter().find(|config| self.disk.is_file(config))
    }

    /// Those of all files that are called like a config, in whatever letters. There can be a hundred thousand files, and with
    /// this somebody looks at them only once.
    fn called_like_one(&self, files: &[ProjectPath]) -> &[ProjectPath] {
        self.called.get_or_init(|| {
            let is_one = |path: &&ProjectPath| {
                let begin = path.name().get(..CALLED[0].len());
                let is = |begin: &str| CALLED.iter().any(|name| begin.eq_ignore_ascii_case(name));
                begin.is_some_and(is)
            };
            files.iter().filter(is_one).cloned().collect()
        })
    }

    fn opened_among(&self, files: &[ProjectPath]) -> HashMap<String, String> {
        let files = self.called_like_one(files);
        let mut opened = HashMap::default();
        for name in OPENED.iter().rev() {
            let is_it = |path: &&ProjectPath| match self.exact {
                true => path.name() == *name,
                false => path.name().eq_ignore_ascii_case(name),
            };
            let folders = files.iter().filter(is_it).map(ProjectPath::folder);
            let folders = folders.map(|folder| self.disk.full(&folder));
            opened.extend(folders.map(|folder| (folder.clone(), join(&folder, name))));
        }
        opened
    }

    /// The config of the project that a file belongs to: the nearest one that contains it, also by way of
    /// `references`; else the nearest one; nothing when there is none at all.
    pub fn of(&self, file: &ProjectPath) -> Option<Rc<str>> {
        if let Some(known) = self.owners.borrow().get(file) {
            return known.clone();
        }
        let full = self.disk.full(file);
        let mut asked = self.asked_about(&full);
        let is_page = is_mixed(file);
        let owner = asked.find(|(_, config)| self.takes(config, &full, is_page));
        let owner = owner.map(|(path, _)| path).or_else(|| {
            self.strays.borrow_mut().insert(file.clone());
            self.nearest(&full)
        });
        let mut owners = self.owners.borrow_mut();
        owners.entry(file.clone()).or_insert(owner).clone()
    }

    /// The configs that say what the imports of a file mean, always in the same order: that of its project. Nobody
    /// lists `cart.vue`, so a file that no project has can be part of each one to which the nearest config refers.
    pub fn projects_of(&self, file: &ProjectPath) -> Rc<[Rc<str>]> {
        let own = self.of(file);
        let is_stray = self.strays.borrow().contains(file);
        let key = (own, is_stray);
        if let Some(known) = self.together.borrow().get(&key) {
            return known.clone();
        }
        let own = &key.0;
        let referred = own.as_ref().filter(|_| is_stray);
        let referred = referred.map(|own| self.referred(own)).unwrap_or_default();
        let referred = referred.iter().map(|config| Rc::from(config.as_str()));
        let all: Rc<[_]> = own.iter().cloned().chain(referred).collect();
        self.together.borrow_mut().insert(key, all.clone());
        all
    }

    /// The config by which the compiler has to follow the imports of a file, when that is not the one of the project
    /// at which it looks.
    ///
    /// In `packages/ui` the path `@/cart` means another file than in `apps/web`. When the app gets the source of that
    /// package, the compiler takes it for a part of the app. But when the app gets what a build makes of it, its own
    /// config has said what its imports mean, although nothing is built here and the compiler sees the source. The
    /// same holds for a project to which another one refers.
    pub fn deciding(&self, project: Option<&str>, file: &ProjectPath) -> Option<Rc<str>> {
        let home = self.own.around(&self.disk.full(&file.folder()));
        if !self.can_decide(project, home.as_ref()) {
            return None;
        }
        let referred = project.map(|project| self.referred(project));
        let referred = referred.unwrap_or_default();
        let is_built =
            home.is_some_and(|home| self.own.is_built(&home) && !self.has_source(project, &home));
        let own = self.of(file).filter(|own| Some(&**own) != project)?;
        let is_listed = |project| self.contains(project, &self.disk.full(file));
        let is_guest = is_built && !project.is_some_and(is_listed);
        (is_guest || referred.contains(&*own)).then_some(own)
    }

    /// Can another config than that of the project decide about files of the package in this folder, see
    /// [`deciding`](Self::deciding)?
    pub fn can_decide(&self, project: Option<&str>, home: Option<&Arc<str>>) -> bool {
        let refers = project.is_some_and(|project| !self.referred(project).is_empty());
        refers
            || home.is_some_and(|home| self.own.is_built(home) && !self.has_source(project, home))
    }

    /// Does a project get the source of the package in this folder, also when a build makes something else of it for
    /// others? That is so in the package itself, and where the `paths` of a config lead to the source.
    pub fn has_source(&self, project: Option<&str>, home: &Arc<str>) -> bool {
        let Some(project) = project else {
            return false;
        };
        let config = self.read(project);
        if self.own.around(&config.home).as_ref() == Some(home) {
            return true;
        }
        let key = (config.number_of_paths(), home.clone());
        if let Some(known) = self.sources.borrow().get(&key) {
            return *known;
        }
        let is_source = |lead: &String| disk::is_below(lead, home) && !self.own.is_made(lead, home);
        let name = self.own.about(home).name.clone().unwrap_or_default();
        // `"@acme/*": ["./packages/*/src"]`
        let by_name = || [config.leads(&name), config.leads(&format!("{name}/*"))].concat();
        let has_source =
            config.paths().values().flatten().any(is_source) || by_name().iter().any(is_source);
        let mut sources = self.sources.borrow_mut();
        sources.insert(key, has_source);
        has_source
    }

    /// Where a config leads with an import path, see [`Config::leads`]. It can name the folder of a package of the
    /// repository, or what a build makes in there. An answer goes to the source, so that comes in front.
    pub fn leads(&self, config: &Config, path: &str) -> Vec<String> {
        self.leading(config).leads(path)
    }

    fn leading<'c>(&self, config: &'c Config) -> Leading<'d, 'c> {
        Leading {
            disk: self.disk,
            own: self.own,
            paths: &config.paths,
        }
    }

    /// The configs of all projects to which this one refers, also by way of others.
    pub fn referred(&self, project: &str) -> Rc<BTreeSet<String>> {
        if let Some(known) = self.referred.borrow().get(project) {
            return known.clone();
        }
        let mut all = BTreeSet::new();
        let mut queue = self.read(project).references.clone();
        while let Some(path) = queue.pop() {
            if all.insert(path.clone()) {
                queue.extend(self.read(&path).references.iter().cloned());
            }
        }
        let all = Rc::new(all);
        let mut referred = self.referred.borrow_mut();
        referred.insert(project.to_owned(), all.clone());
        all
    }

    /// Why nobody knows for sure what an import in this file means: a config that decides about it, or about
    /// the project of the file, could not be read. Empty for nearly every file.
    pub fn open(&self, file: &ProjectPath) -> Vec<Open> {
        let configs = self.with_gaps(file).into_iter();
        configs.flat_map(|config| config.open.clone()).collect()
    }

    /// The configs with a say in what this file imports that nobody could read completely.
    pub fn with_gaps(&self, file: &ProjectPath) -> Vec<Rc<Config>> {
        if !self.is_near_gap(file) {
            return Vec::new();
        }
        let configs = self.asked(file).into_iter();
        let configs = configs.map(|config| self.read(&config));
        configs.filter(|config| config.has_gaps()).collect()
    }

    /// Those of [`asked_about`](Self::asked_about) up to the one that lists the file.
    pub fn asked(&self, file: &ProjectPath) -> Vec<String> {
        let (full, is_page) = (self.disk.full(file), is_mixed(file));
        let mut asked = Vec::new();
        for (path, config) in self.asked_about(&full) {
            asked.push(path.to_string());
            if self.takes(&config, &full, is_page) {
                break;
            }
        }
        asked
    }

    /// The configs that an editor can ask about a file, see [`Asked`].
    fn asked_about(&self, full: &str) -> impl Iterator<Item = (Rc<str>, Rc<Config>)> {
        let asked = self.asked_in(folder(full).unwrap_or_default());
        (0..).map_while(move |number| {
            let is_known = asked.borrow().known.len() > number;
            let is_there = is_known || self.ask_on(&mut asked.borrow_mut());
            is_there.then(|| asked.borrow().known[number].clone())
        })
    }

    /// The same for the files in a folder.
    fn asked_in(&self, at: &str) -> Rc<RefCell<Asked>> {
        if let Some(known) = self.asked.borrow().get(at) {
            return known.clone();
        }
        let above = folder(at).filter(|_| self.config_in(at).is_none());
        let asked = above.map(|above| self.asked_in(above));
        let asked = asked.unwrap_or_else(|| {
            Rc::new(RefCell::new(Asked {
                known: Vec::new(),
                referred: VecDeque::new(),
                above: Some(at.to_owned()),
            }))
        });
        let mut all = self.asked.borrow_mut();
        all.insert(at.to_owned(), asked.clone());
        asked
    }

    /// Adds the next config that an editor asks. Is there one?
    fn ask_on(&self, asked: &mut Asked) -> bool {
        loop {
            while let Some(path) = asked.referred.pop_front() {
                let is_known = asked.known.iter().any(|(known, _)| **known == *path);
                // To the compiler a reference to nothing is a mistake without a meaning.
                if is_known || !self.disk.is_file(&path) {
                    continue;
                }
                let config = self.read(&path);
                asked.referred.extend(config.references.iter().cloned());
                asked.known.push((path.into(), config));
                return true;
            }
            let Some(at) = asked.above.take() else {
                return false;
            };
            asked.referred.extend(self.config_in(&at));
            asked.above = folder(&at).map(str::to_owned);
        }
    }

    /// Can [`with_gaps`](Self::with_gaps) say anything about any file?
    pub fn has_gaps(&self) -> bool {
        let files = self.disk.files();
        let opened = self.opened.get_or_init(|| self.opened_among(files));
        // One around the repository counts for all of it.
        let mut folders = opened.keys().map(String::as_str).chain([self.disk.root()]);
        folders.any(|folder| self.has_gap_near(folder))
    }

    /// Can a config that nobody could read completely have a say in this file, or in another one of its folder?
    pub fn is_near_gap(&self, file: &ProjectPath) -> bool {
        self.has_gap_near(&self.disk.full(&file.folder()))
    }

    /// Can such a config have a say in the files of this folder? That is certain only file by file, but nearly every folder
    /// is far away from such a config.
    fn has_gap_near(&self, folder: &str) -> bool {
        if let Some(known) = self.near_gaps.borrow().get(folder) {
            return *known;
        }
        let mut configs = Vec::from_iter(self.config_in(folder));
        let mut at = 0;
        let mut is_near = false;
        while let Some(path) = configs.get(at) {
            let config = self.read(path);
            is_near |= config.has_gaps();
            for other in &config.references {
                if !configs.contains(other) {
                    configs.push(other.clone());
                }
            }
            at += 1;
        }
        let above = disk::folder(folder);
        is_near |= above.is_some_and(|above| self.has_gap_near(above));
        let mut known = self.near_gaps.borrow_mut();
        known.insert(folder.to_owned(), is_near);
        is_near
    }

    /// The config that comes closest to a file which no project has.
    fn nearest(&self, full: &str) -> Option<Rc<str>> {
        // `cart.tsx` beside `cart.ts` is in no project, but it was written for the one of that.
        let other = self.better(full).next();
        let other = other.and_then(|other| self.of(&self.disk.inside(&other)?));
        other.or_else(|| Some(self.asked_about(full).next()?.0))
    }

    /// Does the project with this config have the file? Files without a config are one project, too.
    pub fn has(&self, config: Option<&str>, file: &ProjectPath) -> bool {
        let listed = |config| self.contains(config, &self.disk.full(file));
        self.of(file).as_deref() == config || config.is_some_and(listed)
    }

    /// Does a file, given by its absolute path, belong to a config?
    pub fn contains(&self, config: &str, file: &str) -> bool {
        self.place_in(&self.read(config), file).is_some()
    }

    /// Where a file stands among those that belong to a config. The compiler takes first the files that the config
    /// lists itself, and then what one pattern after the other finds.
    fn place_in(&self, config: &Config, file: &str) -> Option<usize> {
        let listed = |file: &str| match config.files.is_empty() {
            true => None,
            false => config.files.get(&self.spelling(file)).copied(),
        };
        if let Some(listed) = listed(file) {
            return Some(listed);
        }
        let pattern = self.finds(config, file)?;
        let has = |other: &String| listed(other).is_some() || self.finds(config, other).is_some();
        let gives_way = self.better(file).any(|other| has(&other));
        (!gives_way).then_some(config.files.len() + pattern)
    }

    /// Those of these files that belong to a config, in the order in which the compiler takes them. Each has with it
    /// what the caller knows it by.
    pub fn listed<'f, T>(
        &self,
        config: &str,
        files: impl Iterator<Item = (T, &'f ProjectPath)>,
    ) -> Vec<T> {
        let mut found = self.found(config, files);
        found.sort_by(by_place);
        self.in_order(config, found.into_iter())
    }

    /// The same files, each with its place among what the config says. For all configs with the same
    /// [`choice`](Config::choice) this is the same.
    pub fn found<'f, T>(
        &self,
        config: &str,
        files: impl Iterator<Item = (T, &'f ProjectPath)>,
    ) -> Vec<(usize, &'f ProjectPath, T)> {
        let config = self.read(config);
        let place = |(known, file): (T, &'f ProjectPath)| {
            let place = self.place_in(&config, &self.disk.full(file))?;
            Some((place, file, known))
        };
        files.filter_map(place).collect()
    }

    /// Brings what [`found`](Self::found) says, sorted [`by_place`], into the order in which the compiler takes the files: of
    /// those with the same place it takes first the ones in the folder of the config.
    pub fn in_order<'f, T>(
        &self,
        config: &str,
        found: impl Iterator<Item = (usize, &'f ProjectPath, T)>,
    ) -> Vec<T> {
        let config = self.read(config);
        let is_outside = |file| !disk::is_below(&self.disk.full(file), &config.home);
        let found = found.map(|(place, file, known)| (place, is_outside(file), known));
        let mut found: Vec<_> = found.collect();
        found.sort_by_key(|(place, is_outside, _)| (*place, *is_outside));
        found.into_iter().map(|(.., known)| known).collect()
    }

    /// Where to look for the files that belong to a config: nowhere else is one.
    pub fn area(&self, config: &str) -> Area {
        let config = self.read(config);
        let root: Vec<_> = names(self.disk.root()).collect();
        // What leads from the root to this path. For a folder around the project, which has fewer names, that is nothing.
        let inside = |path: &str| {
            let mut names = names(path);
            let is_on_the_way = root.iter().all(|folder| {
                let name = names.next();
                name.is_none_or(|name| fits_name(name, folder, self.exact))
            });
            is_on_the_way.then(|| names.collect::<Vec<_>>().join("/"))
        };
        let mut area = Area::default();
        for Pattern { base, parts, .. } in &config.include {
            let is_plain = |part: &&String| !part.contains(['*', '?']);
            let plain = parts.iter().take_while(is_plain).count();
            let front = parts[..plain].iter();
            let front = front.fold(base.clone(), |front, part| front + "/" + part);
            match plain == parts.len() {
                true => area.files.extend(inside(&front)),
                false => area.folders.extend(inside(&front)),
            }
        }
        let named = config.named.iter().filter_map(|file| inside(file));
        area.files.extend(named);
        area
    }

    /// The files beside this one that a pattern finds instead of it.
    fn better(&self, file: &str) -> impl Iterator<Item = String> {
        let (name, ending) = file.split_at(disk::bare(file).len());
        let better = BETTER.iter().find(|(this, _)| *this == ending);
        let better = better.map_or(&[][..], |(_, better)| better).iter();
        let files = better.map(move |ending| [name, ending].concat());
        files.filter(|other| self.disk.is_file(other))
    }

    /// The number of the pattern by which a config finds a file.
    fn finds(&self, config: &Config, file: &str) -> Option<usize> {
        let ending = &file[disk::bare(file).len()..];
        let readable = ending.contains("ts") || (config.scripts && !ending.is_empty());
        let data = file.ends_with(".json");
        // Only a pattern that says so means a file with data.
        self.fitting(config, file, |one| readable || data && one.names_data())
    }

    /// The number of the first pattern of `include` that fits a file, when none of `exclude` does. `can_be`: is it one of those
    /// that count?
    fn fitting(
        &self,
        config: &Config,
        file: &str,
        can_be: impl Fn(&Pattern) -> bool,
    ) -> Option<usize> {
        let here = config.here(folder(file)?, self.exact);
        let name = disk::name(file);
        let fits = |pattern: &Pattern, rest| pattern.takes(rest, name, self.exact);
        let mut included = here.include.iter();
        let (number, _) = included.find(|(number, rest)| {
            let pattern = &config.include[*number];
            can_be(pattern) && fits(pattern, *rest)
        })?;
        let mut excluded = here.exclude.iter();
        let is_excluded = excluded.any(|(number, rest)| fits(&config.exclude[*number], *rest));
        (!is_excluded).then_some(*number)
    }

    /// Does an editor take a file for one of the project with this config? `is_page`: it is one like `cart.vue`. The compiler
    /// leaves it out, but when a pattern finds it, the tools that read it take the options of this project for it.
    fn takes(&self, config: &Config, file: &str, is_page: bool) -> bool {
        self.place_in(config, file).is_some()
            || is_page && self.fitting(config, file, |_| true).is_some()
    }

    /// Is this one of the files that a project names itself? Whatever else the compiler looks at, one of these
    /// imports it.
    pub fn covers(&self, file: &ProjectPath) -> bool {
        let owner = self.of(file);
        owner.is_some_and(|config| self.contains(&config, &self.disk.full(file)))
    }

    fn spelling(&self, path: &str) -> String {
        if self.exact {
            path.to_owned()
        } else {
            path.to_lowercase()
        }
    }

    /// The options of a project that count more than what the compiler reads in its config: import paths of
    /// packages of the repository, and all of them when there is no config that it understands.
    pub fn told(&self, config: Option<&str>, all: &Told) -> Options {
        let config = config.map(|config| self.read(config));
        let mut paths = self.paths_with(config.as_deref(), all);
        let others = match &config {
            Some(config) if config.is_pieced() => {
                // Also that there are none: a part that the compiler does not find can take away those that it finds.
                paths = paths.or_else(|| Some(Leads::default()));
                config.options().clone()
            }
            Some(_) => Map::new(),
            None => {
                let usual = [
                    ("jsx", "preserve"),
                    ("module", "esnext"),
                    ("moduleResolution", "bundler"),
                ];
                let usual = usual.into_iter();
                let usual = usual.map(|(name, value)| (name.to_owned(), value.into()));
                usual.collect()
            }
        };
        Options { others, paths }
    }

    /// The paths that the compiler is told, when there are some.
    fn paths_with(&self, config: Option<&Config>, all: &Told) -> Option<Leads> {
        // In a large repository hundreds of configs take their paths from the same one.
        let same = config.map(Config::number_of_paths);
        if let Some(known) = all.known.borrow().get(&same) {
            return known.clone();
        }
        let paths = match config {
            Some(config) => {
                // Of `"@acme/*": ["./stubs/*"]` and an entry for `@acme/ui` the compiler takes the second one. But the config
                // counts more here than the package, wherever a file lies at the path that it names.
                let (own, leading) = (Vec::from_iter(&all.own), self.leading(config));
                let paths = parallel_quick(&own, |_, (path, sources)| {
                    let leads = leading.leads(path).into_iter();
                    ((*path).clone(), leads.chain((*sources).clone()).collect())
                });
                let mut paths = Paths::from_iter(paths);
                for (path, leads) in config.paths() {
                    paths.entry(path.clone()).or_insert_with(|| leads.clone());
                }
                paths
            }
            None => all.own.clone(),
        };
        let paths = (!paths.is_empty()).then(|| leads(paths));
        all.known.borrow_mut().insert(same, paths.clone());
        paths
    }

    /// What a config says; the same as an empty one when it does not exist.
    pub fn read(&self, path: &str) -> Rc<Config> {
        if let Some(known) = self.configs.borrow().get(path) {
            return known.clone();
        }
        let config = Rc::new(self.finish(path));
        let mut configs = self.configs.borrow_mut();
        configs.insert(path.to_owned(), config.clone());
        config
    }

    fn finish(&self, path: &str) -> Config {
        let written = self.written(path, &mut Vec::new());
        let home = folder(path).unwrap_or_default();
        let mut options = written.options;
        each_path(&mut options, |text| absolute(text, home));
        let base = options.get("baseUrl").and_then(Value::as_str);
        // Up to version 6 `paths` began at `baseUrl`, also when two configs wrote them.
        let begin = base.unwrap_or(&written.paths_in).to_owned();
        let paths = self.finish_paths(written.paths, &begin, base, home);
        let folder_of = |name| options.get(name)?.as_str().map(str::to_owned);
        let switch = |name| options.get(name).and_then(Value::as_bool);

        let include = match (written.include, &written.files) {
            (Some(patterns), _) => patterns,
            (None, Some(_)) => Vec::new(),
            (None, None) => vec!["**/*".to_owned()],
        };
        let exclude = written.exclude.unwrap_or_else(|| {
            let built = [folder_of("outDir"), folder_of("declarationDir")];
            built.into_iter().flatten().collect()
        });
        let all = |texts: Vec<String>| texts.iter().map(|text| absolute(text, home)).collect();
        let choice = Choice {
            files: all(written.files.unwrap_or_default()),
            include: all(include),
            exclude: all(exclude),
            scripts: switch("allowJs")
                .or(switch("checkJs"))
                .unwrap_or(disk::name(path) == "jsconfig.json"),
        };
        let mut files = HashMap::default();
        for file in &choice.files {
            let place = files.len();
            files.entry(self.spelling(file)).or_insert(place);
        }
        let patterns = |texts: &[String], includes| {
            let patterns = texts.iter();
            patterns
                .filter_map(|text| Pattern::new(text, includes))
                .collect()
        };
        let blind = match written.is_vague {
            true => self.disk.root().to_owned(),
            false => folder_of("baseUrl").unwrap_or(home.to_owned()),
        };
        Config {
            home: home.to_owned(),
            files,
            named: choice.files.clone(),
            include: patterns(&choice.include, true),
            exclude: patterns(&choice.exclude, false),
            here: RefCell::default(),
            scripts: choice.scripts,
            choice: self.number_of(choice),
            names_files: written.names_files,
            references: written.references,
            meaning: meaning(&options, paths.number),
            paths,
            options,
            blind: written.hidden.contains("paths").then_some(blind),
            begin,
            begins_anywhere: !written.hidden.contains("paths") && !written.hidden.is_empty(),
            has_usual_paths: written.has_usual_paths,
            open: written.open,
            is_vague: written.is_vague,
            is_pieced: written.is_pieced,
            is_jsconfig: written.is_jsconfig,
        }
    }

    /// See [`Config::choice`].
    fn number_of(&self, choice: Choice) -> usize {
        let mut choices = self.choices.borrow_mut();
        // A config that nobody has read has none.
        let new = choices.len() + 1;
        *choices.entry(choice).or_insert(new)
    }

    /// Where these `paths` lead that begin in a folder.
    fn finish_paths(
        &self,
        written: Option<OwnPaths>,
        begin: &str,
        base: Option<&str>,
        home: &str,
    ) -> Rc<Shared> {
        let by_home = written.as_ref().is_some_and(|written| written.by_home);
        let of = (
            written.clone(),
            begin.to_owned(),
            base.map(str::to_owned),
            by_home.then(|| home.to_owned()),
        );
        let mut known = self.paths.borrow_mut();
        let known = known.entry(of).or_insert_with(|| {
            let mut out = Paths::new();
            if let Some(base) = base {
                // Version 7 finds nothing by `baseUrl` any more. Its message says to write this instead.
                out.insert("*".to_owned(), vec![join(base, "*")]);
            }
            for (spec, targets) in written.iter().flat_map(OwnPaths::all) {
                let targets = targets.map(|text| {
                    let folder = if is_config_dir(text) { home } else { begin };
                    absolute(text, folder)
                });
                out.insert(spec.clone(), targets.collect());
            }
            let all = Arc::new(out);
            let mut different = self.different.borrow_mut();
            let number = different.len();
            let shared = different.entry(all.clone());
            let shared = shared.or_insert_with(|| Rc::new(Shared::new(all, number)));
            shared.clone()
        });
        known.clone()
    }

    /// Reads a config and those that it extends. What it says itself counts more, and of several that it
    /// extends the last one. `way` are the configs that led here.
    fn written(&self, path: &str, way: &mut Vec<String>) -> Written {
        if let Some(known) = self.written.borrow().get(path) {
            return known.clone();
        }
        let home = folder(path).unwrap_or_default();
        let mut out = Written {
            is_jsconfig: disk::name(path) == "jsconfig.json",
            ..Written::default()
        };
        let text = self.disk.text(path);
        let raw = match &text {
            Ok(text) => object(text.as_str()).unwrap_or_else(|at| {
                let at = Some(text.position(at));
                out.open
                    .push(self.gap(path, at, Why::Syntax, "this is no JSON"));
                out.is_vague = true;
                out.hidden = LEADING.into();
                Map::new()
            }),
            Err(refusal) => {
                if refusal.reason != Reason::NoSuchFile {
                    let gap = self.gap(path, None, Why::Unread, &refusal.message);
                    out.open.push(gap);
                    out.is_vague = true;
                    out.hidden = LEADING.into();
                }
                Map::new()
            }
        };

        let extends = match raw.get("extends") {
            Some(Value::Array(several)) => several.as_slice(),
            Some(one) => std::slice::from_ref(one),
            None => &[],
        };
        way.push(path.to_owned());
        for base in extends.iter().filter_map(Value::as_str) {
            let usual = || usual::paths(self.disk, &join(home, base));
            let Some((found, by_compiler)) = self.extended(base, home) else {
                let at = text.as_ref().ok().and_then(|text| {
                    let at = text.as_str().find(&format!("\"{base}\""))?;
                    Some(text.position(at))
                });
                let message = format!("the config {base} is not there");
                out.open.push(self.gap(path, at, Why::Missing, &message));
                out.is_vague |= is_path(base);
                out.hidden = LEADING.into();
                out.take_usual(usual());
                continue;
            };
            if way.contains(&found) {
                // The compiler goes in no circle either.
                continue;
            }
            let is_of_site = usual::is_of_site(base);
            let base = self.written(&found, way);
            // It replaces what came before it.
            out.hidden.retain(|name| !base.has(name));
            out.open.extend(base.open);
            out.is_vague |= base.is_vague;
            out.is_pieced |= base.is_pieced || !by_compiler;
            out.is_jsconfig |= base.is_jsconfig;
            out.files = base.files.or(out.files);
            out.include = base.include.or(out.include);
            out.exclude = base.exclude.or(out.exclude);
            out.hidden.extend(base.hidden);
            if base.paths.is_some() {
                out.paths = base.paths;
                out.paths_in = base.paths_in;
                out.has_usual_paths = base.has_usual_paths;
            }
            out.options.extend(base.options);
            if is_of_site {
                out.take_usual(usual());
            }
        }
        way.pop();

        let texts = |name: &str| {
            let entries = raw.get(name)?.as_array()?.iter();
            let texts = entries.filter_map(Value::as_str);
            Some(texts.map(|text| in_folder(text, home)).collect())
        };
        out.files = texts("files").or(out.files);
        out.include = texts("include").or(out.include);
        out.exclude = texts("exclude").or(out.exclude);
        out.names_files = raw.contains_key("files") || raw.contains_key("include");
        if let Some(Value::Array(entries)) = raw.get("references") {
            let paths = entries
                .iter()
                .filter_map(|entry| entry.get("path")?.as_str());
            let configs = paths.map(|to| match to.ends_with(".json") {
                true => join(home, to),
                false => join(home, &format!("{to}/tsconfig.json")),
            });
            out.references = configs.collect();
            // Nuxt has no config to extend, but several that the one of the app refers to.
            if out.paths.is_none() {
                let mut absent = out.references.iter();
                let mut absent = absent.by_ref().filter(|config| !self.disk.is_file(config));
                out.take_usual(absent.find_map(|config| usual::paths(self.disk, config)));
            }
        }
        if let Some(Value::Object(own)) = raw.get("compilerOptions") {
            out.hidden.retain(|name| !own.contains_key(*name));
            let mut own = own.clone();
            if let Some(paths) = own.remove("paths") {
                out.paths = Some(OwnPaths::new(paths));
                home.clone_into(&mut out.paths_in);
                out.has_usual_paths = false;
            }
            each_path(&mut own, |text| in_folder(text, home));
            out.options.extend(own);
        }
        let mut known = self.written.borrow_mut();
        known.insert(path.to_owned(), out.clone());
        out
    }

    /// Says what is not known about a config. One outside of the project has no path in it.
    fn gap(&self, config: &str, at: Option<Position>, why: Why, what: &str) -> Open {
        let message = format!("{what}, so imports in this project can lead elsewhere");
        match (self.disk.inside(config), at) {
            (Some(path), Some(at)) => Open::at(path, at, why, message),
            (Some(path), None) => Open::file(path, why, message),
            (None, _) => Open::file(ProjectPath::root(), why, format!("{config}: {message}")),
        }
    }

    /// The config that `extends` means: a path, or one in a package. And does the compiler find it, too?
    fn extended(&self, base: &str, home: &str) -> Option<(String, bool)> {
        let first = |tries: &[String]| tries.iter().find(|path| self.disk.is_file(path)).cloned();
        if is_path(base) {
            let path = join(home, base);
            return Some((first(&[path.clone(), path + ".json"])?, true));
        }
        let inside = |folder: &str| {
            let ways = self.own.ways(folder, base).into_iter();
            let mut ways = ways.map(|way| join(folder, &way.path));
            ways.find_map(|way| {
                let mut tries = vec![format!("{way}.json"), format!("{way}/tsconfig.json")];
                tries.extend(way.ends_with(".json").then_some(way));
                first(&tries)
            })
        };
        let name = package(base);
        let installed = upward(home).map(|at| join(at, "node_modules"));
        // Most folders have none. The list of all files knows that, and else the disk is asked in each of them.
        let installed = installed.filter(|at| self.disk.is_folder(at));
        let mut installed = installed.map(|at| join(&at, name));
        if let Some(config) = installed.find_map(|folder| inside(&folder)) {
            return Some((config, true));
        }
        Some((inside(&self.own.folder(name)?)?, false))
    }
}

/// Does `extends` name a file, not one of a package?
fn is_path(base: &str) -> bool {
    disk::is_absolute(base) || base.starts_with("./") || base.starts_with("../")
}

fn is_config_dir(text: &str) -> bool {
    let begin = text.get(..CONFIG_DIR.len());
    begin.is_some_and(|begin| begin.eq_ignore_ascii_case(CONFIG_DIR))
}

/// A path that is written in a config of this folder. It can still depend on who extends the config.
fn in_folder(text: &str, home: &str) -> String {
    match is_config_dir(text) {
        true => text.to_owned(),
        false => join(home, text),
    }
}

/// The same when this config is the one that counts.
fn absolute(text: &str, home: &str) -> String {
    match is_config_dir(text) {
        true => join(home, &format!("./{}", &text[CONFIG_DIR.len()..])),
        false => join(home, text),
    }
}

/// Changes the options that are paths.
fn each_path(options: &mut Map<String, Value>, change: impl Fn(&str) -> String) {
    for name in [
        "baseUrl",
        "outDir",
        "declarationDir",
        "rootDir",
        "rootDirs",
        "typeRoots",
    ] {
        match options.get_mut(name) {
            Some(Value::String(text)) => *text = change(text),
            Some(Value::Array(texts)) => {
                texts.retain(Value::is_string);
                for text in texts {
                    *text = change(text.as_str().unwrap_or_default()).into();
                }
            }
            _ => {}
        }
    }
}

/// `paths`: the number of what they say.
fn meaning(options: &Map<String, Value>, paths: usize) -> String {
    let words = WORDS.iter().filter_map(|name| {
        let word = options.get(*name)?.as_str()?.to_lowercase();
        Some(((*name).to_owned(), word.into()))
    });
    let values = VALUES.iter().filter_map(|name| {
        let value = options.get(*name)?.clone();
        Some(((*name).to_owned(), value))
    });
    let base = options.get("baseUrl").cloned().unwrap_or_default();
    let more = [
        ("baseUrl".to_owned(), base),
        ("paths".to_owned(), paths.into()),
    ];
    Value::Object(words.chain(values).chain(more).collect()).to_string()
}

/// What a pattern asks of the name of a file when it has been followed through all folders of the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Rest {
    /// Nothing: all that lies in this folder is excluded.
    Nothing,
    /// It has to fit this part.
    Part(usize),
    /// It has to be the name at the end of a pattern without a star.
    Name,
}

/// What the patterns of a config ask of the names of the files in one folder, each with its number. Most patterns mean other
/// folders, and one that goes through any number of folders can go on in several ways.
#[derive(Debug, Default)]
struct Here {
    folder: String,
    include: Vec<(usize, Rest)>,
    exclude: Vec<(usize, Rest)>,
}

/// A pattern of `include` or `exclude`, one part for each folder.
#[derive(Debug)]
struct Pattern {
    /// The folders in front of the first part with a star. Most files that do not fit are not in there.
    base: String,
    parts: Vec<String>,
    includes: bool,
}

impl Pattern {
    /// Nothing for `include: ["a/**"]`, with which the compiler finds no file.
    fn new(full: &str, includes: bool) -> Option<Self> {
        let mut parts: Vec<_> = full
            .trim_matches('/')
            .split('/')
            .map(str::to_owned)
            .collect();
        let last = parts.last().map_or("", String::as_str);
        if includes && last == "**" {
            return None;
        }
        if !last.contains(['.', '*', '?']) {
            // A folder stands for everything in it.
            parts.extend(["**".to_owned(), "*".to_owned()]);
        }
        let is_plain = |part: &&String| part.is_ascii() && !part.contains(['*', '?']);
        let count = parts.iter().take_while(is_plain).count();
        Some(Self {
            base: parts.drain(..count).collect::<Vec<_>>().join("/"),
            parts,
            includes,
        })
    }

    fn names_data(&self) -> bool {
        let last = self.parts.last().unwrap_or(&self.base);
        last.ends_with(".json")
    }

    /// Says what the pattern asks of the name of a file in this folder. That can be several things, and one of them is enough.
    /// When it fits no file there, it says nothing.
    fn follow(&self, folder: &str, exact: bool, mut say: impl FnMut(Rest)) {
        let folder = folder.trim_matches('/');
        let is_same = |one: &str, other: &str| same_path(one, other, exact);
        if self.base.is_empty() {
            self.follow_from(0, folder, exact, &mut say);
        } else if let Some((base, inside)) = folder.split_at_checked(self.base.len())
            && is_same(base, &self.base)
            && (inside.is_empty() || inside.starts_with('/'))
        {
            self.follow_from(0, inside.trim_start_matches('/'), exact, &mut say);
        } else {
            let (home, _) = self.base.rsplit_once('/').unwrap_or_default();
            if is_same(folder, home) && self.can_end(0) {
                say(Rest::Name);
            }
        }
    }

    /// The same from one of its parts on. `folders`: those that are left, or nothing when only the name of the file is.
    fn follow_from(&self, at: usize, folders: &str, exact: bool, say: &mut impl FnMut(Rest)) {
        let Some(part) = self.parts.get(at) else {
            // What lies in an excluded folder is excluded, too.
            if !self.includes {
                say(Rest::Nothing);
            }
            return;
        };
        let is_any = part == "**";
        if folders.is_empty() {
            match self.can_end(at + 1) {
                true if is_any => say(Rest::Nothing),
                true => say(Rest::Part(at)),
                false if is_any => self.follow_from(at + 1, folders, exact, say),
                false => {}
            }
            return;
        }
        if self.includes && at + 1 == self.parts.len() {
            return;
        }
        let (name, inside) = folders.split_once('/').unwrap_or((folders, ""));
        if is_any {
            self.follow_from(at + 1, folders, exact, say);
            if !self.includes || !name.starts_with('.') && !is_package_folder(name) {
                self.follow_from(at, inside, exact, say);
            }
        } else if self.takes(Rest::Part(at), name, exact) {
            self.follow_from(at + 1, inside, exact, say);
        }
    }

    /// Can a path end in front of this part?
    fn can_end(&self, at: usize) -> bool {
        self.parts[at..].iter().all(|part| part == "**")
    }

    /// Is a name as the pattern asks for it?
    fn takes(&self, rest: Rest, name: &str, exact: bool) -> bool {
        let part = match rest {
            Rest::Nothing => return true,
            Rest::Name => return same_path(disk::name(&self.base), name, exact),
            Rest::Part(at) => &self.parts[at],
        };
        if !fits_name(part, name, exact) {
            return false;
        }
        // For these a pattern has to say more than a star.
        let is_left_out = || {
            name.starts_with('.') && part.starts_with(['*', '?'])
                || name.ends_with(".min.js") && !part.contains(".min.")
                || is_package_folder(name)
        };
        !(self.includes && part.contains(['*', '?']) && is_left_out())
    }

    #[cfg(test)]
    fn fits(&self, full: &str, exact: bool) -> bool {
        let mut fits = false;
        self.follow(folder(full).unwrap_or_default(), exact, |rest| {
            fits |= self.takes(rest, disk::name(full), exact);
        });
        fits
    }
}

/// Those of the folders on a path, and of what lies at its end.
fn names(path: &str) -> impl Iterator<Item = &str> {
    path.split('/').filter(|name| !name.is_empty())
}

/// Is it the same path? The front of a pattern has only letters of ASCII.
fn same_path(one: &str, other: &str, exact: bool) -> bool {
    one == other || !exact && one.eq_ignore_ascii_case(other)
}

/// The order of what [`Configs::found`] says for all configs with the same [`choice`](Config::choice).
fn by_place<T>(one: &(usize, &ProjectPath, T), other: &(usize, &ProjectPath, T)) -> Ordering {
    let in_folders = || as_found(one.1.as_str(), other.1.as_str());
    one.0.cmp(&other.0).then_with(in_folders)
}

/// In which order does the compiler go through two folders with a pattern? One comes before all folders in it.
pub fn folders_as_found(one: &str, other: &str) -> Ordering {
    // A slash ends a name, and so it comes before all other signs.
    fn signs(folder: &str) -> impl Iterator<Item = u8> {
        folder
            .bytes()
            .map(|sign| if sign == b'/' { 0 } else { sign })
    }
    signs(one).cmp(signs(other))
}

/// In which order does the compiler find two files with a pattern? First come all files in a folder, and then
/// those in one folder of it after the other.
fn as_found(one: &str, other: &str) -> Ordering {
    let letters = one.bytes().zip(other.bytes());
    let same = letters.take_while(|(one, other)| one == other).count();
    let folder = one.as_bytes()[..same]
        .iter()
        .rposition(|sign| *sign == b'/');
    // From here on they differ: is it a folder, and its name.
    let inside = folder.map_or(0, |at| at + 1);
    let [one, other] = [one, other].map(|path| {
        let rest = &path[inside..];
        let folder = rest.split_once('/');
        folder.map_or((false, rest), |(name, _)| (true, name))
    });
    one.cmp(&other)
}

fn is_package_folder(name: &str) -> bool {
    ["node_modules", "bower_components", "jspm_packages"]
        .iter()
        .any(|folder| name.eq_ignore_ascii_case(folder))
}

/// One name against one part of a pattern: `*` is any text, `?` one character.
pub(super) fn fits_name(pattern: &str, name: &str, exact: bool) -> bool {
    if pattern == name || pattern == "*" {
        return true;
    }
    if let Some((begin, end)) = pattern.split_once('*')
        && !begin.contains('?')
        && !end.contains(['*', '?'])
        && (exact || pattern.is_ascii() && name.is_ascii())
    {
        // Nearly every pattern has one star and nothing else.
        let is_same = |one: &[u8], other: &str| match exact {
            true => one == other.as_bytes(),
            false => one.eq_ignore_ascii_case(other.as_bytes()),
        };
        let rest = name.as_bytes().split_at_checked(begin.len());
        return rest.is_some_and(|(first, rest)| {
            let last = rest.len().checked_sub(end.len());
            is_same(first, begin) && last.is_some_and(|last| is_same(&rest[last..], end))
        });
    }
    let same = |a: char, b: char| a == b || !exact && a.to_lowercase().eq(b.to_lowercase());
    let (mut pattern, mut name) = (pattern.chars(), name.chars());
    // What follows the last star, and the text from where it goes on.
    let mut star: Option<(Chars, Chars)> = None;
    loop {
        let (mut behind, mut rest) = (pattern.clone(), name.clone());
        match (behind.next(), rest.next()) {
            (None, None) => return true,
            (Some('*'), _) => {
                star = Some((behind.clone(), name.clone()));
                pattern = behind;
            }
            (Some(sign), Some(letter)) if sign == '?' || same(sign, letter) => {
                (pattern, name) = (behind, rest);
            }
            _ => {
                // It does not go on like this: the star has to take one more.
                let Some((behind, from)) = &mut star else {
                    return false;
                };
                if from.next().is_none() {
                    return false;
                }
                (pattern, name) = (behind.clone(), from.clone());
            }
        }
    }
}

/// JSON as configs are written: with comments, and with commas behind the last item. The compiler takes an
/// empty text, too.
///
/// # Errors
/// The offset at which it is something else.
pub fn object(text: &str) -> Result<Map<String, Value>, usize> {
    let plain = plain(text);
    if plain.trim().is_empty() {
        return Ok(Map::new());
    }
    match serde_json::from_str(&plain) {
        Ok(Value::Object(object)) => Ok(object),
        Ok(_) => Err(0),
        Err(error) => {
            let before = plain
                .split_inclusive('\n')
                .take(error.line().saturating_sub(1));
            Err(before.map(str::len).sum::<usize>() + error.column().saturating_sub(1))
        }
    }
}

/// The text with blanks in place of comments and of commas in front of a closing bracket. Everything else
/// stays where it is.
fn plain(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut comma = None;
    while let Some(sign) = text[out.len()..].chars().next() {
        let rest = &text[out.len()..];
        let comment = |begin: &str, end: &str| {
            let inside = rest.strip_prefix(begin)?;
            let length = inside.find(end).map(|at| begin.len() + at + end.len());
            Some(length.unwrap_or(rest.len()))
        };
        let blank = comment("//", "\n").or_else(|| comment("/*", "*/"));
        let blank = blank.or(sign.is_whitespace().then_some(sign.len_utf8()));
        if let Some(length) = blank {
            let bytes = rest[..length].bytes();
            out.extend(bytes.map(|byte| if byte == b'\n' { '\n' } else { ' ' }));
            continue;
        }
        if let (Some(at), ']' | '}') = (comma.take(), sign) {
            out.replace_range(at..=at, " ");
        }
        comma = (sign == ',').then_some(out.len());
        let length = if sign == '"' {
            let mut escaped = false;
            let end = rest[1..].find(|sign| {
                let ends = sign == '"' && !escaped;
                escaped = sign == '\\' && !escaped;
                ends
            });
            end.map_or(rest.len(), |end| end + 2)
        } else {
            sign.len_utf8()
        };
        out.push_str(&rest[..length]);
    }
    out
}

#[cfg(test)]
mod tests {
    use std::cmp::Reverse;

    use oma_code_core::Root;
    use oma_code_core::testing::Project;
    use serde_json::json;

    use super::*;
    use crate::engine::Engine;
    use crate::given::Files;
    use crate::random::Random;

    /// Files with every ending, in every place that patterns treat in a special way.
    const FILES: [&str; 29] = [
        "src/a.ts",
        "src/a.d.mts",
        "src/b.tsx",
        "src/c.js",
        "src/c.min.js",
        "src/deep/d.cts",
        "src/deep/deeper/e.ts",
        "src/deep-er/w.ts",
        "src/.hidden.ts",
        "src/.hidden/f.ts",
        "src/.hidden/shown/g.ts",
        "src/node_modules/pack/h.ts",
        "src/a.spec.ts",
        "src/data.json",
        "src/v1.2/i.ts",
        "Src2/j.ts",
        "dist/k.ts",
        "dist/types/l.d.ts",
        "other/m.ts",
        "other/n.jsx",
        "o.ts",
        "p.mjs",
        "node_modules/pack/q.ts",
        "configs/r.ts",
        "configs/deep/s.ts",
        "packages/ui/src/t.ts",
        "packages/ui/test/u.ts",
        "packages/ui/src/index.vue",
        "übung/v.ts",
    ];

    /// What the compiler says about the same configs is the measure.
    #[test]
    fn a_config_has_the_files_that_the_compiler_finds() {
        let configs = [
            ("a.json", "{}"),
            ("b.json", r#"{"include": ["src"]}"#),
            (
                "c.json",
                r#"{"include": ["src/**/*"], "exclude": ["**/*.spec.ts", "src/deep"]}"#,
            ),
            (
                "d.json",
                r#"{"include": ["src/*", "o.ts"], "compilerOptions": {"allowJs": true}}"#,
            ),
            (
                "e.json",
                r#"{"include": ["src/**/?.ts", "src/.hidden/**/*"]}"#,
            ),
            ("f.json", r#"{"include": ["src/**", "other/m*"]}"#),
            (
                "g.json",
                r#"{"files": ["src/.hidden.ts", "o.ts", "./src/a.ts", "src/../o.ts", "Src2/j.ts"]}"#,
            ),
            (
                "h.json",
                r#"{"files": ["o.ts"], "include": ["packages/*/src"]}"#,
            ),
            (
                "i.json",
                r#"{"compilerOptions": {"outDir": "dist", "checkJs": true}}"#,
            ),
            (
                "j.json",
                r#"{"compilerOptions": {"outDir": "dist"}, "exclude": ["other"]}"#,
            ),
            ("k.json", r#"{"include": ["src/v1.2", "src/v1.2/*"]}"#),
            (
                "ka.json",
                r#"{"files": ["src/deep/d.cts"], "include": ["src/deep", "other", "src", "*.ts"]}"#,
            ),
            (
                "l.json",
                r#"{"include": ["src/*.min.js"], "compilerOptions": {"allowJs": true}}"#,
            ),
            (
                "m.json",
                r#"{"include": ["src/node_modules/**/*", "src/node_modules/pack"]}"#,
            ),
            ("n.json", r#"{"include": ["SRC2"], "exclude": []}"#),
            (
                "o.json",
                "{ // here\n\"include\": [\"src/*.ts\", /* */ \"p.mjs\",], }",
            ),
            ("p.json", r#"{"extends": "./configs/base.json"}"#),
            (
                "q.json",
                r#"{"extends": "./configs/base", "include": ["o.ts"]}"#,
            ),
            (
                "r.json",
                r#"{"extends": ["./configs/base.json", "./configs/next.json"]}"#,
            ),
            ("s.json", r#"{"extends": "pack"}"#),
            ("t.json", r#"{"extends": "pack/strict", "files": ["o.ts"]}"#),
            ("u.json", r#"{"extends": "./configs/template.json"}"#),
            ("v.json", r#"{"extends": "./v.json", "include": ["other"]}"#),
            (
                "w.json",
                r#"{"extends": "./gone.json", "include": ["other/**/*.ts"]}"#,
            ),
            (
                "x.json",
                r#"{"include": ["**/deep/**/*.ts"], "exclude": ["**/deeper"]}"#,
            ),
            (
                "y.json",
                r#"{"include": ["./configs/../o*", "packages/ui/{src,test}"]}"#,
            ),
            (
                "z.json",
                r#"{"include": ["sRc/A.ts", "src/data.json", "src/dee", "SRC/Deep/deeper/"]}"#,
            ),
            (
                "za.json",
                r#"{"exclude": ["src/deep/d", "Src/A.ts", "other/m.ts", "Dist", "node_modules"]}"#,
            ),
            (
                "zb.json",
                r#"{"include": ["ÜBUNG", "src/a.ts/b", "o.ts/"]}"#,
            ),
            ("jsconfig.json", r#"{"include": ["src", "other"]}"#),
            (
                "configs/base.json",
                r#"{"include": [".", "../other"], "exclude": ["deep"]}"#,
            ),
            (
                "configs/next.json",
                r#"{"compilerOptions": {"allowJs": true}, "exclude": []}"#,
            ),
            (
                "configs/template.json",
                r#"{"include": ["${configDir}/src/*", "deep"]}"#,
            ),
            (
                "configs/out.json",
                r#"{"extends": "../i.json", "include": ["../**/*"]}"#,
            ),
            (
                "node_modules/pack/tsconfig.json",
                r#"{"include": ["../../other"]}"#,
            ),
            ("node_modules/pack/strict.json", r#"{"include": ["*"]}"#),
        ];
        have_the_same(&configs, &FILES);
    }

    #[test]
    fn where_the_files_of_a_config_lie() {
        let project = Project::new(&[
            (
                "Größe/shop/app/tsconfig.json",
                r#"{"include": ["Src/**/*", "../Types", "../../SHOP/a.ts", "Maß/in", "../../bank"],
                    "files": ["Main.ts", "../Maß/b.ts", "../../bank/c.ts"]}"#,
            ),
            (
                "Größe/shop/app/all.json",
                r#"{"include": ["../../*/a.ts"]}"#,
            ),
        ]);
        let root = Root::open(&project.root().path().join("Größe/shop")).unwrap();
        let context = project.context_in(root);
        let disk = Disk::new(&context);
        let own = Own::new(&disk);
        for is_exact in [false, true] {
            let configs = Configs::new(&disk, &own, is_exact);
            let area = |name: &str| {
                let mut area = configs.area(&join(disk.root(), name));
                area.folders.sort_unstable();
                area.files.sort_unstable();
                (area.folders.join(" "), area.files.join(" "))
            };
            let expected = match is_exact {
                true => "Maß/b.ts app/Main.ts",
                false => "Maß/b.ts a.ts app/Main.ts",
            };
            let (folders, files) = area("app/tsconfig.json");
            assert_eq!(folders, "Types app/Maß/in app/Src");
            assert_eq!(files, expected);
            let all = configs.area(&join(disk.root(), "app/all.json"));
            assert_eq!((all.folders, all.files), (vec![String::new()], Vec::new()));
        }
    }

    /// `cart.tsx` is not in the project when `cart.ts` is, too.
    #[test]
    fn of_files_with_one_name_the_compiler_takes_the_first() {
        let endings = [
            ("all", ".ts .tsx .d.ts .js .jsx"),
            ("low", ".tsx .d.ts .js .jsx"),
            ("old", ".d.ts .js .jsx"),
            ("new", ".js .jsx"),
            ("mod", ".mts .d.mts .mjs"),
            ("made", ".d.mts .mjs"),
            ("com", ".cts .d.cts .cjs"),
            ("each", ".ts .mts .cjs .json"),
        ];
        let files = endings.iter().flat_map(|(name, endings)| {
            let endings = endings.split(' ');
            endings.map(move |ending| format!("src/{name}{ending}"))
        });
        let files: Vec<_> = files.collect();
        let configs = [
            ("a.json", "{}"),
            ("b.json", r#"{"compilerOptions": {"allowJs": true}}"#),
            ("c.json", r#"{"include": ["src/*.tsx", "src/*.d.ts"]}"#),
            (
                "d.json",
                r#"{"compilerOptions": {"allowJs": true}, "exclude": ["src/*.ts"]}"#,
            ),
            (
                "e.json",
                r#"{"files": ["src/all.tsx", "src/all.d.ts"], "include": ["src"]}"#,
            ),
            (
                "f.json",
                r#"{"compilerOptions": {"allowJs": true}, "files": ["src/low.tsx"], "include": ["src/*.js"]}"#,
            ),
        ];
        have_the_same(
            &configs,
            &files.iter().map(String::as_str).collect::<Vec<_>>(),
        );
    }

    /// Asks for these files whether each config has them, and in which order, and the compiler, too.
    fn have_the_same(configs: &[(&str, &str)], paths: &[&str]) {
        let mut files = configs.to_vec();
        files.extend(paths.iter().map(|path| (*path, "export {}")));
        let project = Project::new(&files);
        let context = project.context();
        let disk = Disk::new(&context);
        let files = Arc::new(Files::new(&context, disk.folders()));
        let own = Own::new(&disk);
        let read = Configs::new(&disk, &own, files.is_exact());
        for (config, text) in configs {
            let config = join(disk.root(), config);
            let expected = Engine::listed(&files, &config).into_iter();
            let expected = expected.map(|file| disk.inside(&file).unwrap());
            let mut expected: Vec<_> = expected.map(|path| path.to_string()).collect();
            // One that is listed twice counts where it stands first.
            let mut seen = BTreeSet::new();
            expected.retain(|path| seen.insert(path.clone()));
            let all = paths.iter().map(|path| ProjectPath::new(path).unwrap());
            let all: Vec<_> = all.collect();
            let area = read.area(&config);
            let lies_in = |path: &str| {
                let path = read.spelling(path);
                let is_below = |folder: String| folder.is_empty() || disk::is_below(&path, &folder);
                let folders = area.folders.iter().map(|folder| read.spelling(folder));
                let mut files = area.files.iter().map(|file| read.spelling(file));
                files.any(|file| file == path) || folders.into_iter().any(is_below)
            };
            let mut found = read.listed(&config, all.iter().map(|path| (path.as_str(), path)));
            assert!(found.iter().all(|path| lies_in(path)), "{config}: {area:?}");
            // What has only data comes after all others.
            found.sort_by_key(|path| path.ends_with(".json"));
            assert_eq!(found, expected, "{config}: {text}");
        }
    }

    fn owner(configs: &Configs, file: &str) -> String {
        let config = configs.of(&ProjectPath::new(file).unwrap());
        let config = config.map(|config| configs.disk.inside(&config).unwrap());
        config.map_or("none".to_owned(), |config| config.to_string())
    }

    #[test]
    fn the_project_of_a_file() {
        let project = Project::new(&[
            (
                "tsconfig.json",
                r#"{"files": [], "references": [{"path": "apps/web"}]}"#,
            ),
            (
                "apps/web/tsconfig.json",
                r#"{"files": [], "references": [{"path": "./tsconfig.app.json"},
                    {"path": "./tsconfig.node.json"}, {"path": "../../gone"}]}"#,
            ),
            (
                "apps/web/tsconfig.app.json",
                r#"{"include": ["src", "../shared"]}"#,
            ),
            (
                "apps/web/tsconfig.node.json",
                r#"{"include": ["*.ts"], "references": [{"path": "./tsconfig.app.json"}]}"#,
            ),
            ("lib/tsconfig.json", r#"{"include": ["src"]}"#),
            ("lib/jsconfig.json", r#"{"include": ["test"]}"#),
            ("scripts/jsconfig.json", "{}"),
            (".gitignore", "gen/"),
            ("gen/tsconfig.json", "{}"),
            ("node_modules/tool/tsconfig.json", "{}"),
        ]);
        for is_listed in [false, true] {
            let context = project.context();
            let disk = Disk::new(&context);
            if is_listed {
                assert!(!disk.files().is_empty());
            }
            let own = Own::new(&disk);
            let configs = Configs::new(&disk, &own, true);
            for (file, config) in [
                ("apps/web/src/a.ts", "apps/web/tsconfig.app.json"),
                ("apps/web/vite.config.ts", "apps/web/tsconfig.node.json"),
                // By way of the references of the config at the top.
                ("apps/shared/a.ts", "apps/web/tsconfig.app.json"),
                // The compiler reads no file like this one, but the project finds it.
                ("apps/web/src/a.vue", "apps/web/tsconfig.app.json"),
                // No config contains it: the nearest one counts.
                ("apps/web/test/a.ts", "apps/web/tsconfig.json"),
                ("apps/web/test/a.vue", "apps/web/tsconfig.json"),
                ("lib/src/a.ts", "lib/tsconfig.json"),
                ("lib/test/a.ts", "lib/tsconfig.json"),
                ("scripts/a.js", "scripts/jsconfig.json"),
                ("a.ts", "tsconfig.json"),
                ("gen/deep/a.d.ts", "gen/tsconfig.json"),
                ("node_modules/lib/a.ts", "tsconfig.json"),
                ("node_modules/tool/a.ts", "node_modules/tool/tsconfig.json"),
            ] {
                assert_eq!(owner(&configs, file), config, "{file}");
            }
            // A project that a tool has made is for its own files. Nobody opens it.
            let generated = join(disk.root(), "gen/tsconfig.json");
            assert!(configs.all().all(|config| config != generated));
        }
        let project = Project::new(&[("a.ts", "")]);
        let context = project.context();
        let disk = Disk::new(&context);
        let own = Own::new(&disk);
        let configs = Configs::new(&disk, &own, true);
        assert_eq!(owner(&configs, "a.ts"), "none");
        assert!(configs.has(None, &ProjectPath::new("a.ts").unwrap()));
    }

    #[test]
    fn projects_that_have_a_file() {
        let project = Project::new(&[
            ("tsconfig.json", r#"{"include": ["src"]}"#),
            ("tsconfig.test.json", r#"{"include": ["src", "test"]}"#),
        ]);
        let context = project.context();
        let disk = Disk::new(&context);
        let own = Own::new(&disk);
        let configs = Configs::new(&disk, &own, true);
        for (file, wanted) in [
            ("src/a.ts", [true, true, false]),
            // The nearest one has it, although it does not say so.
            ("test/a.ts", [true, true, false]),
            ("a.ts", [true, false, false]),
        ] {
            let file = ProjectPath::new(file).unwrap();
            let all = ["tsconfig.json", "tsconfig.test.json"].map(|name| join(disk.root(), name));
            let [first, second] = all.each_ref().map(|config| Some(config.as_str()));
            let has = [first, second, None].map(|config| configs.has(config, &file));
            assert_eq!(has, wanted, "{file}");
        }
    }

    #[test]
    fn who_decides_about_imports() {
        let with_paths = |paths| format!(r#"{{"compilerOptions": {{"paths": {{{paths}}}}}}}"#);
        let near = with_paths(r#""@acme/ui": ["../../packages/ui/src/index.ts"]"#);
        let parts = with_paths(r#""@acme/*": ["../../packages/*/src"]"#);
        let other = with_paths(r#""~ui/*": ["../../packages/ui/src/*"]"#);
        let far = with_paths(r#""@acme/ui": ["../../packages/ui/dist"]"#);
        let project = Project::new(&[
            ("package.json", r#"{"name": "acme"}"#),
            ("tsconfig.json", r#"{"include": ["packages/*/src"]}"#),
            (
                "packages/ui/package.json",
                r#"{"name": "@acme/ui", "main": "./dist/index.js"}"#,
            ),
            ("packages/ui/tsconfig.json", "{}"),
            ("packages/ui/src/index.ts", ""),
            ("packages/ui/test/tsconfig.json", "{}"),
            (
                "packages/plain/package.json",
                r#"{"name": "@acme/plain", "main": "./src/index.ts"}"#,
            ),
            ("packages/plain/tsconfig.json", "{}"),
            ("packages/plain/src/index.ts", ""),
            ("apps/web/tsconfig.json", "{}"),
            ("apps/near/tsconfig.json", &near),
            ("apps/parts/tsconfig.json", &parts),
            ("apps/other/tsconfig.json", &other),
            ("apps/far/tsconfig.json", &far),
            (
                "apps/shop/tsconfig.json",
                r#"{"files": [], "references": [{"path": "./tsconfig.app.json"}]}"#,
            ),
            (
                "apps/shop/tsconfig.app.json",
                r#"{"references": [{"path": "../../packages/plain"}]}"#,
            ),
        ]);
        let context = project.context();
        let disk = Disk::new(&context);
        let own = Own::new(&disk);
        let configs = Configs::new(&disk, &own, true);
        // Whether the package decides itself: the one that a build makes, and the one with its source.
        for (config, wanted) in [
            (None, [true, false]),
            (Some("apps/web/tsconfig.json"), [true, false]),
            // The app gets the source of both.
            (Some("apps/near/tsconfig.json"), [false, false]),
            (Some("apps/parts/tsconfig.json"), [false, false]),
            (Some("apps/other/tsconfig.json"), [false, false]),
            (Some("apps/far/tsconfig.json"), [true, false]),
            // It refers to one, also by way of another config.
            (Some("apps/shop/tsconfig.app.json"), [true, true]),
            (Some("apps/shop/tsconfig.json"), [true, true]),
            // It has the files itself.
            (Some("tsconfig.json"), [false, false]),
            (Some("packages/ui/tsconfig.json"), [false, false]),
            (Some("packages/ui/test/tsconfig.json"), [false, false]),
            (Some("packages/plain/tsconfig.json"), [true, false]),
        ] {
            let config = config.map(|config| join(disk.root(), config));
            let decides = ["packages/ui", "packages/plain"].map(|home| {
                let file = ProjectPath::new(&join(home, "src/index.ts")).unwrap();
                let own = configs.deciding(config.as_deref(), &file);
                let itself = join(&join(disk.root(), home), "tsconfig.json");
                assert!(own.is_none() || own.as_deref() == Some(&*itself));
                own.is_some()
            });
            assert_eq!(decides, wanted, "{config:?}");
        }
    }

    /// A config can name the folder of a package, or what a build makes in there. An answer goes to the source.
    #[test]
    fn paths_to_a_package_of_the_repository() {
        let project = Project::new(&[
            (
                "packages/ui/package.json",
                r#"{"name": "@acme/ui", "main": "./dist/index.js"}"#,
            ),
            ("packages/ui/src/index.ts", ""),
            ("packages/ui/src/parts.ts", ""),
            ("packages/ui/lib/cart.ts", ""),
            (
                "tsconfig.json",
                r#"{"compilerOptions": {"paths": {
                    "@acme/ui": ["./stubs/ui", "./packages/ui"],
                    "@acme/ui/parts": ["./packages/ui/dist/parts"],
                    "@acme/ui/none": ["./packages/ui/dist/none"],
                    "@acme/ui/lib/*": ["./packages/ui/lib/*"],
                    "@acme/*": ["./packages/*/src"]
                }}}"#,
            ),
            (
                "packages/ui/tsconfig.json",
                r#"{"extends": "../../tsconfig.json", "compilerOptions": {"outDir": "dist"}}"#,
            ),
        ]);
        let context = project.context();
        let disk = Disk::new(&context);
        let own = Own::new(&disk);
        let configs = Configs::new(&disk, &own, true);
        let own_paths = ["", "/parts", "/none", "/lib/cart", "/shelf"];
        let own_paths =
            own_paths.map(|path| (format!("@acme/ui{path}"), vec!["source".to_owned()]));
        let all = Told {
            own: own_paths.into(),
            ..Told::default()
        };
        let at = |path| join(disk.root(), path);
        let told = |path| configs.told(Some(&at(path)), &all);
        let shared = told("packages/ui/tsconfig.json").paths;
        let told = told("tsconfig.json");
        let of_ui = |path| join(&at("packages/ui"), path);
        let expected = json!({
            "@acme/ui": [at("stubs/ui"), of_ui("src/index.ts"), of_ui(""), "source"],
            "@acme/ui/parts": [of_ui("src/parts.ts"), of_ui("dist/parts"), "source"],
            // Nobody knows from what this is made.
            "@acme/ui/none": [of_ui("dist/none"), "source"],
            // The source itself lies in a folder that is called like one of a build.
            "@acme/ui/lib/cart": [of_ui("lib/cart"), "source"],
            "@acme/ui/shelf": [of_ui("shelf/src"), "source"],
            "@acme/ui/lib/*": [of_ui("lib/*")],
            "@acme/*": [at("packages/*/src")],
        });
        let paths = told.paths.unwrap();
        assert_eq!(paths, leads(from_value(expected).unwrap()));
        // Both configs say the same about paths, and so these are there once.
        assert!(Arc::ptr_eq(&shared.unwrap(), &paths));
    }

    /// Whoever writes for Node names the ending of a file, and a bundler understands that, too.
    #[test]
    fn configs_that_find_the_same_file() {
        let config = |options: Value| Config {
            options: options.as_object().unwrap().clone(),
            ..Config::default()
        };
        let node = config(json!({ "module": "NodeNext" }));
        let old = config(json!({ "module": "commonjs", "moduleResolution": "node16" }));
        let bundler = config(json!({ "module": "esnext", "moduleResolution": "bundler" }));
        let phone = config(json!({ "module": "esnext", "moduleSuffixes": [".ios", ""] }));
        for (here, there, wanted) in [
            (&node, &node, true),
            (&node, &old, true),
            (&bundler, &node, true),
            (&node, &bundler, false),
            (&old, &bundler, false),
            (&bundler, &phone, false),
            (&phone, &phone, true),
        ] {
            assert_eq!(here.finds_like(there), wanted, "{here:?} {there:?}");
        }
    }

    #[test]
    fn where_paths_lead() {
        let project = Project::new(&[
            (
                "tsconfig.json",
                r##"{"compilerOptions": {"paths": {"@/*": ["./src/*"], "#a": ["${configDir}/a.ts"]}}}"##,
            ),
            ("app/tsconfig.json", r#"{"extends": "../tsconfig.json"}"#),
            (
                "old/tsconfig.json",
                r#"{"extends": "../tsconfig.json", "compilerOptions": {"baseUrl": "./src"}}"#,
            ),
            (
                "own/tsconfig.json",
                r#"{"compilerOptions": {"baseUrl": ".", "paths": {"*": ["./types/*", "./*"]}}}"#,
            ),
        ]);
        let context = project.context();
        let disk = Disk::new(&context);
        let own = Own::new(&disk);
        let configs = Configs::new(&disk, &own, true);
        let paths = |config: &str| {
            let config = configs.read(&join(disk.root(), config));
            let paths = config.paths().iter().map(|(spec, targets)| {
                let targets = targets.iter().map(|path| path.replace(disk.root(), ""));
                format!("{spec} {}", targets.collect::<Vec<_>>().join(" "))
            });
            paths.collect::<Vec<_>>()
        };
        assert_eq!(paths("tsconfig.json"), ["#a /a.ts", "@/* /src/*"]);
        assert_eq!(paths("app/tsconfig.json"), ["#a /app/a.ts", "@/* /src/*"]);
        assert_eq!(
            paths("old/tsconfig.json"),
            ["#a /old/a.ts", "* /old/src/*", "@/* /old/src/src/*"]
        );
        assert_eq!(paths("own/tsconfig.json"), ["* /own/types/* /own/*"]);
        assert_eq!(paths("gone/tsconfig.json"), [""; 0]);
        let leads = |config: &str, path: &str| {
            let leads = configs.read(&join(disk.root(), config)).leads(path);
            let leads = leads.iter().map(|path| path.replace(disk.root(), ""));
            leads.collect::<Vec<_>>().join(" ")
        };
        assert_eq!(leads("tsconfig.json", "#a"), "/a.ts");
        assert_eq!(leads("tsconfig.json", "@/cart"), "/src/cart");
        assert_eq!(leads("tsconfig.json", "cart"), "");
        // `*` fits, too, but the compiler does not try that any more.
        assert_eq!(leads("old/tsconfig.json", "@/cart"), "/old/src/src/cart");
        assert_eq!(leads("old/tsconfig.json", "cart"), "/old/src/cart");
        assert_eq!(leads("own/tsconfig.json", "a"), "/own/types/a /own/a");
    }

    /// A repository with a thousand packages can have a thousand paths, and each package takes all of them from one config.
    #[test]
    fn projects_share_the_paths_that_they_extend() {
        let options = |options: &str| format!(r#"{{"compilerOptions": {{{options}}}}}"#);
        let extending = |options: &str| {
            format!(r#"{{"extends": "../tsconfig.json", "compilerOptions": {{{options}}}}}"#)
        };
        let project = Project::new(&[
            (
                "tsconfig.json",
                &options(r#""paths": {"@/*": ["./src/*"]}"#),
            ),
            ("a/tsconfig.json", &extending("")),
            ("b/tsconfig.json", &extending(r#""strict": true"#)),
            // The same words mean another folder.
            (
                "c/tsconfig.json",
                &extending(r#""paths": {"@/*": ["./src/*"]}"#),
            ),
            ("d/tsconfig.json", &extending(r#""baseUrl": ".""#)),
            // And other words the same one.
            (
                "e/tsconfig.json",
                &extending(r#""paths": {"@/*": ["../src/*"]}"#),
            ),
            ("f/tsconfig.json", &options("")),
            ("g/tsconfig.json", &extending(r#""paths": {}"#)),
            // Whoever extends this one means its own folder.
            (
                "h/tsconfig.json",
                &options(r#""paths": {"@/*": ["${configDir}/src/*"]}"#),
            ),
            ("i/tsconfig.json", r#"{"extends": "../h/tsconfig.json"}"#),
            ("j/tsconfig.json", r#"{"extends": "../h/tsconfig.json"}"#),
        ]);
        let context = project.context();
        let disk = Disk::new(&context);
        let own = Own::new(&disk);
        let configs = Configs::new(&disk, &own, true);
        let read =
            |folder: &str| configs.read(&join(disk.root(), &format!("{folder}/tsconfig.json")));
        let is_same = |one: &str, other: &str| {
            let (one, other) = (read(one), read(other));
            let is_same = one.number_of_paths() == other.number_of_paths();
            assert_eq!(is_same, one.paths() == other.paths());
            // And both are one in memory.
            assert_eq!(is_same, std::ptr::eq(one.paths(), other.paths()));
            is_same
        };
        assert!(is_same(".", "a") && is_same("a", "b"));
        assert!(!is_same("a", "c") && !is_same("a", "d"));
        assert!(is_same("a", "e") && is_same("f", "g"));
        assert!(!is_same("h", "i") && !is_same("i", "j"));
        assert_eq!(read("a").meaning(), read("e").meaning());
        assert_ne!(read("a").meaning(), read("b").meaning());
        assert_ne!(read("a").meaning(), read("c").meaning());
    }

    #[test]
    fn the_pattern_that_counts() {
        let patterns =
            "* *.css @/* @/*.css @/*/total @/*x* @/cart @/cart* @/cart/* a*a a*ba é é* éa*";
        let patterns: Vec<_> = patterns.split(' ').collect();
        let targets = |pattern: &str| vec![format!("{pattern} to *"), format!("{pattern} and */*")];
        let all = patterns
            .iter()
            .map(|pattern| ((*pattern).to_owned(), targets(pattern)));
        let config = Config {
            paths: Rc::new(Shared::new(Arc::new(all.collect()), 0)),
            ..Config::default()
        };
        // The first one is empty.
        let paths = " a aa aba abba cart cart.css @ @/ @/car @/cart @/carts @/cart/ @/cart/total @/cart.css \
            @/shop/total @/shop.css @/x* @/* * é éa ê éab.css";
        for path in paths.split(' ') {
            // This is how it is meant: whoever goes through all of them takes the one with the longest text in front.
            let fits = |pattern: &&str| match pattern.split_once('*') {
                Some((begin, end)) => {
                    let rest = path.strip_prefix(begin);
                    rest.is_some_and(|rest| rest.ends_with(end))
                }
                None => *pattern == path,
            };
            let length = |pattern: &&str| pattern.find('*').unwrap_or(usize::MAX);
            let fitting = patterns.iter().copied().filter(fits);
            let best = fitting.min_by_key(|pattern| Reverse(length(pattern)));
            let star = |pattern: &str| match pattern.split_once('*') {
                Some((begin, end)) => &path[begin.len()..path.len() - end.len()],
                None => "",
            };
            let expected = best.map(|pattern| {
                let targets = targets(pattern).into_iter();
                // The pattern itself is a part of these targets.
                let targets = targets.map(|target| target.replace('*', star(pattern)));
                targets.collect::<Vec<_>>()
            });
            assert_eq!(config.leads(path), expected.unwrap_or_default(), "{path}");
        }
    }

    /// First all files of a folder, and then its folders.
    #[test]
    fn two_files_as_they_are_found() {
        let mut random = Random(5);
        let names = ["a", "A", "a-b", "a.b", "b", "ab", "é", "ê"];
        let mut path = || {
            let parts = (0..=random.below(4)).map(|_| names[random.below(names.len())]);
            parts.collect::<Vec<_>>()
        };
        for _ in 0..4000 {
            let (one, other) = (path(), path());
            let parts = |path: &[&'static str]| -> Vec<_> {
                let parts = path.iter().enumerate();
                let parts = parts.map(|(at, part)| (at + 1 < path.len(), *part));
                parts.collect()
            };
            let expected = parts(&one).cmp(&parts(&other));
            let [one, other] = [one, other].map(|path| path.join("/"));
            assert_eq!(as_found(&one, &other), expected, "{one} {other}");
            // Files in two folders have the same order as these.
            let [one, other] = [&one, &other].map(|path| folder(path).unwrap_or_default());
            if one != other {
                assert_eq!(folders_as_found(one, other), expected, "{one} {other}");
            }
        }
    }

    /// Most patterns ask nothing in most folders, and the others only ask for names.
    #[test]
    fn what_a_pattern_asks_in_a_folder() {
        use Rest::{Name, Nothing, Part};
        let cases = [
            // The stars do not lead into `.next` and `node_modules`.
            (true, "/web/**/*.ts", "/web /web/src/deep", vec![Part(1)]),
            (
                true,
                "/web/**/*.ts",
                "/website /web/src/.next /web/node_modules/a",
                vec![],
            ),
            (
                true,
                "/web/.next/**/*.ts",
                "/web/.next /web/.next/types",
                vec![Part(1)],
            ),
            (true, "/web/next-env.d.ts", "/web", vec![Name]),
            (true, "/web/next-env.d.ts", "/web/src /", vec![]),
            // A folder stands for everything in it.
            (true, "/web/src", "/web/src /web/src/deep", vec![Part(1)]),
            (true, "/web/*/deep/*", "/web/src/deep", vec![Part(2)]),
            (true, "/web/*/deep/*", "/web/src /web/src/deep/er", vec![]),
            // It is enough to know once what two ways lead to.
            (true, "/web/**/a/**/b.ts", "/web/a /web/a/a", vec![Part(3)]),
            (true, "/web/**/a/**/a/*.ts", "/web/a/a/a", vec![Part(4)]),
            (false, "/web/out", "/web /web/src", vec![]),
            (false, "/web/out", "/web/out", vec![Part(1)]),
            (
                false,
                "/web/**/*.test.ts",
                "/web /web/node_modules/a",
                vec![Part(1)],
            ),
            // All that lies in what is excluded is excluded, too.
            (false, "/web/out", "/web/out/deep", vec![Nothing, Part(1)]),
            (
                false,
                "/web/*/test/**",
                "/web/src/test /web/src/test/deep",
                vec![Nothing],
            ),
            (false, "/web/*.d", "/web/a.d/deep", vec![Nothing]),
            (false, "/web/*.d", "/web", vec![Part(0)]),
        ];
        for (includes, pattern, folders, expected) in cases {
            let mut config = Config::default();
            let patterns = match includes {
                true => &mut config.include,
                false => &mut config.exclude,
            };
            patterns.extend(Pattern::new(pattern, includes));
            for folder in folders.split(' ') {
                let here = config.here(folder, true);
                let found = [&here.include, &here.exclude].into_iter().flatten();
                let found: Vec<_> = found.map(|(_, rest)| *rest).collect();
                assert_eq!(found, expected, "{pattern} {folder}");
            }
        }
    }

    #[test]
    fn a_name_and_a_star() {
        for (pattern, name, exactly, anyhow) in [
            ("*.ts", "a.ts", true, true),
            ("*.ts", "a.tsx", false, false),
            ("*.TS", "a.ts", false, true),
            // The same letter cannot stand in front of the star and behind it.
            ("a*a", "a", false, false),
            ("a*a", "aa", true, true),
            ("a*b*.ts", "a-b-c.ts", true, true),
            ("a?*.ts", "ab.ts", true, true),
            ("*.ts", "É.ts", true, true),
            ("É*", "é.ts", false, true),
            // The sign for Kelvin is another letter, and in lower case it is a k.
            ("k*", "\u{212a}.ts", false, true),
        ] {
            assert_eq!(fits_name(pattern, name, true), exactly, "{pattern} {name}");
            assert_eq!(fits_name(pattern, name, false), anyhow, "{pattern} {name}");
        }
    }

    /// Where the disk does not tell `A.ts` from `a.ts`, a pattern does not either.
    #[test]
    fn a_pattern_in_another_spelling() {
        for (pattern, path, exactly, anyhow) in [
            ("/src/deep", "/src/deep/a.ts", true, true),
            ("/SRC/Deep", "/src/deep/a.ts", false, true),
            ("/SRC/*.ts", "/src/a.ts", false, true),
            ("/ÜBUNG", "/übung/a.ts", false, true),
            ("/ÜBUNG/*.ts", "/übung/a.ts", false, true),
            // Another folder begins with the same letters.
            ("/dist/**", "/distant/a.ts", false, false),
        ] {
            let pattern = Pattern::new(pattern, false).unwrap();
            assert_eq!(pattern.fits(path, true), exactly, "{pattern:?} {path}");
            assert_eq!(pattern.fits(path, false), anyhow, "{pattern:?} {path}");
        }
    }

    #[test]
    fn projects_that_mean_the_same() {
        let project = Project::new(&[
            (
                "a.json",
                r#"{"compilerOptions": {"module": "ESNext", "noEmit": true}}"#,
            ),
            (
                "b.json",
                r#"{"compilerOptions": {"module": "esnext"}, "include": ["b"]}"#,
            ),
            ("c.json", r#"{"compilerOptions": {"module": "commonjs"}}"#),
            (
                "d.json",
                r#"{"compilerOptions": {"module": "esnext", "strict": true}}"#,
            ),
        ]);
        let context = project.context();
        let disk = Disk::new(&context);
        let own = Own::new(&disk);
        let configs = Configs::new(&disk, &own, true);
        let [a, b, c, d] = ["a", "b", "c", "d"]
            .map(|name| configs.read(&join(disk.root(), &format!("{name}.json"))));
        assert_eq!(a.meaning(), b.meaning());
        assert_ne!(a.meaning(), c.meaning());
        assert_ne!(a.meaning(), d.meaning());
        assert_eq!(d.options["strict"], true);
    }

    /// Configs that take all they say from one are the same for the compiler, wherever they lie. Is it so with one that says no
    /// more, and with one in another folder that says as much?
    #[test]
    fn configs_that_say_the_same_to_the_compiler() {
        let base = r#"{"include": ["src"], "compilerOptions": {"allowJs": true, "paths": {"@/*": ["./src/*"]}}}"#;
        let says = |more: &str| format!(r#"{{"extends": "../base.json"{more}}}"#);
        let plain = says("");
        for (more, is_plain, is_alike) in [
            ("", true, true),
            // What the compiler is told in any case does not count.
            (
                r#", "compilerOptions": {"composite": true, "noEmit": false}"#,
                true,
                true,
            ),
            (r#", "compilerOptions": {"strict": true}"#, false, true),
            (r#", "compilerOptions": {"paths": {}}"#, false, true),
            (r#", "references": [{"path": "../c"}]"#, false, true),
            (r#", "include": ["."]"#, false, false),
            // Without `rootDir` that is the folder of the config.
            (r#", "compilerOptions": {"outDir": "../out"}"#, false, false),
            (
                r#", "compilerOptions": {"outDir": "../out", "rootDir": ".."}"#,
                false,
                true,
            ),
            (r#", "compilerOptions": {"types": ["./kit"]}"#, false, false),
            (r#", "compilerOptions": {"types": ["kit"]}"#, false, true),
        ] {
            let text = says(more);
            let project = Project::new(&[
                ("base.json", base),
                ("a/tsconfig.json", &plain),
                ("b/tsconfig.json", &text),
                ("c/tsconfig.json", &text),
                ("d/jsconfig.json", &text),
            ]);
            let context = project.context();
            let disk = Disk::new(&context);
            let own = Own::new(&disk);
            let configs = Configs::new(&disk, &own, true);
            let names = ["a/tsconfig", "b/tsconfig", "c/tsconfig", "d/jsconfig"];
            let [a, b, c, d] =
                names.map(|name| configs.read(&join(disk.root(), &format!("{name}.json"))));
            // The compiler adds something to one with the last name.
            assert_eq!(
                [&a, &c, &d].map(|other| b.says_like(other)),
                [is_plain, is_alike, false],
                "{more}"
            );
        }
    }

    /// The options are the same in all of these. But the compiler finds a base or not, it adds some to a `jsconfig.json`, and of
    /// one that is broken or not there nobody knows what it says.
    #[test]
    fn configs_that_only_seem_to_say_the_same() {
        let kit = "@shop/kit/base.json";
        let told =
            r#", "compilerOptions": {"allowJs": false, "composite": true, "skipLibCheck": false}"#;
        let depth = r#", "compilerOptions": {"maxNodeModuleJsDepth": 2}"#;
        for (one, other, expected) in [
            (("../base.json", ""), ("../base.json", told), true),
            // What it is told in any case counts here, too.
            ((kit, ""), (kit, told), true),
            ((kit, ""), ("../base.json", ""), false),
            (("../jsconfig.json", ""), ("../base.json", ""), false),
            (("../jsconfig.json", ""), ("../base.json", depth), false),
            (("../broken.json", ""), ("../base.json", ""), false),
            (("../broken.json", ""), ("../torn.json", ""), false),
            (("../none.json", ""), ("@shop/none", ""), false),
        ] {
            let [this, that] = [one, other].map(|(base, more)| {
                format!(r#"{{"extends": "{base}", "include": ["../src"]{more}}}"#)
            });
            let project = Project::new(&[
                ("a/tsconfig.json", &this),
                ("b/tsconfig.json", &that),
                ("base.json", "{}"),
                ("jsconfig.json", "{}"),
                ("broken.json", "{"),
                ("torn.json", "{"),
                ("kit/package.json", r#"{"name": "@shop/kit"}"#),
                ("kit/base.json", "{}"),
            ]);
            let context = project.context();
            let disk = Disk::new(&context);
            let own = Own::new(&disk);
            let configs = Configs::new(&disk, &own, true);
            let read = |name| configs.read(&join(disk.root(), name));
            let [a, b] = ["a/tsconfig.json", "b/tsconfig.json"].map(read);
            assert_eq!(a.says_like(&b), expected, "{one:?} {other:?}");
            assert_eq!(b.says_like(&a), expected, "{one:?} {other:?}");
        }
    }

    #[test]
    fn a_library_with_the_part_of_the_browser() {
        let project = Project::new(&[
            ("a.json", "{}"),
            ("b.json", r#"{"compilerOptions": {"lib": ["ES2022"]}}"#),
            (
                "c.json",
                r#"{"compilerOptions": {"lib": ["ES2022", "DOM"]}}"#,
            ),
            (
                "d.json",
                r#"{"extends": "./b", "compilerOptions": {"strict": true}}"#,
            ),
        ]);
        let context = project.context();
        let disk = Disk::new(&context);
        let own = Own::new(&disk);
        let configs = Configs::new(&disk, &own, true);
        for (name, wanted) in [("a", true), ("b", false), ("c", true), ("d", false)] {
            let config = configs.read(&join(disk.root(), &format!("{name}.json")));
            assert_eq!(config.has_browser(), wanted, "{name}");
        }
    }

    #[test]
    fn packages_that_a_config_names() {
        let project = Project::new(&[
            (
                "a.json",
                r#"{"compilerOptions": {"types": ["node", "expect/all"]}}"#,
            ),
            ("b.json", r#"{"extends": "./a"}"#),
            (
                "c.json",
                r#"{"extends": "./a", "compilerOptions": {"types": []}}"#,
            ),
            ("d.json", "{}"),
        ]);
        let context = project.context();
        let disk = Disk::new(&context);
        let own = Own::new(&disk);
        let configs = Configs::new(&disk, &own, true);
        let both = &["node", "expect/all"][..];
        for (name, wanted) in [("a", both), ("b", both), ("c", &[]), ("d", &[])] {
            let config = configs.read(&join(disk.root(), &format!("{name}.json")));
            assert_eq!(config.types().collect::<Vec<_>>(), wanted, "{name}");
        }
    }

    #[test]
    fn json_with_comments() {
        for (text, plain_text) in [
            (r#"{"a": "//", /* x, */ "b": 1,}"#, r#"{"a":"//","b":1}"#),
            ("{\"a\": [1, 2, // three\n ] , }", r#"{"a":[1,2]}"#),
            (r#"{"a\"/*": "\\", "b": "é"}"#, r#"{"a\"/*":"\\","b":"é"}"#),
        ] {
            assert_eq!(Value::Object(object(text).unwrap()).to_string(), plain_text);
        }
        for empty in ["", " // nothing\n", "/* {", "{\u{a0}}"] {
            assert_eq!(object(empty), Ok(Map::new()), "{empty}");
        }
        for (wrong, at) in [
            ("[1]", 0),
            ("{", 0),
            ("/", 0),
            ("{\"a\": \"", 6),
            ("{\"a\": tru}", 9),
            ("{ /* é */\n  \"é\": 1\n  <<<<<<< HEAD", 23),
        ] {
            assert_eq!(object(wrong), Err(at), "{wrong}");
        }
    }

    #[test]
    fn a_config_that_nobody_can_read() {
        let missing = "{\n  \"extends\": \"@tsconfig/node20/tsconfig.json\",\n}";
        let project = Project::new(&[
            (
                "tsconfig.json",
                r#"{"files": [], "references": [{"path": "web"}, {"path": "gone"}]}"#,
            ),
            ("web/tsconfig.json", missing),
            (
                "lib/tsconfig.json",
                "{\n  // here\n  \"include\": [\"src\"\n}",
            ),
            ("lib/app/tsconfig.json", r#"{"extends": "../tsconfig"}"#),
            ("ok/tsconfig.json", ""),
        ]);
        let context = project.context();
        let disk = Disk::new(&context);
        let own = Own::new(&disk);
        let configs = Configs::new(&disk, &own, true);
        let open = |file: &str| {
            let open = configs.open(&ProjectPath::new(file).unwrap()).into_iter();
            let open = open.map(|open| {
                let at = open.at.unwrap();
                format!("{}:{}:{} {:?}", open.path, at.line(), at.column(), open.why)
            });
            open.collect::<Vec<_>>()
        };
        assert_eq!(open("ok/a.ts"), [""; 0]);
        assert_eq!(open("web/a.ts"), ["web/tsconfig.json:2:14 Missing"]);
        assert_eq!(open("lib/a.ts"), ["lib/tsconfig.json:4:1 Syntax"]);
        // It extends that one.
        assert_eq!(open("lib/app/a.ts"), ["lib/tsconfig.json:4:1 Syntax"]);
        // Nobody knows whether the project of `web` has this file.
        assert_eq!(open("gone/a.ts"), ["web/tsconfig.json:2:14 Missing"]);
        assert!(configs.has_gaps());
        assert_eq!(owner(&configs, "gone/a.ts"), "tsconfig.json");
        // A package says nothing about the files of others.
        let is_vague = |file| configs.read(&join(disk.root(), file)).is_vague();
        let vague = [
            "web/tsconfig.json",
            "lib/tsconfig.json",
            "lib/app/tsconfig.json",
        ];
        assert_eq!(vague.map(is_vague), [false, true, true]);
        let blind = |file| {
            let config = configs.read(&join(disk.root(), file));
            config.blind().and_then(|folder| disk.inside(folder))
        };
        let blind = ["web/tsconfig.json", "lib/tsconfig.json", "ok/tsconfig.json"].map(blind);
        let folder = |path| Some(ProjectPath::new(path).unwrap());
        assert_eq!(blind, [folder("web"), folder(""), None]);
    }

    /// The `paths` of the config that counts most replace all others, so nobody has to know those.
    #[test]
    fn what_a_config_hides_that_is_not_there() {
        const PATHS: &str = r#""paths": {"@/*": ["./src/*"]}"#;
        const GONE: &str = r#""./gone.json""#;
        for (extends, options, hidden) in [
            (GONE, "", "paths"),
            (GONE, r#""baseUrl": ".""#, "paths"),
            (GONE, PATHS, "baseUrl"),
            (GONE, r#""baseUrl": ".", "paths": {}"#, ""),
            (r#"["./gone.json", "./paths.json"]"#, "", "baseUrl"),
            // Here the one that is not there counts more.
            (r#"["./paths.json", "./gone.json"]"#, "", "paths"),
            (r#""./above.json""#, "", "paths"),
            (r#""./above.json""#, PATHS, "baseUrl"),
            (r#""./between.json""#, "", "baseUrl"),
            (r#""./broken.json""#, PATHS, "baseUrl"),
            (r#""./paths.json""#, "", ""),
        ] {
            let text = format!(r#"{{"extends": {extends}, "compilerOptions": {{{options}}}}}"#);
            let project = Project::new(&[
                ("tsconfig.json", &text),
                (
                    "paths.json",
                    &format!(r#"{{"compilerOptions": {{{PATHS}}}}}"#),
                ),
                ("above.json", &format!(r#"{{"extends": {GONE}}}"#)),
                (
                    "between.json",
                    &format!(r#"{{"extends": {GONE}, "compilerOptions": {{"paths": {{}}}}}}"#),
                ),
                ("broken.json", r#"{"compilerOptions": {"paths": {}"#),
            ]);
            let context = project.context();
            let disk = Disk::new(&context);
            let own = Own::new(&disk);
            let configs = Configs::new(&disk, &own, true);
            let config = configs.read(&join(disk.root(), "tsconfig.json"));
            let found = match (config.blind(), config.begins_anywhere()) {
                (Some(_), false) => "paths",
                (None, true) => "baseUrl",
                (None, false) => "",
                both => panic!("{both:?} for {text}"),
            };
            assert_eq!(found, hidden, "{text}");
            assert_eq!(configs.has_gaps(), config.has_gaps(), "{text}");
        }
    }

    /// In a new worktree nothing in `node_modules` leads to the packages of the repository.
    #[test]
    fn a_base_in_a_package_of_the_repository() {
        let project = Project::new(&[
            ("web/tsconfig.json", r#"{"extends": "@acme/config/base"}"#),
            ("web/tsconfig.test.json", r#"{"extends": "./tsconfig"}"#),
            ("node/tsconfig.json", r#"{"extends": "@acme/config/base"}"#),
            (
                "node/app/tsconfig.json",
                r#"{"extends": "@acme/config/base"}"#,
            ),
            (
                "config/package.json",
                r#"{"name": "@acme/config", "exports": {"./*": "./*.json", "./base": "./shared/base.json"}}"#,
            ),
            (
                "config/shared/base.json",
                r#"{"compilerOptions": {"strict": true, "rootDir": "src", "typeRoots": ["./types"]}}"#,
            ),
            (
                "node/node_modules/@acme/config/package.json",
                r#"{"name": "@acme/config", "tsconfig": "all.json", "exports": {"./base": "./b.json"}}"#,
            ),
            ("node/node_modules/@acme/config/b.json", "{}"),
            (
                "shop/tsconfig.json",
                r#"{"extends": ["./paths.json", "@acme/config/none"]}"#,
            ),
            (
                "shop/paths.json",
                r#"{"compilerOptions": {"paths": {"@/*": ["./src/*"]}}}"#,
            ),
            ("config/none.json", r#"{"compilerOptions": {"paths": {}}}"#),
        ]);
        let context = project.context();
        let disk = Disk::new(&context);
        let own = Own::new(&disk);
        let configs = Configs::new(&disk, &own, true);
        for path in ["web/tsconfig.json", "web/tsconfig.test.json"] {
            let config = configs.read(&join(disk.root(), path));
            let options = config.options();
            let paths = [&options["rootDir"], &options["typeRoots"][0]];
            let paths = paths.map(|path| disk.inside(path.as_str().unwrap()).unwrap());
            let paths = paths.each_ref().map(ProjectPath::as_str);
            assert_eq!(paths, ["config/shared/src", "config/shared/types"]);
            assert!(config.is_pieced && config.open.is_empty(), "{path}");
        }
        for path in ["node/tsconfig.json", "node/app/tsconfig.json"] {
            let config = configs.read(&join(disk.root(), path));
            assert!(!config.is_pieced && config.open.is_empty(), "{path}");
        }
        // The compiler finds only the first one of the two. It has to know that its paths do not hold.
        let shop = join(disk.root(), "shop/tsconfig.json");
        assert!(configs.read(&shop).is_pieced);
        let told = configs.told(Some(&shop), &Told::default());
        assert_eq!(told.paths, Some(Leads::default()));
    }
}
