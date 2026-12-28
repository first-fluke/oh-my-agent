//! Which module an import means, when several folders have one with this name.
//!
//! `ty` searches in the same folders for all files, and only then above the importing one. When several packages of a
//! repository have a module `tests.utils`, or a `config` in their `src`, all files get the first one, and so they do
//! with `from .utils import a`, which `ty` turns into `tests.utils` where a folder above has a name like `my-app`.
//! Python and pytest begin near the file, and a package means its own modules.
//!
//! So the folder with the module that a file means comes first in the `ty` for this file. There it comes first for all
//! other files as well, and [`walk`](crate::walk) finds out for which imports that matters.

use std::borrow::Cow;
use std::cell::{OnceCell, RefCell};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::LazyLock;
use std::{iter, slice};

use oma_code_core::{ProjectPath, Why};
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};

use crate::environment::{End, Installed, layout};
use crate::files::{Files, Module, PACKAGE, PROJECT, Where, inside, joined};
use crate::influence::KEYWORDS;
use crate::search_path::{self, Change, Changing, Mode, Place, When};
use crate::settings::Folders;
use crate::setup::Step;
use crate::tokens::{Import, Load, OWN, Tokens};

pub struct Around<'f> {
    pub files: &'f Files<'f>,
    /// Where `ty` begins.
    pub folder: ProjectPath,
    /// Folders elsewhere that the project names. They count as if `ty` searched there first of all.
    outside: Vec<PathBuf>,
    /// The folders of the project in which `ty` searches for all files, in this order. The installed packages come
    /// behind so many of them.
    seen: (Vec<ProjectPath>, usize),
    /// So many of these are named by the project, and nothing comes before them.
    further: usize,
    /// In so many of them a stub counts more than every source.
    extra: usize,
    /// Up to one of these `ty` also searches above a file.
    roots: Vec<ProjectPath>,
    installed: Option<Rc<Installed>>,
    step: Step,
    /// In which of the folders that count for all files something has this name.
    named: OnceCell<HashMap<String, Vec<usize>>>,
    /// What a search through all these folders finds, and everything that it could find there.
    known: RefCell<HashMap<String, Option<(Module, Where)>>>,
    everywhere: RefCell<HashMap<String, Rc<Vec<Part>>>>,
    /// Modules that are installed, or are not.
    packages: RefCell<HashMap<String, Option<End>>>,
    sources: OnceCell<Sources>,
    /// How the files below plain folders import what lies in these.
    taken: RefCell<HashMap<ProjectPath, Rc<Taken>>>,
    places: RefCell<HashMap<ProjectPath, Rc<Surroundings>>>,
    /// What the files do to the folders in which Python looks.
    changes: RefCell<HashMap<ProjectPath, Rc<Vec<Change>>>>,
    /// Which files do it, by themselves or by what they import, and which can find it done.
    changing: RefCell<HashMap<ProjectPath, bool>>,
    changed: RefCell<HashMap<ProjectPath, bool>>,
    /// Where the imports of a file lead.
    leads: RefCell<HashMap<ProjectPath, LeadsByImport>>,
}

/// The folders from which the packages of the repository are imported, when these are not the folders of the packages.
struct Sources {
    /// By the folder of the package.
    of: HashMap<ProjectPath, Vec<ProjectPath>>,
    all: HashSet<ProjectPath>,
}

/// The folders around the files of one folder, the nearest first.
struct Surroundings {
    /// The folder itself and all above it.
    above: Vec<ProjectPath>,
    /// Those from which a file here can import something, and the sources of the packages around it.
    near: Vec<Near>,
    /// Other plain folders between it and the sources that it lies in. Only a program that is started there imports from
    /// them.
    inner: Vec<Near>,
    /// Those in which `ty` searches for what is in none of the usual ones, as far as they lie in a root.
    last: Vec<ProjectPath>,
    /// Is there anything with this name in one of all these folders?
    known: RefCell<HashMap<String, bool>>,
    /// Every `conftest.py` that pytest reads for a file here.
    settings: OnceCell<Vec<ProjectPath>>,
    /// The files of the packages around a file here. Python reads them before it.
    packages: OnceCell<Vec<ProjectPath>>,
    /// What the settings of pytest and tox do to the folders in which Python looks.
    of_tests: OnceCell<search_path::Settings>,
}

/// A folder in which Python can look for what a file imports.
#[derive(Clone)]
struct Near {
    folder: ProjectPath,
    /// Nobody can tell which one comes first of those with the same number.
    level: usize,
    cause: Cause,
    /// The one that is left when pytest does not put the folders of the tests in front.
    other: Cause,
    /// Can any other one come before it, because somebody has changed their order, or can do so?
    is_open: bool,
}

impl Surroundings {
    /// The folders from which a file can import something, in the order in which Python looks there when pytest has this mode.
    fn order(&self, mode: Mode) -> Cow<'_, [Near]> {
        let near = self.near.iter().cloned();
        let is_package = |near: &Near| near.cause == Cause::Package;
        let open = |near| Near {
            is_open: true,
            ..near
        };
        Cow::Owned(match mode {
            Mode::Prepend => return Cow::Borrowed(&self.near),
            Mode::Unknown => near.map(open).collect(),
            // Those that have no other cause come last.
            Mode::Importlib => {
                let near = near.map(|near| Near {
                    cause: near.other,
                    ..near
                });
                let (packages, others): (Vec<_>, Vec<_>) = near.partition(is_package);
                [packages, others].concat()
            }
            // The first `conftest.py` that pytest reads is the outermost one. Python looks into the folder of a package before
            // that, but only when somebody has installed it, or starts `python -m pytest` there.
            Mode::Append => {
                let (packages, others): (Vec<_>, Vec<_>) = near.partition(is_package);
                let packages: Vec<_> = packages.into_iter().map(open).collect();
                let (mut last, others): (Vec<_>, Vec<_>) = others
                    .into_iter()
                    .partition(|near| near.cause == Cause::First);
                last.reverse();
                [packages, last, others].concat()
            }
        })
    }
}

/// Why Python looks into a folder.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Cause {
    /// The program lies there, or pytest puts it before all others.
    First,
    /// It has a package, or is that of the project. It can come before the installed packages or behind them.
    Package,
    /// None is known. Somebody can start a program there.
    Unknown,
    /// A file says so, as with `sys.path.insert(0, "app")` or with `pythonpath = app` in `pytest.ini`.
    Given,
    /// A file says so about some folder, and nobody knows which one it is.
    Guess,
}

impl Cause {
    fn is_known(self) -> bool {
        !matches!(self, Self::Unknown | Self::Guess)
    }
}

/// How the files below a plain folder import what lies in it.
enum Taken {
    /// A program can start here. Neither question below needs any more imports.
    Begin,
    Names {
        /// By these names alone, like `import shop` for `src/app/shop`. They can also name Python or installed modules.
        alone: HashSet<String>,
        /// By these names behind that of the folder, or behind dots.
        whole: HashSet<String>,
    },
}

impl Taken {
    /// Can a program started here reach this file? An import that could also name a module of Python or an installed
    /// package says so only for files under that name.
    fn is_started(&self, folder: &ProjectPath, path: &ProjectPath) -> bool {
        match self {
            Self::Begin => true,
            Self::Names { alone, .. } => {
                part(folder, path).is_some_and(|name| alone.contains(name))
            }
        }
    }

    /// Is this folder only part of a package? A file directly in it can itself be a program unless somebody imports it.
    fn is_part(&self, folder: &ProjectPath, path: &ProjectPath) -> bool {
        let Self::Names { whole, .. } = self else {
            return false;
        };
        let is_imported = || part(folder, path).is_some_and(|name| whole.contains(name));
        !whole.is_empty() && (path.folder() != *folder || is_imported())
    }
}

/// Where an import leads. One that takes several modules from a plain folder leads to each of them.
pub type Leads = Rc<Vec<Lead>>;

/// By the offset at which an import begins, and whether `ty` got further modules with it.
type LeadsByImport = BTreeMap<(usize, bool), Leads>;

pub struct Lead {
    dots: usize,
    /// Does it take every name of the module?
    star: bool,
    module: Vec<String>,
    /// What it takes from the module.
    pub names: Vec<String>,
    /// The file or package that is meant, by its path without an ending. Nothing when it is not in the project.
    meant: Option<String>,
    way: Way,
    /// What is read for it.
    pub files: Vec<ProjectPath>,
}

impl Lead {
    /// Does it lead to this module, as the import names it?
    pub fn is(&self, module: &[&str]) -> bool {
        self.module == module
    }

    /// The file or package that is meant, or nothing when it is not in the project. An error when nobody can tell.
    pub fn end(&self) -> Result<Option<&str>, Unknown> {
        match self.way {
            Way::Unsure(_) => Err(Unknown),
            Way::Open | Way::Behind(_) => Ok(self.meant.as_deref()),
        }
    }

    /// The module as the import names it. Nothing when it does so from its own package, with dots.
    pub fn name(&self) -> Option<Vec<&str>> {
        let parts = self.module.iter().map(String::as_str);
        (self.dots == 0).then(|| parts.collect())
    }

    /// What is meant and each package above it that the import names, by their paths without an ending.
    pub fn named(&self) -> Vec<String> {
        let named = iter::successors(self.meant.as_deref(), |path| Some(path.rsplit_once('/')?.0));
        let named = named.take(self.module.len().max(1));
        named.map(str::to_owned).collect()
    }

    /// The folder that has to come first, so that `ty` finds what is meant.
    pub fn behind(&self) -> Option<&ProjectPath> {
        match &self.way {
            Way::Behind(folder) => Some(folder),
            Way::Open | Way::Unsure(_) => None,
        }
    }
}

/// Nobody can tell which module an import means.
#[derive(Debug)]
pub struct Unknown;

/// How `ty` gets to what an import means.
enum Way {
    /// By itself.
    Open,
    /// When this folder comes first.
    Behind(ProjectPath),
    /// Nobody can tell whether it is meant, or what `ty` finds.
    Unsure(Option<Where>),
}

impl Way {
    /// It can also be this file or package of the project.
    fn or(path: String) -> Self {
        Self::Unsure(Some(Where::Project(path)))
    }
}

/// What one of the folders that count for all files has for a module.
struct Part {
    /// The place of this folder among them.
    place: usize,
    kind: Module,
    path: String,
}

impl Part {
    /// Is it a file or a package? Otherwise some of the module can lie in this plain folder.
    fn is_module(&self) -> bool {
        self.kind != Module::Folder
    }
}

/// What `ty` finds for a module.
struct Hit {
    path: String,
    /// In none of the folders that count for all files.
    is_last: bool,
}

/// Modules of Python that are there before the first file is read. No other one can take their names.
const BUILT_IN: [&str; 12] = [
    "__future__",
    "atexit",
    "builtins",
    "errno",
    "faulthandler",
    "gc",
    "itertools",
    "marshal",
    "posix",
    "sys",
    "time",
    "types",
];
/// More that `ty` never searches for, although others can hide them.
const UNSEARCHED: [&str; 18] = [
    "array",
    "audioop",
    "binascii",
    "cmath",
    "fcntl",
    "grp",
    "math",
    "mmap",
    "pwd",
    "pyexpat",
    "readline",
    "resource",
    "select",
    "syslog",
    "termios",
    "typing_extensions",
    "unicodedata",
    "zlib",
];
/// The other modules of Python that a file can hide.
static STANDARD: LazyLock<HashSet<&str>> = LazyLock::new(|| {
    "_thread _typeshed abc annotationlib antigravity argparse ast asyncio base64 bdb bisect bz2 cProfile calendar \
    cmd code codecs codeop collections colorsys compileall compression concurrent configparser \
    contextlib contextvars copy copyreg csv ctypes curses dataclasses datetime dbm decimal \
    difflib dis doctest email encodings ensurepip enum filecmp fileinput fnmatch fractions ftplib \
    functools genericpath getopt getpass gettext glob graphlib gzip hashlib heapq hmac html http \
    imaplib importlib inspect io ipaddress json keyword linecache locale logging lzma mailbox \
    mimetypes modulefinder msvcrt multiprocessing netrc nt ntpath nturl2path numbers opcode \
    operator optparse os pathlib pdb pickle pickletools pkgutil platform plistlib poplib \
    posixpath pprint profile profiling pstats pty py_compile pyclbr pydoc pydoc_data queue quopri \
    random re reprlib rlcompleter runpy sched secrets selectors shelve shlex shutil signal site \
    smtplib socket socketserver sqlite3 ssl stat statistics string stringprep struct subprocess \
    symtable sysconfig tabnanny tarfile tempfile textwrap this threading timeit tkinter token \
    tokenize tomllib trace traceback tracemalloc tty turtle typing unittest urllib uuid venv \
    warnings wave weakref webbrowser winreg winsound wsgiref xml xmlrpc xxlimited zipapp zipfile \
    zipimport zoneinfo"
        .split(' ')
        .collect()
});

/// Has it the name of a module of Python?
pub fn is_standard(module: &[&str]) -> bool {
    let first = module.first();
    first.is_some_and(|name| can_hide_standard(name) || BUILT_IN.contains(name))
}

/// A project can supply a module of this name before Python's own, unlike a built-in module.
pub fn can_hide_standard(name: &str) -> bool {
    STANDARD.contains(name) || UNSEARCHED.contains(&name)
}

/// Can this file or folder have a part in the name of a module?
pub fn is_name(name: &str) -> bool {
    let mut letters = name.chars();
    let first = letters.next();
    first.is_some_and(|first| first.is_alphabetic() || first == '_')
        && letters.all(|other| other.is_alphanumeric() || other == '_')
        && !KEYWORDS.contains(&name)
}

/// The path of a file or folder from another folder that it lies in.
fn below<'p>(folder: &ProjectPath, path: &'p ProjectPath) -> Option<&'p str> {
    if folder.is_root() {
        return Some(path.as_str());
    }
    path.as_str()
        .strip_prefix(folder.as_str())?
        .strip_prefix('/')
}

/// The module or package of a folder in which a file lies, or the file itself.
fn part<'p>(folder: &ProjectPath, path: &'p ProjectPath) -> Option<&'p str> {
    below(folder, path)?.split(['/', '.']).next()
}

/// Does pytest begin at this file, as far as its name says it?
fn is_test(name: &str) -> bool {
    name == "conftest.py" || name.starts_with("test_") || name.ends_with("_test.py")
}

fn owned(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

impl<'f> Around<'f> {
    /// From its `folder` `ty` searches in those that the project names, and in the packages of the repository that are given
    /// to it, some `before` the roots of the project, and some `behind` the installed packages.
    pub fn new(
        files: &'f Files<'f>,
        folder: ProjectPath,
        named: &Folders,
        [before, behind]: [Vec<ProjectPath>; 2],
        installed: Option<Rc<Installed>>,
        step: Step,
    ) -> Self {
        let further = named.further.len();
        let extra = further + before.len();
        let before = [&named.further[..], &before, &named.roots].concat();
        let count = before.len();
        Self {
            files,
            folder,
            outside: named.outside.clone(),
            seen: ([before, behind].concat(), count),
            further,
            extra,
            roots: named.roots.clone(),
            installed,
            step,
            named: OnceCell::new(),
            known: RefCell::default(),
            everywhere: RefCell::default(),
            packages: RefCell::default(),
            sources: OnceCell::new(),
            taken: RefCell::default(),
            places: RefCell::default(),
            changes: RefCell::default(),
            changing: RefCell::default(),
            changed: RefCell::default(),
            leads: RefCell::default(),
        }
    }

    /// Pytest reads each `conftest.py` above a test, and there the test has its fixtures from.
    pub fn settings(&self, path: &ProjectPath) -> Vec<ProjectPath> {
        let around = self.surroundings(path);
        let find = || {
            let above = around.above.iter();
            let settings = above.flat_map(|folder| self.files_of(&joined(folder, &["conftest"])));
            settings.collect()
        };
        let settings = around.settings.get_or_init(find).iter();
        settings.filter(|file| *file != path).cloned().collect()
    }

    /// How far this folder is from a file, among those from which it can import something. What a file puts in front of
    /// them comes first.
    pub fn distance(&self, path: &ProjectPath, folder: &ProjectPath) -> Option<(usize, usize)> {
        let mode = self.mode(path);
        let around = self.surroundings(path);
        let near = around.order(mode);
        let is_it = |change: &Change| change.folder.as_ref() == Some(folder);
        let place = |changes: &[Change]| Some(1 + changes.iter().position(is_it)?);
        let before = || self.changes_before(path, None).concat();
        let is_late = mode.is_late();
        let all = is_late.then(|| [before(), self.settings_for(path)].concat());
        if let Some(place) = all.and_then(|all| place(&all)) {
            return Some((0, place));
        }
        if let Some(place) = near.iter().position(|near| near.folder == *folder) {
            return Some((place + 1, 0));
        }
        if let Some(place) = place(&before()) {
            return Some((0, place));
        }
        // Pytest puts the folders of the tests in front of those from its settings.
        let first = near.iter().rposition(|near| near.cause == Cause::First);
        Some((
            first.unwrap_or_default() + 1,
            place(&self.settings_for(path))?,
        ))
    }

    /// Where an import of a file leads, and the further modules that `ty` got with it.
    pub fn leads(&self, path: &ProjectPath, tokens: &Tokens, import: &Import) -> Leads {
        let begin = tokens.range(import.all.start).start;
        let further = self.files.further.borrow();
        let further = further.get(path).and_then(|all| all.get(&begin));
        let begin = (begin, further.is_some());
        let known = self.leads.borrow();
        if let Some(known) = known.get(path).and_then(|known| known.get(&begin)) {
            return known.clone();
        }
        drop(known);
        let further = further.into_iter().flatten();
        let further = further.map(|module| (module.iter().map(String::as_str).collect(), vec![]));
        let modules = tokens.modules(import).into_iter().chain(further);
        let leads = modules.flat_map(|(module, names)| {
            let place = (path, Some(begin.0));
            self.follow(place, (import.dots, import.star), &module, &names)
        });
        let leads = Rc::new(leads.collect());
        let mut known = self.leads.borrow_mut();
        let of_file = known.entry(path.clone()).or_default();
        of_file.insert(begin, Rc::clone(&leads));
        leads
    }

    /// The same for the plugins that a file names for pytest.
    pub fn plugins(&self, path: &ProjectPath, tokens: &Tokens) -> Leads {
        let plugins = tokens.plugins().into_iter();
        let leads = plugins.flat_map(|module| self.follow((path, None), (0, true), &module, &[]));
        // The file itself gets no names from them.
        let leads = leads.map(|lead| Lead {
            star: false,
            ..lead
        });
        Rc::new(leads.collect())
    }

    /// The same for a call like `import_module("shop.cart")`.
    pub fn loaded(&self, path: &ProjectPath, tokens: &Tokens, load: &Load) -> Leads {
        let place = (path, Some(tokens.range(load.argument).start));
        let modules = load.modules.iter().filter_map(|module| {
            let (first, rest) = module.split_once('.').unwrap_or((module, ""));
            let (dots, name) = if OWN.contains(&first) {
                let name = rest.trim_start_matches('.');
                // `shop.cart` is the name of `shop/cart.py`, and nothing lies in that.
                let is_module = first == "__name__" && !path.name().starts_with("__init__.");
                let dots = 1 + rest.len() - name.len() - usize::from(is_module);
                (Some(dots).filter(|dots| *dots > 0)?, name)
            } else {
                (0, module.as_str())
            };
            let is_there = dots == 0 || !name.is_empty();
            let names: Vec<_> = name.split('.').filter(|_| is_there).collect();
            let is_whole = names.iter().all(|name| is_name(name));
            is_whole.then_some((dots, names))
        });
        let leads =
            modules.flat_map(|(dots, names)| self.follow(place, (dots, false), &names, &[]));
        Rc::new(leads.collect())
    }

    /// Does it lead to an installed package? Nothing of the project has the name for this file then.
    pub fn is_installed_one(&self, lead: &Lead) -> bool {
        let module: Vec<_> = lead.module.iter().map(String::as_str).collect();
        lead.dots == 0
            && matches!((&lead.way, &lead.meant), (Way::Open, None))
            && self.installed(&module) == Some(End::There)
    }

    /// Why an import can lead elsewhere when these folders come first, or what is missing to know what it gives.
    pub fn why(
        &self,
        first: &[ProjectPath],
        path: &ProjectPath,
        lead: &Lead,
    ) -> Option<(Why, String)> {
        let hidden = self.hidden(first, path, lead);
        let undecided = hidden.or_else(|| self.replaced(first, path, lead));
        let undecided = undecided.map(|why| (Why::Undecided, why));
        undecided.or_else(|| Some((Why::Missing, self.unknown(first, path, lead)?)))
    }

    /// Does nobody know which names a star import gives? `ty` says that it finds no such module, and nothing about the names.
    fn unknown(&self, first: &[ProjectPath], path: &ProjectPath, lead: &Lead) -> Option<String> {
        if !lead.star || lead.meant.is_some() {
            return None;
        }
        let module: Vec<_> = lead.module.iter().map(String::as_str).collect();
        let is_pythons = lead.dots == 0 && is_standard(&module);
        if is_pythons || self.ends(first, path, lead.dots, &module).is_some() {
            return None;
        }
        let gone = self.gone(lead.dots, &module);
        Some(format!(
            "{gone}, and nobody knows which names a star import takes from it"
        ))
    }

    /// Says about a module that it is missing.
    fn gone(&self, dots: usize, module: &[&str]) -> String {
        let is_own = |name: &&str| self.everywhere(&[name]).iter().any(Part::is_module);
        let is_foreign = dots == 0 && !module.first().is_some_and(is_own);
        let gone = if is_foreign { "installed" } else { "there" };
        format!("`{}{}` is not {gone}", ".".repeat(dots), module.join("."))
    }

    /// Does it lead to another module?
    fn hidden(&self, first: &[ProjectPath], path: &ProjectPath, lead: &Lead) -> Option<String> {
        let mut module: Vec<_> = lead.module.iter().map(String::as_str).collect();
        let other = match &lead.way {
            Way::Unsure(other) => other.clone(),
            Way::Open if !self.can_hide(first, path, lead) => return None,
            _ => {
                let find = |module: &[&str]| {
                    let (end, _) = self.ends(first, path, lead.dots, module)?;
                    // What is not in the project is an installed one.
                    (lead.dots > 0 || matches!(end, Where::Project(_))).then_some(end)
                };
                let mut found = find(&module);
                if found.is_none() && lead.meant.is_none() {
                    // A plain folder gives nothing itself, only what lies in it.
                    let names = lead.names.iter().map(String::as_str);
                    let mut inside = names.map(|name| [&module[..], &[name]].concat());
                    module = inside.find(|module| find(module).is_some())?;
                    found = find(&module);
                }
                if found == lead.meant.clone().map(Where::Project) {
                    return None;
                }
                found
            }
        };
        let shown = |path: &str| self.shown(&Where::Project(path.to_owned()));
        let other = other.map(|other| self.shown(&other));
        let name = ".".repeat(lead.dots) + &module.join(".");
        Some(match (lead.meant.as_deref(), other) {
            (None, None) => return None,
            (Some(meant), None) => format!("`ty` does not find {} for `{name}`", shown(meant)),
            (None, Some(other)) if lead.dots > 0 => {
                format!("`ty` takes {other} for `{name}`, but that lies elsewhere")
            }
            (meant, Some(other)) => {
                let elsewhere = match is_standard(&module) {
                    true => "a module of Python",
                    false => "an installed package",
                };
                let meant = meant.map_or(elsewhere.to_owned(), shown);
                format!("`{name}` can be {meant} or {other}")
            }
        })
    }

    /// Does it lead to the right package, and there to another module? `ty` looks for one with the name in all folders
    /// when nothing is behind the name in the package. So it is where that comes from another package, and this one is not
    /// installed, or `ty` does not see it yet.
    fn replaced(&self, first: &[ProjectPath], path: &ProjectPath, lead: &Lead) -> Option<String> {
        let there = lead.meant.as_ref().filter(|_| !lead.names.is_empty())?;
        let module: Vec<_> = lead.module.iter().map(String::as_str).collect();
        let whole = self.whole(first, path, lead.dots, &module)?;
        let package = Where::Project(there.clone());
        if !self.is_split(first, path, &whole, there) || self.files.folders.is_shared(&package) {
            return None;
        }
        lead.names.iter().find_map(|name| {
            let (other, _) = self.search(first, path, &[&whole[..], &[name]].concat())?;
            let is_inside = other == Where::Project(format!("{there}/{name}"));
            if is_inside || self.gives(first, there, name, 10) {
                return None;
            }
            let module = ".".repeat(lead.dots) + &[&module[..], &[name]].concat().join(".");
            let (package, other) = (self.shown(&package), self.shown(&other));
            Some(format!("`{module}` can be a name in {package} or {other}"))
        })
    }

    /// Does an import lead to a package that shares its name with another one?
    fn is_shared(&self, path: &ProjectPath, lead: &Lead) -> bool {
        let folders = &self.files.folders;
        // Most imports lead to a file that is none.
        let is_package = |file: &ProjectPath| file.name().starts_with("__init__.");
        let package = lead.meant.as_ref();
        let package = package.filter(|_| lead.files.first().is_some_and(is_package));
        package.is_some_and(|package| {
            let module: Vec<_> = lead.module.iter().map(String::as_str).collect();
            let whole = self.whole(&[], path, lead.dots, &module);
            whole.is_some_and(|whole| self.is_split(&[], path, &whole, package))
                && folders.is_shared(&Where::Project(package.clone()))
        })
    }

    /// Has another folder a part of this module?
    fn is_split(
        &self,
        first: &[ProjectPath],
        path: &ProjectPath,
        module: &[&str],
        there: &str,
    ) -> bool {
        let all = self.everywhere(module);
        let installed = self.installed.as_ref();
        let is_installed = || installed.is_some_and(|installed| installed.has(module[0]));
        let is_real = self.step == Step::Real;
        if all.iter().any(|part| part.path != there) || is_real && is_installed() {
            return true;
        }
        let around = self.surroundings(path);
        let mut near = first.iter().chain(&around.last);
        near.any(|folder| {
            self.has_name(folder, module[0])
                && joined(folder, module) != there
                && self.files.folders.module(folder, module).is_some()
        })
    }

    /// Does `ty` get to something with this name in a module? Imports can lead back to where they began, so it goes only so
    /// many steps.
    fn gives(&self, first: &[ProjectPath], there: &str, name: &str, steps: usize) -> bool {
        let files = self.files_of(there);
        let Some(file) = files.first().filter(|_| steps > 0) else {
            return false;
        };
        let outline = self.files.outline(file);
        if outline.is_ok_and(|outline| outline.all().iter().any(|symbol| symbol.name == name)) {
            return true;
        }
        let Ok(tokens) = self.files.imports(file) else {
            return false;
        };
        tokens.imports().iter().any(|import| {
            let mut names = import.names.iter();
            let given = names.position(|(parts, alias)| tokens.is(alias.unwrap_or(parts[0]), name));
            let modules = tokens.modules(import);
            let (module, taken) = match given {
                _ if import.star => (&modules[0].0, name),
                Some(number) if import.is_from() => (&modules[0].0, modules[0].1[number]),
                Some(number) => (&modules[number].0, name),
                None => return false,
            };
            match self.ends(first, file, import.dots, module) {
                Some((Where::Project(next), _)) if import.is_from() => {
                    let is_module = !self.files_of(&format!("{next}/{taken}")).is_empty();
                    is_module || self.gives(first, &next, taken, steps - 1)
                }
                // Only `ty` knows what is in there, but a program that runs finds the name.
                Some(_) => true,
                None if import.dots == 0 && is_standard(module) => true,
                // A plain folder gives nothing itself, only what lies in it.
                None => {
                    let module = [&module[..], &[taken]].concat();
                    self.ends(first, file, import.dots, &module).is_some()
                }
            }
        })
    }

    /// The file of a module, or what else it is.
    fn shown(&self, module: &Where) -> String {
        match module {
            Where::Project(path) => {
                let files = self.files_of(path);
                files.first().map_or(path.clone(), ToString::to_string)
            }
            Where::Installed(_) => "an installed package".to_owned(),
        }
    }

    /// Can folders that come first change where this import leads?
    fn can_hide(&self, first: &[ProjectPath], path: &ProjectPath, lead: &Lead) -> bool {
        first.iter().any(|folder| {
            if self.roots.contains(folder) {
                return true;
            }
            let listed = self.files.folders.listed(folder.as_str());
            let has = |name: &str| listed.has(name);
            if lead.dots == 0 {
                return lead.module.first().is_some_and(|name| has(name));
            }
            let name = self.name(&[], path);
            path.is_within(folder) || name.is_some_and(|name| has(name[0]))
        })
    }

    /// Where an import leads that names a module, or some of what lies in it. Without an offset it is one that comes when
    /// the whole file has been read.
    fn follow(
        &self,
        (path, begin): (&ProjectPath, Option<usize>),
        (dots, star): (usize, bool),
        module: &[&str],
        names: &[&str],
    ) -> Vec<Lead> {
        // Nothing of the project may take the name of what is not in it.
        let foreign = |names| Lead {
            dots,
            star,
            module: owned(module),
            names: owned(names),
            meant: None,
            way: Way::Open,
            files: vec![],
        };
        // Most modules are in none of the folders around a file.
        let is_built_in = matches!(module, [name] if BUILT_IN.contains(name));
        let is_moved = |module: &[&str]| self.moved((path, begin), module).is_some();
        let mut parts = names.iter().map(|name| [module, &[*name]].concat());
        let mut is_gone = || {
            !self.is_around(path, module[0])
                && !is_moved(module)
                && !parts.any(|module| is_moved(&module))
        };
        if dots == 0 && (is_built_in || is_gone()) {
            return vec![foreign(names)];
        }
        let around = self.surroundings(path);
        let lead = |module: &[&str], names: &[&str], star| {
            let (meant, way) = match dots {
                0 => {
                    let moved = self.moved((path, begin), module);
                    let near = moved.as_deref().unwrap_or(&around.near);
                    self.absolute((path, near), module, names, star)?
                }
                _ => self.relative(path, dots, module)?,
            };
            // `import a.b` gives `a`, and `b` through it.
            let is_alone = names.is_empty() && !star;
            let above = iter::successors(meant.as_deref(), |path| Some(path.rsplit_once('/')?.0));
            let above = above.take(if is_alone { module.len().max(1) } else { 1 });
            let mut files: Vec<_> = above.flat_map(|path| self.files_of(path)).collect();
            let inside = meant.iter().flat_map(|there| {
                let names = names.iter();
                names.flat_map(move |name| self.files_of(&format!("{there}/{name}")))
            });
            files.extend(inside);
            Some(Lead {
                dots,
                star,
                module: owned(module),
                names: owned(names),
                meant,
                way,
                files,
            })
        };
        let inside = |name: &&str| lead(&[module, &[*name]].concat(), &[], false);
        if let Some(whole) = lead(module, names, star) {
            let mut all = vec![whole];
            // Each part of a package that shares its name can lie in another folder.
            let is_sure = !matches!(all[0].way, Way::Unsure(_));
            if is_sure && !names.is_empty() && self.is_shared(path, &all[0]) {
                all.extend(names.iter().filter_map(inside));
            }
            return all;
        }
        // A plain folder gives nothing itself, only what lies in it.
        let (mut all, mut others) = (Vec::new(), Vec::new());
        for name in names {
            match inside(name) {
                Some(lead) => all.push(lead),
                None => others.push(*name),
            }
        }
        if all.is_empty() || !others.is_empty() {
            all.push(foreign(&others));
        }
        all
    }

    /// What a module means that is named by its whole name, and how `ty` gets there. Nothing when it is no file or
    /// package of the project.
    fn absolute(
        &self,
        (path, near): (&ProjectPath, &[Near]),
        module: &[&str],
        names: &[&str],
        star: bool,
    ) -> Option<(Option<String>, Way)> {
        let found = self.found(&[], path, 0, module);
        let is_found = |path: &str| found.as_ref().is_some_and(|found| found.path == path);
        let is_standard = is_standard(module);
        let has = |there: &str| self.has(there, module, names, star);
        let around = self.surroundings(path);
        let nears = (near, &around.inner[..]);
        let candidates = self.candidates(nears, path, (module, names, star), found.as_ref());
        let mut candidates = candidates.into_iter();
        if let Some((near, there)) = candidates.next() {
            // A package hides a plain folder in every order.
            let kind = self.files.folders.module(&near.folder, &module[..1]);
            let is_plain = kind == Some(Module::Folder);
            // Python has read many of its own modules before it comes to the first file. But no import takes something from
            // them that they do not have.
            let is_clear = || !is_plain && is_found(&there) && self.has_all(&there, names);
            if is_standard && !is_clear() {
                return Some((None, Way::or(there)));
            }
            if near.cause == Cause::Guess {
                let other = candidates.next();
                return Some((other.map(|(_, other)| other), Way::or(there)));
            }
            // What a package takes from itself is never one that is installed.
            let is_own = || {
                let own = ProjectPath::new(&joined(&near.folder, &module[..1]));
                own.is_ok_and(|own| {
                    let kind = self.files.folders.module(&own, &[]);
                    kind == Some(Module::Package) && path.is_within(&own)
                })
            };
            let is_given = near.cause == Cause::Given && !near.is_open;
            let is_first =
                near.cause == Cause::First || is_given || self.is_named(&near.folder) || is_own();
            if (is_plain || !is_first) && self.is_installed(module, names, &there) {
                return Some((None, Way::or(there)));
            }
            let other = candidates.next().map(|(_, other)| other).or_else(|| {
                let is_unknown = near.cause == Cause::Unknown;
                let far = is_unknown.then(|| self.everywhere(module))?;
                let mut far = far.iter().filter(|part| part.is_module());
                let other = far.find(|other| other.path != there && has(&other.path));
                other.map(|other| other.path.clone())
            });
            let other = other.or_else(|| {
                let hiding =
                    is_plain.then(|| self.hiding(nears.0, &near.folder, (module, names, star)));
                hiding.flatten()
            });
            // A test or a program can begin between the file and its sources.
            let other = other.or_else(|| {
                let inner = around.inner.iter();
                let inner = inner.filter(|_| near.level > 0 && !is_given);
                let mut inner = inner.filter_map(|near| self.inside(&near.folder, module));
                inner.find(|other| has(other) && !self.needs_another(other, (module, names, star)))
            });
            if let Some(other) = other {
                return Some((Some(there), Way::or(other)));
            }
            if is_found(&there) {
                return Some((Some(there), Way::Open));
            }
            let then = self.found(slice::from_ref(&near.folder), path, 0, module);
            let way = match found {
                _ if then.is_some_and(|then| then.path == there) => {
                    Way::Behind(near.folder.clone())
                }
                Some(found) => Way::or(found.path),
                None => return Some((None, Way::or(there))),
            };
            return Some((Some(there), way));
        }
        let Hit {
            path: there,
            is_last,
        } = found?;
        // It is meant when nothing else has this name.
        let is_installed =
            || self.installed(module).is_some() || self.is_installed(module, names, &there);
        let is_other = || !has(&there) || self.needs_another(&there, (module, names, star));
        if is_standard || is_installed() || is_last && is_other() {
            return Some((None, Way::or(there)));
        }
        if is_last {
            return Some((Some(there), Way::Open));
        }
        let everywhere = self.everywhere(module);
        let inner = around.inner.iter();
        let inner = inner.filter_map(|near| self.inside(&near.folder, module));
        let (modules, plain): (Vec<_>, Vec<_>) =
            everywhere.iter().partition(|part| part.is_module());
        let far = modules
            .into_iter()
            .chain(plain)
            .map(|part| part.path.clone());
        let mut others = far.chain(inner);
        let other = others.find(|other| *other != there && has(other));
        Some((Some(there), other.map_or(Way::Open, Way::or)))
    }

    /// The nearest folder around a file that has what an import takes, and what that is. More than one when nobody can tell
    /// which of them comes first.
    fn candidates<'n>(
        &self,
        (near, inner): (&'n [Near], &'n [Near]),
        path: &ProjectPath,
        (module, names, star): (&[&str], &[&str], bool),
        found: Option<&Hit>,
    ) -> Vec<(&'n Near, String)> {
        let has = |there: &str| self.has(there, module, names, star);
        // What a folder has for it, and whether it is clear that the names are there.
        let inside = |near: &'n Near| {
            let folder = &near.folder;
            // A package means itself, also when it is only there as sources and some of it has to be built.
            let is_package = || {
                near.cause == Cause::Package || self.files.folders.has_settings(folder, &PACKAGE)
            };
            let is_out = |there: &String, taken: (&[&str], &[&str], bool)| {
                !is_package() && self.needs_another(there, taken)
            };
            let Some(there) = self.inside(folder, module) else {
                // A plain folder with a module that the import names. A package elsewhere hides it.
                let mut names = names.iter();
                let there = names.find_map(|name| {
                    let module = [module, &[*name]].concat();
                    self.files.folders.module(folder, &module)?;
                    let there = joined(folder, &module);
                    (!is_out(&there, (&module, &[], false))).then_some(there)
                });
                return Some((near, there?, true));
            };
            if is_out(&there, (module, names, star)) {
                return None;
            }
            let is_found = found.is_some_and(|found| found.path == there)
                && (self.is_named(folder)
                    || !is_standard(module) && self.installed(module).is_none());
            (is_found || has(&there)).then_some((near, there, !is_found))
        };
        // A program that is started in such a folder finds what lies there before the modules of Python. The names that are
        // taken from the module say themselves whether it can be this one.
        let is_bare = module.len() == 1 && names.is_empty() && !star;
        let inner = inner.iter().filter(|Near { folder, .. }| {
            is_standard(module)
                && self.has_name(folder, module[0])
                && (!is_bare || self.taken(folder).is_started(folder, path))
        });
        // What is only imported as a part of a package hides nothing.
        let can_be_other = is_standard(module) || self.installed(&module[..1]).is_some();
        let is_place = |near: &&Near| {
            !can_be_other
                || matches!(near.cause, Cause::Package | Cause::Given)
                || !self.has_name(&near.folder, module[0])
                || !self.taken(&near.folder).is_part(&near.folder, path)
        };
        let mut near = near.iter().chain(inner).filter(is_place);
        let Some(nearest) = near.find_map(inside) else {
            return vec![];
        };
        // When `ty` finds no such package, each of the names leads there by itself.
        let kind = self.files.folders.module(&nearest.0.folder, module);
        if found.is_none() && kind == Some(Module::Folder) {
            return vec![];
        }
        let Near { level, cause, .. } = *nearest.0;
        let is_open = nearest.0.is_open || cause == Cause::Unknown;
        let others = near.take_while(|near| is_open || near.level == level);
        let mut all: Vec<_> = iter::once(nearest)
            .chain(others.filter_map(inside))
            .collect();
        if all.len() > 1 {
            // The import takes something, so one that does not have it is not meant.
            let mut having: Vec<_> = all
                .iter()
                .map(|(_, there, is_so)| *is_so || has(there))
                .collect();
            if !having.contains(&true) {
                having[0] = true;
            }
            let mut having = having.into_iter();
            all.retain(|_| having.next().unwrap_or_default());
            // A package hides a plain folder in every order, but not when others with its name belong to it, or when nobody
            // knows whether Python looks into its folder.
            let near = all.iter().map(|(near, ..)| *near);
            let known = near.clone().filter(|near| near.cause.is_known());
            let known = known.map(|near| Where::of(&near.folder));
            let mut ends = near.map(|near| {
                let order = iter::once(Where::of(&near.folder)).chain(known.clone());
                match self.files.folders.find(order, module)? {
                    (Module::File | Module::Package, Where::Project(end)) => Some(end),
                    _ => None,
                }
            });
            if let Some(Some(end)) = ends.next()
                && ends.all(|other| other.as_ref() == Some(&end))
            {
                all.retain(|(_, there, _)| *there == end);
            }
        }
        all.into_iter()
            .map(|(near, there, _)| (near, there))
            .collect()
    }

    /// A package or a file of the project that hides the plain folder that `near` has for a part of a module, wherever it
    /// lies. The one in the folder that Python searches first does it also when it does not have the module.
    fn hiding(
        &self,
        all: &[Near],
        near: &ProjectPath,
        (module, names, star): (&[&str], &[&str], bool),
    ) -> Option<String> {
        let hides = |folder: &ProjectPath, module: &[&str]| {
            let both = [near, folder].map(Where::of);
            match self.files.folders.find(both, module)? {
                (Module::File | Module::Package, Where::Project(path)) => {
                    (path != joined(near, module)).then_some(path)
                }
                _ => None,
            }
        };
        let known = all.iter().filter(|near| near.cause.is_known());
        let first = &all.first()?.folder;
        // Of the others only those can do it that have a file or a package for a part of the module.
        let mut hiding = BTreeSet::new();
        for count in 1..=module.len() {
            let all = self.everywhere(&module[..count]);
            let all = all.iter().filter(|part| part.is_module());
            hiding.extend(all.map(|part| part.place));
        }
        let all = hiding.iter().map(|place| &self.seen.0[*place]);
        let mut folders = known.map(|near| &near.folder).chain(all);
        let other = folders.find_map(|folder| {
            let whole = hides(folder, module);
            let whole = whole.filter(|there| self.has(there, module, names, star));
            // What an import takes from a plain folder can also be a value in a file that hides this folder.
            whole.or_else(|| {
                let (name, package) = module.split_last()?;
                let there = hides(folder, package).filter(|_| names.is_empty() && !star)?;
                self.has(&there, package, &[*name], false).then_some(there)
            })
        });
        other.or_else(|| (1..=module.len()).find_map(|count| hides(first, &module[..count])))
    }

    fn taken(&self, folder: &ProjectPath) -> Rc<Taken> {
        let mut known = self.taken.borrow_mut();
        let find = || Rc::new(self.taken_from(folder));
        known.entry(folder.clone()).or_insert_with(find).clone()
    }

    fn taken_from(&self, folder: &ProjectPath) -> Taken {
        let mut alone = HashSet::default();
        let mut whole = HashSet::default();
        let folders = &self.files.folders;
        let listed = folders.listed(folder.as_str());
        let Ok(files) = self.files.code_in(folder) else {
            return Taken::Begin;
        };
        for file in files {
            let above = || {
                iter::successors(Some(file.folder()), |folder| {
                    (!folder.is_root()).then(|| folder.folder())
                })
            };
            let is_plain =
                |folder: &ProjectPath| folders.module(folder, &[]) != Some(Module::Package);
            if is_test(file.name()) && above().find(is_plain).as_ref() == Some(folder) {
                return Taken::Begin;
            }
            let Ok(tokens) = self.files.imports(&file) else {
                return Taken::Begin;
            };
            for import in tokens.imports() {
                for (module, names) in tokens.modules(import) {
                    // So many parts of the name are those of the folder.
                    let own = match import.dots {
                        0 => (1..=module.len()).rev().find(|count| {
                            Path::new(folder.as_str()).ends_with(module[..*count].join("/"))
                        }),
                        dots => (above().nth(dots - 1).as_ref() == Some(folder)).then_some(0),
                    };
                    if let Some(own) = own {
                        let behind = module.get(own).map_or(&names[..], slice::from_ref);
                        let behind = behind.iter().filter(|name| listed.has(name));
                        whole.extend(behind.map(|name| (*name).to_owned()));
                    }
                    if import.dots > 0 || !listed.has(module[0]) {
                        continue;
                    }
                    let name = module[0];
                    if !is_standard(&[name]) && self.installed(&[name]).is_none() {
                        return Taken::Begin;
                    }
                    if part(folder, &file) != Some(name) {
                        alone.insert(name.to_owned());
                    }
                }
            }
        }
        Taken::Names { alone, whole }
    }

    /// What a module means that is named from the folder of the file. That is always clear, but `ty` counts the names of the
    /// packages above the file from some folder, and can find another one in this way.
    fn relative(
        &self,
        path: &ProjectPath,
        dots: usize,
        module: &[&str],
    ) -> Option<(Option<String>, Way)> {
        let folders = &self.files.folders;
        let around = self.surroundings(path);
        let above = &around.above;
        let package = above.get(dots - 1)?;
        let there = if module.is_empty() {
            let is_package = folders.module(package, &[]) == Some(Module::Package);
            is_package.then(|| package.as_str().to_owned())
        } else {
            self.inside(package, module)
        };
        let found = self.ends(&[], path, dots, module).map(|(end, _)| end);
        let Some(there) = there else {
            let found = found?;
            // Parts of a package that shares its name lie in other folders as well.
            if folders.is_shared(&Where::of(package)) {
                let whole = self.whole(&[], path, dots, module)?;
                return self.absolute((path, &around.near), &whole, &[], false);
            }
            // What has the same name in another folder is not meant.
            return Some((None, Way::Unsure(Some(found))));
        };
        if matches!(&found, Some(Where::Project(found)) if *found == there) {
            return Some((Some(there), Way::Open));
        }
        let names = above.iter().take_while(|folder| is_name(folder.name()));
        let highest = above.get(names.count());
        let seen = self.seen.0.iter().filter(|folder| above.contains(folder));
        let project = above
            .iter()
            .filter(|folder| folders.has_settings(folder, &PROJECT));
        // The folder with the outermost package around the file.
        let is_plain = |folder: &&ProjectPath| folders.module(folder, &[]) != Some(Module::Package);
        let outside = above.iter().find(is_plain);
        let begins = seen.chain(project).chain(highest).chain(outside);
        let mut begins = begins.chain([package]);
        let folder = begins.find(|folder| {
            let then = self.found(slice::from_ref(*folder), path, dots, module);
            then.is_some_and(|then| then.path == there)
        });
        let way = folder.map_or(Way::Unsure(found), |folder| Way::Behind(folder.clone()));
        Some((Some(there), way))
    }

    /// What `ty` finds for an import when these folders come first. Nothing when it is no file or package of the
    /// project.
    fn found(
        &self,
        first: &[ProjectPath],
        path: &ProjectPath,
        dots: usize,
        module: &[&str],
    ) -> Option<Hit> {
        match self.ends(first, path, dots, module)? {
            (Where::Project(path), is_last) => Some(Hit { path, is_last }),
            (Where::Installed(_), _) => None,
        }
    }

    /// The same, also when it is an installed one, and whether it is in none of the folders that count for all files.
    fn ends(
        &self,
        first: &[ProjectPath],
        path: &ProjectPath,
        dots: usize,
        module: &[&str],
    ) -> Option<(Where, bool)> {
        self.search(first, path, &self.whole(first, path, dots, module)?)
    }

    /// The whole name of a module that a file names with some dots, as `ty` counts it.
    fn whole<'n>(
        &self,
        first: &[ProjectPath],
        path: &'n ProjectPath,
        dots: usize,
        module: &[&'n str],
    ) -> Option<Vec<&'n str>> {
        if dots == 0 {
            return Some(module.to_vec());
        }
        let mut name = self.name(first, path)?;
        let is_package = path.name().starts_with("__init__.");
        let kept = (name.len() + usize::from(is_package)).checked_sub(dots);
        name.truncate(kept.filter(|kept| *kept > 0)?);
        name.extend(module);
        Some(name)
    }

    fn search(
        &self,
        first: &[ProjectPath],
        path: &ProjectPath,
        module: &[&str],
    ) -> Option<(Where, bool)> {
        let folders = &self.files.folders;
        let (seen, count) = &self.seen;
        let name = module.first()?;
        if module.len() == 1 && (BUILT_IN.contains(name) || UNSEARCHED.contains(name)) {
            return None;
        }
        // Where nothing has the first name nothing is found.
        let has = |folder: &&ProjectPath| self.has_name(folder, name);
        let named = self.named(name);
        let (before, behind) = named.split_at(named.partition_point(|place| place < count));
        let (further, before) = before.split_at(before.partition_point(|at| *at < self.further));
        let of = |place: &usize| Where::of(&seen[*place]);
        let outside = self.outside.iter().cloned().map(Where::Installed);
        let first_ones = outside.chain(further.iter().map(of));
        let first_ones = first_ones.chain(first.iter().filter(has).map(Where::of));
        let (extra, roots) = before.split_at(before.partition_point(|at| *at < self.extra));
        let extra = first_ones.chain(extra.iter().map(of));
        let roots = roots.iter().map(of);
        if module.len() > 1
            && let Some(stub @ Where::Project(_)) = folders.stub(extra.clone(), module)
        {
            return Some((stub, false));
        }
        // A plain folder does not hide a module of Python. What that has in it only `ty` knows.
        let is_hidden = || {
            let hides = folders.find(extra.clone().chain(roots.clone()), &module[..1]);
            hides.is_some_and(|(kind, _)| kind != Module::Folder)
        };
        let is_pythons = is_standard(module) && !is_hidden();
        if is_pythons && module.len() == 1 {
            return None;
        }
        let find = || {
            let shown = self.installed.iter().filter(|_| self.step == Step::Real);
            let sites = shown.filter(|all| all.has(name));
            let sites = sites.flat_map(|all| &all.sites);
            let sites = sites.map(|site| Where::Installed(site.clone()));
            let others = roots.clone().chain(sites).chain(behind.iter().map(of));
            folders.find_twice(extra.clone(), others, module)
        };
        let found = if is_pythons {
            None
        } else if first.is_empty() {
            // The same modules are imported again and again.
            let module = module.join(".");
            let known = self.known.borrow().get(&module).cloned();
            known.unwrap_or_else(|| {
                let found = find();
                let mut known = self.known.borrow_mut();
                known.insert(module, found.clone());
                found
            })
        } else {
            find()
        };
        let is_last = found.is_none();
        let found = found.or_else(|| {
            let root = self.root(first, path)?;
            let around = self.surroundings(path);
            let last = around.last.iter().filter(|folder| folder.is_within(root));
            folders.find(last.filter(has).map(Where::of), module)
        });
        let (kind, there) = found?;
        (kind != Module::Folder).then_some((there, is_last))
    }

    /// Up to where `ty` searches above a file. A root that comes first for another reason is none for it any more.
    fn root(&self, first: &[ProjectPath], path: &ProjectPath) -> Option<&ProjectPath> {
        let extra = &self.seen.0[..self.extra];
        let mut roots = self.roots.iter().filter(|root| path.is_within(root));
        roots.find(|root| !first.contains(root) && !extra.contains(root))
    }

    /// Everything that the folders that count for all files have for a module, in their order.
    fn everywhere(&self, module: &[&str]) -> Rc<Vec<Part>> {
        let whole = module.join(".");
        if let Some(known) = self.everywhere.borrow().get(&whole) {
            return Rc::clone(known);
        }
        let (name, package) = module.split_last().expect("a module has a name");
        let enter = |place, folder: &str| {
            let kind = self.files.folders.at(folder, name)?;
            let path = inside(folder, name);
            Some(Part { place, kind, path })
        };
        let all: Vec<_> = if package.is_empty() {
            let places = self.named(name).iter();
            let all = places.filter_map(|place| enter(*place, self.seen.0[*place].as_str()));
            all.collect()
        } else {
            let packages = self.everywhere(package);
            let packages = packages.iter().filter(|part| part.kind != Module::File);
            let all = packages.filter_map(|part| enter(part.place, &part.path));
            all.collect()
        };
        let all = Rc::new(all);
        let mut known = self.everywhere.borrow_mut();
        known.insert(whole, Rc::clone(&all));
        all
    }

    /// The folders that count for all files in which something has this name, by their places.
    fn named(&self, name: &str) -> &[usize] {
        let named = self.named.get_or_init(|| {
            let mut named = HashMap::<_, Vec<_>>::default();
            for (place, folder) in self.seen.0.iter().enumerate() {
                for name in self.files.folders.listed(folder.as_str()).names() {
                    let places = named.entry(name.to_owned()).or_default();
                    if places.last() != Some(&place) {
                        places.push(place);
                    }
                }
            }
            named
        });
        named.get(name).map_or(&[], Vec::as_slice)
    }

    /// Does the project say itself that this folder comes before the installed packages? For the packages of the
    /// repository only we do that, so that `ty` finds them.
    fn is_named(&self, folder: &ProjectPath) -> bool {
        self.seen.0[..self.further].contains(folder) || self.roots.contains(folder)
    }

    fn has_name(&self, folder: &ProjectPath, name: &str) -> bool {
        self.files.folders.listed(folder.as_str()).has(name)
    }

    /// A module that an imported file sees can depend on where the program starts.
    pub fn depends_on_order(&self, lead: &Lead) -> bool {
        lead.name()
            .is_some_and(|module| self.everywhere(&module).len() > 1)
    }

    /// The destination of an absolute import that has a single meaning. Nothing inside when it is not in the project.
    pub fn unique_module(&self, path: &ProjectPath, module: &[&str]) -> Option<Option<String>> {
        if module.is_empty() {
            return None;
        }
        let leads = self.follow((path, None), (0, false), module, &[]);
        let [lead] = leads.as_slice() else {
            return None;
        };
        match lead.end() {
            Ok(there) => Some(there.map(str::to_owned)),
            // Only a folder that nobody knows can have it.
            Err(_) => (!self.has_module(path, module[0])).then_some(None),
        }
    }

    /// Can this file import a file or a package with this name from the project? A plain folder can also have the name of
    /// something that is not there.
    pub fn has_module(&self, path: &ProjectPath, name: &str) -> bool {
        let around = self.surroundings(path);
        let near = around.near.iter().map(|near| &near.folder);
        let seen = self.named(name).iter().map(|place| &self.seen.0[*place]);
        let folders = &self.files.folders;
        near.chain(seen)
            .any(|folder| folders.at(folder.as_str(), name) > Some(Module::Folder))
    }

    /// The folder without an `__init__.py` that an import names, with so many dots in front. Nothing when a file or an
    /// installed package can be meant.
    pub fn plain_folder(&self, path: &ProjectPath, dots: usize, names: &[&str]) -> Option<String> {
        let folders = &self.files.folders;
        let find =
            |folder: &ProjectPath| Some((folders.module(folder, names)?, joined(folder, names)));
        let mut ends = if dots > 0 {
            let folder = (1..dots).fold(path.folder(), |folder, _| folder.folder());
            Vec::from_iter(find(&folder))
        } else {
            let around = self.surroundings(path);
            let near = around.near.iter().map(|near| &near.folder);
            let seen = self.named(names[0]).iter();
            let seen = seen.map(|place| &self.seen.0[*place]);
            let ends = near.chain(seen).filter_map(find);
            ends.collect()
        };
        ends.sort_by_key(|(kind, _)| *kind);
        let is_plain = ends.last()?.0 == Module::Folder;
        let is_installed = || dots == 0 && self.installed(names).is_some();
        (is_plain && !is_installed()).then(|| ends.swap_remove(0).1)
    }

    /// Can this file import something with this name from the project?
    fn is_around(&self, path: &ProjectPath, name: &str) -> bool {
        let around = self.surroundings(path);
        if let Some(known) = around.known.borrow().get(name) {
            return *known;
        }
        let mut above = around.above.iter();
        let is_there =
            !self.named(name).is_empty() || above.any(|folder| self.has_name(folder, name));
        let mut known = around.known.borrow_mut();
        known.insert(name.to_owned(), is_there);
        is_there
    }

    /// Does this module import another one with its name, and has itself nothing of what somebody takes from it? In
    /// `examples/yaml.py`, `import yaml` means an installed package, and so it does in the files beside it: when a program there
    /// found this one, it would find nothing but itself.
    fn needs_another(&self, there: &str, (module, names, star): (&[&str], &[&str], bool)) -> bool {
        let Ok(folder) = ProjectPath::new(there) else {
            return false;
        };
        let is_inside = |parts: &[&str]| self.files.folders.module(&folder, parts).is_some();
        self.files_of(there).iter().any(|file| {
            let Ok(tokens) = self.files.imports(file) else {
                return false;
            };
            let declares = |is_so: &dyn Fn(&str) -> bool| {
                let outline = self.files.outline(file);
                outline.is_ok_and(|outline| outline.all().iter().any(|symbol| is_so(&symbol.name)))
            };
            let has = |name: &&str| is_inside(&[name]) || declares(&|known| known == *name);
            // In a package `from shop import cart` can take a value, and from a plain folder it only takes the module.
            let is_plain = self.files.folders.module(&folder.folder(), &[]) == Some(Module::Folder);
            // What it takes from itself says nothing.
            let is_another = |(from, names): &(Vec<&str>, Vec<&str>)| {
                if let Some([name]) = module.strip_prefix(&from[..]) {
                    return is_plain && names.contains(name);
                }
                let inner = from.strip_prefix(module);
                inner.is_some_and(|inner| match inner {
                    [] => names.is_empty() || !names.iter().all(has),
                    _ => !is_inside(inner),
                })
            };
            let mut imports = tokens
                .imports()
                .iter()
                .filter(|import| import.dots == 0 && tokens.modules(import).iter().any(is_another));
            let is_there = imports.any(|import| {
                let begin = tokens.range(import.all.start).start;
                self.is_import(file, Some(begin))
            });
            is_there && !names.iter().any(has) && !(star && declares(&|_| true))
        })
    }

    /// Is there an import at this place, and not only words in a text?
    pub fn is_import(&self, path: &ProjectPath, begin: Option<usize>) -> bool {
        begin.is_none_or(|begin| {
            let tokens = self.files.tokens(path);
            tokens.is_ok_and(|tokens| tokens.is_import(begin))
        })
    }

    /// The file or package that this folder has for a module.
    fn inside(&self, folder: &ProjectPath, module: &[&str]) -> Option<String> {
        match self.files.folders.find([Where::of(folder)], module)? {
            (Module::File | Module::Package, Where::Project(path)) => Some(path),
            _ => None,
        }
    }

    /// Can the installed packages have what an import takes, and not only the project `there`? A package that shares its name
    /// with others can have parts in both.
    fn is_installed(&self, module: &[&str], names: &[&str], there: &str) -> bool {
        let is_there = |module: &[&str]| self.installed(module) == Some(End::There);
        let shared = || {
            self.files
                .folders
                .is_shared(&Where::Project(there.to_owned()))
        };
        let mut inside = names.iter().map(|name| [module, &[*name]].concat());
        is_there(module) || inside.any(|module| is_there(&module)) && shared()
    }

    /// Says which module is missing when an import wants one that is neither in the project nor installed.
    pub fn lacks(&self, lead: &Lead) -> Option<String> {
        let module: Vec<_> = lead.module.iter().map(String::as_str).collect();
        let is_pythons = lead.dots == 0 && is_standard(&module);
        if is_pythons || lead.meant.is_some() || !matches!(lead.way, Way::Open) {
            return None;
        }
        let is_there =
            |module: &[&str]| lead.dots == 0 && self.installed(module) == Some(End::There);
        // Of a plain folder one part can be there, and another one not.
        let names = lead.names.iter().map(String::as_str);
        let mut parts = names.map(|name| [&module[..], &[name]].concat());
        if is_there(&module) || parts.clone().any(|part| is_there(&part)) {
            return None;
        }
        let has = |name: &&str| self.installed.as_ref().is_some_and(|all| all.has(name));
        let is_part = module
            .first()
            .is_none_or(|name| lead.dots == 0 && has(name));
        let module = parts.next().filter(|_| is_part).unwrap_or(module);
        Some(self.gone(lead.dots, &module))
    }

    /// How the search for a module ends at the installed packages. Copies of what the project has itself are none.
    fn installed(&self, module: &[&str]) -> Option<End> {
        let all = self.installed.as_ref()?;
        if !all.has(module[0]) {
            return None;
        }
        let mut known = self.packages.borrow_mut();
        let find = || {
            let end = all.finds(module)?;
            let is_copied = all.is_copied(module[0], self.files.context.root());
            (!is_copied).then_some(end)
        };
        *known.entry(module.join(".")).or_insert_with(find)
    }

    /// The name of the module that `ty` sees in a file when these folders come first. It has to lead back to the file.
    fn name<'p>(&self, first: &[ProjectPath], path: &'p ProjectPath) -> Option<Vec<&'p str>> {
        let (own, _) = path.as_str().rsplit_once('.')?;
        let own = own.strip_suffix("/__init__").unwrap_or(own);
        let below = |folder: &ProjectPath| {
            let rest = match folder.as_str() {
                "" => own,
                folder => own.strip_prefix(folder)?.strip_prefix('/')?,
            };
            let parts: Vec<_> = rest.split('/').collect();
            parts.iter().all(|part| is_name(part)).then_some(parts)
        };
        // A package hides a file with its name, and a module of Python hides both. A stub elsewhere hides only other stubs.
        let is_stub = |file: &ProjectPath| file.name().ends_with(".pyi");
        let leads_back = |name: &Vec<&str>| {
            let Some((Where::Project(found), _)) = self.search(first, path, name) else {
                return false;
            };
            let files = self.files_of(&found);
            files.contains(path) || !is_stub(path) && files.iter().all(is_stub)
        };
        let (further, others) = self.seen.0.split_at(self.further);
        let mut seen = further.iter().chain(first).chain(others);
        let name = seen.find_map(below);
        // It takes this one all the same when it does not know where Python lies.
        if let Some(name) = &name
            && is_standard(name)
            && self.search(first, path, name).is_none()
        {
            return None;
        }
        name.filter(leads_back).or_else(|| {
            let root = self.root(first, path)?;
            let around = self.surroundings(path);
            let mut above = around.above.iter().filter(|folder| folder.is_within(root));
            let folders = &self.files.folders;
            let project = above.find(|folder| folders.has_settings(folder, &PROJECT))?;
            below(project).filter(leads_back)
        })
    }

    fn surroundings(&self, path: &ProjectPath) -> Rc<Surroundings> {
        let folder = path.folder();
        if let Some(known) = self.places.borrow().get(&folder) {
            return known.clone();
        }
        let above = iter::successors(Some(folder.clone()), |folder| {
            (!folder.is_root()).then(|| folder.folder())
        });
        let above: Vec<_> = above.collect();
        let folders = &self.files.folders;
        // What lies in a package is imported through it.
        let is_begin = |folder: &&ProjectPath| {
            folders.module(folder, &[]) != Some(Module::Package)
                || folders.has_settings(folder, &PROJECT)
        };
        let has_settings = above.iter().map(|folder| self.has_name(folder, "conftest"));
        let has_conftest: Vec<_> = has_settings.collect();
        let own: Vec<_> = above.iter().map(|folder| self.sources_of(folder)).collect();
        let is_source = |folder: &ProjectPath| {
            let mut own = own.iter().flatten();
            self.sources().all.contains(folder) || own.any(|source| source == folder)
        };
        let source = above.iter().position(is_source);
        let is_package = |folder: &ProjectPath| {
            folder.is_root()
                || *folder == self.folder
                || is_source(folder)
                || folders.has_settings(folder, &PACKAGE)
        };
        let mut near = Vec::<Near>::new();
        let new = |folder: &ProjectPath, level, cause| Near {
            folder: folder.clone(),
            level,
            cause,
            other: match cause {
                Cause::First if is_package(folder) => Cause::Package,
                Cause::First => Cause::Unknown,
                cause => cause,
            },
            is_open: false,
        };
        let mut add = |folder: &ProjectPath, level, cause| {
            if near.iter().all(|known| known.folder != *folder) {
                near.push(new(folder, level, cause));
            }
        };
        // Python puts the folder of a program before all others, and pytest the first one above a test that is no package. A
        // module that is imported has its sources there.
        if let Some(source) = source {
            add(&above[source], 0, Cause::Package);
        } else if let Some(begin) = above.iter().find(is_begin) {
            add(begin, 0, Cause::First);
        }
        let mut inner = Vec::new();
        let mut has_settings = false;
        for (at, folder) in above.iter().enumerate() {
            // Pytest does the same for each `conftest.py`.
            has_settings |= has_conftest[at];
            let is_plain = is_begin(&folder);
            if source.is_some_and(|source| at < source) {
                if is_plain && (at == 0 || has_settings) {
                    add(folder, 0, Cause::Unknown);
                } else if is_plain {
                    inner.push(new(folder, 0, Cause::Unknown));
                }
            } else {
                own[at]
                    .iter()
                    .for_each(|source| add(source, at + 1, Cause::Package));
                if is_plain {
                    let cause = match has_settings {
                        true => Cause::First,
                        false if is_package(folder) => Cause::Package,
                        false => Cause::Unknown,
                    };
                    add(folder, at + 1, cause);
                }
            }
            has_settings &= !is_plain;
        }
        let last = above.iter().filter(is_begin);
        let around = Rc::new(Surroundings {
            last: last.cloned().collect(),
            near,
            inner,
            above,
            known: RefCell::default(),
            settings: OnceCell::new(),
            packages: OnceCell::new(),
            of_tests: OnceCell::new(),
        });
        self.places.borrow_mut().insert(folder, around.clone());
        around
    }

    /// Where Python looks for a module when it comes to an import, after somebody has changed that. Nothing when it makes no
    /// difference: nobody has done it, or the project has only one module with this name, and that is found anyway.
    fn moved(
        &self,
        (path, begin): (&ProjectPath, Option<usize>),
        module: &[&str],
    ) -> Option<Vec<Near>> {
        let around = self.surroundings(path);
        let counts = |having: Vec<ProjectPath>| {
            let is_near = |folder: &ProjectPath| {
                let mut near = around.near.iter().map(|near| &near.folder);
                near.any(|near| near == folder) || self.seen.0.contains(folder)
            };
            let is_found = having.len() == 1 && is_near(&having[0]);
            (!having.is_empty() && !is_found).then_some(having)
        };
        let mut settings = self.settings_for(path);
        settings.retain(|change| {
            let mut folder = change.folder.iter();
            folder.any(|folder| self.has_name(folder, module[0]))
        });
        // Another order of the usual ones makes a difference when several of them have the module.
        let mode = self.mode(path);
        let is_other = mode != Mode::Prepend && {
            let having = around.near.iter();
            let having = having.filter(|near| self.has_name(&near.folder, module[0]));
            having.count() > 1
        };
        let can_be_changed = self.can_be_changed(path);
        if !can_be_changed && settings.is_empty() && !is_other {
            return None;
        }
        // Without a list of all files somebody has to give a reason to make one.
        let known = self.files.is_listed();
        let known = known.then(|| counts(self.files.with_module(module)));
        if known == Some(None) {
            return None;
        }
        // The package around the file is there already.
        let own = self.packages_around(path).last();
        if own.is_some_and(|own| own.name() == module[0]) {
            return None;
        }
        let begin = self.first_import((path, begin), module[0]);
        let changes = can_be_changed.then(|| self.changes_before(path, begin));
        let [mut front, mut behind] = changes.unwrap_or_default();
        let is_changed = !front.is_empty() || !behind.is_empty();
        if !is_changed && settings.is_empty() && !is_other {
            return None;
        }
        // The settings always say which folder it is, so nobody has to look for others.
        let having = match known {
            Some(known) => known?,
            None if !is_changed => vec![],
            None => {
                let changes = [&front, &behind, &settings].into_iter().flatten();
                let given: Option<Vec<_>> = changes.map(|change| change.folder.as_ref()).collect();
                counts(match given {
                    Some(mut asked) => {
                        asked.extend(around.near.iter().map(|near| &near.folder));
                        asked.extend(&self.seen.0);
                        self.files.with_known_module(module, &asked)
                    }
                    // One of them can be any folder.
                    None => self.files.with_module(module),
                })?
            }
        };
        let mut all = Vec::<Near>::new();
        // Each new one has a level of its own.
        let add = |all: &mut Vec<Near>, folder, cause, is_open| {
            let level = usize::MAX - all.len();
            all.push(Near {
                folder,
                level,
                cause,
                other: cause,
                is_open,
            });
        };
        let near = around.order(mode);
        let (first, others) = near.split_at(near.len().min(1));
        if mode.is_late() {
            front.append(&mut behind);
            front.append(&mut settings);
        }
        // A test among the sources begins in another folder than these.
        if is_test(path.name()) && first.iter().any(|near| near.cause != Cause::First) {
            front.extend(settings.drain(..).map(|change| change.known(false)));
        }
        // Pytest puts the folder of each `conftest.py` in front of those from its settings.
        let is_early = |near: &Near| settings.is_empty() || near.cause == Cause::First;
        let (early, late) = others.iter().cloned().partition(is_early);
        let folders = [(front, first.to_vec()), (behind, early), (settings, late)];
        let (mut is_open, mut last) = (false, Vec::new());
        for (changes, folders) in folders {
            let (ends, changes): (Vec<_>, Vec<_>) = changes.into_iter().partition(Change::is_last);
            last.extend(ends);
            for Change { place, folder, .. } in changes {
                match folder {
                    None => is_open = true,
                    // It comes first in any case.
                    Some(folder)
                        if place == Place::Unknown
                            && first.iter().any(|first| first.folder == folder) => {}
                    Some(folder) => {
                        let is_open = is_open || place == Place::Unknown;
                        add(&mut all, folder, Cause::Given, is_open);
                    }
                }
            }
            all.extend(folders.into_iter().map(|near| Near {
                is_open: is_open || near.is_open,
                ..near
            }));
        }
        // When pytest does not put the folders of the tests in front, nobody knows whether Python comes to them, and to the
        // root, before it comes to those that a file puts at the end.
        let mut ends = last.iter().filter_map(|change| change.folder.as_ref());
        if mode.is_late() && ends.any(|folder| self.has_name(folder, module[0])) {
            let near = all.iter_mut().filter(|near| near.cause != Cause::Given);
            near.for_each(|near| near.is_open = true);
        }
        // At the end the first one that came there comes first, and behind what Python has itself.
        last.reverse();
        last.sort_by_key(|change| !change.is_called());
        for Change { place, folder, .. } in last.into_iter().filter(|_| !is_standard(module)) {
            match folder {
                None => is_open = true,
                Some(folder) => {
                    let is_open = is_open || place == Place::MaybeLast;
                    add(&mut all, folder, Cause::Package, is_open);
                }
            }
        }
        for folder in having.into_iter().filter(|_| is_open) {
            add(&mut all, folder, Cause::Guess, true);
        }
        // Then Python looks beside a test only when somebody starts it there.
        if mode == Mode::Importlib {
            all.sort_by_key(|near| near.cause == Cause::Unknown);
        }
        let mut known = HashSet::default();
        all.retain(|near| known.insert(near.folder.clone()));
        Some(all)
    }

    /// The first import with this name that a program has come to when it comes to an import. Python reads a module only once,
    /// so what happens after that has no say.
    fn first_import(
        &self,
        (path, begin): (&ProjectPath, Option<usize>),
        name: &str,
    ) -> Option<usize> {
        let Ok(tokens) = self.files.tokens(path) else {
            return begin;
        };
        let now = begin.and_then(|begin| tokens.at(begin));
        let is_late = now.is_none_or(|now| !tokens.runs_at_once(now));
        let first = tokens.imports().iter().find(|import| {
            let at = import.all.start;
            let modules = tokens.modules(import);
            import.dots == 0
                && (is_late || now.is_some_and(|now| at < now))
                && modules.iter().any(|(module, _)| module[0] == name)
                && search_path::is_always(&tokens, at)
        });
        let first = first.map(|import| tokens.range(import.all.start).start);
        first.or(begin)
    }

    /// What the settings of pytest and tox do to the folders for a file. They count for every test, and nobody knows who
    /// starts another file.
    fn settings_for(&self, path: &ProjectPath) -> Vec<Change> {
        let around = self.surroundings(path);
        let settings = self.settings_of_tests(&around);
        let is_test = is_test(path.name());
        let changes = settings.changes.iter();
        changes.map(|change| change.known(is_test)).collect()
    }

    fn settings_of_tests<'s>(&self, around: &'s Surroundings) -> &'s search_path::Settings {
        let find = || search_path::settings(self.files, &around.above);
        around.of_tests.get_or_init(find)
    }

    /// What pytest does with the folder of this file. Nobody knows who starts another file than a test.
    fn mode(&self, path: &ProjectPath) -> Mode {
        match is_test(path.name()) {
            true => self.settings_of_tests(&self.surroundings(path)).mode,
            false => Mode::Prepend,
        }
    }

    /// Can somebody have changed the folders in which Python looks for what this file names? Hardly any file has to look closer.
    fn can_be_changed(&self, path: &ProjectPath) -> bool {
        let changing = self.files.changing.get();
        if changing.is_some_and(Changing::is_empty) {
            return false;
        }
        let known = self.changed.borrow().get(path).copied();
        known.unwrap_or_else(|| {
            let does = |file: &ProjectPath| !self.changes(file).is_empty();
            let is_so = self.can_change(path)
                || self.files_around(path).iter().any(does)
                || self
                    .settings_before(path)
                    .iter()
                    .any(|file| match changing {
                        Some(_) => self.can_change(file),
                        None => does(file),
                    });
            self.changed.borrow_mut().insert(path.clone(), is_so);
            is_so
        })
    }

    /// Does a file do it, or one that it can import or names as a plugin?
    fn can_change(&self, path: &ProjectPath) -> bool {
        let known = self.changing.borrow().get(path).copied();
        known.unwrap_or_else(|| {
            let imports = || {
                let tokens = self.files.imports(path).ok()?;
                let mut imports = tokens.imports().iter();
                let plugins = (path.name() == "conftest.py").then(|| tokens.plugins());
                let mut plugins = plugins.into_iter().flatten().map(|module| (module, vec![]));
                Some(
                    imports.any(|import| self.can_lead_to_change(path, &tokens, import))
                        || plugins.any(|module| self.can_mean_change(path, 0, &module)),
                )
            };
            let is_so = !self.changes(path).is_empty() || imports().unwrap_or_default();
            self.changing.borrow_mut().insert(path.clone(), is_so);
            is_so
        })
    }

    fn can_lead_to_change(&self, path: &ProjectPath, tokens: &Tokens, import: &Import) -> bool {
        // Most imports have none of the names.
        if let Some(changing) = self.files.changing.get() {
            let names = import.names.iter().flat_map(|(parts, _)| parts);
            let mut names = import.module.iter().chain(names);
            if !names.any(|name| changing.has_name(tokens.text(*name))) {
                return false;
            }
        }
        let modules = tokens.modules(import);
        let mut modules = modules.iter();
        modules.any(|module| self.can_mean_change(path, import.dots, module))
    }

    /// What has been done to the folders in which Python looks when the program comes to an import, the last one first: what
    /// counts before the folder in which it begins, and what counts behind that.
    fn changes_before(&self, path: &ProjectPath, begin: Option<usize>) -> [Vec<Change>; 2] {
        let mut front = self.changes_at(path, begin);
        front.extend(self.changes_by(self.files_around(path)));
        let mut behind = Vec::new();
        // Pytest reads these for a test, and puts the folder of the test in front afterwards.
        for file in self.settings_before(path) {
            let changes = match self.files.changing.get() {
                Some(_) => {
                    let plugged = self.changes_by(self.plugged(&file));
                    [plugged, self.changes_at(&file, None)].concat()
                }
                // To read what it imports would take longer than many a definition.
                None => self.changes_by([file]),
            };
            for change in changes {
                let is_early = || self.runs_at_once(path, begin);
                match change.when {
                    // Another file can also run without pytest.
                    When::Always | When::Maybe => behind.push(change.known(is_test(path.name()))),
                    When::Called if is_early() => behind.push(change),
                    When::Fixture if is_early() => {}
                    When::Called | When::Fixture => front.push(change),
                }
            }
        }
        [front, behind]
    }

    /// Every `conftest.py` that can have run before this file. For a module of a package it is the program that counts, but
    /// tests can have a package with modules of their own.
    fn settings_before(&self, path: &ProjectPath) -> Vec<ProjectPath> {
        let mut settings = self.settings(path);
        if self.is_inner(path) {
            let packages: Vec<_> = self.packages_around(path).collect();
            settings.retain(|file| packages.contains(&file.folder()));
        }
        settings
    }

    /// What a file has done to them when it comes to one of its imports or to its end, the last change first. What it
    /// imports does it as well.
    fn changes_at(&self, path: &ProjectPath, begin: Option<usize>) -> Vec<Change> {
        let own = self.changes(path);
        let Ok(tokens) = self.files.imports(path) else {
            return vec![];
        };
        // In the first column stands no function, which would run when the whole file has been read.
        let is_plain = begin.is_some_and(|begin| tokens.source().position(begin).column() == 1);
        let imports = tokens.imports().iter().filter_map(|import| {
            let at = tokens.range(import.all.start).start;
            let is_behind = is_plain && begin.is_some_and(|begin| at >= begin);
            // Hardly any leads to a file that does it, and to find out where one leads takes long.
            (!is_behind && self.can_lead_to_change(path, &tokens, import)).then_some(at)
        });
        let imports: Vec<_> = imports.collect();
        if own.is_empty() && imports.is_empty() {
            return vec![];
        }
        let Ok(tokens) = self.files.tokens(path) else {
            return vec![];
        };
        let now = begin.and_then(|begin| tokens.at(begin));
        let is_late = now.is_none_or(|now| !tokens.runs_at_once(now));
        let is_done = |place| search_path::is_done(&tokens, place, now);
        let own = own.iter();
        let own = own.filter_map(|change| Some(change.known(is_done(change.at)?)));
        let mut all: Vec<_> = own.collect();
        for import in imports.into_iter().filter_map(|at| tokens.import_from(at)) {
            let at = import.all.start;
            let is_early = tokens.runs_at_once(at);
            // Two functions can wait for each other.
            let can_ask = is_early || is_late && now.is_none_or(|now| at < now);
            let Some(is_sure) = is_done(at).filter(|_| can_ask) else {
                continue;
            };
            for lead in &*self.leads(path, &tokens, import) {
                let files = lead.files.iter();
                let files = files.flat_map(|file| self.with_packages(file));
                all.extend(self.changes_by(files).into_iter().map(|change| Change {
                    at,
                    when: if is_early { change.when } else { When::Called },
                    ..change.known(is_sure)
                }));
            }
        }
        all.sort_by_key(|change| Reverse(change.at));
        all
    }

    /// Does the program come to this import when it reads the file, and not later?
    fn runs_at_once(&self, path: &ProjectPath, begin: Option<usize>) -> bool {
        let tokens = self.files.tokens(path).ok().zip(begin);
        tokens.is_some_and(|(tokens, begin)| {
            let import = tokens.at(begin);
            import.is_some_and(|import| tokens.runs_at_once(import))
        })
    }

    /// Does a file change them that can be this module, or one of the names in it? As long as nobody has read the whole project
    /// this has to be quick: then only the files in the folders around a test or a program count.
    fn can_mean_change(
        &self,
        path: &ProjectPath,
        dots: usize,
        (module, names): &(Vec<&str>, Vec<&str>),
    ) -> bool {
        let is_known = self.files.changing.get().is_some();
        // Most modules are in none of these folders.
        let is_gone = || dots == 0 && !self.is_around(path, module[0]);
        if !is_known && self.is_inner(path) || is_gone() {
            return false;
        }
        let around = self.surroundings(path);
        let above = &around.above;
        let begins = match dots {
            0 => &above[..],
            dots => above.get(dots - 1..dots).unwrap_or_default(),
        };
        let folders = &self.files.folders;
        let is_beside = |there: &String| {
            let (folder, name) = there.rsplit_once('/').unwrap_or(("", there));
            let is_above = above.iter().any(|above| above.as_str() == folder);
            is_above && folders.listed(folder).has_file(name)
        };
        let does = |there: String| {
            let files = Some(&there).filter(|there| is_known || is_beside(there));
            let files = files.into_iter().flat_map(|there| self.files_of(there));
            let mut files = files.flat_map(|file| self.with_packages(&file));
            files.any(|file| !self.changes(&file).is_empty())
        };
        begins.iter().any(|begin| {
            let there = joined(begin, module);
            names.iter().any(|name| does(inside(&there, name))) || does(there)
        })
    }

    /// What files do to them as soon as somebody reads them. The last one comes first.
    fn changes_by(&self, files: impl IntoIterator<Item = ProjectPath>) -> Vec<Change> {
        let mut all = Vec::new();
        for file in files {
            let changes = self.changes(&file);
            let changes = changes.iter().rev();
            all.extend(changes.map(|change| change.known(change.when == When::Always)));
        }
        all
    }

    fn changes(&self, path: &ProjectPath) -> Rc<Vec<Change>> {
        if let Some(known) = self.changes.borrow().get(path) {
            return Rc::clone(known);
        }
        let changes = Rc::new(search_path::changes(self.files, path));
        let mut known = self.changes.borrow_mut();
        known.insert(path.clone(), Rc::clone(&changes));
        changes
    }

    /// The packages that a file lies in, from the inside to the outside.
    fn packages_around(&self, path: &ProjectPath) -> impl Iterator<Item = ProjectPath> {
        let above = iter::successors(Some(path.folder()), |folder| {
            (!folder.is_root()).then(|| folder.folder())
        });
        let folders = Rc::clone(&self.files.folders);
        above.take_while(move |folder| folders.module(folder, &[]) == Some(Module::Package))
    }

    /// Their files. Python reads them before this one.
    fn files_around(&self, path: &ProjectPath) -> Vec<ProjectPath> {
        let around = self.surroundings(path);
        let files = around.packages.get_or_init(|| {
            let packages = self.packages_around(path);
            let files = packages.flat_map(|folder| self.files_of(folder.as_str()));
            files.collect()
        });
        files.iter().filter(|file| *file != path).cloned().collect()
    }

    fn with_packages(&self, path: &ProjectPath) -> Vec<ProjectPath> {
        [vec![path.clone()], self.files_around(path)].concat()
    }

    /// The files that a file names for pytest as plugins.
    fn plugged(&self, path: &ProjectPath) -> Vec<ProjectPath> {
        let tokens = self.files.imports(path).ok();
        let leads = tokens.map(|tokens| self.plugins(path, &tokens));
        let leads = leads.iter().flat_map(|leads| leads.iter());
        leads.flat_map(|lead| lead.files.clone()).collect()
    }

    /// Is it a module of a package, and no test?
    fn is_inner(&self, path: &ProjectPath) -> bool {
        self.packages_around(path).next().is_some() && !is_test(path.name())
    }

    /// Do the settings of pytest or tox name this folder for a file?
    pub fn is_set(&self, path: &ProjectPath, folder: &str) -> bool {
        let settings = self.settings_for(path).into_iter();
        let mut folders = settings.filter_map(|change| change.folder);
        folders.any(|known| known.as_str() == folder)
    }

    /// Does any file change the folders in which Python looks for what this one names?
    pub fn is_moved(&self, path: &ProjectPath) -> bool {
        let is_so = |changes: &Vec<Change>| !changes.is_empty();
        self.can_be_changed(path) && self.changes_before(path, None).iter().any(is_so)
    }

    /// The sources of the package in this folder, also when it is not installed. Nothing when they are the folder itself.
    fn sources_of(&self, folder: &ProjectPath) -> Vec<ProjectPath> {
        let known = self.sources().of.get(folder);
        let mut known = known.cloned().unwrap_or_default();
        // The settings of `ty` can name others than those from which it gets installed.
        let is_complete = known.iter().any(|source| !self.is_named(source));
        let is_flat = self.seen.0.contains(folder) && !folder.is_root() && !self.is_named(folder);
        if is_complete || is_flat || !self.files.folders.has_settings(folder, &PACKAGE) {
            return known;
        }
        let sources = layout(self.files, folder).into_iter();
        let sources: Vec<_> = sources
            .filter(|source| source != folder && !known.contains(source))
            .collect();
        known.extend(sources);
        known
    }

    fn sources(&self) -> &Sources {
        self.sources.get_or_init(|| {
            let mut of = HashMap::<_, Vec<_>>::default();
            let folders = &self.files.folders;
            for source in &self.seen.0 {
                let above = iter::successors(Some(source.clone()), |folder| Some(folder.folder()));
                let mut above = above
                    .filter(|folder| folder.is_root() || folders.has_settings(folder, &PACKAGE));
                let home = match self.roots.contains(source) {
                    true => Some(self.folder.clone()),
                    false => above.next(),
                };
                if let Some(home) = home.filter(|home| home != source) {
                    of.entry(home).or_default().push(source.clone());
                }
            }
            let all = of.values().flatten().cloned().collect();
            Sources { of, all }
        })
    }

    fn files_of(&self, module: &str) -> Vec<ProjectPath> {
        self.files.folders.files_of(module)
    }

    /// Has a module every one of these names, when there are any?
    fn has_all(&self, there: &str, names: &[&str]) -> bool {
        let mut each = names.iter();
        !names.is_empty() && each.all(|name| self.has(there, &[], &[name], false))
    }

    /// Has a module what an import takes from it? The `__init__.py` in `tests/shop` is not meant by
    /// `from shop import Cart`.
    fn has(&self, there: &str, module: &[&str], names: &[&str], star: bool) -> bool {
        let folders = &self.files.folders;
        let folder = ProjectPath::new(there).expect("a path in the project");
        let is_module = |name: &&str| folders.module(&folder, &[name]).is_some();
        if names.iter().any(is_module) {
            return true;
        }
        let files = self.files_of(there);
        let mut tokens = files.iter().filter_map(|path| self.files.tokens(path).ok());
        tokens.any(|tokens| {
            if names.is_empty() && !star {
                return module.len() > 1 || tokens.len() > 0;
            }
            star || tokens.imports().iter().any(|import| import.star)
                || (0..tokens.len()).any(|token| names.contains(&tokens.text(token)))
        })
    }
}

#[cfg(test)]
mod tests {
    use oma_code_core::testing::Project;

    use super::*;
    use crate::environment::{Environments, Group, Order};
    use crate::testing::{self, path};
    use crate::ty::Seen;
    use crate::walk::About;

    /// What has to be known about each of these files when `ty` has followed all imports of the project: the folders that
    /// come first, and why something is unsure.
    fn needs(project: &Project, step: Step, files: &[&str]) -> Vec<String> {
        needs_when(false, project, step, files)
    }

    /// The same, also when the files of the project are listed.
    fn needs_when(is_listed: bool, project: &Project, step: Step, files: &[&str]) -> Vec<String> {
        let context = project.context();
        let read = Files::new(&context);
        let about = About {
            fixtures: true,
            ..About::default()
        };
        let environments = Environments::with(&read, |_| None).about(about, HashSet::default());
        let paths: Vec<_> = files.iter().map(|file| path(file)).collect();
        let used: HashSet<_> = read.all().unwrap().into_iter().collect();
        let mut all = vec![String::new(); files.len()];
        let root = ProjectPath::root();
        // No question knows the files already when it follows their imports.
        let views = [Files::new(&context), Files::new(&context)];
        if is_listed {
            let changing = |view: &Files| {
                let all = read.all().unwrap().into_iter();
                Changing::new(all.filter(|file| view.is_changing(file)))
            };
            views.iter().for_each(|view| {
                view.changing.get_or_init(|| changing(view));
            });
        }
        let groups = |view| {
            environments
                .groups(view, &paths, &root, (step, Order::Own))
                .unwrap()
        };
        let check = |group: &Group| {
            let asked = group.numbers.iter().map(|number| paths[*number].clone());
            let seen = Seen {
                asked: asked.collect(),
                used: used.clone(),
                ..Seen::default()
            };
            environments.check(group, seen).unsure
        };
        for group in groups(&views[0]) {
            check(&group);
        }
        // Now it is known what `ty` uses.
        for group in groups(&views[1]) {
            let unsure = check(&group);
            let first = group.modules.first.iter();
            let first = first.map(|folder| context.root().relative(folder).unwrap().to_string());
            let first: Vec<_> = first.collect();
            for number in group.numbers {
                let unsure = unsure.get(&paths[number]).into_iter().flatten();
                let unsure = unsure.map(|(_, (_, why))| why.clone());
                let needs: Vec<_> = first.iter().cloned().chain(unsure).collect();
                all[number] = needs.join("; ");
            }
        }
        all
    }

    /// Each file comes with what has to be known about it. Nothing is said about the others. It makes no difference whether
    /// the files of the project are listed.
    fn check(step: Step, environment: &[(&str, &str)], files: &[(&str, &str, Option<&str>)]) {
        for is_listed in [false, true] {
            check_when(is_listed, step, environment, files);
        }
    }

    fn check_when(
        is_listed: bool,
        step: Step,
        environment: &[(&str, &str)],
        files: &[(&str, &str, Option<&str>)],
    ) {
        let texts: Vec<_> = files.iter().map(|(file, text, _)| (*file, *text)).collect();
        let project = Project::new(&texts);
        for (file, text) in environment {
            testing::environment(&project, ".venv", file, text);
        }
        let asked = files
            .iter()
            .filter_map(|(file, _, needed)| Some((*file, (*needed)?)));
        let (asked, needed): (Vec<_>, Vec<_>) = asked.unzip();
        let found = needs_when(is_listed, &project, step, &asked);
        for ((file, needed), found) in asked.iter().zip(needed).zip(found) {
            assert_eq!(found, needed, "{file}, listed: {is_listed}");
        }
    }

    /// Installs folders of the project as links.
    fn link(project: &Project, folders: &[&str]) {
        let root = project.root().path();
        let links = folders.iter().map(|folder| root.join(folder));
        let links: Vec<_> = links.map(|link| link.display().to_string()).collect();
        testing::environment(project, ".venv", "links.pth", &links.join("\n"));
    }

    const MAKE: &str = "def make(): ...\n";
    /// Others with the name of the package belong to it.
    const SHARED: &str = "__path__ = __import__('pkgutil').extend_path(__path__, __name__)\n";
    const PROJECT: &str = "[project]\n";

    #[test]
    fn packages_with_equal_tests() {
        let near = Some("packages/my-lib");
        check(
            Step::Hidden,
            &[],
            &[
                ("tests/__init__.py", "", None),
                ("tests/utils.py", MAKE, None),
                (
                    "tests/a.py",
                    "from tests.utils import make\nfrom .utils import make\n",
                    Some(""),
                ),
                ("packages/my-lib/pyproject.toml", PROJECT, None),
                ("packages/my-lib/src/lib/__init__.py", "", None),
                ("packages/my-lib/tests/__init__.py", "", None),
                ("packages/my-lib/tests/utils.py", MAKE, None),
                (
                    "packages/my-lib/tests/a.py",
                    "from tests.utils import make\n",
                    near,
                ),
                (
                    "packages/my-lib/tests/b.py",
                    "from .utils import make\n",
                    near,
                ),
                (
                    "packages/my-lib/tests/c.py",
                    "import os, lib\nfrom lib import x\n",
                    Some(""),
                ),
                ("packages/my-lib/tests/d.py", "import tests.utils\n", near),
                // These get it from another module.
                ("packages/my-lib/tests/e.py", "from .b import make\n", near),
                (
                    "packages/my-lib/tests/f.py",
                    "from tests import a, c\n",
                    near,
                ),
                (
                    "packages/my-lib/tests/g.py",
                    "from tests.c import x\n",
                    Some(""),
                ),
                // And this one from the tests beside the library.
                (
                    "packages/my-lib/src/lib/a.py",
                    "from tests.a import make\n",
                    near,
                ),
                ("packages/plain/tests/__init__.py", "", None),
                ("packages/plain/tests/utils.py", MAKE, None),
                (
                    "packages/plain/tests/a.py",
                    "from tests.utils import make\n",
                    Some("packages/plain"),
                ),
                // This is `packages.plain.tests.utils` for `ty`.
                (
                    "packages/plain/tests/b.py",
                    "from .utils import make\n",
                    Some(""),
                ),
            ],
        );
    }

    /// The settings of a package say where its modules lie, also when only others are installed. The folder `core` in
    /// between is no package, but nobody starts a program there.
    #[test]
    fn sources_that_are_not_installed() {
        let use_ = "import shop\n";
        let named = "[project]\n[tool.setuptools.packages.find]\nwhere = ['code']\n";
        let project = Project::new(&[
            ("other/pyproject.toml", PROJECT),
            ("other/src/other/__init__.py", ""),
            ("my-app/pyproject.toml", PROJECT),
            ("my-app/src/shop/__init__.py", MAKE),
            ("my-app/src/core/shop/__init__.py", use_),
            ("my-lib/pyproject.toml", named),
            ("my-lib/code/shop.py", MAKE),
            ("my-lib/code/core/shop/__init__.py", use_),
        ]);
        let other = project.root().path().join("other").join("src");
        let link = other.display().to_string();
        testing::environment(&project, ".venv", "links.pth", &link);
        let files = [
            "my-app/src/core/shop/__init__.py",
            "my-lib/code/core/shop/__init__.py",
        ];
        let found = needs(&project, Step::Hidden, &files);
        assert_eq!(found, ["my-app/src", "my-lib/code"]);
        // The package hides the plain folder beside its sources, although `ty` does not see it.
        project.write("my-app/shop/tools.py", MAKE);
        project.write("my-app/src/shop/a.py", "import shop.tools\n");
        let found = needs(&project, Step::Hidden, &["my-app/src/shop/a.py"]);
        let why = "`shop.tools` can be my-app/shop/tools.py or my-app/src/shop/__init__.py here";
        assert_eq!(found, [why]);
    }

    /// The folder with the tests is installed together with the package. Pytest begins at the first folder that is no package,
    /// and somebody who imports the module begins in `lib`.
    #[test]
    fn tests_in_the_sources() {
        let use_ = "from utils import make\n";
        let project = Project::new(&[
            ("utils.py", MAKE),
            ("lib/data.py", MAKE),
            ("lib/tests/utils.py", MAKE),
            ("lib/tests/data.py", MAKE),
            ("lib/tests/a.py", use_),
            ("lib/tests/unit/__init__.py", ""),
            ("lib/tests/unit/a.py", use_),
            ("lib/tests/unit/b.py", "from data import make\n"),
            // This one wants the other one itself.
            ("tools.py", MAKE),
            ("lib/tests/tools.py", "from tools import make\n"),
            ("lib/tests/unit/c.py", "import tools\n"),
        ]);
        link(&project, &["lib"]);
        for (file, why) in [
            (
                "lib/tests/a.py",
                "`utils` can be lib/tests/utils.py or utils.py here",
            ),
            (
                "lib/tests/unit/a.py",
                "`utils` can be utils.py or lib/tests/utils.py here",
            ),
            ("lib/tests/unit/b.py", ""),
            ("lib/tests/unit/c.py", ""),
        ] {
            let found = needs(&project, Step::Hidden, &[file]);
            assert_eq!(found, [why], "{file}");
        }
    }

    /// `ty` takes what has the same name elsewhere for what is not there.
    #[test]
    fn a_module_that_is_missing_near_the_file() {
        let settings = "[project]\n[tool.ty.environment]\nextra-paths = ['two']\n";
        let elsewhere = |file, name| {
            format!("`ty` takes two/tests/{file} for `{name}`, but that lies elsewhere here")
        };
        check(
            Step::Hidden,
            &[],
            &[
                ("pyproject.toml", settings, None),
                ("two/tests/__init__.py", MAKE, None),
                ("two/tests/utils.py", MAKE, None),
                ("tests/cart.py", MAKE, None),
                (
                    "tests/a.py",
                    "from .utils import make\n",
                    Some(&elsewhere("utils.py", ".utils")),
                ),
                (
                    "tests/b.py",
                    "from . import make\n",
                    Some(&elsewhere("__init__.py", ".")),
                ),
                ("tests/c.py", "from .gone import make\n", Some("")),
                ("two/tests/d.py", "from .gone import make\n", Some("")),
            ],
        );
    }

    /// The folder that comes first gives the file another name, and with that `ty` finds what lies in the root.
    #[test]
    fn a_module_that_is_only_found_behind_another_folder() {
        let use_ = |other| format!("from tests.utils import make\n{other}\n");
        let found = |name| {
            format!("one; `ty` takes tests/gone.py for `{name}`, but that lies elsewhere here")
        };
        let own = [
            use_("from .gone import make as a"),
            use_("from . import gone"),
        ];
        check(
            Step::Hidden,
            &[],
            &[
                ("tests/utils.py", MAKE, None),
                ("tests/gone.py", MAKE, None),
                ("one/pyproject.toml", PROJECT, None),
                ("one/tests/utils.py", MAKE, None),
                ("one/tests/a.py", &own[0], Some(&found(".gone"))),
                ("one/tests/b.py", &own[1], Some(&found(".gone"))),
            ],
        );
    }

    /// Some packages install their tests as well.
    #[test]
    fn a_plain_folder_with_the_name_of_an_installed_package() {
        let use_ = "from .utils import make\n";
        check(
            Step::Real,
            &[("tests/__init__.py", MAKE), ("tests/utils.py", MAKE)],
            &[
                ("tests/utils.py", MAKE, None),
                (
                    "tests/a.py",
                    use_,
                    Some("`.utils` can be tests/utils.py or an installed package here"),
                ),
                (
                    "tests/b.py",
                    "from . import make\n",
                    Some("`ty` takes an installed package for `.`, but that lies elsewhere here"),
                ),
                ("tests/c.py", "from .gone import make\n", Some("")),
            ],
        );
    }

    /// For the types of these modules `ty` takes the stubs, and the files themselves keep their names.
    #[test]
    fn stubs_in_another_folder() {
        let settings = "[project]\n[tool.ty.environment]\nextra-paths = ['stubs']\n";
        check(
            Step::Hidden,
            &[],
            &[
                ("pyproject.toml", settings, None),
                ("shop/__init__.py", "", None),
                ("shop/cart.py", "from .tools import make\n", Some("")),
                ("shop/tools.py", MAKE, None),
                (
                    "shop/page.py",
                    "from .gone import make\n",
                    Some(
                        "`ty` takes stubs/shop/gone.pyi for `.gone`, but that lies elsewhere here",
                    ),
                ),
                ("stubs/shop/cart.pyi", MAKE, None),
                ("stubs/shop/page.pyi", MAKE, None),
                ("stubs/shop/gone.pyi", MAKE, None),
            ],
        );
    }

    /// A name with dots counts from the name of the file, and `ty` only knows that when it leads back to the file.
    #[test]
    fn a_file_without_a_name() {
        let use_ = "from .cart import make\n";
        let lost = "`ty` does not find lib/src/core/cart.py for `.cart` here";
        check(
            Step::Hidden,
            &[],
            &[
                ("lib/pyproject.toml", PROJECT, None),
                ("lib/src/core/cart.py", MAKE, None),
                ("lib/src/core/a.py", use_, Some("")),
                ("lib/src/core/not-a-name.py", use_, Some(lost)),
                // The package hides the file.
                ("lib/src/core/shop.py", use_, Some(lost)),
                (
                    "lib/src/core/shop/__init__.py",
                    "from ..cart import make\n",
                    Some(""),
                ),
                // So does a module of Python, as long as nothing comes before it.
                ("my-app/pyproject.toml", PROJECT, None),
                ("my-app/email/cart.py", MAKE, None),
                ("my-app/email/__init__.py", use_, Some("my-app")),
                ("my-app/email/a.py", use_, Some("")),
            ],
        );
    }

    /// A repository inside of another one can have the name of its package, and the package can be installed as well. That one
    /// hides the folder, so the names of the modules in it count from there.
    #[test]
    fn a_folder_with_the_name_of_its_package() {
        let use_ = "from .lib import make\nfrom ..cart import make as other\n";
        check(
            Step::Real,
            &[("shop/__init__.py", ""), ("shop/cart.py", MAKE)],
            &[
                ("shop/setup.py", "", None),
                ("shop/shop/__init__.py", "", None),
                ("shop/shop/cart.py", MAKE, None),
                ("shop/shop/test/__init__.py", "", None),
                ("shop/shop/test/lib.py", MAKE, None),
                ("shop/shop/test/a.py", use_, Some("shop")),
            ],
        );
    }

    /// Behind the links `ty` finds the `json` of Python, and only takes the name for the file when it does not know where
    /// Python lies. Nobody can tell from here.
    #[test]
    fn a_file_with_a_name_from_python() {
        let project = Project::new(&[
            ("my-lib/pyproject.toml", PROJECT),
            ("my-lib/src/cart.py", MAKE),
            ("my-lib/src/json/more.py", MAKE),
            ("my-lib/src/json/__init__.py", "from ..cart import make\n"),
            ("my-lib/src/json/a.py", "from .more import make\n"),
        ]);
        link(&project, &["my-lib/src"]);
        let files = ["my-lib/src/json/__init__.py", "my-lib/src/json/a.py"];
        assert_eq!(needs(&project, Step::Hidden, &files), ["my-lib", ""]);
    }

    #[test]
    fn where_a_program_can_start() {
        let folder = path("lib");
        let imports = Taken::Names {
            alone: ["json".to_owned()].into_iter().collect(),
            whole: ["cart".to_owned()].into_iter().collect(),
        };
        for (file, started, part) in [
            ("lib/json/load.py", true, true),
            ("lib/cart.py", false, true),
            ("lib/run.py", false, false),
        ] {
            let file = path(file);
            assert_eq!(imports.is_started(&folder, &file), started);
            assert_eq!(imports.is_part(&folder, &file), part);
            assert!(Taken::Begin.is_started(&folder, &file));
            assert!(!Taken::Begin.is_part(&folder, &file));
        }
    }

    /// Nobody starts a program in a plain folder whose files import each other as parts of a package. So nothing there hides a
    /// module of Python, except for a file that lies there itself and that nobody imports.
    #[test]
    fn a_plain_folder_that_is_a_package() {
        let whole = "from shop.errors import Lost\n";
        let why = "`warnings` can be a module of Python or lib/shop/warnings.py here; \
                   `typing` can be a module of Python or lib/shop/typing.py here";
        for (import, other, needed) in [
            (whole, "more.py", ""),
            ("from shop import errors\n", "more.py", ""),
            ("import shop.errors\n", "more.py", ""),
            ("from ..errors import Lost\n", "more.py", ""),
            ("from .. import errors\n", "more.py", ""),
            ("", "more.py", why),
            // The folder has no such module, so another one is meant.
            ("from shop.others import Lost\n", "more.py", why),
            // A program starts there, or pytest does.
            ("from errors import Lost\n", "more.py", why),
            (whole, "test_more.py", why),
        ] {
            let text = format!("import warnings\nfrom typing import Any\n{import}");
            let other = format!("lib/shop/graph/{other}");
            check(
                Step::Hidden,
                &[],
                &[
                    ("lib/pyproject.toml", PROJECT, None),
                    ("lib/shop/errors.py", "class Lost: ...\n", None),
                    ("lib/shop/typing.py", "Any = 1\n", None),
                    ("lib/shop/warnings.py", "one = 1\n", None),
                    ("lib/shop/graph/__init__.py", "", None),
                    ("lib/shop/graph/state.py", &text, Some(needed)),
                    (&other, "", None),
                ],
            );
        }
        // These lie in the folder itself, and one of them is imported.
        let imports = "import warnings\nfrom typing import Any\n";
        check(
            Step::Hidden,
            &[],
            &[
                ("lib/pyproject.toml", PROJECT, None),
                ("lib/shop/errors.py", imports, Some("")),
                ("lib/shop/run.py", &format!("{imports}{whole}"), Some(why)),
                ("lib/shop/typing.py", "Any = 1\n", None),
                ("lib/shop/warnings.py", "one = 1\n", None),
            ],
        );
    }

    /// A root with an `__init__.py` and a test must not loop while looking for a plain folder above it, and a folder
    /// prefix must not match a sibling folder whose name starts with it.
    #[test]
    fn a_test_when_the_root_is_a_package() {
        check(
            Step::Hidden,
            &[],
            &[
                ("__init__.py", "", None),
                ("typing.py", "Any = 1\n", None),
                (
                    "test_a.py",
                    "from typing import Any\nfrom ..... import x\n",
                    Some("`typing` can be a module of Python or typing.py here"),
                ),
            ],
        );
        let shop = ProjectPath::new("shop").unwrap();
        let sibling = ProjectPath::new("shop_extra/a.py").unwrap();
        let inside = ProjectPath::new("shop/a.py").unwrap();
        assert_eq!(below(&shop, &sibling), None);
        assert_eq!(below(&shop, &inside), Some("a.py"));
    }

    /// The folder `tests` is no package here, and has a folder with the name of the package that is tested.
    #[test]
    fn only_a_module_that_has_the_name_is_meant() {
        check(
            Step::Hidden,
            &[],
            &[
                ("src/shop/__init__.py", "from .cart import Cart\n", None),
                ("src/shop/cart.py", "class Cart: ...\n", None),
                ("tests/shop/__init__.py", "", None),
                ("tests/shop/data.py", "one = 1\n", None),
                (
                    "tests/shop/a.py",
                    "import shop\nfrom shop import Cart\nfrom shop.cart import *\n",
                    Some(""),
                ),
                // When the package has no such module, `ty` looks near the file by itself.
                ("tests/shop/b.py", "from shop.data import one\n", Some("")),
                ("tests/shop/c.py", "from shop import data\n", Some("tests")),
                ("tests/shop/d.py", "import shop.data\n", Some("")),
            ],
        );
    }

    #[test]
    fn folders_without_any_settings() {
        check(
            Step::Hidden,
            &[],
            &[
                ("tool-a/shop/__init__.py", "", None),
                ("tool-a/shop/one.py", MAKE, None),
                // Without a `pyproject.toml` nothing says where the names of the packages begin.
                (
                    "tool-a/shop/two.py",
                    "from .one import make\n",
                    Some("tool-a"),
                ),
                (
                    "tool-a/shop/inner/three.py",
                    "from ..one import make\nfrom ....one import make\n",
                    Some("tool-a"),
                ),
                // A keyword is in the name of no module.
                (
                    "tool-a/shop/in/three.py",
                    "from ..one import make\n",
                    Some("`ty` does not find tool-a/shop/one.py for `..one` here"),
                ),
                (
                    "tool-a/four.py",
                    "import shop.one\nfrom shop import one\n",
                    Some(""),
                ),
                ("tool-b/shop/one.py", MAKE, None),
            ],
        );
    }

    /// Nobody looks above the file once a folder with this name is found, though it has nothing.
    #[test]
    fn a_plain_folder_in_front() {
        check(
            Step::Hidden,
            &[],
            &[
                ("tests/other.py", "", None),
                ("app/tests/__init__.py", MAKE, None),
                ("app/tests/one.py", MAKE, None),
                ("app/tests/a.py", "from tests import make\n", Some("app")),
                ("app/tests/b.py", "from tests.one import make\n", Some("")),
            ],
        );
    }

    /// Whoever puts a folder in front decides which of two modules an import means.
    #[test]
    fn a_folder_that_a_file_puts_in_front() {
        let files = [("stock.py", MAKE, None), ("app/stock.py", MAKE, None)];
        let app = Some("app");
        let own = Some("");
        let open = Some("`stock` can be app/stock.py or stock.py here");
        let both = Some("app; `stock` can be stock.py or app/stock.py here");
        for (text, needed) in [
            ("PUT\nUSE\n", app),
            ("USE\nPUT\n", own),
            ("sys.path.append('app')\nUSE\n", own),
            ("sys.path.append(far)\nUSE\n", own),
            ("sys.path.insert(1, 'app')\nUSE\n", open),
            // Somebody has to come there, or to call the function.
            ("if far:\n    PUT\nUSE\n", open),
            ("if far:\n    PUT\n    USE\n", app),
            ("if far: PUT\nUSE\n", open),
            ("def put():\n    PUT\nput()\nUSE\n", open),
            ("USE\ndef put():\n    PUT\n", own),
            // A function runs when the file has been read.
            ("def test_a():\n    PUT\n    USE\n", app),
            ("def test_a():\n    USE\n    PUT\n", own),
            ("def test_a():\n    USE\nPUT\n", app),
            ("def test_a():\n    USE\nif far:\n    PUT\n", open),
            ("def test_a():\n    USE\ndef test_b():\n    PUT\n", open),
            // The last one comes first.
            ("sys.path.insert(0, far)\nPUT\nUSE\n", app),
            ("PUT\nsys.path.insert(0, '')\nUSE\n", own),
            // Python reads a module only once.
            ("USE\nPUT\nUSE\n", own),
            ("import stock\nPUT\ndef test_a():\n    USE\n", own),
            ("PUT\nUSE\nsys.path.insert(0, far)\nUSE\n", app),
            ("if far:\n    USE\nPUT\nUSE\n", both),
        ] {
            let text = text
                .replace("PUT", "sys.path.insert(0, 'app')")
                .replace("USE", "from stock import make");
            check(
                Step::Hidden,
                &[],
                &[&files[..], &[("a.py", &text, needed)]].concat(),
            );
        }
        // Nobody knows which one it is, and the project has a second one.
        let other = Some("`stock` can be stock.py or app/stock.py here");
        for (text, needed) in [
            ("sys.path.insert(0, far)\nfrom stock import make\n", other),
            ("sys.path = ['app']\nfrom stock import make\n", other),
            (
                "sys.path.insert(0, 'app')\nsys.path.pop(0)\nfrom stock import make\n",
                open,
            ),
        ] {
            let test = ("a.py", text, needed);
            check(Step::Hidden, &[], &[&files[..], &[test]].concat());
            check(Step::Hidden, &[], &[files[0], ("a.py", text, own)]);
        }
        // At the end the first one comes first.
        let files = [("app/stock.py", MAKE, None), ("lib/stock.py", MAKE, None)];
        let (app, lib) = (Some("app"), Some("lib"));
        let open = Some("`stock` can be app/stock.py or lib/stock.py here");
        let other = Some("`stock` can be lib/stock.py or app/stock.py here");
        for (text, needed) in [
            ("APP\nLIB\nUSE\n", app),
            ("LIB\nAPP\nUSE\n", lib),
            ("sys.path.insert(0, 'app')\nLIB\nUSE\n", app),
            ("LIB\nsys.path.insert(0, 'app')\nUSE\n", app),
            // Nobody knows whether the first one is there, or which one it is.
            ("if far:\n    APP\nLIB\nUSE\n", open),
            ("LIB\nif far:\n    APP\nUSE\n", lib),
            ("sys.path.append(far)\nLIB\nUSE\n", other),
            ("LIB\nsys.path.append(far)\nUSE\n", lib),
            // A function can have run before, wherever it stands.
            ("def put():\n    APP\nput()\nLIB\nUSE\n", open),
            (
                "def test_a():\n    LIB\n    USE\ndef put():\n    APP\n",
                open,
            ),
        ] {
            let text = text
                .replace("APP", "sys.path.append('app')")
                .replace("LIB", "sys.path.append('lib')")
                .replace("USE", "from stock import make");
            check(
                Step::Hidden,
                &[],
                &[&files[..], &[("a.py", &text, needed)]].concat(),
            );
        }
        // Pytest reads the settings before the test.
        let settings = "import sys\nsys.path.append('app')\n";
        let test = "import sys\nsys.path.append('lib')\nfrom stock import make\n";
        for (file, needed) in [("tests/test_a.py", app), ("tests/tool.py", open)] {
            let settings = ("tests/conftest.py", settings, None);
            let all = [settings, (file, test, needed)];
            check(Step::Hidden, &[], &[&files[..], &all].concat());
        }
    }

    /// Such a call is as good as an import.
    #[test]
    fn a_module_that_a_call_gets_by_its_name() {
        let files = [("stock.py", MAKE, None), ("app/stock.py", MAKE, None)];
        let (app, own) = (Some("app"), Some(""));
        for (text, needed) in [
            ("PUT\nstock = importlib.import_module('stock')\n", app),
            ("PUT\npytest.importorskip('stock', reason='far')\n", app),
            ("PUT\nprint(__import__('stock').make)\n", app),
            ("importlib.import_module('stock')\nPUT\n", own),
            (
                "if far: PUT\nstock = import_module('stock')\n",
                Some("`stock` can be app/stock.py or stock.py here"),
            ),
            // It can also get a name for the text.
            ("NAME = 'stock'\nPUT\nimport_module(NAME)\n", app),
            ("NAME: str = 'stock'\nPUT\nimport_module(NAME)\n", app),
            // The function or its argument can have a name.
            (
                "from importlib import import_module as load\nPUT\nload('stock')\n",
                app,
            ),
            ("PUT\nload = importlib.import_module\nload('stock')\n", app),
            ("PUT\nimport_module(package=None, name='stock')\n", app),
            (
                "PUT\npytest.importorskip(reason='far', modname='stock')\n",
                app,
            ),
            // The text can come in pieces.
            ("PUT\nimport_module('st' 'ock')\n", app),
            ("PUT\nimport_module('st' + 'ock')\n", app),
            ("NAME = 'st' + 'ock'\nPUT\nimport_module(NAME)\n", app),
            ("NAME = 'st'\nPUT\nimport_module(f'{NAME}ock')\n", app),
            // It can be one of several.
            ("PUT\nimport_module('stock' if sys else 'far')\n", app),
            ("PUT\nimport_module('far' if sys else 'stock')\n", app),
            (
                "NAME, FAR = 'stock', 'far'\nPUT\nimport_module(NAME)\n",
                app,
            ),
            (
                "for name in names:\n    PUT\n    import_module(name)\n",
                own,
            ),
            // Nobody imports these.
            ("PUT\nload('stock')\n", own),
            ("PUT\nload = import_module(name)\n", own),
            ("PUT\ndef import_module(name): ...\n", own),
            ("PUT\nimport_module('stock-one')\n", own),
            ("PUT\nimport_module('far', 'stock')\n", own),
            ("PUT\n'import_module(\"stock\")'\n", own),
        ] {
            let text = text.replace("PUT", "sys.path.insert(0, 'app')");
            let file = ("a.py", &*text, needed);
            check(Step::Hidden, &[], &[&files[..], &[file]].concat());
        }
    }

    /// Where the settings of pytest and tox stand, and in which form.
    #[test]
    fn a_folder_that_the_settings_of_the_tests_name() {
        let (app, own) = (Some("app"), Some(""));
        let open = Some("`stock` can be app/stock.py or stock.py here");
        for (file, settings, needed) in [
            ("pytest.toml", "[pytest]\npythonpath = ['app']\n", app),
            (".pytest.toml", "[pytest]\npythonpath = ['app']\n", app),
            ("pytest.ini", "[pytest]\npythonpath = app\n", app),
            (".pytest.ini", "[pytest]\npythonpath: ./app lib\n", app),
            (
                "pyproject.toml",
                "[tool.pytest]\npythonpath = ['app']\n",
                app,
            ),
            ("tox.ini", "[tox]\n[pytest]\npythonpath = app\n", app),
            ("setup.cfg", "[tool:pytest]\npython_paths = 'app'\n", app),
            (
                "pyproject.toml",
                "[tool.pytest.ini_options]\npythonpath = 'app lib'\n",
                app,
            ),
            (
                "pytest.ini",
                "[pytest]\npythonpath =\n    # far\n    app\n    lib\n",
                app,
            ),
            // Not for pytest, or not its folders.
            ("setup.cfg", "[pytest]\npythonpath = app\n", own),
            ("pyproject.toml", "[tool.ruff]\npythonpath = ['app']\n", own),
            ("pytest.ini", "[pytest]\n[far]\npythonpath = app\n", own),
            ("pytest.ini", "[pytest]\npythonpath =\naddopts = app\n", own),
            ("pytest.ini", "[pytest]\n# pythonpath = app\n", own),
            // Tox starts the tests in this way. Somebody else can do it without.
            (
                "tox.ini",
                "[testenv]\nsetenv =\n    PYTHONPATH = {toxinidir}{/}app:lib\n",
                open,
            ),
            (
                "tox.ini",
                "[testenv]\nset_env = PYTHONPATH={env:PYTHONPATH:}{:}{tox_root}/app\n",
                open,
            ),
            (
                "pyproject.toml",
                "[tool.tox.env.test]\nset_env = { PYTHONPATH = \"app\" }\n",
                open,
            ),
            ("tox.ini", "[testenv]\npassenv = PYTHONPATH\n    app\n", own),
            ("tox.ini", "[testenv]\n# PYTHONPATH = app\n", own),
        ] {
            let files = [
                (file, settings, None),
                ("stock.py", MAKE, None),
                ("app/stock.py", MAKE, None),
                ("tests/test_a.py", "from stock import make\n", needed),
            ];
            check(Step::Hidden, &[], &files);
        }
    }

    /// Pytest puts them in front of the installed packages, but behind the folders of the tests.
    #[test]
    fn the_place_of_the_folders_that_pytest_gets() {
        let use_ = "from stock import make\n";
        let settings = |text| ("pytest.ini", text, None);
        let app_lib = settings("[pytest]\npythonpath = app lib\n");
        let lib_app = settings("[pytest]\npythonpath = lib app\n");
        let files = [("app/stock.py", MAKE, None), ("lib/stock.py", MAKE, None)];
        let (app, lib) = (Some("app"), Some("lib"));
        let installed = [("stock.py", MAKE)];
        for environment in [&[][..], &installed] {
            for (settings, needed) in [(app_lib, app), (lib_app, lib)] {
                let test = ("tests/test_a.py", use_, needed);
                let files = [files[0], files[1], settings, test];
                check(Step::Real, environment, &files);
            }
        }
        let put = "import sys\nsys.path.insert(0, 'lib')\n";
        let append = "import sys\nsys.path.append('lib')\nfrom stock import make\n";
        let own = ("tests/stock.py", MAKE, None);
        let root = ("stock.py", MAKE, None);
        for (others, needed) in [
            // `ty` finds it there by itself.
            (&[own][..], Some("")),
            // The root comes first because of its `conftest.py`.
            (&[root], app),
            (&[root, ("conftest.py", "", None)], Some("")),
            (&[("tests/conftest.py", put, None)], lib),
        ] {
            let test = ("tests/test_a.py", use_, needed);
            let files = [files[0], files[1], app_lib, test];
            check(Step::Hidden, &[], &[&files[..], others].concat());
        }
        let test = ("tests/test_a.py", append, app);
        check(Step::Hidden, &[], &[files[0], files[1], app_lib, test]);
        // Nobody knows whether pytest starts the other files. The root is the folder of the first one.
        let open = Some("`stock` can be app/stock.py or stock.py here");
        let only = ("app/only.py", MAKE, None);
        for (file, text, needed) in [
            ("tool.py", use_, Some("")),
            ("tests/tool.py", use_, open),
            ("tests/tool.py", "from only import make\n", app),
        ] {
            let files = [files[0], root, only, app_lib, (file, text, needed)];
            check(Step::Hidden, &[], &files);
        }
        // The place of the caller decides which settings count.
        let near = ("tests/pytest.ini", "[pytest]\n", None);
        let test = ("tests/test_a.py", use_, open);
        check(Step::Hidden, &[], &[files[0], root, app_lib, near, test]);
        // These tests begin beside the sources, and nobody has installed those.
        let project = ("pyproject.toml", PROJECT, None);
        let source = ("src/stock.py", MAKE, None);
        let open = Some("`stock` can be app/stock.py or src/stock.py here");
        for (file, needed) in [("src/tests/test_a.py", open), ("tests/test_a.py", app)] {
            let files = [files[0], source, project, app_lib, (file, use_, needed)];
            check(Step::Hidden, &[], &files);
        }
    }

    /// Pytest puts the folder of a test in front of all others only in its usual import mode.
    #[test]
    fn a_test_whose_folder_does_not_come_first() {
        let test = ("tests/test_a.py", "from stock import make\n");
        let [root, app, own] =
            ["stock.py", "app/stock.py", "tests/stock.py"].map(|file| (file, MAKE, None));
        let conftest = ("conftest.py", "", None);
        let is_first = |file, settings, others: &[_], needed| {
            let test = (test.0, test.1, Some(needed));
            let files = [others, &[(file, settings, None), test]].concat();
            check(Step::Hidden, &[], &files);
        };
        for (file, settings, needed) in [
            (
                "pytest.ini",
                "[pytest]\npythonpath = app\naddopts = --import-mode=importlib\n",
                "app",
            ),
            (
                ".pytest.ini",
                "[pytest]\naddopts = -q --import-mode append\npythonpath = app\n",
                "app",
            ),
            (
                "tox.ini",
                "[pytest]\naddopts =\n    -q\n    --import-mode=importlib\npythonpath = app\n",
                "app",
            ),
            (
                "setup.cfg",
                "[tool:pytest]\naddopts = '--import-mode=importlib' -q\npythonpath = app\n",
                "app",
            ),
            (
                "pytest.toml",
                "[pytest]\npythonpath = ['app']\naddopts = ['-q', '--import-mode=importlib']\n",
                "app",
            ),
            (
                "pyproject.toml",
                "[tool.pytest]\npythonpath = ['app']\naddopts = ['--import-mode', 'importlib']\n",
                "app",
            ),
            (
                "pyproject.toml",
                "[tool.pytest.ini_options]\npythonpath = 'app'\naddopts = '--import-mode=append'\n",
                "app",
            ),
            // `ty` finds the one beside the test by itself, and that in the root as well.
            (
                "pytest.ini",
                "[pytest]\npythonpath = app\naddopts = --import-mode=prepend\n",
                "",
            ),
            (
                "pytest.ini",
                "[pytest]\npythonpath = app\naddopts = --import-mode=append --import-mode=prepend\n",
                "",
            ),
            (
                "pytest.ini",
                "[pytest]\npythonpath = app\n# addopts = --import-mode=importlib\n",
                "",
            ),
            (
                "pytest.ini",
                "[pytest]\npythonpath = app\naddopts = -k --import-modes\n",
                "",
            ),
        ] {
            is_first(file, settings, &[root, app, conftest], needed);
            is_first(file, settings, &[own, app], needed);
        }
        let usual = "[pytest]\n";
        let late = "[pytest]\naddopts = --import-mode=importlib\n";
        let last = "[pytest]\naddopts = --import-mode=append\n";
        let put = "import sys\nsys.path.insert(0, 'app')\n";
        let put = ("tests/conftest.py", put, None);
        let end = "import sys\nsys.path.append('app')\n";
        let [end, near_end] = ["conftest.py", "tests/conftest.py"].map(|file| (file, end, None));
        let package = ("tests/__init__.py", "", None);
        let [root_or_own, own_or_root] = [
            "`stock` can be stock.py or tests/stock.py here",
            "`stock` can be tests/stock.py or stock.py here",
        ];
        let [root_or_app, own_or_app] = [
            "`stock` can be stock.py or app/stock.py here",
            "`stock` can be tests/stock.py or app/stock.py here",
        ];
        for (settings, others, needed) in [
            // Most people start it in the root.
            (usual, &[root, own][..], "tests"),
            (late, &[root, own], ""),
            (late, &[own], ""),
            (late, &[root, own, package], ""),
            // Only `python -m pytest` puts the root in front, and then the folder of the test is at the end.
            (last, &[root, own], root_or_own),
            (last, &[root, own, conftest], ""),
            (last, &[root, own, package], ""),
            (last, &[own], ""),
            // What a `conftest.py` does comes before that.
            (usual, &[own, app, put], ""),
            (late, &[own, app, put], "app"),
            (last, &[own, app, put], "app"),
            // Unless it puts the folder at the end.
            (late, &[own, app, near_end], "app"),
            (late, &[root, app, end], root_or_app),
            (last, &[own, app, near_end], own_or_app),
            (last, &[root, own, end], ""),
        ] {
            is_first("pytest.ini", settings, others, needed);
        }
        // These settings count only when pytest starts somewhere below them.
        let near = |settings| ("tests/pytest.ini", settings, None);
        for (settings, others, needed) in [
            (late, &[root, own, near(usual)][..], own_or_root),
            (usual, &[root, own, near(late)], own_or_root),
            (late, &[root, own, near(late)], ""),
            (
                "[pytest]\npythonpath = app\naddopts = --import-mode=importlib\n",
                &[own, app, near(usual)],
                own_or_app,
            ),
            ("[tox]\n", &[root, own, near(late)], own_or_root),
            ("[tox]\n", &[root, own, near(usual)], "tests"),
        ] {
            is_first("tox.ini", settings, others, needed);
        }
        // Both say the same.
        let [far, near] = ["app", "../app"].map(|folder| {
            format!("[pytest]\npythonpath = {folder}\naddopts = --import-mode=importlib\n")
        });
        is_first(
            "pytest.ini",
            &far,
            &[own, app, ("tests/pytest.ini", &near, None)],
            "app",
        );
    }

    /// Others run before the file: what it imports, the packages around it, and for a test every `conftest.py` above it.
    #[test]
    fn a_folder_that_another_file_puts_in_front() {
        let put = "import sys\nsys.path.insert(0, 'app')\n";
        let use_ = "from stock import make\n";
        let open = Some("`stock` can be app/stock.py or stock.py here");
        let files = [
            ("stock.py", MAKE, None),
            ("app/stock.py", MAKE, None),
            ("context.py", put, None),
        ];
        let all = [
            (
                "a.py",
                "import context\nfrom stock import make\n",
                Some("app"),
            ),
            (
                "b.py",
                "from context import sys\nfrom stock import make\n",
                Some("app"),
            ),
            ("c.py", "from stock import make\nimport context\n", Some("")),
            (
                "d.py",
                "try:\n    import context\nexcept ImportError: ...\nfrom stock import make\n",
                open,
            ),
            (
                "e.py",
                "def run():\n    from stock import make\nimport context\n",
                Some("app"),
            ),
            ("f.py", use_, Some("")),
        ];
        check(Step::Hidden, &[], &[&files[..], &all].concat());
        let near = ("tests/near/stock.py", MAKE, None);
        for (file, needed) in [
            ("tests/test_a.py", Some("app")),
            ("tests/deep/test_a.py", Some("app")),
            // Pytest puts the folder of a test in front of all others.
            ("tests/near/test_a.py", Some("tests/near")),
            // This one can run without pytest as well.
            ("tests/tool.py", open),
        ] {
            let settings = ("tests/conftest.py", put, None);
            let files = [files[0], files[1], near, settings, (file, use_, needed)];
            check(Step::Hidden, &[], &files);
        }
        let late = "def test_a():\n    from stock import make\n";
        let hook = "import sys\ndef pytest_configure():\n    sys.path.insert(0, 'app')\n";
        let fixture =
            "@pytest.fixture\ndef put(monkeypatch):\n    monkeypatch.syspath_prepend('app')\n";
        for (settings, test, needed) in [
            (hook, use_, open),
            (hook, late, open),
            // A fixture runs when the files of all tests have been read.
            (fixture, use_, Some("")),
            (fixture, late, open),
        ] {
            let test = ("tests/test_a.py", test, needed);
            let settings = [("tests/conftest.py", settings, None), test];
            check(Step::Hidden, &[], &[&files[..], &settings].concat());
        }
        // What this file reads does it as well, but that counts only when the project is listed.
        for (settings, needed) in [
            ("import context\n", Some("app")),
            ("if far:\n    import context\n", open),
            ("def put():\n    import context\n", open),
            ("from tests.pack import tool\n", Some("app")),
            ("pytest_plugins = ['context']\n", Some("app")),
        ] {
            let pack = [
                ("tests/pack/__init__.py", put, None),
                ("tests/pack/tool.py", "", None),
                ("tests/conftest.py", settings, None),
            ];
            for (is_listed, needed) in [(true, needed), (false, Some(""))] {
                let test = [("tests/test_a.py", use_, needed)];
                let files = [&files[..], &pack, &test].concat();
                check_when(is_listed, Step::Hidden, &[], &files);
            }
        }
        // Tests can have modules of their own, but the ones of a package run with other programs.
        let put_far = "import sys\nsys.path.insert(0, 'far')\n";
        let files_of_package = [
            ("far/only.py", MAKE, None),
            ("conftest.py", put_far, None),
            ("shop/__init__.py", "", None),
            ("shop/a.py", "from only import make\n", Some("")),
            ("tests/__init__.py", "", None),
            ("tests/conftest.py", put_far, None),
            ("tests/tool.py", "from only import make\n", Some("far")),
            ("tests/test_a.py", "from only import make\n", Some("far")),
        ];
        check(Step::Hidden, &[], &files_of_package);
        for (file, needed) in [
            ("tests/test_a.py", Some("app")),
            ("tests/deep/test_a.py", Some("app")),
            ("tests/plain/test_a.py", Some("")),
        ] {
            let packages = [
                ("tests/__init__.py", put, None),
                ("tests/deep/__init__.py", "", None),
            ];
            let files = [files[0], files[1], packages[0], packages[1]];
            let test = (file, use_, needed);
            check(Step::Hidden, &[], &[&files[..], &[test]].concat());
        }
    }

    /// Without the text nobody would find it, or would take it for something else.
    #[test]
    fn a_module_that_only_a_changed_folder_has() {
        let put = "import sys\nsys.path.insert(0, 'far')\n";
        let test = |text: &str| format!("{put}{text}");
        let only = test("from only import make\n");
        let sched = test("from sched import make\n");
        let inner = test("from plain import inner\n");
        let late = "import sys\nsys.path.append('far')\nfrom only import make\n";
        let files = [
            ("far/only.py", MAKE, None),
            ("far/sched.py", MAKE, None),
            ("far/plain/inner.py", MAKE, None),
            ("far/plain/deep/only.py", MAKE, None),
            ("a.py", &*only, Some("far")),
            ("b.py", late, Some("far")),
            (
                "c.py",
                &sched,
                Some("`sched` can be a module of Python or far/sched.py here"),
            ),
            ("d.py", &inner, Some("far")),
            ("e.py", "from only import make\n", Some("")),
        ];
        check(Step::Hidden, &[], &files);
        let installed = [("only.py", MAKE)];
        let open = Some("`only` can be an installed package or far/only.py here");
        let files = [
            ("far/only.py", MAKE, None),
            ("a.py", &*only, Some("far")),
            ("b.py", late, open),
        ];
        check(Step::Real, &installed, &files);
    }

    /// Both have a `src` that others import from, and both have the same names in there.
    #[test]
    fn services_with_equal_modules() {
        let use_ = "from config import make\n";
        check(
            Step::Hidden,
            &[],
            &[
                ("services/a/pyproject.toml", PROJECT, None),
                ("services/a/src/config.py", MAKE, None),
                ("services/a/src/main.py", use_, Some("")),
                (
                    "services/a/tests/test_main.py",
                    "from main import make\n",
                    Some(""),
                ),
                ("services/b/pyproject.toml", PROJECT, None),
                ("services/b/src/config.py", MAKE, None),
                ("services/b/src/main.py", use_, Some("services/b/src")),
                (
                    "services/b/tests/test_main.py",
                    "from main import make\n",
                    Some("services/b/src"),
                ),
                (
                    "start.py",
                    use_,
                    Some(
                        "`config` can be services/a/src/config.py or services/b/src/config.py here",
                    ),
                ),
            ],
        );
    }

    /// In the package that comes first somebody has forgotten an `__init__.py`. There `ty` goes on to the other package with this
    /// name, which Python never does.
    #[test]
    fn a_plain_folder_in_a_package() {
        let use_ = "from app.utils.tools import make\n";
        let why = "`app.utils.tools` can be services/b/src/app/utils/tools.py or \
            services/a/src/app/utils/tools.py here";
        check(
            Step::Hidden,
            &[],
            &[
                ("services/a/pyproject.toml", PROJECT, None),
                ("services/a/src/app/__init__.py", "", None),
                ("services/a/src/app/utils/__init__.py", "", None),
                ("services/a/src/app/utils/tools.py", MAKE, None),
                ("services/a/src/app/main.py", use_, Some("")),
                ("services/b/pyproject.toml", PROJECT, None),
                ("services/b/src/app/__init__.py", "", None),
                ("services/b/src/app/utils/tools.py", MAKE, None),
                ("services/b/src/app/main.py", use_, Some(why)),
            ],
        );
    }

    /// What comes first for one import comes first for the others as well.
    #[test]
    fn a_folder_that_hides_something() {
        check(
            Step::Hidden,
            &[],
            &[
                ("tests/__init__.py", "", None),
                (
                    "tests/utils.py",
                    "def make(): ...\ndef other(): ...\n",
                    None,
                ),
                ("tests/far.py", MAKE, None),
                ("setup.py", "from tests.utils import make\n", None),
                ("app/pyproject.toml", PROJECT, None),
                ("app/tests/__init__.py", "", None),
                ("app/tests/utils.py", MAKE, None),
                (
                    "app/tests/a.py",
                    "from tests.utils import make\nfrom tests.utils import other\n",
                    Some("app; `tests.utils` can be tests/utils.py or app/tests/utils.py here"),
                ),
                (
                    "app/tests/b.py",
                    "from tests.utils import make\nimport tests.far\n",
                    Some("app; `ty` does not find tests/far.py for `tests.far` here"),
                ),
                (
                    "app/tests/c.py",
                    "from tests.utils import make\nimport setup\n",
                    Some(
                        "app; `tests.utils` can be tests/utils.py or app/tests/utils.py in setup.py",
                    ),
                ),
                // Pytest reads a `conftest.py` for all tests below it.
                ("app/tests/in/conftest.py", "import tests.far\n", None),
                (
                    "app/tests/in/test_a.py",
                    "from tests.utils import make\n",
                    Some(
                        "app; `ty` does not find tests/far.py for `tests.far` in app/tests/in/conftest.py",
                    ),
                ),
                ("app/tests/in/test_b.py", "import tests.far\n", Some("")),
            ],
        );
    }

    /// `ty` takes no folder twice. Where the root has to come first it does not search above the file any more.
    #[test]
    fn a_root_that_comes_first() {
        check(
            Step::Hidden,
            &[],
            &[
                ("src/tests/__init__.py", "", None),
                ("src/tests/utils.py", MAKE, None),
                ("tests/__init__.py", "", None),
                ("tests/utils.py", MAKE, None),
                ("tests/a.py", "from tests.utils import make\n", Some(".")),
                ("tests/in/data.py", MAKE, None),
                ("tests/in/b.py", "from data import make\n", Some("")),
                ("tests/in/c.py", "import tests.a\n", Some(".")),
                (
                    "tests/in/d.py",
                    "import tests.a\nfrom data import make\n",
                    Some(".; `ty` does not find tests/in/data.py for `data` here"),
                ),
            ],
        );
    }

    /// The package `shop` has the same names beside its sources and in them.
    #[test]
    fn folders_without_a_certain_order() {
        let use_ = "from config import make\n";
        check(
            Step::Hidden,
            &[],
            &[
                ("shop/pyproject.toml", PROJECT, None),
                ("shop/config.py", "def make(): ...\ndef more(): ...\n", None),
                ("shop/src/config.py", MAKE, None),
                // A program finds what lies beside it, and an installed module what lies in its sources.
                ("shop/run.py", use_, Some("shop")),
                ("shop/src/main.py", use_, Some("")),
                // For a test both can come first.
                (
                    "shop/tests/test_a.py",
                    use_,
                    Some("`config` can be shop/src/config.py or shop/config.py here"),
                ),
                (
                    "shop/tests/test_b.py",
                    "from config import more\n",
                    Some("shop"),
                ),
                // Pytest puts the folder of a `conftest.py` before them.
                ("shop/more/conftest.py", "", None),
                ("shop/more/config.py", MAKE, None),
                ("shop/more/unit/test_c.py", use_, Some("shop/more")),
                // Without one nobody looks there, or somebody has started a program there.
                ("shop/else/config.py", MAKE, None),
                (
                    "shop/else/unit/test_d.py",
                    use_,
                    Some("`config` can be shop/else/config.py or shop/src/config.py here"),
                ),
                ("shop/else/data.py", MAKE, None),
                (
                    "shop/else/unit/test_e.py",
                    "from data import make\n",
                    Some(""),
                ),
                ("shop/src/in/config.py", MAKE, None),
                (
                    "shop/src/in/run.py",
                    use_,
                    Some("`config` can be shop/src/config.py or shop/src/in/config.py here"),
                ),
                // Then a package there hides the folder in the sources.
                ("shop/src/in/web/__init__.py", "", None),
                ("shop/src/in/web/one.py", MAKE, None),
                ("shop/src/web/one.py", MAKE, None),
                (
                    "shop/src/in/go.py",
                    "from web.one import make\n",
                    Some("`web.one` can be shop/src/web/one.py or shop/src/in/web/one.py here"),
                ),
                // A package hides a plain folder in every order.
                ("shop/src/all/__init__.py", "", None),
                ("shop/src/all/one.py", MAKE, None),
                ("shop/all/one.py", MAKE, None),
                (
                    "shop/tests/test_f.py",
                    "from all.one import make\n",
                    Some(""),
                ),
            ],
        );
    }

    /// A package hides a plain folder with its name wherever that lies.
    #[test]
    fn a_plain_folder_behind_a_package() {
        check(
            Step::Hidden,
            &[],
            &[
                ("a/pyproject.toml", PROJECT, None),
                ("a/src/shop/__init__.py", "def cart(): ...\n", None),
                ("b/pyproject.toml", PROJECT, None),
                ("b/src/shop/cart.py", MAKE, None),
                // The package has no such module, and then `ty` looks near the file.
                ("b/src/one.py", "from shop.cart import make\n", Some("")),
                (
                    "b/src/two.py",
                    "from shop import cart\n",
                    Some("`shop` can be b/src/shop/cart.py or a/src/shop/__init__.py here"),
                ),
                ("a/src/three.py", "from shop import cart\n", Some("")),
                // This package lies beside the sources, where `ty` does not search.
                ("b/grpc/__init__.py", "", None),
                ("b/grpc/aio.py", MAKE, None),
                ("b/src/grpc/aio.py", MAKE, None),
                (
                    "b/src/four.py",
                    "import grpc.aio\n",
                    Some("`grpc.aio` can be b/src/grpc/aio.py or b/grpc/aio.py here"),
                ),
                // Further down a file does the same.
                ("b/core/web.py", "view = 1\n", None),
                ("b/src/core/web/view.py", MAKE, None),
                (
                    "b/src/five.py",
                    "from core.web import view\n",
                    Some("`core.web.view` can be b/src/core/web/view.py or b/core/web.py here"),
                ),
                // In the folder of a test also when it does not have the name.
                ("b/tests/core/page.py", "other = 1\n", None),
                ("b/src/core/page/view.py", MAKE, None),
                (
                    "b/tests/six.py",
                    "from core.page import view\n",
                    Some(
                        "`core.page.view` can be b/src/core/page/view.py or b/tests/core/page.py here",
                    ),
                ),
            ],
        );
    }

    /// `ty` takes a stub from the folder that comes first before it looks for a package that hides this folder.
    #[test]
    fn a_stub_in_a_plain_folder() {
        let why = "`shop.cart` can be src/shop/cart.pyi or lib/src/shop/cart.py here";
        let files = |why| {
            [
                ("src/shop/cart.pyi", MAKE, None),
                ("tests/a.py", "import shop.cart\n", Some(why)),
            ]
        };
        let package = [
            ("lib/pyproject.toml", PROJECT, None),
            ("lib/src/shop/__init__.py", "", None),
            ("lib/src/shop/cart.py", MAKE, None),
        ];
        check(Step::Hidden, &[], &[&files(why)[..], &package].concat());
        let environment = [("shop/__init__.py", ""), ("shop/cart.py", MAKE)];
        let why = "`shop.cart` can be an installed package or src/shop/cart.pyi here";
        check(Step::Real, &environment, &files(why));
    }

    /// The installed package hides both of them, and then `ty` takes the one above the file. In an environment in which this
    /// import works it can be the other one.
    #[test]
    fn two_plain_folders_behind_a_package() {
        let why = "`shop.cart` can be app/src/shop/cart.py or app/shop/cart.py here";
        check(
            Step::Real,
            &[("shop/__init__.py", "")],
            &[
                ("app/pyproject.toml", PROJECT, None),
                ("app/src/shop/cart.py", MAKE, None),
                ("app/shop/cart.py", MAKE, None),
                ("app/shop/a.py", "from shop import cart\n", Some(why)),
            ],
        );
    }

    /// Nobody knows whether both of the packages are there when this runs.
    #[test]
    fn a_plain_folder_in_another_package() {
        check(
            Step::Hidden,
            &[],
            &[
                ("a/pyproject.toml", PROJECT, None),
                ("a/src/shop/__init__.py", "", None),
                ("a/src/shop/cart.py", MAKE, None),
                ("b/pyproject.toml", PROJECT, None),
                ("b/src/shop/cart.py", MAKE, None),
                (
                    "run.py",
                    "from shop import cart\n",
                    Some("`shop` can be a/src/shop/__init__.py or b/src/shop here"),
                ),
                ("walk.py", "import shop\n", Some("")),
            ],
        );
    }

    /// Nobody starts a program in `web`, so the package there does not hide what lies near the file.
    #[test]
    fn a_plain_folder_near_the_file() {
        check(
            Step::Hidden,
            &[],
            &[
                ("web/core/__init__.py", SHARED, None),
                ("web/core/shop.py", MAKE, None),
                ("web/src/core/shop.py", MAKE, None),
                ("web/src/a.py", "from core import shop\n", Some("")),
            ],
        );
    }

    /// Each has a file that says that others belong to the same package.
    #[test]
    fn packages_that_share_a_name() {
        check(
            Step::Hidden,
            &[],
            &[
                ("core/pyproject.toml", PROJECT, None),
                ("core/src/all/__init__.py", SHARED, None),
                ("core/src/all/core.py", MAKE, None),
                ("web/pyproject.toml", PROJECT, None),
                ("web/src/all/__init__.py", SHARED, None),
                ("web/src/all/cart.py", MAKE, None),
                (
                    "web/src/all/web.py",
                    "from all.core import make\nfrom .cart import make as own\n",
                    Some(""),
                ),
                (
                    "web/tests/a.py",
                    "import all.web\nfrom all.cart import make\n",
                    Some(""),
                ),
                // Such a package does not hide a plain folder.
                ("web/all/page.py", MAKE, None),
                ("web/src/all/page.py", MAKE, None),
                (
                    "web/tests/b.py",
                    "from all import page\n",
                    Some("`all` can be web/src/all/__init__.py or web/all/page.py here"),
                ),
                ("web/all/tool.py", MAKE, None),
                ("web/src/all/cli.py", "import all.tool\n", Some("")),
                ("core/tests/a.py", "from all import cart\n", Some("")),
            ],
        );
    }

    /// Two such packages have modules with the same names.
    #[test]
    fn equal_modules_in_packages_that_share_a_name() {
        let shared = |folder: &str| format!("{folder}/all/__init__.py");
        let [core, web, flat] = ["core/src", "my-web/src", "my-web"].map(shared);
        let why = "`all` can be core/src/all/__init__.py or my-web/src/all/__init__.py here";
        check(
            Step::Hidden,
            &[],
            &[
                ("core/pyproject.toml", PROJECT, None),
                (&core, SHARED, None),
                ("core/src/all/core.py", MAKE, None),
                ("core/src/all/utils.py", MAKE, None),
                ("core/tests/a.py", "from all import utils\n", Some("")),
                ("my-web/pyproject.toml", PROJECT, None),
                (&web, SHARED, None),
                ("my-web/src/all/utils.py", MAKE, None),
                (
                    "my-web/src/all/a.py",
                    "from . import utils\n",
                    Some("my-web/src"),
                ),
                // Only the other one has this.
                (
                    "my-web/src/all/b.py",
                    "from . import core\n",
                    Some("my-web/src"),
                ),
                ("my-web/src/all/c.py", "from .core import make\n", Some("")),
                (
                    "my-web/tests/a.py",
                    "from all import utils\n",
                    Some("my-web/src"),
                ),
                ("tests/a.py", "from all import utils\n", Some(why)),
                // Here a program finds the plain folder of its own package first, but that hides nothing.
                (&flat, SHARED, None),
                ("my-web/all/page/text.py", MAKE, None),
                ("my-web/src/all/page/__init__.py", MAKE, None),
                ("core/src/all/page.py", MAKE, None),
                (
                    "my-web/a.py",
                    "from all import page\n",
                    Some("my-web; my-web/src"),
                ),
            ],
        );
    }

    /// Another version of one of their modules is installed, and it belongs to the same package.
    #[test]
    fn a_part_of_a_package_is_installed() {
        let why = "`all` can be an installed package or lib/src/all/__init__.py here";
        let environment = [("all/cart.py", MAKE)];
        for step in [Step::Hidden, Step::Real] {
            check(
                step,
                &environment,
                &[
                    ("lib/pyproject.toml", PROJECT, None),
                    ("lib/src/all/__init__.py", SHARED, None),
                    ("lib/src/all/cart.py", MAKE, None),
                    ("lib/src/all/shop.py", MAKE, None),
                    ("lib/tests/a.py", "from all import cart\n", Some(why)),
                    ("lib/tests/b.py", "from all import shop\n", Some("")),
                    ("tests/a.py", "from all import cart\n", Some(why)),
                    ("tests/b.py", "from all import shop\n", Some("")),
                ],
            );
        }
    }

    /// Some packages install their tests by mistake. For Python and for `ty` these hide a plain folder wherever it is.
    #[test]
    fn a_package_with_the_same_name() {
        let use_ = "from tests.utils import make\n";
        let files = |plain, package| {
            [
                ("app/pyproject.toml", "", None),
                ("app/tests/utils.py", MAKE, None),
                ("app/tests/a.py", use_, Some(plain)),
                ("app/tests/b.py", "from other.utils import make\n", Some("")),
                ("lib/pyproject.toml", "", None),
                ("lib/tests/__init__.py", "", None),
                ("lib/tests/utils.py", MAKE, None),
                ("lib/tests/a.py", use_, Some(package)),
            ]
        };
        let why = "`tests.utils` can be an installed package or app/tests/utils.py here";
        for (file, plain, package) in [
            // It has no such module, and then `ty` looks near the file.
            ("tests/__init__.py", "", ""),
            ("tests/utils.py", why, "lib"),
        ] {
            let environment = [("tests/__init__.py", ""), (file, "")];
            check(Step::Hidden, &environment, &files(plain, ""));
            check(Step::Real, &environment, &files(plain, package));
        }
    }

    /// Python finds the installed one, and whoever works on the package means that one. Only what lies in a root of the
    /// project comes before all that is installed.
    #[test]
    fn another_version_of_a_package_is_installed() {
        let why = "`shop` can be an installed package or lib/src/shop/__init__.py here";
        let environment = [("shop/__init__.py", MAKE), ("cart/__init__.py", MAKE)];
        for step in [Step::Hidden, Step::Real] {
            check(
                step,
                &environment,
                &[
                    ("lib/pyproject.toml", PROJECT, None),
                    ("lib/src/shop/__init__.py", MAKE, None),
                    ("lib/src/shop/a.py", "import shop\n", Some("")),
                    ("lib/tests/a.py", "from shop import make\n", Some(why)),
                    ("tests/b.py", "from shop import make\n", Some(why)),
                    ("src/cart/__init__.py", MAKE, None),
                    ("tests/c.py", "from cart import make\n", Some("")),
                ],
            );
        }
    }

    /// Without the installed packages `ty` finds a module in the package that wants to import one of them.
    #[test]
    fn a_module_with_the_name_of_a_package() {
        let files = |[here, there]: [_; 2]| {
            [
                ("lib/pyproject.toml", PROJECT, None),
                ("lib/src/far/grpc/__init__.py", "", None),
                ("lib/src/far/grpc/a.py", "import grpc\n", Some(here)),
                (
                    "lib/src/far/grpc/b.py",
                    "from grpc import Channel\n",
                    Some(here),
                ),
                (
                    "lib/tests/test_a.py",
                    "from far.grpc.a import make\n",
                    Some(there),
                ),
                ("lib/tests/test_b.py", "from far import grpc\n", Some("")),
            ]
        };
        let environment = [("grpc/__init__.py", "class Channel: ...\n")];
        let why = "`grpc` can be an installed package or lib/src/far/grpc/__init__.py";
        let there = format!("{why} in lib/src/far/grpc/a.py");
        let here = format!("{why} here");
        check(Step::Hidden, &environment, &files([&here, &there]));
        check(Step::Real, &environment, &files(["", ""]));
    }

    /// These files have the names of the packages that they import. `ty` finds them when these are not installed.
    #[test]
    fn a_file_with_the_name_of_a_package() {
        let why = |name: &str, path: &str| {
            let why = format!("`{name}` can be an installed package or {path}");
            [format!("{why} here"), format!("{why} in {path}")]
        };
        let [yaml, inside] = &why("yaml", "tools/yaml.py");
        let [grpc, _] = &why("grpc", "lib/src/far/grpc/__init__.py");
        let [far, _] = &why("far.far", "tools/far/far.py");
        let files = |yaml, inside, grpc| {
            vec![
                ("tools/yaml.py", "import yaml\ndef make(): ...\n", yaml),
                ("tools/a.py", "import yaml\n", yaml),
                ("tools/b.py", "from yaml import load\n", yaml),
                ("tools/f.py", "from yaml import *\n", inside),
                // This it has itself. When it comes first, it does so for its own import as well.
                ("tools/c.py", "from yaml import make\n", inside),
                // Here only a text says so.
                ("tools/flask.py", "'''\nimport flask\n'''\n", None),
                ("tools/d.py", "import flask\n", Some("tools")),
                ("lib/src/flask.py", MAKE, None),
                ("lib/pyproject.toml", PROJECT, None),
                (
                    "lib/src/far/grpc/__init__.py",
                    "from grpc import Channel\n",
                    grpc,
                ),
                // This package only takes its own modules.
                (
                    "tools/shop/__init__.py",
                    "from shop import cart\nimport shop.order\n",
                    Some(""),
                ),
                ("tools/shop/cart.py", "import shop.order\n", Some("")),
                ("tools/shop/order.py", "", None),
                (
                    "tools/e.py",
                    "import shop\nfrom shop import cart\n",
                    Some(""),
                ),
                // The first of these takes a value from its package, and the second one takes itself.
                ("tools/app/__init__.py", "app = 1\n", None),
                ("tools/app/app.py", "from app import app\n", None),
                ("tools/g.py", "import app.app\n", Some("")),
                ("tools/far/far.py", "from far import far\n", None),
                ("tools/h.py", "import far.far\n", Some(far)),
                // And these a value of the package that hides their own folders.
                ("lib/src/web/__init__.py", "cart = 1\n", None),
                ("lib/core/web/cart.py", "from web import cart\n", Some("")),
                ("lib/tests/conftest.py", "", None),
                ("lib/tests/web/cart.py", "from web import cart\n", Some("")),
                // A package means itself, also where a part of it has to be built.
                ("flat/pyproject.toml", PROJECT, None),
                ("flat/fast/__init__.py", "from fast import built\n", None),
                ("flat/i.py", "from fast import built\n", Some("")),
            ]
        };
        check(
            Step::Hidden,
            &[],
            &files(Some(yaml), Some(inside), Some(grpc)),
        );
        let installed = [("yaml/__init__.py", ""), ("grpc/__init__.py", "")];
        let inside = format!("tools; {inside}");
        check(
            Step::Real,
            &installed,
            &files(Some(""), Some(&inside), Some("")),
        );
    }

    /// The tests have folders with the names of the packages. When nothing is behind a name in a package, `ty` takes the
    /// module with this name in there.
    #[test]
    fn a_module_with_the_name_of_something_in_a_package() {
        let why = |name| {
            let [package, other] =
                ["src/shop/__init__.py", &format!("tests/shop/{name}.py")].map(ToString::to_string);
            format!("`shop.{name}` can be a name in {package} or {other} here")
        };
        let (client, server) = (why("client"), why("server"));
        let files = |client, server| {
            vec![
                ("pyproject.toml", PROJECT, None),
                (
                    "src/shop/__init__.py",
                    "from webpay import client\nfrom .far import server, total\nfrom .near import *\n\
                     import json\nrate = 1\n",
                    None,
                ),
                (
                    "src/shop/far.py",
                    "from webserver import start as server\ndef total(): ...\n",
                    None,
                ),
                ("src/shop/near.py", MAKE, None),
                ("tests/shop/client.py", MAKE, None),
                ("tests/shop/server.py", MAKE, None),
                ("tests/shop/total.py", MAKE, None),
                ("tests/shop/make.py", MAKE, None),
                ("tests/shop/json.py", MAKE, None),
                ("tests/shop/rate.py", MAKE, None),
                ("tests/shop/a.py", "from shop import client\n", client),
                ("tests/shop/b.py", "from shop import server\n", server),
                (
                    "tests/shop/c.py",
                    "from shop import total, make, json, rate\n",
                    Some(""),
                ),
            ]
        };
        let hidden = files(Some(&client), Some(&server));
        check(Step::Hidden, &[], &hidden);
        let webpay = ("webpay/client.py", "");
        check(Step::Hidden, &[webpay], &hidden);
        check(Step::Real, &[webpay], &files(Some(""), Some(&server)));
        let all = [webpay, ("webserver.py", "")];
        check(Step::Real, &all, &files(Some(""), Some("")));
        // An installed copy can have the module as well.
        check(
            Step::Real,
            &[("shop/__init__.py", ""), ("shop/client.py", "")],
            &[
                ("lib/pyproject.toml", PROJECT, None),
                (
                    "lib/src/shop/__init__.py",
                    "from webpay import client\n",
                    None,
                ),
                ("lib/src/shop/client/data.txt", "", None),
                (
                    "lib/src/shop/more.py",
                    "from shop import client\n",
                    Some(
                        "`shop.client` can be a name in lib/src/shop/__init__.py or an installed package here",
                    ),
                ),
            ],
        );
    }

    /// Python has read many of its own modules before it comes to the first file, and `ty` never looks near the file for
    /// such a name.
    #[test]
    fn a_module_with_a_name_from_python() {
        let why = "`secrets` can be a module of Python or tools/secrets.py here";
        check(
            Step::Hidden,
            &[],
            &[
                ("tools/secrets.py", MAKE, None),
                ("tools/a.py", "from secrets import make\n", Some(why)),
                ("tools/b.py", "import secrets\n", Some(why)),
                ("tools/c.py", "from secrets import token_hex\n", Some("")),
                // Nobody ever searches for some modules, but Python can find another one.
                ("tools/sys.py", MAKE, None),
                ("tools/d.py", "import sys, os\n", Some("")),
                ("tools/math.py", MAKE, None),
                (
                    "tools/f.py",
                    "import math\n",
                    Some("`math` can be a module of Python or tools/math.py here"),
                ),
                // The root comes before them.
                ("calendar.py", MAKE, None),
                ("tools/e.py", "from calendar import make\n", Some("")),
                (
                    "tools/g.py",
                    "import calendar\n",
                    Some("`calendar` can be a module of Python or calendar.py here"),
                ),
                // This file does not mean itself.
                ("tools/json.py", "from json import loads\n", Some("")),
                // So does the folder of a script.
                ("lib/src/scripts/secrets.py", MAKE, None),
                (
                    "lib/src/scripts/run.py",
                    "import secrets\n",
                    Some("`secrets` can be a module of Python or lib/src/scripts/secrets.py here"),
                ),
                // Only the name alone is never searched for.
                ("resource/__init__.py", "", None),
                ("resource/models.py", MAKE, None),
                ("tools/k.py", "from resource.models import make\n", Some("")),
                // A plain folder does not hide a module of Python, wherever it lies. When that has no such module, `ty`
                // looks near the file.
                (
                    "select/models.py",
                    "import calendar\ndef make(): ...\n",
                    None,
                ),
                (
                    "tools/l.py",
                    "import select.models\n",
                    Some("`select.models` can be a module of Python or select/models.py here"),
                ),
                (
                    "tools/m.py",
                    "from select.models import make\n",
                    Some("`select.models` can be a module of Python or select/models.py here"),
                ),
                (
                    "select/n.py",
                    "from .models import make\n",
                    Some("`calendar` can be a module of Python or calendar.py in select/models.py"),
                ),
                // Nobody means one of another package.
                ("lib/pyproject.toml", PROJECT, None),
                ("lib/src/queue.py", MAKE, None),
                (
                    "tools/h.py",
                    "import queue\nfrom queue import make\n",
                    Some(""),
                ),
                (
                    "lib/tests/a.py",
                    "import queue\n",
                    Some("`queue` can be a module of Python or lib/src/queue.py here"),
                ),
            ],
        );
    }

    /// Nobody starts a program in a folder of the sources whose modules are imported through it.
    #[test]
    fn a_module_with_a_name_from_python_in_the_sources() {
        let why = |path: &str| format!("`json` can be a module of Python or lib/src/{path} here");
        let far = why("far/json/__init__.py");
        let [app, code, odd] = ["app", "code", "odd"].map(|name| why(&format!("{name}/json.py")));
        check(
            Step::Real,
            &[("grpc/__init__.py", "")],
            &[
                ("lib/pyproject.toml", PROJECT, None),
                (
                    "lib/src/far/json/__init__.py",
                    "from far.shop import make\n",
                    Some(""),
                ),
                ("lib/src/far/shop/__init__.py", "import json\n", Some("")),
                // The files in the folder import each other by their whole names, so nobody starts a program there.
                ("lib/src/far/shop/a.py", "from json import make\n", Some("")),
                // The installed one is meant.
                (
                    "lib/src/far/grpc/__init__.py",
                    "import grpc, json\n",
                    Some(""),
                ),
                // This file can be a program itself.
                ("lib/src/far/run.py", "import json\n", Some(&far)),
                // But here somebody starts one.
                ("lib/src/app/json.py", MAKE, None),
                ("lib/src/app/run.py", "import parts\n", None),
                ("lib/src/app/parts/__init__.py", "import json\n", Some(&app)),
                ("lib/src/app/parts/deep/a.py", "import json\n", Some(&app)),
                // Not by a file of the folder, but like `python -m shop.run`.
                ("lib/src/code/json.py", MAKE, None),
                (
                    "lib/src/code/shop/__init__.py",
                    "import json\n",
                    Some(&code),
                ),
                (
                    "lib/src/code/shop/deep/run.py",
                    "from shop import make\n",
                    None,
                ),
                // When this is a program, it comes to only one of them.
                ("lib/src/odd/json.py", MAKE, None),
                ("lib/src/odd/run.py", "import queue\n", None),
                ("lib/src/odd/queue/__init__.py", "import json\n", Some(&odd)),
                ("lib/src/odd/shop/__init__.py", "import json\n", Some("")),
            ],
        );
    }

    /// What the settings of the project name comes before everything, also before the folder that a file needs.
    #[test]
    fn a_folder_that_always_comes_first() {
        check(
            Step::Hidden,
            &[],
            &[
                ("ty.toml", "[environment]\nextra-paths = ['lib']\n", None),
                ("lib/utils.py", MAKE, None),
                ("utils.py", MAKE, None),
                ("tools/utils.py", MAKE, None),
                (
                    "tools/a.py",
                    "from utils import make\n",
                    Some("`utils` can be tools/utils.py or lib/utils.py here"),
                ),
                ("more.py", MAKE, None),
                ("tools/more.py", MAKE, None),
                ("tools/b.py", "from more import make\n", Some("tools")),
            ],
        );
        // It has other sources as well, and nobody knows which of them come first.
        let project = Project::new(&[
            ("ty.toml", "[environment]\nextra-paths = ['.']\n"),
            ("pyproject.toml", PROJECT),
            ("tests/__init__.py", MAKE),
            ("lib/tests/__init__.py", MAKE),
            ("tools/a.py", "from tests import make\n"),
        ]);
        link(&project, &["lib", ""]);
        let found = needs(&project, Step::Hidden, &["tools/a.py"]);
        let why = "`tests` can be lib/tests/__init__.py or tests/__init__.py here";
        assert_eq!(found, [why]);
    }

    /// A name that comes from elsewhere has nothing to do with the other imports of its file.
    #[test]
    fn only_imports_with_an_asked_name_count() {
        let project = Project::new(&[
            ("tests/utils.py", MAKE),
            ("app/pyproject.toml", ""),
            ("app/tests/utils.py", MAKE),
            (
                "app/tests/a.py",
                "from shop import Cart as C\nfrom tests.utils import make as new\n",
            ),
            (
                "app/tests/b.py",
                "from shop import Cart\nfrom tests.utils import *\n",
            ),
        ]);
        let context = project.context();
        let files = Files::new(&context);
        for (file, name, is_near) in [
            ("a", "Cart", false),
            ("a", "C", false),
            ("a", "make", true),
            ("a", "new", true),
            ("b", "Cart", true),
        ] {
            let paths = [path(&format!("app/tests/{file}.py"))];
            let about = About {
                names: [name.to_owned()].into(),
                fixtures: false,
            };
            let environments = Environments::with(&files, |_| None)
                .about(about, HashSet::from_iter(paths.clone()));
            let groups = environments
                .groups(
                    &files,
                    &paths,
                    &ProjectPath::root(),
                    (Step::Hidden, Order::Own),
                )
                .unwrap();
            let first = groups[0].modules.first.iter();
            let first: Vec<_> = first
                .map(|folder| context.root().relative(folder))
                .collect();
            let near = is_near.then(|| Some(path("app")));
            assert_eq!(first, Vec::from_iter(near), "{file} {name}");
        }
    }

    /// A module from there can hide one of the project. Nobody knows better who is meant.
    #[test]
    fn a_folder_elsewhere_that_the_project_names() {
        let files = [
            ("utils.py", MAKE),
            ("shop/__init__.py", ""),
            ("shop/utils.py", MAKE),
            (
                "shop/a.py",
                "from .utils import make\nfrom utils import make\n",
            ),
            ("b.py", "from more import make\n"),
            ("more.py", MAKE),
        ];
        let project = Project::new(&files);
        let elsewhere = Project::new(&[("utils.py", MAKE), ("sub/x.py", MAKE)]);
        let asked = ["shop/a.py", "b.py"];
        let found = needs(&project, Step::Hidden, &asked);
        assert_eq!(found, ["", ""]);
        let folder = elsewhere.root().path().display().to_string();
        project.write(
            "ty.toml",
            &format!("[environment]\nextra-paths = [{folder:?}]\n"),
        );
        let found = needs(&project, Step::Hidden, &asked);
        let why = "`utils` can be an installed package or utils.py here";
        assert_eq!(found, [why, ""]);
    }

    /// It holds stubs, or is the folder of the package. That does not say that the package has no other sources.
    #[test]
    fn a_folder_in_a_package_that_the_project_names() {
        for named in [
            "extra-paths = ['app/typings']",
            "extra-paths = ['app']",
            "root = ['app']",
        ] {
            let project = Project::new(&[
                ("ty.toml", &format!("[environment]\n{named}\n")),
                ("app/pyproject.toml", PROJECT),
                ("app/typings/other.pyi", ""),
                ("app/src/config.py", MAKE),
                ("app/tests/a.py", "from config import make\n"),
                ("web/pyproject.toml", PROJECT),
                ("web/src/config.py", MAKE),
            ]);
            link(&project, &["web/src"]);
            let found = needs(&project, Step::Hidden, &["app/tests/a.py"]);
            assert_eq!(found, ["app/src"], "{named}");
        }
    }

    /// A stub for a module counts there, also when the package lies elsewhere and has something else with this name.
    #[test]
    fn a_stub_for_a_part_of_a_package() {
        let project = Project::new(&[
            ("ty.toml", "[environment]\nextra-paths = ['typings']\n"),
            ("typings/shop/client.pyi", MAKE),
            ("pyproject.toml", PROJECT),
            ("src/shop/__init__.py", "from webpay import client\n"),
            ("tests/a.py", "from shop import client\n"),
        ]);
        let found = needs(&project, Step::Hidden, &["tests/a.py"]);
        let why =
            "`shop.client` can be a name in src/shop/__init__.py or typings/shop/client.pyi here";
        assert_eq!(found, [why]);
    }

    #[test]
    fn a_folder_that_the_project_names() {
        let project = Project::new(&[
            ("ty.toml", "[environment]\nroot = ['./code', 'lib']\n"),
            ("code/utils.py", MAKE),
            ("lib/a.py", "from utils import make\n"),
            ("scripts/utils.py", MAKE),
            ("scripts/a.py", "from utils import make\n"),
        ]);
        let files = ["lib/a.py", "scripts/a.py"];
        assert_eq!(needs(&project, Step::Hidden, &files), ["", "scripts"]);
    }
}
