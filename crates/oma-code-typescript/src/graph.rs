//! Who imports whom, read from the texts of all files in one pass.
//!
//! The graph decides which files are looked at. So it may have an edge too many, which costs time, but none
//! too few. An import path that leads to no known file is therefore taken to mean every file with such a
//! name: it can come from the settings of a bundler, or lead through folders that a build puts together.
//!
//! Files like `cart.vue` are part of it, too. They use what TypeScript declares, and only the compiler of
//! their framework can say what a name in them means.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::rc::Rc;

use memchr::memchr3_iter;
use oma_code_core::{
    Answer, Context, Found, Language, Open, ProjectPath, Reason, Refusal, SourceText, Word,
    parallel,
};

use crate::config::Configs;
use crate::disk::{Disk, bare, folder, join, name};
use crate::own::{Own, package};
use crate::parts;
use crate::statements::{Reader, Token, in_name};

/// No import path is longer.
const LONGEST: usize = 300;

/// Files of frameworks that have code in them.
const MIXED: [&str; 4] = ["astro", "mdx", "svelte", "vue"];

/// What a pass over the files found.
pub struct Scanned {
    name: Option<String>,
    files: Vec<(ProjectPath, Seen)>,
    open: Vec<Open>,
}

struct Seen {
    /// With each comes whether it is really an import, and not a text that some tool can take for one.
    paths: Vec<(Written, bool)>,
    /// What it describes with `declare module "name"`. Who imports that has this file, too.
    describes: Vec<Written>,
    /// It has the name that the scan looked for.
    named: bool,
    /// It declares something for files that do not import it.
    for_everyone: bool,
    /// It holds in its project without an import.
    ambient: bool,
}

/// An import path as it stands in a file.
enum Written {
    /// A relative one, already joined with the folder of the file.
    Relative(String),
    Other(String),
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
}

impl Seen {
    fn new(path: &ProjectPath, text: &str, word: Option<&Word>) -> Self {
        let (mut paths, mut describes) = (Vec::new(), Vec::new());
        for (spec, front) in quoted(text) {
            if front == Front::Module {
                describes.push(Written::new(spec, path));
            }
            // `declare module "./cart"` does not import it, but it is about this file.
            if front != Front::Module || looks_like_path(spec) {
                paths.push((Written::new(spec, path), front == Front::Import));
            }
        }
        let for_everyone =
            !is_mixed(path) && (!describes.is_empty() || is_for_everyone(path.as_str(), text));
        Self {
            paths,
            describes,
            named: word.is_some_and(|word| word.is_in(text)),
            for_everyone,
            ambient: for_everyone
                || has_only_declarations(path.as_str())
                || referred(text).next().is_some(),
        }
    }
}

/// Reads all files of the language once, and those that mix it with something else. `name` is the one that
/// the question is about, as far as it is known already.
///
/// # Errors
/// The question is over.
pub fn scan(context: &Context, name: Option<&str>) -> Result<Scanned, Refusal> {
    let word = name.map(|name| Word::new(name, Language::TypeScript));
    let found = each(context, |path, text| {
        Some(Seen::new(path, text.as_str(), word.as_ref()))
    })?;
    let (mut files, open) = parts(found);
    files.sort_unstable_by(|(one, _), (other, _)| one.cmp(other));
    Ok(Scanned {
        name: name.map(str::to_owned),
        files,
        open,
    })
}

/// What `look` finds in the files of the language, and in those that mix it with something else.
///
/// # Errors
/// The question is over.
pub fn each<T: Send>(
    context: &Context,
    look: impl Fn(&ProjectPath, &SourceText) -> Option<T> + Sync,
) -> Answer<Vec<(ProjectPath, T)>> {
    let (mut files, mut open) = parts(context.scan(Language::TypeScript, &look)?);
    let (mut mixed, _) = parts(context.files()?);
    mixed.retain(is_mixed);
    let seen: Vec<Result<_, Refusal>> = parallel(&mixed, |_, path| {
        context.check()?;
        Ok(context.read(path).map(|text| look(path, &text)))
    });
    for (path, seen) in mixed.into_iter().zip(seen) {
        match seen? {
            Ok(seen) => files.extend(seen.map(|seen| (path, seen))),
            Err(unread) if unread.reason == Reason::NoSuchFile => {}
            Err(unread) => open.push(unread.into()),
        }
    }
    Ok(Found::new(files, open))
}

/// Is this a file of a framework, with code in it that only the compiler of the framework understands?
pub fn is_mixed(path: &ProjectPath) -> bool {
    path.extension().is_some_and(|end| MIXED.contains(&end))
}

/// Files that seem to import something, by their numbers in the graph, and whether they really do.
type Importers = BTreeMap<usize, bool>;

/// The same for one file, in a form that only gets read.
type Near = Rc<[(usize, bool)]>;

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
    /// What an import path without a dot in front can mean, by `paths` of any config: patterns, and the
    /// paths from the root that they stand for.
    aliases: BTreeSet<(String, String)>,
    /// All files. The number of a file is its place here.
    files: Vec<ProjectPath>,
    /// All paths, without their endings, by which files can be imported, and whether one of these files was
    /// written by a person. Those that Git ignores were made from something else.
    known: HashMap<String, bool>,
    /// The folders of the packages of this repository, in lower case.
    homes: HashSet<String>,
    /// What `declare module "*.svg"` fits: the text in front of the star, and behind it.
    patterns: BTreeSet<(String, String)>,
    /// The keys that a file has by what it describes.
    described: HashMap<ProjectPath, Vec<String>>,
    /// Which files import what a key stands for, see [`keys_of`].
    importers: HashMap<String, Importers>,
    /// The same for a file, once somebody has asked for it.
    near: RefCell<HashMap<ProjectPath, Near>>,
    /// Import paths without a dot in front, without their endings, and the files with them.
    others: BTreeMap<String, Importers>,
    leads: RefCell<HashMap<String, Rc<[String]>>>,
    /// Files with an import path that only their config explains, while nobody can read all of the config, and
    /// the keys of all that such a path can mean.
    unsure: BTreeMap<ProjectPath, Vec<String>>,
    /// The name that was looked for, and the files that have it.
    name: Option<String>,
    named: BTreeSet<ProjectPath>,
    for_everyone: BTreeSet<ProjectPath>,
    ambient: BTreeSet<ProjectPath>,
    open: Vec<Open>,
}

impl<'q> Graph<'q> {
    pub fn new(
        context: &'q Context,
        disk: &'q Disk<'q>,
        own: &'q Own<'q>,
        configs: &Configs,
        Scanned { name, files, open }: Scanned,
    ) -> Self {
        let blind = |(path, seen): &(ProjectPath, Seen)| {
            let gaps = configs.with_gaps(path);
            let folders = gaps.iter().filter_map(|config| config.blind());
            let folders = folders.map(|folder| disk.inside(folder).unwrap_or(ProjectPath::root()));
            let keys: Vec<_> = folders.map(|folder| within(folder.as_str())).collect();
            let has_free = || {
                seen.paths.iter().any(|(written, imported)| {
                    matches!(written, Written::Other(spec) if *imported && is_free(own, spec, path))
                })
            };
            (!keys.is_empty() && has_free()).then(|| (path.clone(), keys))
        };
        let unsure = files.iter().filter_map(blind).collect();
        let mut graph = Self {
            context,
            disk,
            own,
            aliases: aliases(disk, configs),
            unsure,
            files: Vec::with_capacity(files.len()),
            known: HashMap::new(),
            homes: own.homes().map(|at| at.as_str().to_lowercase()).collect(),
            patterns: BTreeSet::new(),
            described: HashMap::new(),
            importers: HashMap::new(),
            near: RefCell::default(),
            others: BTreeMap::new(),
            leads: RefCell::default(),
            name,
            named: BTreeSet::new(),
            for_everyone: BTreeSet::new(),
            ambient: BTreeSet::new(),
            open,
        };
        for (path, seen) in &files {
            let written = !context.is_ignored(path);
            for name in import_names(path.as_str()) {
                *graph.known.entry(name).or_default() |= written;
            }
            let patterns = seen.describes.iter().filter_map(|module| match module {
                Written::Other(name) => name.split_once('*'),
                Written::Relative(_) => None,
            });
            let patterns = patterns.map(|(begin, end)| (begin.to_owned(), end.to_lowercase()));
            graph.patterns.extend(patterns);
        }
        for (path, seen) in files {
            let number = graph.files.len();
            graph.files.push(path.clone());
            if !seen.describes.is_empty() {
                let keys = seen.describes.iter().flat_map(|name| graph.keys(name));
                graph.described.insert(path.clone(), keys.collect());
            }
            for (written, imported) in seen.paths {
                match written {
                    Written::Relative(_) => {
                        for key in graph.keys(&written) {
                            let importers = graph.importers.entry(key).or_default();
                            *importers.entry(number).or_default() |= imported;
                        }
                    }
                    // Many files have the same.
                    Written::Other(spec) => {
                        let files = graph.others.entry(bare(&spec).to_owned()).or_default();
                        *files.entry(number).or_default() |= imported;
                    }
                }
            }
            if seen.for_everyone {
                graph.for_everyone.insert(path.clone());
            }
            if seen.ambient {
                graph.ambient.insert(path.clone());
            }
            if seen.named {
                graph.named.insert(path);
            }
        }
        for (spec, files) in std::mem::take(&mut graph.others) {
            for key in graph.keys(&Written::Other(spec.clone())) {
                let importers = graph.importers.entry(key).or_default();
                for (file, imported) in &files {
                    *importers.entry(*file).or_default() |= imported;
                }
            }
            graph.others.insert(spec, files);
        }
        for (number, file) in graph.files.iter().enumerate() {
            for key in graph.unsure.get(file).into_iter().flatten() {
                let importers = graph.importers.entry(key.clone()).or_default();
                importers.insert(number, true);
            }
        }
        graph
    }

    /// Everything that an import path stands for: paths of files without their endings, patterns that it
    /// fits, and what [`vague`] and [`within`] make.
    fn keys(&self, written: &Written) -> Vec<String> {
        let (mut keys, text) = match written {
            // Where one leads to no known file, a build makes a file. Nobody knows from what, but that has
            // the same name and is in the package.
            Written::Relative(path) => match self.known.contains_key(path) {
                true => (vec![path.clone()], path),
                false => (vec![vague(self.home(path), path)], path),
            },
            Written::Other(spec) => (self.leads(spec).to_vec(), spec),
        };
        let fits = |(begin, end): &&(String, String)| {
            // A pattern fits itself.
            let rest = text.strip_prefix(begin.as_str());
            rest.is_some_and(|rest| rest.to_lowercase().ends_with(end.as_str()))
        };
        let fitting = self.patterns.iter().filter(fits);
        keys.extend(fitting.map(|(begin, end)| format!("{begin}*{end}")));
        keys
    }

    /// The folder of the package around a path, or the root.
    fn home<'p>(&self, path: &'p str) -> &'p str {
        let mut above = std::iter::successors(folder(path), |path| folder(path));
        above.find(|at| self.homes.contains(*at)).unwrap_or("")
    }

    /// The keys that an import path without a dot in front stands for.
    fn leads(&self, spec: &str) -> Rc<[String]> {
        let spec = bare(spec.trim_end_matches('/'));
        if let Some(known) = self.leads.borrow().get(spec) {
            return known.clone();
        }
        let fits = |(pattern, target): &(String, String)| match pattern.split_once('*') {
            None => (bare(pattern) == spec).then(|| target.clone()),
            Some((begin, end)) => {
                let star = spec.strip_prefix(begin)?.strip_suffix(end)?;
                Some(target.replace('*', star))
            }
        };
        let by_config = self.aliases.iter().filter_map(fits);
        let own = self.own.leads(spec);
        let own = own.iter().filter_map(|path| self.disk.inside(path));
        let all = by_config.chain(own.map(|path| path.as_str().to_owned()));
        let mut keys: Vec<_> = all
            .map(|path| key(&path))
            .filter(|path| self.known.contains_key(path))
            .collect();
        if !keys.iter().any(|key| self.known[key]) {
            let home = self.own.folder(package(spec));
            if let Some(home) = home.and_then(|home| self.disk.inside(&home)) {
                // Nobody knows from what it was made, but that is in the package.
                keys.push(within(home.as_str()));
            } else {
                let homes = self.own.nameless(package(spec)).iter();
                let homes = homes.filter_map(|home| self.disk.inside(home));
                keys.extend(homes.map(|home| within(home.as_str())));
                keys.push(vague("", spec));
            }
        }
        for other in self.own.renamed(spec) {
            keys.extend(self.leads(&other).iter().cloned());
        }
        let keys: Rc<[String]> = keys.into();
        let mut leads = self.leads.borrow_mut();
        leads.insert(spec.to_owned(), keys.clone());
        keys
    }

    /// Does the file have an import path of which nobody knows what it means, because its config cannot be
    /// read?
    pub fn is_unsure(&self, file: &ProjectPath) -> bool {
        self.unsure.contains_key(file)
    }

    /// The files that can import this one directly.
    pub fn importers(&self, file: &ProjectPath) -> impl Iterator<Item = &ProjectPath> {
        self.near(file, false)
    }

    /// Only those that really do, so that this one is part of each project that has one of them.
    pub fn loaders(&self, file: &ProjectPath) -> impl Iterator<Item = &ProjectPath> {
        self.near(file, true)
    }

    /// The files that import a module which this one describes with `declare module "./cart"`. It says
    /// something about that module only in projects that have this file.
    pub fn users(&self, file: &ProjectPath) -> impl Iterator<Item = &ProjectPath> {
        let keys = self.described.get(file);
        let users = self.with_keys(file, keys.map_or(&[], Vec::as_slice));
        users.into_keys().map(|file| &self.files[file])
    }

    fn with_keys(&self, own: &ProjectPath, keys: &[String]) -> Importers {
        let mut found = Importers::new();
        let files = keys.iter().filter_map(|key| self.importers.get(key));
        for (file, imported) in files.flatten() {
            if self.files[*file] != *own {
                *found.entry(*file).or_default() |= imported;
            }
        }
        found
    }

    /// The importers of a file. Many ways lead past the same files, and each has many keys.
    fn near<'g>(
        &'g self,
        file: &ProjectPath,
        really: bool,
    ) -> impl Iterator<Item = &'g ProjectPath> + use<'g, 'q> {
        let known = self.near.borrow().get(file).cloned();
        let near = known.unwrap_or_else(|| {
            let near = self.with_keys(file, &keys_of(file.as_str()));
            let near: Near = near.into_iter().collect();
            self.near.borrow_mut().insert(file.clone(), near.clone());
            near
        });
        let files = (0..near.len()).map(move |place| near[place]);
        let files = files.filter(move |(_, imported)| *imported || !really);
        files.map(|(file, _)| &self.files[file])
    }

    /// Adds a file to these modules, with what it describes.
    pub fn add(&self, file: &ProjectPath, modules: &mut Modules) {
        if modules.files.insert(file.clone()) {
            modules.keys.extend(keys_of(file.as_str()));
            let described = self.described.get(file).into_iter().flatten();
            modules.keys.extend(described.cloned());
        }
    }

    /// Can this import path, written in `importer`, mean one of these modules?
    pub fn means(&self, spec: &str, importer: &ProjectPath, modules: &Modules) -> bool {
        let written = Written::new(spec, importer);
        let mut keys = self.keys(&written);
        if let (Written::Other(spec), Some(blind)) = (&written, self.unsure.get(importer))
            && is_free(self.own, spec, importer)
        {
            keys.extend(blind.iter().cloned());
        }
        keys.iter().any(|key| modules.keys.contains(key))
    }

    /// Does one of these modules say with `declare module` what this import path means, or add to it?
    pub fn is_described(&self, spec: &str, importer: &ProjectPath, modules: &Modules) -> bool {
        let keys = self.keys(&Written::new(spec, importer));
        let described = modules.files.iter();
        let described = described.filter_map(|file| self.described.get(file));
        described.flatten().any(|key| keys.contains(key))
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

    /// Only those that really have one, so that it is part of each project that has one of these.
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
        let files: BTreeSet<_> = files.into_iter().collect();
        let mut queue: Vec<_> = files.iter().collect();
        let mut seen = HashSet::new();
        while let Some(file) = queue.pop() {
            self.context.check()?;
            let new = self.near(file, really).filter(|file| seen.insert(*file));
            queue.extend(new);
        }
        Ok(seen.into_iter().chain(&files).cloned().collect())
    }

    /// Is there still time?
    ///
    /// # Errors
    /// The question is over.
    pub fn check(&self) -> Result<(), Refusal> {
        self.context.check()
    }

    /// All files that take part, those that Git ignores, too.
    pub fn files(&self) -> &[ProjectPath] {
        &self.files
    }

    /// Those that have this name, when the scan looked for it.
    pub fn named(&self, name: &str) -> Option<&BTreeSet<ProjectPath>> {
        (self.name.as_deref() == Some(name)).then_some(&self.named)
    }

    /// Does this file declare something for files that do not import it?
    pub fn speaks_for_everyone(&self, file: &ProjectPath) -> bool {
        self.for_everyone.contains(file)
    }

    /// The files that hold in their project without an import: they declare something for everyone, ask for
    /// such files with `/// <reference`, or have only declarations.
    pub fn ambient(&self) -> &BTreeSet<ProjectPath> {
        &self.ambient
    }

    /// The files that could not be read.
    pub fn open(&self) -> &[Open] {
        &self.open
    }

    /// The import paths that begin with a package of the repository, without endings, and their files.
    pub fn own_paths(&self) -> BTreeMap<String, BTreeSet<ProjectPath>> {
        let own = self.others.iter();
        let own = own.filter(|(spec, _)| self.own.folder(package(spec)).is_some());
        own.map(|(spec, files)| {
            let files = files.keys().map(|file| self.files[*file].clone());
            (spec.clone(), files.collect())
        })
        .collect()
    }

    /// The import paths that begin with something else, and the files that import them.
    pub fn foreign_paths(&self) -> impl Iterator<Item = (&str, Vec<&ProjectPath>)> {
        let others = self.others.iter();
        let others = others.filter(|(spec, _)| self.own.folder(package(spec)).is_none());
        others.map(|(spec, files)| {
            let files = files.iter().filter(|(_, imported)| **imported);
            let files = files.map(|(file, _)| &self.files[*file]);
            (spec.as_str(), files.collect())
        })
    }
}

/// Can only a config say what this import path means in this file?
fn is_free(own: &Own, spec: &str, file: &ProjectPath) -> bool {
    let is_own = spec.starts_with('.') || own.folder(package(spec)).is_some();
    !is_own && !own.is_elsewhere(spec, file)
}

/// `paths` and `baseUrl` of every config that has them. Which of them holds for a file does not matter: a
/// file can be part of several projects.
fn aliases(disk: &Disk, configs: &Configs) -> BTreeSet<(String, String)> {
    let mut out = BTreeSet::new();
    for config in configs.all() {
        for (pattern, targets) in configs.read(&config).paths() {
            let targets = targets.iter().filter_map(|target| {
                // `inside` refuses no star: to it a pattern is a path like any other.
                disk.inside(target)
            });
            out.extend(targets.map(|target| (pattern.clone(), target.as_str().to_owned())));
        }
    }
    out
}

/// Paths are compared without endings and without regard to upper and lower case, because some disks do not
/// care about it.
fn key(path: &str) -> String {
    bare(path).to_lowercase()
}

/// Stands for every file in this folder with the last part of the path as its name.
fn vague(folder: &str, path: &str) -> String {
    format!("{folder}/*/{}", name(path)).to_lowercase()
}

/// Stands for every file in this folder.
fn within(folder: &str) -> String {
    format!("{}/**", folder.to_lowercase())
}

/// The paths, without an ending, by which a file can be imported.
fn import_names(file: &str) -> Vec<String> {
    let path = key(file);
    let (at, stem) = path.rsplit_once('/').unwrap_or(("", &path));
    let begin = &path[..path.len() - stem.len()];
    // `button.ios.tsx` can be `./button`.
    let dots = stem.match_indices('.');
    let mut names: Vec<_> = dots
        .map(|(dot, _)| format!("{begin}{}", &stem[..dot]))
        .collect();
    if stem == "index" || stem.starts_with("index.") {
        names.push(at.to_owned());
    }
    if stem.contains(".d.") {
        // `theme.d.css.ts` says what `./theme.css` is.
        names.push(format!("{begin}{}", stem.replacen(".d.", ".", 1)));
    }
    names.push(path);
    names
}

/// What the path of a file has in common with import paths that mean it.
fn keys_of(file: &str) -> Vec<String> {
    let names = import_names(file);
    let mut keys = Vec::new();
    let folders = std::iter::successors(folder(file), |path| folder(path));
    for folder in folders.chain([""]) {
        keys.push(within(folder));
        keys.extend(names.iter().map(|name| vague(folder, name)));
    }
    keys.extend(names);
    keys
}

/// What stands in front of a text in quotation marks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Front {
    /// `import`, `from`, `require`, or `/// <reference path=`.
    Import,
    /// `declare module`.
    Module,
    Other,
}

impl Front {
    fn new(before: &str) -> Self {
        let before = before.trim_end();
        let called = before.strip_suffix('(').map_or(before, str::trim_end);
        // The last sign alone rules out nearly everything.
        match called.as_bytes().last() {
            Some(b'm') if called.ends_with("from") => Self::Import,
            Some(b't') if called.ends_with("import") => Self::Import,
            Some(b'e') if called.ends_with("require") => Self::Import,
            Some(b'e') if before.strip_suffix("module").is_some_and(ends_with_no_name) => {
                Self::Module
            }
            Some(b'/') if called.ends_with("*/") => {
                let comment = called.rfind("/*").unwrap_or_default();
                match Self::new(&called[..comment]) {
                    Self::Module => Self::Module,
                    // `import(/* webpackChunkName: "cart" */ "./cart")`, or whatever stands there.
                    _ => Self::Import,
                }
            }
            _ => Self::Other,
        }
    }
}

/// Is what follows a word of its own, and not a part of a longer one or the beginning of a text?
fn ends_with_no_name(before: &str) -> bool {
    !before.ends_with(|sign| in_name(sign) || matches!(sign, '\'' | '"' | '`'))
}

/// Every import path in a text, every name behind `declare module`, and whatever else in quotation marks
/// looks like an import path.
fn quoted(text: &str) -> impl Iterator<Item = (&str, Front)> {
    let bytes = text.as_bytes();
    // Nobody knows here which marks are the first of a pair: `'` stands in comments, too.
    let marks = memchr3_iter(b'\'', b'"', b'`', bytes);
    marks.filter_map(|mark| {
        let (before, rest) = (&text[..mark], &text[mark + 1..]);
        match Front::new(before) {
            Front::Other => {
                let front = |_| match is_referred(before) {
                    true => Front::Import,
                    false => Front::Other,
                };
                path_until_mark(rest).map(|path| (path, front(path)))
            }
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
    if !b"@#~".contains(first) {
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

/// Does a text in quotation marks behind this one belong to `/// <reference path=`?
fn is_referred(before: &str) -> bool {
    let line = before.rsplit('\n').next().unwrap_or(before);
    let name = line.trim_end().strip_suffix('=').map(str::trim_end);
    line.trim_start().starts_with("///") && name.is_some_and(|name| name.ends_with(" path"))
}

fn looks_like_path(text: &str) -> bool {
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

/// With `declare global`, `declare module "name"`, a name for the whole module, or because it is no module.
pub fn speaks_for_everyone(path: &str, text: &str) -> bool {
    quoted(text).any(|(_, front)| front == Front::Module) || is_for_everyone(path, text)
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

/// Is this a file of JavaScript?
pub fn is_script(path: &str) -> bool {
    let endings = [".js", ".jsx", ".mjs", ".cjs"];
    endings.iter().any(|ending| path.ends_with(ending))
}

/// The import paths of which a file says with `declare module "name"` what they mean. Each can have a `*`. In a
/// module that only adds to what is known already.
pub fn described(path: &str, text: &str) -> Vec<String> {
    let modules = quoted(text).filter(|(_, front)| *front == Front::Module);
    let modules: Vec<_> = modules.map(|(name, _)| name.to_owned()).collect();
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

/// What a file asks for with `/// <reference types="node" />`: `types="node" />`. This counts only in the
/// comments at the beginning.
fn referred(text: &str) -> impl Iterator<Item = &str> {
    let mut rest = text.trim_start_matches('\u{feff}');
    if rest.starts_with("#!") {
        rest = rest.split_once('\n').unwrap_or_default().1;
    }
    let comments = std::iter::from_fn(move || {
        rest = rest.trim_start();
        let (comment, behind) = if let Some(comment) = rest.strip_prefix("/*") {
            comment.split_once("*/").unwrap_or_default()
        } else {
            let comment = rest.strip_prefix("//")?;
            comment.split_once('\n').unwrap_or((comment, ""))
        };
        let is_line = rest.starts_with("//");
        rest = behind;
        Some(if is_line { comment } else { "" })
    });
    let tags = comments.filter_map(|line| {
        line.strip_prefix('/')?
            .trim_start()
            .strip_prefix("<reference")
    });
    tags.map(str::trim_start)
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
}

impl Part {
    pub fn new(path: &str, text: &str) -> Self {
        let mut part = Self::default();
        let (begin, is_script) = (text.as_ptr().addr(), is_script(path));
        for (spec, front) in quoted(text) {
            part.for_everyone |= front == Front::Module;
            if front == Front::Import {
                let at = spec.as_ptr().addr() - begin;
                let line = text[..at].rsplit('\n').next();
                let line = line.unwrap_or_default().trim_start();
                let is_told = line.starts_with(['*', '/']);
                // A comment can stand in front of a path, and also of `"accent-color"?: string`.
                let is_key = text[at + spec.len() + 1..].starts_with([':', '?']);
                // `require("cart")` is only a call, except in a script, or as `import cart = require("cart")`.
                let before = line.trim_end_matches(['\'', '"', '`', ' ', '(']);
                let is_call = !is_script && before.ends_with("require") && !line.contains("import");
                if !is_told && !is_key && !is_call {
                    part.leads.push(spec.to_owned());
                }
            }
        }
        for tag in referred(text) {
            part.for_everyone = true;
            let parts: Vec<_> = tag.split(['"', '\'']).collect();
            for [name, value] in parts.as_chunks().0 {
                match (name.trim_matches([' ', '=']), *value) {
                    ("types", name) if !name.starts_with('.') => part.types.push(name.to_owned()),
                    ("types" | "path", path) => part.leads.push(format!("./{path}")),
                    _ => {}
                }
            }
        }
        part.for_everyone |= is_for_everyone(path, text);
        part
    }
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
                if ahead.token() != Token::Sign('(') {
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
        let real = quoted(text).filter(|(_, front)| *front == Front::Import);
        let real: Vec<_> = real.map(|(path, _)| path).collect();
        assert_eq!(real, ["./a.d.ts", "./d", "./e", "./f"]);
        assert_eq!(quoted(text).count(), 8);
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
        let speaks = |text: &str| Part::new("a.ts", text).for_everyone;
        assert!(speaks("/// <reference types='node' />\nexport {};\n"));
        assert!(speaks("export {};\ndeclare global {}\n") && speaks("declare module '*.svg';\n"));
        assert!(speaks("var a = 1;\n") && !speaks("export const a = 1;\n"));
    }

    #[test]
    fn who_declares_for_everyone() {
        for (file, text, expected) in [
            ("a.ts", "import 'x'", false),
            ("a.ts", "// import\nconst a = 'export {}'", true),
            ("a.ts", "namespace A { export const b = 1 }", true),
            ("a.ts", "const a = 1;\nexport { a }", false),
            ("a.ts", "const a = import('x')", true),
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
                assert_eq!(all(graph.loaders(&index)), [a.clone()].into());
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
        ];
        let expected = ["App/e.ts", "App/f.ts", "a.ts", "b.ts"];
        assert_eq!(importers(&files, "ui/src/types.ts"), expected);
        // What a relative path means is in the package into which it leads.
        let expected = ["App/d.ts", "App/e.ts", "App/f.ts", "a.ts", "b.ts"];
        assert_eq!(importers(&files, "App/src/types.ts"), expected);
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
        ];
        assert_eq!(importers(&files, "src/shopping.ts"), ["src/a.ts"]);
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
            assert!(!graph.means("./b", &path("x/c.ts"), &a));
        });
    }
}
