//! The files of a question, each read once.

use std::cell::{OnceCell, RefCell};
use std::collections::BTreeSet;
use std::fs;
use std::iter;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use oma_code_core::{Context, Found, Language, ProjectPath, Refusal, Unread};
use oma_code_syntax::Outline;
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};
use toml::Table;

use crate::mentions::module_path;
use crate::search_path::{self, Changing};
use crate::submodules::Further;
use crate::tokens::{Kind, LOADERS, Tokens, in_name};

pub struct Files<'c> {
    pub context: &'c Context,
    tokens: RefCell<HashMap<ProjectPath, Rc<Tokens>>>,
    imports: RefCell<HashMap<ProjectPath, Rc<Tokens>>>,
    tables: RefCell<HashMap<ProjectPath, Option<Rc<Table>>>>,
    tree: OnceCell<Tree>,
    /// The files that can be imported, by the last part of their names.
    modules: OnceCell<HashMap<String, Vec<ProjectPath>>>,
    /// Those that can change where Python looks for modules. Somebody has to read all files for that.
    pub changing: OnceCell<Changing>,
    own_names: OnceCell<HashSet<String>>,
    /// Modules that `ty` got for a file, although the file does not import them itself.
    pub further: RefCell<HashMap<ProjectPath, Further>>,
    pub folders: Rc<Folders<'c>>,
}

/// Where a build tool is told that a package is called otherwise than its folder.
const RENAMED: [&[&str]; 7] = [
    &["setuptools", "package-dir"],
    &["poetry", "packages"],
    &["scikit-build", "wheel", "packages"],
    &["hatch", "build", "sources"],
    &["hatch", "build", "force-include"],
    &["hatch", "build", "targets", "wheel", "sources"],
    &["hatch", "build", "targets", "wheel", "force-include"],
];

/// What a `pyproject.toml` says to a tool.
pub fn tool<'t>(settings: &'t Table, at: &[&str]) -> Option<&'t toml::Value> {
    let (first, rest) = at.split_first()?;
    let value = settings.get("tool")?.get(first)?;
    rest.iter().try_fold(value, |value, key| value.get(key))
}

/// What an import can find in the project, wherever it lies.
#[derive(Debug, Default)]
pub struct Tree {
    /// By their paths, without an ending.
    modules: HashMap<String, Module>,
    /// The folders that have a module with this name.
    folders: HashMap<String, Vec<String>>,
    /// The files that say how packages are built.
    settings: Vec<ProjectPath>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Module {
    /// A folder with Python in it, but without an `__init__.py`. Several folders can be one package together.
    Folder,
    /// `a.py`
    File,
    /// `a/__init__.py`
    Package,
}

/// The endings of files that can be imported.
const ENDINGS: [&str; 2] = ["py", "pyi"];
/// The files that say that a folder is a package.
pub const PACKAGE: [&str; 3] = ["pyproject.toml", "setup.py", "setup.cfg"];
/// Those that say it to `ty`.
pub const PROJECT: [&str; 2] = ["pyproject.toml", "ty.toml"];
/// Those in which pytest looks for its settings, in this order.
pub const PYTEST: [&str; 7] = [
    "pytest.toml",
    ".pytest.toml",
    "pytest.ini",
    ".pytest.ini",
    "pyproject.toml",
    "tox.ini",
    "setup.cfg",
];

/// What an import finds at this path without an ending.
pub fn module_at(path: &Path) -> Option<Module> {
    let is_file = |path: &Path| {
        let mut endings = ENDINGS.iter();
        endings.any(|ending| path.with_extension(ending).is_file())
    };
    if is_file(&path.join("__init__")) {
        Some(Module::Package)
    } else if is_file(path) {
        Some(Module::File)
    } else {
        path.is_dir().then_some(Module::Folder)
    }
}

impl Tree {
    fn new(files: &[ProjectPath]) -> Self {
        let mut tree = Self::default();
        for path in files {
            if ["pyproject.toml", "setup.cfg", "setup.py"].contains(&path.name()) {
                tree.settings.push(path.clone());
            }
            if Language::of(path) != Some(Language::Python) {
                continue;
            }
            let (path, _) = path.as_str().rsplit_once('.').unwrap_or_default();
            if path == "__init__" {
                tree.add("", Module::Package);
            } else if let Some(folder) = path.strip_suffix("/__init__") {
                tree.add(folder, Module::Package);
            } else {
                tree.add(path, Module::File);
            }
        }
        tree
    }

    fn add(&mut self, path: &str, module: Module) {
        if let Some(known) = self.modules.get_mut(path) {
            *known = module.max(*known);
            return;
        }
        self.modules.insert(path.to_owned(), module);
        let (folder, name) = path.rsplit_once('/').unwrap_or(("", path));
        let folders = self.folders.entry(name.to_owned()).or_default();
        folders.push(folder.to_owned());
        if !folder.is_empty() {
            self.add(folder, Module::Folder);
        }
    }

    /// Can `a.b` be something in the project, wherever it lies?
    pub fn has(&self, parts: &[&str]) -> bool {
        let folders = parts.first().and_then(|first| self.folders.get(*first));
        let mut folders = folders.into_iter().flatten();
        folders.any(|folder| self.follow(folder.clone(), parts).is_some())
    }

    /// Has the project something for the whole name `a.b`, wherever it lies?
    fn has_whole(&self, parts: &[&str]) -> bool {
        let folders = parts.first().and_then(|first| self.folders.get(*first));
        let mut folders = folders.into_iter().flatten();
        folders.any(|folder| self.modules.contains_key(&inside(folder, &parts.join("/"))))
    }

    /// Can `a.b.c` mean the file `b.py` or `b/c.py` of the root, or something in it? Once a project is installed, its
    /// modules can have more in front: `ansible_collections.our.own.plugins.cart` is `plugins/cart.py`.
    fn has_end_of(&self, parts: &[&str]) -> bool {
        let ends = (1..parts.len()).map(|at| self.follow(String::new(), &parts[at..]));
        ends.max().flatten() > Some(Module::Folder)
    }

    /// The folders of a package `a.b` that have a module with this name, wherever they lie.
    pub fn around(&self, package: &[&str], name: &str) -> impl Iterator<Item = &str> {
        let package = package.join("/");
        let folders = self.folders.get(name).into_iter().flatten();
        let folders = folders.filter(move |folder| Path::new(folder).ends_with(&package));
        folders.map(String::as_str)
    }

    /// Where the search for `a.b` in this folder ends: at the first file or package, also when there is no
    /// `b` in it, or else at a folder `a/b`.
    pub fn end(&self, folder: &ProjectPath, parts: &[&str]) -> Option<Module> {
        self.follow(folder.as_str().to_owned(), parts)
    }

    fn follow(&self, mut path: String, parts: &[&str]) -> Option<Module> {
        let mut end = None;
        for part in parts {
            push(&mut path, part);
            end = self.modules.get(&path).copied();
            if end != Some(Module::Folder) {
                break;
            }
        }
        end
    }
}

/// The folders of the project as they are on the disk. Each is listed when somebody asks for it: the list of all files
/// would cost more than the rest of a question about definitions.
pub struct Folders<'c> {
    context: &'c Context,
    known: RefCell<HashMap<String, Rc<Folder>>>,
    /// What lies outside of the project at a path without an ending.
    installed: RefCell<HashMap<PathBuf, Option<Module>>>,
    /// Which packages say that others with their name belong to them.
    shared: RefCell<HashMap<Where, bool>>,
    /// These files count as if they were there.
    gone: Vec<ProjectPath>,
}

/// What an import can find in one of them.
#[derive(Debug, Default)]
pub struct Folder {
    /// The names of the files with code, and which of the [`ENDINGS`] each has.
    files: HashMap<String, [bool; 2]>,
    /// The names of the folders, and whether each is a package as soon as somebody has asked for that.
    folders: HashMap<String, OnceCell<bool>>,
    /// Which files it has of [`PACKAGE`], [`PROJECT`] and [`PYTEST`].
    settings: Vec<&'static str>,
    /// Is anything written in its `__init__.py`? In most packages it is empty.
    is_written: bool,
}

impl Folder {
    /// The names of everything in it. One that a file and a folder have comes twice.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        let names = self.files.keys().chain(self.folders.keys());
        names.map(String::as_str)
    }

    pub fn has(&self, name: &str) -> bool {
        self.files.contains_key(name) || self.folders.contains_key(name)
    }

    fn is_package(&self) -> bool {
        self.has_file("__init__")
    }

    pub fn has_file(&self, name: &str) -> bool {
        self.files.contains_key(name)
    }
}

/// A folder in which a module is searched, or the path of one that is found there, without an ending.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Where {
    Project(String),
    Installed(PathBuf),
}

impl Where {
    pub fn of(folder: &ProjectPath) -> Self {
        Self::Project(folder.as_str().to_owned())
    }
}

impl<'c> Folders<'c> {
    fn new(context: &'c Context) -> Self {
        Self {
            context,
            known: RefCell::default(),
            installed: RefCell::default(),
            shared: RefCell::default(),
            gone: vec![],
        }
    }

    /// What `a.b` leads to when it is searched in this folder.
    pub fn module(&self, folder: &ProjectPath, parts: &[&str]) -> Option<Module> {
        let mut path = folder.as_str().to_owned();
        let mut found = None;
        for part in parts {
            // Nothing lies in a file, also when a folder has the same name.
            if found == Some(Module::File) {
                return None;
            }
            found = Some(self.at(&path, part)?);
            push(&mut path, part);
        }
        found.or_else(|| match path.rsplit_once('/') {
            Some((folder, name)) => self.at(folder, name),
            None if path.is_empty() => Some(match self.listed("").is_package() {
                true => Module::Package,
                false => Module::Folder,
            }),
            None => self.at("", &path),
        })
    }

    /// Has a folder one of these files, which are all of [`PACKAGE`], [`PROJECT`] or [`PYTEST`]? It is not listed only for
    /// that.
    pub fn has_settings(&self, folder: &ProjectPath, names: &[&str]) -> bool {
        if let Some(known) = self.known.borrow().get(folder.as_str()) {
            return names.iter().any(|name| known.settings.contains(name));
        }
        let folder = self.context.root().absolute(folder);
        names.iter().any(|name| folder.join(name).is_file())
    }

    /// Is this a folder without an `__init__.py`? Then it has no file of its own.
    pub fn is_plain(&self, path: &str) -> bool {
        let (folder, name) = path.rsplit_once('/').unwrap_or(("", path));
        !name.is_empty() && self.at(folder, name) == Some(Module::Folder)
    }

    /// The files of the module at this path without an ending: `a.py` or `a/__init__.py`, and the same with `.pyi`.
    pub fn files_of(&self, module: &str) -> Vec<ProjectPath> {
        let (folder, name) = module.rsplit_once('/').unwrap_or(("", module));
        let (folder, name) = match self.at(folder, name) {
            Some(Module::Package) => (module, "__init__"),
            Some(Module::File) => (folder, name),
            Some(Module::Folder) | None => return vec![],
        };
        let listed = self.listed(folder);
        let endings = iter::zip(ENDINGS, listed.files[name]).filter(|(_, is_there)| *is_there);
        let files = endings
            .map(|(ending, _)| ProjectPath::new(&inside(folder, &format!("{name}.{ending}"))));
        files.flatten().collect()
    }

    /// What a search for `a.b` through these folders finds, and where.
    pub fn find(
        &self,
        folders: impl IntoIterator<Item = Where>,
        parts: &[&str],
    ) -> Option<(Module, Where)> {
        self.search(folders, parts).into_iter().next()
    }

    /// The same for `ty` when it knows some of these folders as extra ones. It searches for `a` in them, and then once more in
    /// the others. So there can be two packages, and what the second one has for `b` counts where the first has only a plain
    /// folder.
    pub fn find_twice(
        &self,
        extra: impl Iterator<Item = Where> + Clone,
        others: impl Iterator<Item = Where> + Clone,
        parts: &[&str],
    ) -> Option<(Module, Where)> {
        let (name, rest) = parts.split_at(1);
        let package = |found: Option<(Module, Where)>| {
            let (kind, place) = found?;
            (kind == Module::Package).then_some(place)
        };
        if !rest.is_empty()
            && let Some(first) = package(self.find(extra.clone(), name))
            && let Some(second) = package(self.find(others.clone(), name))
            && first != second
            && ![&first, &second].iter().any(|one| self.is_shared(one))
        {
            // Where the first has nothing it hides the second.
            self.enter(first.clone(), rest[0])?;
            return self.find([first, second], rest);
        }
        self.find(extra.chain(others), parts)
    }

    /// The first stub that these folders have for `a.b`.
    pub fn stub(&self, folders: impl IntoIterator<Item = Where>, parts: &[&str]) -> Option<Where> {
        let (name, package) = parts.split_last()?;
        let places = self.search(folders, package).into_iter();
        let mut stubs = places.filter_map(|(_, place)| {
            let (_, there) = self.enter(place, name)?;
            let is_stub = match &there {
                Where::Project(path) => {
                    let files = self.files_of(path);
                    files.iter().any(|file| file.name().ends_with(".pyi"))
                }
                Where::Installed(path) => {
                    let mut files = [path.join("__init__"), path.clone()].into_iter();
                    files.any(|file| file.with_extension("pyi").is_file())
                }
            };
            is_stub.then_some(there)
        });
        stubs.next()
    }

    /// Everything that is `a.b` together. The first file or package `a` hides all others, also when there is no `b` in
    /// it, and plain folders wherever they are.
    fn search(
        &self,
        folders: impl IntoIterator<Item = Where>,
        parts: &[&str],
    ) -> Vec<(Module, Where)> {
        let folders = folders.into_iter().map(|place| (Module::Folder, place));
        let mut found: Vec<_> = folders.collect();
        for part in parts {
            let around = found.into_iter().filter(|(kind, _)| *kind != Module::File);
            let mut all = around
                .filter_map(|(_, place)| self.enter(place, part))
                .peekable();
            let mut next = Vec::new();
            while let Some((kind, place)) = all.next() {
                let is_plain = kind == Module::Folder
                    || kind == Module::Package
                        // Most have no other one beside them, and need not be read.
                        && (!next.is_empty() || all.peek().is_some())
                        && self.is_shared(&place);
                if !is_plain {
                    next = vec![(kind, place)];
                    break;
                }
                next.push((kind, place));
            }
            found = next;
        }
        found
    }

    /// What has this name in a folder.
    fn enter(&self, folder: Where, name: &str) -> Option<(Module, Where)> {
        Some(match folder {
            Where::Project(mut path) => {
                let module = self.at(&path, name)?;
                push(&mut path, name);
                (module, Where::Project(path))
            }
            Where::Installed(mut path) => {
                path.push(name);
                (self.installed(&path)?, Where::Installed(path))
            }
        })
    }

    /// Many files import the same package, and each asks the disk several times.
    fn installed(&self, path: &Path) -> Option<Module> {
        if let Some(known) = self.installed.borrow().get(path) {
            return *known;
        }
        let module = module_at(path);
        let mut known = self.installed.borrow_mut();
        known.insert(path.to_owned(), module);
        module
    }

    /// Does a package say that others with its name belong to it? This was necessary as long as a folder without an
    /// `__init__.py` could be none.
    pub fn is_shared(&self, package: &Where) -> bool {
        if let Some(known) = self.shared.borrow().get(package) {
            return *known;
        }
        let is_shared = self.says_shared(package);
        let mut known = self.shared.borrow_mut();
        known.insert(package.clone(), is_shared);
        is_shared
    }

    fn says_shared(&self, package: &Where) -> bool {
        let folder = match package {
            Where::Project(path) => match ProjectPath::new(path) {
                Ok(path) => self.context.root().absolute(&path),
                Err(_) => return false,
            },
            Where::Installed(path) => path.clone(),
        };
        let mut texts = ["__init__.pyi", "__init__.py"]
            .iter()
            .filter_map(|name| self.context.read_outside(&folder.join(name)).ok());
        texts.next().is_some_and(|text| {
            text.as_str().lines().any(|line| {
                line.starts_with("__path__") && line.contains("extend_path(")
                    || line.starts_with("__import__(") && line.contains("declare_namespace(")
            })
        })
    }

    /// What has this name in a folder of the project.
    pub fn at(&self, folder: &str, name: &str) -> Option<Module> {
        let around = self.listed(folder);
        let inner = around.folders.get(name);
        let is_package = |known: &OnceCell<bool>| {
            *known.get_or_init(|| self.listed(&inside(folder, name)).is_package())
        };
        if inner.is_some_and(is_package) {
            Some(Module::Package)
        } else if around.files.contains_key(name) {
            Some(Module::File)
        } else {
            inner.map(|_| Module::Folder)
        }
    }

    /// What lies in a folder. Nothing when it is none, or cannot be read: then `ty` finds nothing in it either.
    pub fn listed(&self, path: &str) -> Rc<Folder> {
        if let Some(known) = self.known.borrow().get(path) {
            return known.clone();
        }
        let (around, name) = path.rsplit_once('/').unwrap_or(("", path));
        let known = self.known.borrow().get(around).cloned();
        if known.is_some_and(|around| !name.contains('.') && !around.folders.contains_key(name)) {
            // Often it is a module, and somebody wants to know whether it is a package.
            return Rc::default();
        }
        let mut folder = Folder::default();
        let on_disk = ProjectPath::new(path).map(|path| self.context.root().absolute(&path));
        let entries = on_disk.ok().and_then(|folder| fs::read_dir(folder).ok());
        for entry in entries.into_iter().flatten().flatten() {
            let name = entry.file_name();
            let Some(name) = name.to_str() else { continue };
            let settings = PACKAGE.iter().chain(&PROJECT).chain(&PYTEST);
            folder
                .settings
                .extend(settings.filter(|known| **known == name));
            // No import can write a dot in the name of a folder.
            if let Some((name, ending)) = name.rsplit_once('.') {
                if let Some(ending) = ENDINGS.iter().position(|known| *known == ending) {
                    folder.files.entry(name.to_owned()).or_default()[ending] = true;
                    let is_empty = |file: fs::Metadata| file.is_file() && file.len() == 0;
                    let is_written = || !entry.metadata().is_ok_and(is_empty);
                    folder.is_written |= name == "__init__" && is_written();
                }
            } else if let Ok(kind) = entry.file_type()
                && (kind.is_dir() || kind.is_symlink() && entry.path().is_dir())
            {
                folder.folders.insert(name.to_owned(), OnceCell::new());
            }
        }
        for gone in &self.gone {
            let inner = match path {
                "" => Some(gone.as_str()),
                _ => gone
                    .as_str()
                    .strip_prefix(path)
                    .and_then(|inner| inner.strip_prefix('/')),
            };
            match inner.map(|inner| inner.split_once('/').ok_or(inner)) {
                Some(Ok((name, _))) => {
                    folder.folders.entry(name.to_owned()).or_default();
                }
                Some(Err(name)) => {
                    if let Some((name, ending)) = name.rsplit_once('.')
                        && let Some(ending) = ENDINGS.iter().position(|known| *known == ending)
                    {
                        folder.files.entry(name.to_owned()).or_default()[ending] = true;
                    }
                }
                None => {}
            }
        }
        let folder = Rc::new(folder);
        let mut known = self.known.borrow_mut();
        known.insert(path.to_owned(), folder.clone());
        folder
    }
}

/// The path of what has this name in a folder.
pub fn inside(folder: &str, name: &str) -> String {
    let mut path = String::with_capacity(folder.len() + 1 + name.len());
    path.push_str(folder);
    push(&mut path, name);
    path
}

/// The path of a module without its ending.
pub fn joined(folder: &ProjectPath, parts: &[&str]) -> String {
    let mut path = folder.as_str().to_owned();
    parts.iter().for_each(|part| push(&mut path, part));
    path
}

fn push(path: &mut String, part: &str) {
    if !path.is_empty() {
        path.push('/');
    }
    path.push_str(part);
}

impl<'c> Files<'c> {
    pub fn new(context: &'c Context) -> Self {
        Self {
            context,
            tokens: RefCell::default(),
            imports: RefCell::default(),
            tables: RefCell::default(),
            tree: OnceCell::new(),
            modules: OnceCell::new(),
            changing: OnceCell::new(),
            own_names: OnceCell::new(),
            further: RefCell::default(),
            folders: Rc::new(Folders::new(context)),
        }
    }

    /// The same as if the project still had each of these files.
    pub fn having(context: &'c Context, files: &[ProjectPath]) -> Self {
        let is_gone = |path: &&ProjectPath| !context.root().absolute(path).exists();
        let folders = Folders {
            gone: files.iter().filter(is_gone).cloned().collect(),
            ..Folders::new(context)
        };
        Self {
            folders: Rc::new(folders),
            ..Self::new(context)
        }
    }

    /// The same project where some files have other texts.
    pub fn with<'t>(&self, texts: impl Iterator<Item = (&'t ProjectPath, &'t str)>) -> Self {
        let mut files = Self::new(self.context);
        files.folders = Rc::clone(&self.folders);
        for (path, text) in texts {
            files.keep(path, Tokens::of(text));
        }
        files
    }

    pub fn tokens(&self, path: &ProjectPath) -> Result<Rc<Tokens>, Unread> {
        if let Some(known) = self.tokens.borrow().get(path) {
            return Ok(known.clone());
        }
        let tokens = Tokens::new(self.context.read(path)?);
        Ok(self.keep(path, tokens))
    }

    /// The imports of a file, and nothing else of it when nobody has needed that so far.
    pub fn imports(&self, path: &ProjectPath) -> Result<Rc<Tokens>, Unread> {
        if let Some(known) = self.tokens.borrow().get(path) {
            return Ok(known.clone());
        }
        if let Some(known) = self.imports.borrow().get(path) {
            return Ok(known.clone());
        }
        let source = self.context.read(path)?;
        // They are as good as an import.
        let mut others = iter::once("pytest_plugins").chain(LOADERS);
        if others.any(|name| source.as_str().contains(name)) {
            return self.tokens(path);
        }
        let tokens = Rc::new(Tokens::of_imports(&source));
        let mut known = self.imports.borrow_mut();
        known.insert(path.clone(), tokens.clone());
        Ok(tokens)
    }

    /// What a file declares.
    pub fn outline(&self, path: &ProjectPath) -> Result<Arc<Outline>, Refusal> {
        Outline::of(self.context, path)
    }

    /// A file with settings. Nothing when it is not there or has another form.
    pub fn table(&self, path: &ProjectPath) -> Option<Rc<Table>> {
        let mut known = self.tables.borrow_mut();
        let table = known.entry(path.clone()).or_insert_with(|| {
            let text = self.context.read(path).ok()?;
            text.as_str().parse().ok().map(Rc::new)
        });
        table.clone()
    }

    /// Takes tokens that somebody else has read already.
    pub fn keep(&self, path: &ProjectPath, tokens: Tokens) -> Rc<Tokens> {
        let tokens = Rc::new(tokens);
        let mut known = self.tokens.borrow_mut();
        known.entry(path.clone()).or_insert(tokens).clone()
    }

    /// Can a file change where Python looks for modules, as far as its words say it?
    pub fn is_changing(&self, path: &ProjectPath) -> bool {
        if let Some(changing) = self.changing.get() {
            return changing.has(path);
        }
        // Somebody can have given another text than that on disk.
        if let Some(tokens) = self.tokens.borrow().get(path) {
            return search_path::is_changing(tokens.source().as_str());
        }
        // To open a file takes longer than everything else here.
        let folder = self.folders.listed(path.folder().as_str());
        let is_empty = path.name().starts_with("__init__.") && !folder.is_written;
        let text = (!is_empty).then(|| self.context.read(path).ok()).flatten();
        text.is_some_and(|text| search_path::is_changing(text.as_str()))
    }

    /// All files of the project.
    pub fn all(&self) -> Result<Vec<ProjectPath>, Refusal> {
        // A folder that cannot be listed is named by the search for the name of the question.
        let mut all = match self.context.unignored_files()? {
            Found::Complete(all) => all.into_items(),
            Found::Incomplete(some) => some.into_items(),
        };
        all.extend(self.folders.gone.iter().cloned());
        Ok(all)
    }

    /// Does the import that this token belongs to lead out of the project? What it names is nowhere in it then.
    pub fn is_foreign(&self, tokens: &Tokens, token: usize) -> Result<bool, Refusal> {
        let Some(import) = tokens.import_at(token).filter(|import| import.dots == 0) else {
            return Ok(false);
        };
        let mut names = import.names.iter();
        let named = names.find(|(parts, alias)| parts.contains(&token) || *alias == Some(token));
        let named = named.map_or(&[][..], |(parts, _)| parts);
        let parts = import.module.iter().chain(named);
        let parts: Vec<_> = parts.map(|part| tokens.text(*part)).collect();
        let tree = self.tree()?;
        if parts.is_empty() || tree.has(&parts) || tree.has_end_of(&parts) {
            return Ok(false);
        }
        Ok(!self.is_made_here(&parts)?)
    }

    /// Can the project have a module with this whole name? Where `a/b.py` is, it does not have `a.c`.
    pub fn can_have(&self, module: &[&str]) -> Result<bool, Refusal> {
        let tree = self.tree()?;
        Ok(tree.has_whole(module) || tree.has_end_of(module) || self.is_made_here(module)?)
    }

    /// Does a module belong to a package that is made here, by its name? Its files can lie in a folder with another one.
    fn is_made_here(&self, parts: &[&str]) -> Result<bool, Refusal> {
        let own = self.own_names()?;
        let mut packages = (1..=parts.len()).map(|end| parts[..end].join(".").to_lowercase());
        Ok(packages.any(|package| own.contains(&package)))
    }

    /// The names of the packages that are made here. Their folders can be called otherwise, as with
    /// `package-dir = {"shop" = "source"}`.
    fn own_names(&self) -> Result<&HashSet<String>, Refusal> {
        if let Some(known) = self.own_names.get() {
            return Ok(known);
        }
        let mut names = HashSet::default();
        let tree = self.tree()?;
        for path in &tree.settings {
            let Ok(text) = self.context.read(path) else {
                continue;
            };
            for line in text.as_str().lines() {
                let key = line.split('=').next().unwrap_or_default().trim();
                if key == "name" {
                    let words = line.split(|c| !in_name(c) && !matches!(c, '-' | '.'));
                    names.extend(words.map(|word| word.replace(['-', '.'], "_").to_lowercase()));
                }
            }
            if path.name() != "pyproject.toml" {
                let named = self.package_dirs(path).into_iter();
                names.extend(named.map(|(name, _)| name.to_lowercase()));
                continue;
            }
            let table = self.table(path).unwrap_or_default();
            let mut left: Vec<_> = RENAMED.iter().filter_map(|at| tool(&table, at)).collect();
            while let Some(value) = left.pop() {
                let mut add = |text: &str| {
                    let text = text.strip_suffix(".py").unwrap_or(text);
                    names.insert(text.trim_matches('/').replace('/', ".").to_lowercase());
                };
                match value {
                    toml::Value::String(text) => add(text),
                    toml::Value::Array(all) => left.extend(all),
                    toml::Value::Table(all) => {
                        all.keys().for_each(|key| add(key));
                        left.extend(all.values());
                    }
                    _ => {}
                }
            }
        }
        if tree.modules.get("") == Some(&Module::Package) {
            let folder = self.context.root().path().file_name();
            names.extend(folder.map(|name| name.to_string_lossy().to_lowercase()));
        }
        Ok(self.own_names.get_or_init(|| names))
    }

    /// What `setup.cfg` or `setup.py` says about the folders of packages: the name of each and its folder. One without a
    /// name is for all others.
    pub fn package_dirs(&self, settings: &ProjectPath) -> Vec<(String, String)> {
        if settings.name() != "setup.cfg" {
            let Ok(tokens) = self.tokens(settings) else {
                return vec![];
            };
            return setup_package_dirs(&tokens);
        }
        let Ok(text) = self.context.read(settings) else {
            return vec![];
        };
        let text = text.as_str();
        let mut values = Vec::new();
        for (at, key) in text.match_indices("package_dir") {
            let line_start = text[..at].rfind('\n').map_or(0, |end| end + 1);
            if !text[line_start..at].trim().is_empty() {
                continue;
            }
            let value = text[at + key.len()..].trim_start_matches([' ', '\t']);
            let Some(value) = value.strip_prefix(['=', ':']) else {
                continue;
            };
            // It goes on as long as its lines start further right.
            let mut lines = value.match_indices('\n');
            let next = lines.find(|(at, _)| !value[at + 1..].starts_with([' ', '\t']));
            values.push(&value[..next.map_or(value.len(), |(at, _)| at)]);
        }
        let parts = values.iter().flat_map(|value| value.split([',', '\n']));
        let named = parts.filter_map(|part| {
            let (name, folder) = part.split_once([':', '='])?;
            let [name, folder] = [name, folder].map(|word| word.trim().trim_matches(['"', '\'']));
            Some((name.to_owned(), folder.to_owned()))
        });
        named.collect()
    }

    pub fn tree(&self) -> Result<&Tree, Refusal> {
        if let Some(known) = self.tree.get() {
            return Ok(known);
        }
        let tree = Tree::new(&self.all()?);
        Ok(self.tree.get_or_init(|| tree))
    }

    /// Has anybody listed the files of the project? That takes longer than most definitions.
    pub fn is_listed(&self) -> bool {
        self.changing.get().is_some() || self.modules.get().is_some()
    }

    /// The folders in which the project has a file or a package for this whole module, wherever they lie. This costs much
    /// less than the tree.
    pub fn with_module(&self, module: &[&str]) -> Vec<ProjectPath> {
        let modules = self.modules.get_or_init(|| {
            let mut modules = HashMap::<_, Vec<_>>::default();
            let mut files = self.all().unwrap_or_default();
            files.retain(|file| Language::of(file) == Some(Language::Python));
            for file in files {
                let name = module_path(&file).rsplit('/').next().unwrap_or_default();
                modules.entry(name.to_owned()).or_default().push(file);
            }
            modules
        });
        let files = module.last().and_then(|name| modules.get(*name));
        let folders = files.into_iter().flatten().filter_map(|file| {
            let folder = module_path(file).strip_suffix(&*module.join("/"))?;
            let is_whole = folder.is_empty() || folder.ends_with('/');
            ProjectPath::new(folder).ok().filter(|_| is_whole)
        });
        // A module can have a stub beside it.
        let folders: BTreeSet<_> = folders.collect();
        folders.into_iter().collect()
    }

    /// Are the files listed already?
    pub fn has_tree(&self) -> bool {
        self.tree.get().is_some()
    }
}

/// Extracts string entries from `package_dir` dict literals (or assignments to a variable referenced by `package_dir`)
/// in a Python `setup.py`.
fn setup_package_dirs(tokens: &Tokens) -> Vec<(String, String)> {
    let source = tokens.source().as_str();
    let mut dicts = Vec::new();
    let mut names = Vec::new();
    for at in 0..tokens.len() {
        let assign = match tokens.kind(at) {
            Some(Kind::Name) if tokens.is(at, "package_dir") => {
                if tokens.is(at + 1, "=") {
                    Some(at + 1)
                } else if tokens.statement(at) == at && tokens.is(at + 1, ":") {
                    (at + 2..tokens.len())
                        .take_while(|i| tokens.kind(*i) != Some(Kind::End))
                        .find(|i| tokens.bracket(*i).is_none() && tokens.is(*i, "="))
                } else {
                    None
                }
            }
            Some(Kind::Text)
                if &source[tokens.content(at)] == "package_dir" && tokens.is(at + 1, ":") =>
            {
                Some(at + 1)
            }
            _ => None,
        };
        let Some(assign) = assign else {
            continue;
        };
        let rhs = assign + 1;
        if tokens.is(rhs, "{") {
            dicts.push(rhs);
        } else if tokens.kind(rhs) == Some(Kind::Name)
            && matches!(tokens.text(rhs + 1), "" | "," | ")" | "}")
        {
            let var = tokens.text(rhs);
            if var != "package_dir" && !names.contains(&var) {
                names.push(var);
            }
        }
    }
    if !names.is_empty() {
        for at in 0..tokens.len() {
            if tokens.kind(at) == Some(Kind::Name)
                && names.contains(&tokens.text(at))
                && tokens.statement(at) == at
            {
                let mut assign = at + 1;
                if tokens.is(assign, ":") {
                    let eq = (assign + 1..tokens.len())
                        .take_while(|i| tokens.kind(*i) != Some(Kind::End))
                        .find(|i| tokens.bracket(*i).is_none() && tokens.is(*i, "="));
                    let Some(eq) = eq else { continue };
                    assign = eq;
                }
                if tokens.is(assign, "=") && tokens.is(assign + 1, "{") {
                    dicts.push(assign + 1);
                }
            }
        }
    }
    let mut out = Vec::new();
    for open in dicts {
        for at in open + 1..tokens.len() {
            if tokens.bracket(at).is_none_or(|bracket| bracket < open) {
                break;
            }
            if tokens.bracket(at) != Some(open) {
                continue;
            }
            if tokens.is(at, "}") {
                break;
            }
            if tokens.kind(at) == Some(Kind::Text)
                && tokens.is(at + 1, ":")
                && tokens.kind(at + 2) == Some(Kind::Text)
                && matches!(tokens.text(at + 3), "," | "}")
            {
                let name = source[tokens.content(at)].trim().to_owned();
                let folder = source[tokens.content(at + 2)].trim().to_owned();
                out.push((name, folder));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use oma_code_core::testing::Project;

    use super::*;

    #[test]
    fn imports_that_lead_out_of_the_project() {
        let project = Project::new(&[
            ("src/shop/__init__.py", ""),
            ("docs/django/pages.py", ""),
            ("src/google/ours/a.pyi", ""),
            ("texts/f.txt", ""),
        ]);
        let context = project.context();
        let files = Files::new(&context);
        for (line, name, is_foreign) in [
            ("from shop import Cart", "Cart", false),
            ("from shop.gone import Cart", "Cart", false),
            ("import shop.gone as gone", "gone", false),
            ("from . import django", "django", false),
            // Only a folder has the same name.
            ("from django.urls import path", "path", true),
            ("from django import urls", "urls", true),
            ("from django import pages", "pages", false),
            ("from google.cloud import a", "a", true),
            ("from google.ours import a as b", "b", false),
            ("import texts", "texts", true),
            ("import os.path", "path", true),
        ] {
            let tokens = Tokens::of(line);
            let token = tokens.at(line.rfind(name).unwrap()).unwrap();
            assert_eq!(files.is_foreign(&tokens, token), Ok(is_foreign), "{line}");
        }
    }

    /// What is installed can be called otherwise than the folders here, or have more in front.
    #[test]
    fn imports_that_have_another_name_than_their_folder() {
        for (files, line, is_foreign) in [
            (
                &["plugins/tools/cart.py"][..],
                "from all.our.plugins.tools.cart import Cart",
                false,
            ),
            (
                &["plugins/tools/cart.py"],
                "from all.our.plugins.tools import cart as Cart",
                false,
            ),
            (
                &["plugins/tools/cart.py"],
                "from all.our.plugins.tools import Cart",
                true,
            ),
            (
                &["plugins/tools/cart.py"],
                "from all.our.tools.cart import Cart",
                true,
            ),
            // The project itself is a package.
            (
                &["__init__.py", "cart.py"],
                "from shop.cart import Cart",
                false,
            ),
            (&["source/__init__.py"], "from shop import Cart", true),
            (
                &["source/__init__.py", "pyproject.toml"],
                "from shop import Cart",
                false,
            ),
            (
                &["source/__init__.py", "setup.py"],
                "from shop import Cart",
                false,
            ),
            (
                &["source/__init__.py", "setup.py"],
                "from other import Cart",
                true,
            ),
        ] {
            let text = |file: &&'static str| match *file {
                "pyproject.toml" => (*file, "[project]\nname = 'Shop'\n"),
                "setup.py" => (*file, "setup(\n    package_dir={'shop': 'source'},\n)\n"),
                _ => (*file, ""),
            };
            let texts: Vec<_> = files.iter().map(text).collect();
            let project = Project::new(&texts);
            let context = project.context();
            let tokens = Tokens::of(line);
            let token = tokens.at(line.rfind("Cart").unwrap()).unwrap();
            let found = Files::new(&context).is_foreign(&tokens, token);
            assert_eq!(found, Ok(is_foreign), "{line} {files:?}");
        }
        let project = Project::new(&[("__init__.py", "")]);
        let context = project.context();
        let folder = context.root().path().file_name().unwrap().to_owned();
        let folder = folder.to_string_lossy().to_lowercase();
        assert!(Files::new(&context).own_names().unwrap().contains(&folder));
    }

    /// The build tools have several forms for that, and setuptools reads three files.
    #[test]
    fn packages_whose_folder_is_called_otherwise() {
        for (file, text) in [
            (
                "pyproject.toml",
                "[tool.setuptools]\npackage-dir = {tools = 'source', 'company.shop' = 'shop'}\n",
            ),
            (
                "pyproject.toml",
                "[tool.setuptools.package-dir]\ntools = 'source'\n'company.shop' = 'shop'\n",
            ),
            (
                "setup.cfg",
                "[options]\npackage_dir =\n    tools = source\n    company.shop = shop\n\nother = 1\n",
            ),
            (
                "setup.cfg",
                "[options]\npackage_dir = tools=source, company.shop=shop\r\nother = 1\r\n",
            ),
            (
                "setup.py",
                "setup(name='x', package_dir={'tools': 'source', 'company.shop': 'shop'}, other=1)\n",
            ),
            (
                "setup.py",
                "package_dir = {\n    \"tools\": \"source\",\n    \"company.shop\": \"shop\",\n}\n\
                 setup(package_dir=package_dir, other={'other': 1})\n",
            ),
            (
                "setup.py",
                "FOLDERS = {'tools': 'source', 'company.shop': 'shop'}\nsetup(package_dir=FOLDERS)\n",
            ),
            (
                "pyproject.toml",
                "[tool.poetry]\npackages = [\n    { include = 'x', to = 'tools' },\n    \
                 { include = 'y', from = 'z', to = 'company/shop' },\n]\n",
            ),
            (
                "pyproject.toml",
                "[tool.hatch.build.targets.wheel.sources]\nsource = 'tools'\nshop = 'company/shop'\n",
            ),
            (
                "pyproject.toml",
                "[tool.scikit-build.wheel.packages]\ntools = 'source'\n'company/shop' = 'shop'\n",
            ),
        ] {
            let project = Project::new(&[(file, text), ("source/__init__.py", "")]);
            let context = project.context();
            let files = Files::new(&context);
            for (line, is_foreign) in [
                ("from tools.cart import Cart", false),
                ("from company.shop.cart import Cart", false),
                ("from company import shop as Cart", false),
                // Others can have this name in front as well.
                ("from company.far import Cart", true),
                ("from other import Cart", true),
            ] {
                let tokens = Tokens::of(line);
                let token = tokens.at(line.rfind("Cart").unwrap()).unwrap();
                let found = files.is_foreign(&tokens, token);
                assert_eq!(found, Ok(is_foreign), "{line} {text}");
            }
        }
    }

    #[test]
    fn where_a_search_finds_a_module() {
        let project = Project::new(&[
            ("a/one/__init__.py", ""),
            ("a/one/x.py", ""),
            ("a/two/x.py", ""),
            ("a/three/x.py", ""),
            ("b/one/y.py", ""),
            ("b/two/y.pyi", ""),
            ("b/three.py", ""),
            ("b/four.py", ""),
            ("b/four.pyi", ""),
            ("b/four/x.py", ""),
        ]);
        let context = project.context();
        let files = Files::new(&context);
        let folders = ["a", "b"].map(|folder| ProjectPath::new(folder).unwrap());
        for (module, found) in [
            ("one", Some((Module::Package, "a/one"))),
            ("one.x", Some((Module::File, "a/one/x"))),
            // The package is found, and nobody looks for another one.
            ("one.y", None),
            // These are only folders.
            ("two", Some((Module::Folder, "a/two"))),
            ("two.x", Some((Module::File, "a/two/x"))),
            ("two.y", Some((Module::File, "b/two/y"))),
            // A file counts more than a folder without an `__init__.py`.
            ("three", Some((Module::File, "b/three"))),
            ("three.x", None),
            // Nothing lies in a file, also when a folder has its name.
            ("four", Some((Module::File, "b/four"))),
            ("four.x", None),
            ("five", None),
        ] {
            let parts: Vec<_> = module.split('.').collect();
            let there = files.folders.find(folders.iter().map(Where::of), &parts);
            let found = found.map(|(kind, path)| (kind, Where::Project(path.to_owned())));
            assert_eq!(there, found, "{module}");
        }
        let [a, b] = folders;
        let module = |folder, parts: &[&str]| files.folders.module(folder, parts);
        assert_eq!(module(&a, &["one", "x"]), Some(Module::File));
        assert_eq!(module(&a, &["one", "y"]), None);
        assert_eq!(module(&a, &["gone", "y"]), None);
        assert_eq!(module(&a, &["one"]), Some(Module::Package));
        assert_eq!(module(&a, &[]), Some(Module::Folder));
        assert_eq!(module(&b, &["four"]), Some(Module::File));
        assert_eq!(module(&b, &["four", "x"]), None);
        let files_of = |module| {
            let files = files.folders.files_of(module).into_iter();
            files.map(|file| file.to_string()).collect::<Vec<_>>()
        };
        assert_eq!(files_of("a/one"), ["a/one/__init__.py"]);
        assert_eq!(files_of("b/four"), ["b/four.py", "b/four.pyi"]);
        assert_eq!(files_of("a/two"), [""; 0]);
        assert_eq!(files_of("a/one/y"), [""; 0]);
        assert_eq!(module(&ProjectPath::root(), &[]), Some(Module::Folder));
        project.write("__init__.py", "");
        let later = Files::new(&context);
        let root = later.folders.module(&ProjectPath::root(), &[]);
        assert_eq!(root, Some(Module::Package));
        let tree = files.tree().unwrap();
        assert_eq!(tree.end(&a, &["one", "y"]), Some(Module::Package));
        assert_eq!(tree.end(&a, &["two", "y"]), None);
        assert_eq!(tree.end(&b, &["two"]), Some(Module::Folder));
        assert!(Module::Folder < Module::File);
    }

    /// A package can say in its own file that others with its name belong to it.
    #[test]
    fn packages_that_lie_in_several_folders() {
        let extend = "__path__ = __import__('pkgutil').extend_path(__path__, __name__)\n";
        let declare = "__import__('pkg_resources').declare_namespace(__name__)\n";
        let project = Project::new(&[
            ("a/one/__init__.py", extend),
            ("a/one/x.py", ""),
            ("b/one/__init__.py", declare),
            ("b/one/y.py", ""),
            ("a/two/__init__.py", extend),
            ("a/two/x.py", ""),
            ("b/two/__init__.py", ""),
            ("a/three/__init__.py", ""),
            ("b/three/__init__.py", extend),
            ("b/three/y.py", ""),
            ("a/four/x.py", ""),
            ("b/four/__init__.py", extend),
            ("b/four/y.py", ""),
        ]);
        let context = project.context();
        let files = Files::new(&context);
        for (module, found) in [
            ("one", Some((Module::Package, "a/one"))),
            ("one.x", Some((Module::File, "a/one/x"))),
            ("one.y", Some((Module::File, "b/one/y"))),
            // One that says nothing hides them, also from behind.
            ("two", Some((Module::Package, "b/two"))),
            ("two.x", None),
            ("three.y", None),
            ("four", Some((Module::Folder, "a/four"))),
            ("four.y", Some((Module::File, "b/four/y"))),
        ] {
            let parts: Vec<_> = module.split('.').collect();
            let folders = ["a", "b"].map(|folder| Where::Project(folder.to_owned()));
            let there = files.folders.find(folders, &parts);
            let found = found.map(|(kind, path)| (kind, Where::Project(path.to_owned())));
            assert_eq!(there, found, "{module}");
        }
        // It is the same with those that are installed.
        let installed =
            ["a", "b"].map(|folder| Where::Installed(project.root().path().join(folder)));
        let there = files.folders.find(installed, &["one", "y"]);
        let y = project.root().path().join("b/one/y");
        assert_eq!(there, Some((Module::File, Where::Installed(y))));
    }

    #[test]
    fn packages_with_the_same_name_in_extra_folders() {
        let project = Project::new(&[
            ("a/one/__init__.py", ""),
            ("a/one/x.py", ""),
            ("a/one/plain/x.py", ""),
            ("a/one/plains/x.py", ""),
            ("a/two/__init__.py", ""),
            ("a/two/plain/x.py", ""),
            ("b/one/__init__.py", ""),
            ("b/one/x/__init__.py", ""),
            ("b/one/y.py", ""),
            ("b/one/plain/__init__.py", ""),
            ("b/one/plain/y.py", ""),
            ("b/one/plains/y.py", ""),
            (
                "b/two/__init__.py",
                "__path__ = extend_path(__path__, __name__)",
            ),
            ("b/two/plain/__init__.py", ""),
        ]);
        let context = project.context();
        let files = Files::new(&context);
        for (extra, other, module, found) in [
            ("a", "b", "one", Some((Module::Package, "a/one"))),
            ("a", "b", "one.x", Some((Module::File, "a/one/x"))),
            ("a", "b", "one.y", None),
            (
                "a",
                "b",
                "one.plain",
                Some((Module::Package, "b/one/plain")),
            ),
            ("a", "b", "one.plain.x", None),
            (
                "a",
                "b",
                "one.plain.y",
                Some((Module::File, "b/one/plain/y")),
            ),
            (
                "a",
                "b",
                "one.plains.x",
                Some((Module::File, "a/one/plains/x")),
            ),
            (
                "a",
                "b",
                "one.plains.y",
                Some((Module::File, "b/one/plains/y")),
            ),
            (
                "b",
                "a",
                "one.plain",
                Some((Module::Package, "b/one/plain")),
            ),
            ("b", "a", "one.plain.x", None),
            ("a", "a", "one.plain", Some((Module::Folder, "a/one/plain"))),
            // A package that others belong to is hidden like a plain folder.
            ("a", "b", "two.plain", Some((Module::Folder, "a/two/plain"))),
        ] {
            let parts: Vec<_> = module.split('.').collect();
            let [extra, other] = [extra, other].map(|folder| Where::Project(folder.to_owned()));
            let [extra, other] = [extra, other].map(iter::once);
            let there = files.folders.find_twice(extra, other, &parts);
            let found = found.map(|(kind, path)| (kind, Where::Project(path.to_owned())));
            assert_eq!(there, found, "{module}");
        }
    }

    #[test]
    fn stubs_in_several_folders() {
        let project = Project::new(&[
            ("a/one/x.py", ""),
            ("b/one/x.pyi", ""),
            ("b/one/y/__init__.pyi", ""),
            ("a/two/__init__.py", ""),
            ("b/two/x.pyi", ""),
        ]);
        let context = project.context();
        let files = Files::new(&context);
        for (module, found) in [
            ("one.x", Some("b/one/x")),
            ("one.y", Some("b/one/y")),
            ("one", None),
            // The package hides the plain folder.
            ("two.x", None),
        ] {
            let parts: Vec<_> = module.split('.').collect();
            let folders = ["a", "b"].map(|folder| Where::Project(folder.to_owned()));
            let there = files.folders.stub(folders, &parts);
            let found = found.map(|path| Where::Project(path.to_owned()));
            assert_eq!(there, found, "{module}");
        }
    }

    /// `ty` goes through a link like any other folder.
    #[cfg(unix)]
    #[test]
    fn folders_that_are_links() {
        use std::os::unix::fs::symlink;

        let project = Project::new(&[("lib/one/x.py", ""), ("app/a.py", "")]);
        let app = project.root().path().join("app");
        symlink("../lib/one", app.join("two")).unwrap();
        symlink("gone", app.join("three")).unwrap();
        let context = project.context();
        let files = Files::new(&context);
        let app = ProjectPath::new("app").unwrap();
        let module = |parts: &[&str]| files.folders.module(&app, parts);
        assert_eq!(module(&["two", "x"]), Some(Module::File));
        assert_eq!(module(&["three"]), None);
    }

    #[test]
    fn package_dirs_ignores_comments_and_unrelated_entries() {
        let parse = |text: &str| {
            let project = Project::new(&[("setup.py", text)]);
            let context = project.context();
            let files = Files::new(&context);
            files.package_dirs(&ProjectPath::new("setup.py").unwrap())
        };
        // `package_dir` only in a comment must not scan the whole file.
        assert_eq!(
            parse(
                "# package_dir = {'fake': 'dir'}\nsetup(name='x', url='https://example.com', other={'other': 'src'})\n"
            ),
            Vec::<(String, String)>::new()
        );
        // Unresolved variable or call must not scan arbitrary dicts/kwargs.
        assert_eq!(
            parse("setup(name='x', package_dir=get_dirs(), extras={'other': 'src'})\n"),
            Vec::<(String, String)>::new()
        );
        assert_eq!(
            parse("setup(name='x', package_dir=EXTERNAL, extras={'other': 'src'})\n"),
            Vec::<(String, String)>::new()
        );
        // Variable assigned to a dict literal only reads that dict, not unrelated dicts.
        assert_eq!(
            parse(
                "FOLDERS = {'tools': 'source', '': 'src'}\n\
                 OTHER = {'other': 'bad'}\n\
                 setup(name='x', package_dir=FOLDERS, extras={'extra': 'val'})\n"
            ),
            vec![
                ("tools".to_owned(), "source".to_owned()),
                (String::new(), "src".to_owned()),
            ]
        );
        // Dict literal passed via kwargs dict.
        assert_eq!(
            parse(
                "kwargs = {'package_dir': {'tools': 'source'}, 'other': {'bad': 'dir'}}\nsetup(**kwargs)\n"
            ),
            vec![("tools".to_owned(), "source".to_owned())]
        );
    }

    #[test]
    fn a_file_is_read_once() {
        let project = Project::new(&[("a.py", "a")]);
        let context = project.context();
        let files = Files::new(&context);
        let path = ProjectPath::new("a.py").unwrap();
        let first = files.tokens(&path).unwrap();
        assert!(Rc::ptr_eq(&first, &files.keep(&path, Tokens::of("b"))));
        assert!(files.tokens(&ProjectPath::new("b.py").unwrap()).is_err());
    }
}
