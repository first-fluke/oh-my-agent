//! The files between an import path and the declaration of a name, found in the texts alone.
//!
//! Often an import leads to a file that only passes the name on. The compiler would load everything that any
//! of these files imports; here only the trail of the one name is followed: by relative paths, `paths`,
//! packages of the repository and the types of installed ones. What a name means is still for the compiler
//! to say. This only decides what it gets to see.

use std::cell::{RefCell, RefMut};
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;
use std::sync::Arc;

use oma_code_core::{Language, ProjectPath, SourceText, Word};
use rustc_hash::FxHashMap as HashMap;
use serde_json::Value;

use crate::config::{Built, Config, Configs, Options, Told};
use crate::disk::{Disk, bare, folder, is_in_output, join, upward};
use crate::graph::{Part, is_mixed, modules_in, paths_in, tags_from};
use crate::names::Texts;
use crate::own::{Own, is_usual, package, without_file_ending};
use crate::packages::Places;
use crate::program::{Guests, Project};
use crate::statements::{ALL, DEFAULT, Passed, Reader, Statements, Token};

/// Files by the config that decides about their imports, see [`Configs::deciding`].
pub type Decided = BTreeMap<Rc<str>, BTreeSet<ProjectPath>>;

/// What the compiler has to be told about files to which it goes on by itself.
#[derive(Debug, Default)]
pub struct Followed {
    /// Those whose imports another config explains.
    pub decided: Decided,
    /// What a build makes, and one of them imports it.
    pub built: BTreeSet<Rc<Built>>,
}

/// In place of a name: only the module itself, whatever it takes from others.
pub const FILE: &str = "";

/// Conditions in a `package.json` that an import seldom has.
const SELDOM: [&str; 6] = [
    "require",
    "browser",
    "worker",
    "deno",
    "react-native",
    "edge-light",
];

/// `import { name } from "path"`, as it stands in a file.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Import {
    /// The absolute path of the file.
    pub file: String,
    pub path: String,
    /// The name in the module: [`DEFAULT`] when it has none, [`ALL`] for everything in it, and [`FILE`] for
    /// nothing of that.
    pub name: String,
}

impl Import {
    pub fn new(file: &str, path: &str, name: &str) -> Self {
        let [file, path, name] = [file, path, name].map(str::to_owned);
        Self { file, path, name }
    }
}

/// Where an import leads.
#[derive(Debug, Default)]
pub struct Way {
    /// The files on it, by their absolute paths, up to the one with the declaration.
    pub files: BTreeSet<String>,
    /// Imports on it whose module nobody finds.
    pub lost: BTreeSet<Import>,
    /// Imports by which it leaves the repository.
    pub foreign: BTreeSet<Import>,
}

/// Where import paths lead, by the place in which files find their packages.
pub type Known = RefCell<HashMap<Rc<str>, HashMap<String, Option<String>>>>;

pub struct Ways<'q> {
    disk: &'q Disk<'q>,
    own: &'q Own<'q>,
    configs: &'q Configs<'q>,
    texts: &'q Texts<'q>,
    /// The files of packages that were read.
    packed: RefCell<HashMap<String, Rc<Statements>>>,
    /// Which file an import path means in a folder.
    modules: RefCell<HashMap<(String, String), Option<String>>>,
    /// Import paths of own packages, without their endings, and the folders with files that have them.
    own_paths: RefCell<BTreeMap<String, BTreeSet<ProjectPath>>>,
    /// What the compiler is told because of them, until there is a new one.
    told: RefCell<Option<Told>>,
    /// Files with an import of what a build makes.
    built: RefCell<BTreeMap<ProjectPath, BTreeSet<Rc<Built>>>>,
    ways: RefCell<HashMap<Import, Rc<Way>>>,
    places: Places,
    /// What is known about imports of packages, by the [`meaning`](Config::meaning) of the configs for which it holds.
    known: RefCell<HashMap<String, Rc<Known>>>,
    /// What files of packages mean for a project that has them.
    parts: RefCell<HashMap<String, Arc<Part>>>,
    /// The same of the files of whole projects, for [`all_parts`](Self::all_parts).
    scanned: RefCell<Vec<(String, Part)>>,
}

impl<'q> Ways<'q> {
    pub fn new(
        disk: &'q Disk<'q>,
        own: &'q Own<'q>,
        configs: &'q Configs<'q>,
        texts: &'q Texts<'q>,
    ) -> Self {
        Self {
            disk,
            own,
            configs,
            texts,
            packed: RefCell::default(),
            modules: RefCell::default(),
            own_paths: RefCell::default(),
            told: RefCell::default(),
            built: RefCell::default(),
            ways: RefCell::default(),
            places: Places::default(),
            known: RefCell::default(),
            parts: RefCell::default(),
            scanned: RefCell::default(),
        }
    }

    /// Where the files in a folder find their packages.
    pub fn place(&self, home: &str) -> Rc<str> {
        self.places.of(self.disk, home)
    }

    /// What is known about imports of packages in all projects whose configs say the same about them as this one.
    pub fn known_by(&self, config: Option<&Config>) -> Rc<Known> {
        let meaning = config.map_or("", Config::meaning);
        let mut known = self.known.borrow_mut();
        known.entry(meaning.to_owned()).or_default().clone()
    }

    /// The files of packages that somebody has read, and what they mean for a project that has them.
    pub fn parts(&self) -> &RefCell<HashMap<String, Arc<Part>>> {
        &self.parts
    }

    /// Keeps what the files of a whole project mean. These are many, and hardly anybody asks for a single one of them. So they
    /// only get sorted when somebody does.
    pub fn keep(&self, scanned: Vec<(String, Part)>) {
        self.scanned.borrow_mut().extend(scanned);
    }

    /// The [`parts`](Self::parts), and all that somebody has kept.
    pub fn all_parts(&self) -> RefMut<'_, HashMap<String, Arc<Part>>> {
        let mut parts = self.parts.borrow_mut();
        let scanned = self.scanned.take().into_iter();
        parts.extend(scanned.map(|(file, part)| (file, Arc::new(part))));
        parts
    }

    /// Adds import paths that begin with a package of the repository, without their endings, and the folders with files that
    /// have them.
    pub fn add_paths(&self, paths: BTreeMap<String, BTreeSet<ProjectPath>>) {
        let mut own_paths = self.own_paths.borrow_mut();
        for (path, folders) in paths {
            own_paths.entry(path).or_default().extend(folders);
        }
        self.told.take();
    }

    /// Adds files with an import of what a build makes.
    pub fn add_built(&self, built: impl Iterator<Item = (ProjectPath, Rc<Built>)>) {
        let mut all = self.built.borrow_mut();
        for (file, built) in built {
            all.entry(file).or_default().insert(built);
        }
    }

    /// Adds the files on these ways to a project. Is there anything new?
    pub fn extend<'i>(
        &self,
        project: &mut Project,
        imports: impl Iterator<Item = &'i Import>,
    ) -> bool {
        let old = (project.others.len(), project.outside.len());
        for import in imports {
            for file in &self.follow(import).files {
                match self.inside(file) {
                    Some(file) if project.files.contains(&file) => {}
                    Some(file) => drop(project.others.insert(file)),
                    None => drop(project.outside.insert(file.clone())),
                }
            }
        }
        // They can lie in a package of the repository that the compiler does not find by itself.
        let options = self.options(project.config.as_deref());
        let is_new = options != project.options;
        project.options = options;
        is_new || old != (project.others.len(), project.outside.len())
    }

    /// Puts a file into a project because it declares more under these names, with `declare module "./cart"` for
    /// example. That line imports nothing, and the compiler ignores it as long as `./cart` is missing. So the files on
    /// the way to these names come, too.
    pub fn grow<'n>(
        &self,
        project: &mut Project,
        file: &ProjectPath,
        names: impl Iterator<Item = &'n str>,
    ) {
        let full = &self.disk.full(file);
        let text = self.text(full);
        let paths: Vec<_> = modules_in(text.as_str()).collect();
        let imports = names.flat_map(|name| {
            let paths = paths.iter();
            paths.map(move |path| Import::new(full, path, name))
        });
        let imports: Vec<_> = imports.collect();
        project.others.insert(file.clone());
        self.extend(project, imports.iter());
    }

    /// Follows an import to the declaration of its name.
    pub fn follow(&self, import: &Import) -> Rc<Way> {
        if let Some(known) = self.ways.borrow().get(import) {
            return known.clone();
        }
        let mut trail = Trail::new(self, false);
        if !trail.lead(&import.file, &import.path, &import.name) {
            // It is declared in a way that nobody sees here, like `export const { total } = cart`. Then every
            // file on the way counts that has the word.
            trail = Trail::new(self, true);
            trail.lead(&import.file, &import.path, &import.name);
        }
        let way = Rc::new(trail.way);
        let mut ways = self.ways.borrow_mut();
        ways.insert(import.clone(), way.clone());
        way
    }

    /// Does an import certainly lead out of the repository: into a package, or to a file that is no source,
    /// like `./logo.svg`? What such a file means is declared somewhere for all of its kind.
    pub fn is_elsewhere(&self, import: &Import) -> bool {
        let Some(file) = self.inside(&import.file) else {
            return true;
        };
        if !import.path.starts_with('.') {
            return self.own.is_elsewhere(&import.path, &file);
        }
        // `./logo.svg?url`
        let path = import.path.split('?').next().unwrap_or_default();
        let full = join(folder(&import.file).unwrap_or_default(), path);
        let has_code = self.inside(&full).is_some_and(|path| is_mixed(&path));
        !has_code && self.disk.is_file(&full) && self.module(&import.file, &import.path).is_none()
    }

    /// The import by which a file has a name, when it is another statement than the one that hands it on.
    pub fn imported(&self, file: &str, name: &str) -> Option<Import> {
        let statements = self.statements(file);
        let (path, there) = imported(&statements, name)?;
        Some(Import::new(file, path, there))
    }

    /// The import by which a file knows what its tags are. The compiler makes it up when the file or the config says
    /// from where they come, or the config says `"jsx": "react-jsx"`. Otherwise it takes the `JSX` of what is called
    /// `React` there.
    pub fn tags(&self, config: Option<&str>, file: &str) -> Option<Import> {
        let config = config.map(|config| self.configs.read(config));
        let config = config.unwrap_or_default();
        let option = |name| config.options().get(name)?.as_str();
        let text = self.text(file);
        let from = tags_from(text.as_str()).or_else(|| option("jsxImportSource"));
        let jsx = option("jsx").unwrap_or_default().to_lowercase();
        let path = match from {
            Some(from) => config.runtime_from(from),
            None if jsx.starts_with("react-jsx") => config.runtime_from("react"),
            None => self.imported(file, "React")?.path,
        };
        Some(Import::new(file, &path, "JSX"))
    }

    /// Is the file with this absolute path one of the repository?
    pub fn is_own(&self, file: &str) -> bool {
        self.inside(file).is_some()
    }

    /// The options of a project with this config. The compiler does not find all packages of the repository, so
    /// they say where those are that were on a way.
    pub fn options(&self, config: Option<&str>) -> Options {
        let mut told = self.told.borrow_mut();
        let told = told.get_or_insert_with(|| {
            let own_paths = self.own_paths.borrow();
            Told::new(self.own.paths(&own_paths))
        });
        self.configs.told(config, told)
    }

    /// The files of a project whose imports the compiler has to follow by other configs than that of the project.
    /// `others` are such files, too, to which it goes on by itself. When a file imports what a build makes, the source is
    /// one of them: only then the compiler goes there.
    pub fn guests(&self, project: &Project, others: Followed) -> Vec<Guests> {
        let mut all = others.decided;
        let mut built = others.built;
        let config = project.config.as_deref();
        for file in project.files.iter().chain(&project.others) {
            built.extend(self.built.borrow().get(file).into_iter().flatten().cloned());
            if let Some(own) = self.configs.deciding(config, file)
                && self.is_led_elsewhere(file, &own, config)
            {
                all.entry(own).or_default().insert(file.clone());
            }
        }
        let guests = all.into_iter().map(|(config, files)| Guests {
            options: self.options(Some(&config)),
            config,
            files,
        });
        let mut sources: BTreeMap<_, BTreeSet<_>> = BTreeMap::new();
        for built in built {
            let way = (built.config.clone(), built.from.clone(), built.to.clone());
            sources.entry(way).or_default().insert(built.source.clone());
        }
        let sources = sources.into_iter().map(|((config, from, to), files)| {
            let mut options = self.options(Some(&config));
            let folders = [("rootDir", &from), ("outDir", &to), ("declarationDir", &to)];
            let folders = folders.map(|(option, at)| (option.to_owned(), at.as_str().into()));
            options.others.extend(folders);
            Guests {
                config,
                files,
                options,
            }
        });
        guests.chain(sources).collect()
    }

    /// Does an import in this file lead elsewhere by the second one of these configs than by the first one?
    fn is_led_elsewhere(&self, file: &ProjectPath, own: &str, other: Option<&str>) -> bool {
        let own = self.configs.read(own);
        let other = other.map(|config| self.configs.read(config));
        let other = other.unwrap_or_default();
        let text = self.texts.text(file);
        let mut paths = paths_in(text.as_str());
        paths.any(|path| {
            let module = |config: &Config| {
                let by_config = self.led_by(config, path);
                by_config.or_else(|| self.of_own_package(file, path))
            };
            match path.as_bytes().first() {
                // Without its config nobody knows from what a build makes `./dist/cart.js`.
                Some(b'#') => true,
                Some(b'.') => !other.finds_like(&own),
                _ => !other.finds_like(&own) || module(&own) != module(&other),
            }
        })
    }

    /// The path of a file that is no part of an installed package.
    pub fn inside(&self, full: &str) -> Option<ProjectPath> {
        let file = self.disk.inside(full)?;
        let mut folders = file.as_str().split('/');
        (!folders.any(|name| name == "node_modules")).then_some(file)
    }

    fn text(&self, full: &str) -> Arc<SourceText> {
        let text = self.disk.text(full);
        text.unwrap_or_else(|_| Arc::new(SourceText::new("")))
    }

    fn statements(&self, full: &str) -> Rc<Statements> {
        if let Some(file) = self.inside(full) {
            return self.texts.statements(&file);
        }
        if let Some(known) = self.packed.borrow().get(full) {
            return known.clone();
        }
        let statements = Rc::new(Statements::read(self.text(full).as_str()));
        let mut packed = self.packed.borrow_mut();
        packed.insert(full.to_owned(), statements.clone());
        statements
    }

    /// The file that an import path means.
    pub fn module(&self, file: &str, path: &str) -> Option<String> {
        let home = folder(file)?;
        let key = (home.to_owned(), path.to_owned());
        if let Some(known) = self.modules.borrow().get(&key) {
            return known.clone();
        }
        let module = match self.inside(file) {
            Some(file) if path.starts_with('.') => self.beside(&file, &join(home, path)),
            _ if path.starts_with(['.', '/']) => self.disk.source(&join(home, path)),
            Some(file) => self
                .by_config(&file, path)
                .or_else(|| self.of_own_package(&file, path))
                .or_else(|| self.types(home, path, None)),
            None => self.types(home, path, None),
        };
        let mut modules = self.modules.borrow_mut();
        modules.insert(key, module.clone());
        module
    }

    /// The file that a relative import of a file of the repository means, by its absolute path. For what a build makes that
    /// is the source.
    fn beside(&self, file: &ProjectPath, path: &str) -> Option<String> {
        let found = self.disk.source(path);
        let is_written = |found: &String| {
            let inside = self.inside(found);
            inside.is_none_or(|file| !is_in_output(file.as_str()))
        };
        if found.as_ref().is_some_and(is_written) {
            return found;
        }
        let Some(built) = self.configs.behind(path) else {
            return found;
        };
        let source = self.disk.full(&built.source);
        let mut all = self.built.borrow_mut();
        all.entry(file.clone()).or_default().insert(built);
        Some(source)
    }

    /// The files of the repository to which these import paths lead, where the disk has another spelling: it
    /// can take `./Cart` for `cart.ts`.
    pub fn misspelled(&self, file: &str, paths: &[String]) -> Vec<ProjectPath> {
        let found = paths.iter().filter_map(|path| {
            let written = self.inside(&self.module(file, path)?)?;
            let real = self.disk.spelled(&written)?;
            let is_same = real.as_str().eq_ignore_ascii_case(written.as_str());
            (is_same && real != written).then_some(real)
        });
        found.collect()
    }

    fn by_config(&self, file: &ProjectPath, path: &str) -> Option<String> {
        self.led_by(&self.configs.read(&self.configs.of(file)?), path)
    }

    /// Where a config leads. For a package of the repository that is its source, see [`Configs::leads`].
    fn led_by(&self, config: &Config, path: &str) -> Option<String> {
        let leads = self.configs.leads(config, path);
        leads.iter().find_map(|path| self.disk.source(path))
    }

    /// What `paths` and `baseUrl` of a project say.
    pub fn by_paths(&self, config: &Config, path: &str) -> Option<String> {
        let targets = config.leads(path);
        targets.iter().find_map(|target| self.disk.source(target))
    }

    fn of_own_package(&self, file: &ProjectPath, path: &str) -> Option<String> {
        if path.starts_with('#') {
            let leads = self.own.inner(path, file);
            return leads.iter().find_map(|path| self.disk.source(path));
        }
        if self.own.is_elsewhere(path, file) {
            return None;
        }
        let path = without_file_ending(path);
        let source = self.own.source(path)?;
        let mut paths = self.own_paths.borrow_mut();
        let folders = paths.entry(path.to_owned()).or_default();
        if folders.insert(file.folder()) {
            self.told.take();
        }
        Some(source.file)
    }

    /// The file with the types of an installed package, for files in this folder. `conditions`: those of the
    /// project that count in `exports` beside the usual ones; without this every condition counts.
    pub fn types(&self, home: &str, path: &str, conditions: Option<&[Value]>) -> Option<String> {
        let name = package(path);
        let inner = path[name.len()..].trim_start_matches('/');
        let names = [name.to_owned(), format!("@types/{}", in_types(name))];
        let installed = upward(home).map(|at| join(at, "node_modules"));
        let installed = installed.filter(|at| self.disk.is_folder(at));
        let mut folders = installed.flat_map(|at| names.each_ref().map(|name| join(&at, name)));
        folders.find_map(|folder| self.packed(&folder, inner, conditions))
    }

    /// The file that `/// <reference types="name" />` means in a folder. The compiler looks first where the
    /// config has its types, so that all files of a project get the same.
    pub fn referred(&self, config: Option<&Config>, home: &str, name: &str) -> Option<String> {
        let roots = config.and_then(|config| config.options().get("typeRoots")?.as_array());
        let folders: Vec<_> = match roots {
            Some(roots) => {
                let roots = roots.iter().filter_map(Value::as_str);
                roots.map(|root| join(root, name)).collect()
            }
            None => {
                let at = config.map_or(self.disk.root(), Config::home);
                let types = format!("node_modules/@types/{}", in_types(name));
                upward(at).map(|at| join(at, &types)).collect()
            }
        };
        let mut folders = folders.iter();
        let found = folders.find_map(|folder| self.packed(folder, "", None));
        found.or_else(|| self.types(home, name, None))
    }

    /// The file with the types of a package, or of a path in it. `conditions`: see [`types`](Self::types).
    fn packed(&self, folder: &str, inner: &str, conditions: Option<&[Value]>) -> Option<String> {
        if !self.disk.is_folder(folder) {
            return None;
        }
        // The compiler knows a package by the folder that a link leads to.
        let folder = self.disk.real(folder);
        let about = self.disk.text(&join(&folder, "package.json")).ok();
        let about = about.and_then(|text| serde_json::from_str(text.as_str()).ok());
        let targets = targets(&about.unwrap_or_default(), inner, conditions);
        let mut targets = targets.iter().map(|target| join(&folder, target));
        targets.find_map(|target| self.described(&target))
    }

    /// The file with the types of what lies at a path in a package.
    fn described(&self, path: &str) -> Option<String> {
        let (bare, is_source) = (bare(path), path.ends_with("ts") || path.ends_with("tsx"));
        // `cart.mjs` is described by `cart.d.mts`.
        let kinds = match path[bare.len()..].trim_start_matches(".d").as_bytes() {
            [b'.', b'm', ..] => ["m", "", "c"],
            [b'.', b'c', ..] => ["c", "", "m"],
            _ => ["", "m", "c"],
        };
        let same = is_source.then(|| path.to_owned());
        let mut tries = same
            .into_iter()
            .chain(kinds.map(|kind| format!("{bare}.d.{kind}ts")))
            .chain([join(path, "index.d.ts")]);
        tries.find(|path| self.disk.is_file(path))
    }
}

/// One walk through modules, from an import to the declaration.
struct Trail<'w, 'q> {
    ways: &'w Ways<'q>,
    /// Is a module with the word enough?
    is_loose: bool,
    /// Can this name be had from this module?
    opened: HashMap<(String, String), bool>,
    way: Way,
}

impl<'w, 'q> Trail<'w, 'q> {
    fn new(ways: &'w Ways<'q>, is_loose: bool) -> Self {
        Self {
            ways,
            is_loose,
            opened: HashMap::default(),
            way: Way::default(),
        }
    }

    /// Goes on at an import. Does it end at a declaration?
    fn lead(&mut self, file: &str, path: &str, name: &str) -> bool {
        let import = Import::new(file, path, name);
        if self.ways.is_own(file) && self.ways.is_elsewhere(&import) {
            self.way.foreign.insert(import.clone());
        }
        let Some(module) = self.ways.module(file, path) else {
            self.way.lost.insert(import);
            return false;
        };
        let key = (module, name.to_owned());
        if let Some(known) = self.opened.get(&key) {
            return *known;
        }
        // Modules can pass a name on in a circle.
        self.opened.insert(key.clone(), false);
        let found = self.open(&key.0, name);
        self.opened.insert(key, found);
        found
    }

    /// Can a name be had from this module? The module is on the way also when it only passes the name on.
    fn open(&mut self, file: &str, name: &str) -> bool {
        if name == FILE {
            self.way.files.insert(file.to_owned());
            return true;
        }
        let (text, statements) = (self.ways.text(file), self.ways.statements(file));
        let (text, exports) = (text.as_str(), &statements.exports);
        let has_default = statements.has_default || exports.iter().any(|one| one.here == DEFAULT);
        // Without a default export it is the module itself that is imported, as by `require`.
        let is_all = name == ALL || (name == DEFAULT && !has_default) || file.ends_with(".json");

        let mut found = is_all || declares(text, name);
        let mut is_on_way = found;
        for passed in exports.iter().filter(|one| is_all || one.here == name) {
            is_on_way = true;
            let from = passed.from.as_deref();
            let from = from.map(|path| (path, passed.there.as_str()));
            found |= match from.or_else(|| imported(&statements, &passed.there)) {
                Some((path, there)) => self.lead(file, path, there),
                None => true,
            };
        }
        // `export default () => 1`
        found |= name == DEFAULT && !is_on_way;
        if !found && statements.is_object {
            // `export = cart`: the properties of `cart` are names of the module.
            for passed in exports.iter().filter(|one| one.here == DEFAULT) {
                if let Some((path, _)) = imported(&statements, &passed.there) {
                    found |= self.lead(file, path, name);
                }
            }
            found |= has_word(text, name);
        }
        for path in &statements.stars {
            // Not for `export * as carts from "./cart"`.
            let is_named = |one: &Passed| one.there == ALL && one.from.as_ref() == Some(path);
            if (is_all || !found || self.is_loose) && !exports.iter().any(is_named) {
                found |= self.lead(file, path, name);
            }
        }
        found |= self.is_loose && has_word(text, name);
        if found || is_on_way {
            self.way.files.insert(file.to_owned());
        }
        found
    }
}

/// The import path and the name by which a module has a name that it knows inside. Nothing when it declares
/// it itself.
fn imported<'s>(statements: &'s Statements, name: &str) -> Option<(&'s str, &'s str)> {
    let mut imports = statements.imports.iter().filter(|one| one.here == name);
    imports.find_map(|one| Some((one.from.as_deref()?, one.there.as_str())))
}

fn has_word(text: &str, name: &str) -> bool {
    Word::new(name, Language::TypeScript).is_in(text)
}

/// Does a text declare this name for others, as in `export const total` or `declare function total`?
fn declares(text: &str, name: &str) -> bool {
    let words = ["export", "declare"];
    words.iter().any(|begin| {
        let word = Word::new(begin, Language::TypeScript);
        let mut behind = word.places(text).map(|at| at + begin.len());
        behind.any(|at| declared(Reader { text, at }) == Some(name))
    })
}

/// The name that is declared behind the word `export` or `declare`.
fn declared(mut read: Reader<'_>) -> Option<&str> {
    let words = [
        "abstract",
        "async",
        "class",
        "const",
        "declare",
        "default",
        "enum",
        "function",
        "interface",
        "let",
        "module",
        "namespace",
        "type",
        "var",
    ];
    loop {
        match read.token() {
            Token::Word(word) if words.contains(&word) => {}
            Token::Word(name) => return Some(name),
            // `function* total`
            Token::Sign('*') => {}
            _ => return None,
        }
    }
}

/// The name of the package in `@types` that describes another one: `acme__ui` for `@acme/ui`.
fn in_types(name: &str) -> String {
    name.trim_start_matches('@').replace('/', "__")
}

/// The files in a package that its `package.json` gives for an import path, those with types first. The path
/// itself comes last.
fn targets(about: &Value, inner: &str, conditions: Option<&[Value]>) -> Vec<String> {
    let wanted = match inner {
        "" => ".".to_owned(),
        inner => format!("./{inner}"),
    };
    let mut found = Vec::new();
    match &about["exports"] {
        Value::Object(entries) if entries.keys().any(|key| key.starts_with('.')) => {
            for (key, entry) in entries {
                let star = match key.split_once('*') {
                    Some((begin, end)) => {
                        let rest = wanted.strip_prefix(begin);
                        rest.and_then(|rest| rest.strip_suffix(end))
                    }
                    None => (*key == wanted).then_some(""),
                };
                if let Some(star) = star {
                    collect(entry, star, Rank::default(), conditions, &mut found);
                }
            }
        }
        entry if inner.is_empty() => {
            collect(entry, "", Rank::default(), conditions, &mut found);
        }
        _ => {}
    }
    if inner.is_empty() {
        let types = Rank {
            no_types: false,
            ..Rank::default()
        };
        let code = Rank {
            seldom: true,
            ..Rank::default()
        };
        for (key, rank) in [("types", types), ("typings", types), ("main", code)] {
            found.extend(about[key].as_str().map(|path| (rank, path.to_owned())));
        }
    }
    found.sort_by_key(|(rank, _)| *rank);
    let found = found.into_iter().map(|(_, path)| path);
    let itself = if inner.is_empty() { "index" } else { inner };
    found.chain([itself.to_owned()]).collect()
}

/// What counts less comes later.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Rank {
    /// Nothing says that it has types.
    no_types: bool,
    /// It is not only for some versions of the compiler, as with `types@>=5.5`.
    for_all: bool,
    /// An import seldom gets it.
    seldom: bool,
}

impl Default for Rank {
    fn default() -> Self {
        Self {
            no_types: true,
            for_all: true,
            seldom: false,
        }
    }
}

/// Collects what the conditions of an entry lead to. `own`: see [`Ways::types`].
fn collect(
    entry: &Value,
    star: &str,
    rank: Rank,
    own: Option<&[Value]>,
    found: &mut Vec<(Rank, String)>,
) {
    let counts = |name: &str| {
        let is_own = |own: &[Value]| own.iter().any(|one| one == name);
        is_usual(name) || !name.starts_with("types@") && own.is_none_or(is_own)
    };
    match entry {
        Value::String(path) => {
            let no_types = rank.no_types && !path.contains(".d.");
            found.push((Rank { no_types, ..rank }, path.replace('*', star)));
        }
        Value::Object(conditions) => {
            for (name, entry) in conditions.iter().filter(|(name, _)| counts(name)) {
                let rank = Rank {
                    no_types: rank.no_types && !name.starts_with("types"),
                    for_all: rank.for_all && !name.starts_with("types@"),
                    seldom: rank.seldom || SELDOM.contains(&name.as_str()),
                };
                collect(entry, star, rank, own, found);
            }
        }
        Value::Array(entries) => {
            for entry in entries {
                collect(entry, star, rank, own, found);
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests;
