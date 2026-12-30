//! Packages of the repository itself: which file does an import path like `@scope/name/part` mean when
//! nothing is installed or built?
//!
//! Where packages are installed there is a link in `node_modules`, and the compiler follows it. A new
//! worktree has none, and often `package.json` names only files that a build has yet to make. Both are
//! answered from the `package.json` files of the repository: such an import path gets the source file it
//! stands for, as an entry of `paths` in the config that exists only for the question.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, OnceLock};

use oma_code_core::ProjectPath;
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};
use serde_json::Value;

use crate::config::Paths;
use crate::disk::{
    self, Disk, bare, folder, is_below, is_declaration, is_in_output, is_installed, join, upward,
};
use crate::known::Known;

/// Endings of files with source, in the order in which they are tried.
const SOURCES: [&str; 4] = ["ts", "tsx", "mts", "cts"];

/// The same for files that have only declarations, and for those of JavaScript.
const DECLARATIONS: [&str; 3] = ["d.ts", "d.mts", "d.cts"];
const SCRIPTS: [&str; 4] = ["js", "jsx", "mjs", "cjs"];

/// What a `package.json` says about import paths.
#[derive(Debug, Default)]
pub struct About {
    pub name: Option<String>,
    /// Import paths, and what each of them stands for. Both can have a `*`.
    targets: Vec<(String, Target)>,
    /// What an import of its folder stands for, `"../.."`, in the order in which the compiler takes it. `exports` say
    /// nothing about that.
    pub entries: Vec<String>,
    /// It says which paths others can import, so the compiler does not look for any more.
    is_closed: bool,
    /// The packages that it takes from elsewhere.
    pub dependencies: HashSet<String>,
    /// One of the packages that it asks for is a tool that brings names into its files, see [`Own::is_supplied`].
    has_supplier: bool,
    /// It is there, and nobody can read it.
    pub is_broken: bool,
}

impl About {
    /// What this text of a `package.json` says. Nothing when nobody can read it.
    fn of(text: &str) -> Option<Self> {
        let json = serde_json::from_str(text).ok();
        json.as_ref().map(read)
    }
}

/// What an import path stands for in a package.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    /// A file or a folder, from the folder of the package. It can lack its ending.
    pub path: String,
    /// Does `package.json` name it? Otherwise the import path does it itself.
    is_named: bool,
    /// Does the compiler go there by itself? It knows nothing of conditions that a repository makes up, nor of
    /// what is there for bundlers.
    is_usual: bool,
}

/// The source file that an import path stands for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Source {
    /// Its absolute path.
    pub file: String,
    /// Does the compiler find this file by itself, where the package is installed?
    pub plain: bool,
}

pub struct Own<'d> {
    disk: &'d Disk<'d>,
    /// For a question about a few files, look for new packages around them. A search for uses needs the whole list.
    near: Vec<ProjectPath>,
    /// See [`packages`](Self::packages).
    packages: OnceLock<Vec<String>>,
    names: OnceLock<HashMap<String, Vec<String>>>,
    /// The folders of those that have `imports`, for paths like `#inner`.
    importing: OnceLock<Vec<Arc<str>>>,
    /// The folders of those that nobody can read.
    nameless: OnceLock<Vec<Arc<str>>>,
    folders: Known<Option<Arc<str>>>,
    /// By folder, that of the package around it.
    around: Known<Option<Arc<str>>>,
    /// By the folder of a package, whether others get what a build makes of it.
    built: Known<bool>,
    /// By folder, each `node_modules` that a file in it can use, the nearest first.
    modules: Known<Arc<[String]>>,
    abouts: Known<Arc<About>>,
    /// Does any `package.json` ask for a tool that brings names in?
    has_suppliers: OnceLock<bool>,
    /// By import path, see [`leads`](Self::leads).
    leads: Known<Arc<[String]>>,
    sources: Known<Option<Source>>,
    /// The same with packages that have no source.
    files: Known<Option<Source>>,
}

/// Does a file lie at one of these places, see [`Own::outputs`]?
pub fn is_output(file: &str, outputs: &[String]) -> bool {
    let mut outputs = outputs.iter();
    outputs.any(|at| is_below(file, at) || bare(file) == at)
}

/// The package that an import path begins with: `@scope/name` of `@scope/name/part`.
pub fn package(spec: &str) -> &str {
    let parts = if spec.starts_with('@') { 2 } else { 1 };
    let end = spec.match_indices('/').nth(parts - 1);
    end.map_or(spec, |(at, _)| &spec[..at])
}

/// An import path without the ending of a source file: `@acme/ui/cart` for `@acme/ui/cart.js`. The name of a package can
/// look as if it had one, like `chart.js`, and keeps it.
pub fn without_file_ending(spec: &str) -> &str {
    let bare = bare(spec);
    match bare.len() < package(spec).len() {
        true => spec,
        false => bare,
    }
}

/// Does the compiler go by this condition in a `package.json` without being told?
pub fn is_usual(condition: &str) -> bool {
    match condition.strip_prefix("types@") {
        // `types@<5.0` is for older compilers.
        Some(versions) => !versions.starts_with('<'),
        None => ["types", "import", "require", "node", "default"].contains(&condition),
    }
}

/// Does this package bring names into files that do not import them? Nuxt does so with whatever lies in folders like
/// `composables`, and some plugins for bundlers do it, too.
fn is_supplier(package: &str) -> bool {
    let linters = [
        "eslint-plugin-",
        "eslint-config-",
        "prettier-",
        "stylelint-",
    ];
    if linters.iter().any(|prefix| package.starts_with(prefix)) {
        return false;
    }
    let names = [
        "nuxt",
        "nuxt3",
        "nuxt-nightly",
        "nuxt-edge",
        "@nuxt/kit",
        "@nuxt/schema",
        "@nuxt/bridge",
        "nitro",
        "nitropack",
        "unplugin-vue-components",
        "wxt",
    ];
    let parts = ["auto-import", "autoimport", "unimport"];
    names.contains(&package) || parts.iter().any(|part| package.contains(part))
}

/// Modules that Node has built in.
const BUILT_IN: &str = " assert async_hooks buffer child_process cluster console constants crypto dgram \
    diagnostics_channel dns domain events fs http http2 https inspector module net os path perf_hooks \
    process punycode querystring readline repl stream string_decoder sys test timers tls trace_events \
    tty url util v8 vm wasi worker_threads zlib ";

impl<'d> Own<'d> {
    pub fn new(disk: &'d Disk<'d>) -> Self {
        Self {
            disk,
            near: Vec::new(),
            packages: OnceLock::new(),
            names: OnceLock::new(),
            importing: OnceLock::new(),
            nameless: OnceLock::new(),
            folders: Known::default(),
            around: Known::default(),
            built: Known::default(),
            modules: Known::default(),
            abouts: Known::default(),
            has_suppliers: OnceLock::new(),
            leads: Known::default(),
            sources: Known::default(),
            files: Known::default(),
        }
    }

    /// What the `package.json` in a folder says; nothing when there is none.
    pub fn about(&self, folder: &str) -> Arc<About> {
        self.abouts.get(folder, || {
            let file = join(folder, "package.json");
            let is_broken = self.disk.is_file(&file);
            let text = is_broken.then(|| self.disk.text(&file).ok()).flatten();
            let about = text.and_then(|text| About::of(text.as_str()));
            Arc::new(about.unwrap_or(About {
                is_broken,
                ..About::default()
            }))
        })
    }

    /// The folder in which a package of this repository lies; nothing for all others.
    pub fn folder(&self, package: &str) -> Option<Arc<str>> {
        if package.starts_with('#') {
            // This is something that a package calls so for itself. And colours look like it.
            return None;
        }
        let look = || self.look(package).map(Arc::from);
        self.folders.get(package, look)
    }

    fn look(&self, package: &str) -> Option<String> {
        if let Some(installed) = self.at_root(package) {
            // A link leads to a package of the repository. What really lies there comes from elsewhere.
            return self.linked(&installed);
        }
        self.names().get(package)?.first().cloned()
    }

    /// The folder of a package that is installed at the root. Many texts that look like an import path name none.
    fn at_root(&self, package: &str) -> Option<String> {
        let at = join(self.disk.root(), &format!("node_modules/{package}"));
        (self.disk.can_have(&at) && self.disk.is_folder(&at)).then_some(at)
    }

    /// The folder of the repository that a link in `node_modules` leads to.
    fn linked(&self, installed: &str) -> Option<String> {
        let to = self.disk.link(installed)?;
        (!is_installed(to.as_str())).then(|| self.disk.full(&to))
    }

    /// Look for package settings around these files without a list of the whole repository.
    pub fn near(mut self, files: Vec<ProjectPath>) -> Self {
        self.near = files;
        self
    }

    /// Every folder of the repository with a `package.json`, in the order of their paths. From then on it is known what all
    /// of these files say. There can be more than a thousand, and [`about`](Self::about) reads one after the other.
    fn packages(&self) -> &[String] {
        self.packages.get_or_init(|| {
            let files = self.disk.manifests(&self.near);
            let homes = files.iter().map(|file| self.disk.full(&file.folder()));
            let homes: Vec<_> = homes.collect();
            let abouts = self.disk.look_into(&files, About::of).into_iter();
            let abouts = homes.iter().zip(abouts.map(Option::flatten));
            let abouts = abouts.filter_map(|(home, about)| Some((home.clone(), Arc::new(about?))));
            // Those that somebody has asked for before say the same.
            self.abouts.extend(abouts.collect());
            homes
        })
    }

    /// The folders of all packages by name, those nearer to the root first.
    fn names(&self) -> &HashMap<String, Vec<String>> {
        self.names.get_or_init(|| {
            let mut names: HashMap<String, Vec<String>> = HashMap::default();
            let mut packages: Vec<_> = self.packages().iter().collect();
            packages.sort_by_cached_key(|at| (at.matches('/').count(), *at));
            for at in packages {
                if let Some(name) = &self.about(at).name {
                    names.entry(name.clone()).or_default().push(at.clone());
                }
            }
            names
        })
    }

    /// The folders of all packages that have a name.
    pub fn homes(&self) -> impl Iterator<Item = ProjectPath> {
        let homes = self.names().values().flatten();
        homes.filter_map(|home| self.disk.inside(home))
    }

    /// The folders in which a build puts what others get from the package around a file, by its `package.json`. In place
    /// of the folder of the package itself come the files that lie there, without their endings: what `npm init` writes,
    /// `"main": "index.js"`, says nothing about the folders beside it.
    pub fn outputs(&self, file: &ProjectPath) -> Vec<String> {
        let Some(home) = self.around(&self.disk.full(&file.folder())) else {
            return Vec::new();
        };
        let home = &*home;
        let about = self.about(home);
        let targets = about.targets.iter();
        let targets = targets.filter(|(key, _)| !key.starts_with('#'));
        let places = targets.filter_map(|(_, target)| {
            // `./dist/parts/*.js`
            let begin = join(home, target.path.split('*').next().unwrap_or_default());
            if begin == home || self.is_written(&begin) {
                return None;
            }
            let folder = folder(&begin).filter(|at| *at != home && !is_below(home, at));
            Some(folder.unwrap_or(bare(&begin)).to_owned())
        });
        places.collect()
    }

    /// The folder of the package around this one. Without a name it is none.
    pub fn around(&self, folder: &str) -> Option<Arc<str>> {
        self.around.get(folder, || {
            let mut above = self.above(folder);
            let home = above.find(|at| self.about(at).name.is_some());
            home.map(Arc::from)
        })
    }

    /// Do others get what a build makes of the package in this folder? Otherwise its `package.json` names the source.
    pub fn is_built(&self, home: &str) -> bool {
        self.built.get(home, || {
            let about = self.about(home);
            let mut targets = about.targets.iter();
            targets.any(|(key, target)| match target.path.split_once('*') {
                _ if key.starts_with('#') => false,
                // `./dist/parts/*.js`
                Some((begin, _)) => {
                    let ending = target.path[bare(&target.path).len()..].trim_start_matches('.');
                    let is_code = !ending.is_empty() || target.path.ends_with('*');
                    let (within, _) = begin.rsplit_once('/').unwrap_or_default();
                    let is_there = || self.disk.is_folder(&join(home, within));
                    let is_output = || !is_there() || self.is_made(&join(home, &target.path), home);
                    is_code && !SOURCES.contains(&ending) && is_output()
                }
                None => {
                    let source = self.source_of(home, &self.ways(home, key));
                    source.is_some_and(|source| !source.plain)
                }
            })
        })
    }

    /// Does an absolute path lead to what others get of the package in this folder, and not to its source? The folder
    /// itself does that, too: `package.json` says what they find there. The path can have a `*`.
    pub fn is_made(&self, path: &str, home: &str) -> bool {
        let is_output = || is_below(path, home) && is_in_output(&join(&path[home.len()..], "*"));
        path == home || is_output() && !self.has_source_at(path)
    }

    /// Is there a file with source at this path? It can have a `*`.
    fn has_source_at(&self, path: &str) -> bool {
        let Some((begin, _)) = path.split_once('*') else {
            return self.source_at(path).is_some();
        };
        let begin = begin.strip_prefix(self.disk.root()).unwrap_or(begin);
        let begin = begin.trim_start_matches('/');
        let files = self.disk.files();
        let first = files.partition_point(|file| file.as_str() < begin);
        let near = files[first..].iter().map(ProjectPath::as_str);
        let mut near = near.take_while(|file| file.starts_with(begin));
        near.any(|file| {
            let ending = file.rsplit_once('.').map(|(_, ending)| ending);
            !is_declaration(file) && ending.is_some_and(|ending| SOURCES.contains(&ending))
        })
    }

    /// The folders of the packages whose `package.json` is like this.
    fn folders(&self, is: impl Fn(&About) -> bool) -> Vec<Arc<str>> {
        let homes = self.packages().iter();
        homes
            .filter(|home| is(&self.about(home)))
            .map(|home| Arc::from(home.as_str()))
            .collect()
    }

    fn importing(&self) -> &[Arc<str>] {
        self.importing.get_or_init(|| {
            self.folders(|about| about.targets.iter().any(|(key, _)| key.starts_with('#')))
        })
    }

    /// The folders of the packages that can have this name, because nobody can read what they are called.
    pub fn nameless(&self, package: &str) -> &[Arc<str>] {
        let nameless = self
            .nameless
            .get_or_init(|| self.folders(|about| about.is_broken));
        if nameless.is_empty() || self.at_root(package).is_some() {
            return &[];
        }
        nameless
    }

    /// Does this import path certainly mean something that is no part of the repository? That is a module of
    /// Node or of some other program, and a package that is installed or that a `package.json` asks for.
    pub fn is_elsewhere(&self, spec: &str, file: &ProjectPath) -> bool {
        if spec.contains(':') {
            // `node:fs`, `https://esm.sh/react`
            return true;
        }
        if spec.starts_with(['.', '/', '#']) {
            return false;
        }
        let name = package(spec);
        let folder = self.disk.full(&file.folder());
        if let Some(at) = self.installed(name, &folder) {
            let home = self.linked(&at);
            let is_own = home.is_some();
            if let Some(home) = home {
                // Now nobody has to go through all packages to find it.
                self.folders.get(name, || Some(home.into()));
            }
            return !is_own;
        }
        if BUILT_IN.contains(&format!(" {name} ")) {
            return true;
        }
        let asks = |at: &str| self.about(at).dependencies.contains(name);
        self.folder(name).is_none()
            && self.above(&folder).any(asks)
            && self.nameless(name).is_empty()
    }

    /// Can this file have names that a tool like Nuxt brings in, so that nothing there says where they come from? Its
    /// own `package.json` asks for the tool, or that of the whole workspace.
    pub fn is_supplied(&self, file: &ProjectPath) -> bool {
        let has_supplier = |at: &str| self.about(at).has_supplier;
        // Most repositories have no such tool.
        let is_anywhere = self.has_suppliers.get_or_init(|| {
            let mut homes = self.packages().iter();
            homes.any(|home| has_supplier(home))
        });
        *is_anywhere && {
            let folder = self.disk.full(&file.folder());
            self.above(&folder).any(has_supplier)
        }
    }

    /// The nearest folder around a file that has a `package.json`, whether that says a name or not.
    pub fn app(&self, file: &ProjectPath) -> ProjectPath {
        let folder = self.disk.full(&file.folder());
        let is_app = |at: &&str| self.disk.is_file(&join(at, "package.json"));
        let app = self.above(&folder).find(is_app);
        let app = app.and_then(|app| self.disk.inside(app));
        app.unwrap_or(ProjectPath::root())
    }

    /// The name that the `package.json` in a folder says.
    pub fn called(&self, folder: &ProjectPath) -> Option<String> {
        self.about(&self.disk.full(folder)).name.clone()
    }

    /// This folder and those above it, up to the root of the project.
    fn above<'f>(&self, folder: &'f str) -> impl Iterator<Item = &'f str> {
        let least = self.disk.root().len();
        upward(folder).take_while(move |at| at.len() >= least)
    }

    /// Where a file in this folder finds the package in a `node_modules`.
    fn installed(&self, package: &str, folder: &str) -> Option<String> {
        let modules = self.modules(folder);
        let mut places = modules.iter().map(|at| join(at, package));
        places.find(|at| self.disk.is_folder(at))
    }

    fn modules(&self, folder: &str) -> Arc<[String]> {
        self.modules.get(folder, || {
            let modules = self.above(folder).map(|at| join(at, "node_modules"));
            modules.filter(|at| self.disk.is_folder(at)).collect()
        })
    }

    /// The file with source that a path stands for, whatever its ending is, or a folder.
    fn source_at(&self, path: &str) -> Option<String> {
        if !self.disk.can_have(path) {
            return None;
        }
        // Perhaps all files are listed already.
        let files = self.disk.listing(self.disk.root());
        without_ending(&self.disk.inside(path)?).find_map(|name| {
            let ending = files.and_then(|files| listed_ending(files, &name, &SOURCES));
            let ending = ending.or_else(|| self.ending_on_disk(&name))?;
            Some(join(self.disk.root(), &(name + ending)))
        })
    }

    /// The same for a file with one of these endings, but not for one that a build has made.
    fn written_at(&self, path: &str, endings: &[&'static str]) -> Option<String> {
        if !self.disk.can_have(path) {
            return None;
        }
        without_ending(&self.disk.inside(path)?).find_map(|name| {
            let ending = listed_ending(self.disk.files(), &name, endings)?;
            let file = ProjectPath::new(&(name + ending)).ok()?;
            (!self.disk.is_ignored(&file)).then(|| self.disk.full(&file))
        })
    }

    /// Has somebody written the file at this path, whatever its ending is? Git ignores what a build makes.
    pub fn is_written(&self, path: &str) -> bool {
        let is_there = |endings| self.written_at(path, endings).is_some();
        self.source_at(path).is_some() || is_there(&DECLARATIONS) || is_there(&SCRIPTS)
    }

    /// The same without a list. That has no files with source that Git ignores, but the compiler reads them.
    fn ending_on_disk(&self, name: &str) -> Option<&'static str> {
        let full = join(self.disk.root(), name);
        // Nearly every file that is not there lies in a folder that is not there either.
        folder(&full).filter(|folder| self.disk.is_folder(folder))?;
        let mut endings = SOURCES.into_iter();
        endings.find(|ending| self.disk.is_file(&format!("{full}{ending}")))
    }

    /// What an import path stands for in the package that lies in this folder. Where the compiler goes by itself
    /// comes first, and the path that the import says itself comes last.
    pub fn ways(&self, home: &str, spec: &str) -> Vec<Target> {
        let about = self.about(home);
        let mut ways = targets(&about, spec);
        ways.sort_by_key(|way| !way.is_usual);
        for way in &mut ways {
            // `"main": "../../src/cart.ts"` leads out of the package, and has to stay as it is.
            if !way.path.trim_start_matches("./").starts_with("../") {
                way.path = join("", &way.path);
            }
        }
        let itself = (!spec.starts_with('#')).then(|| Target {
            path: spec[package(spec).len()..].trim_matches('/').to_owned(),
            is_named: false,
            is_usual: !about.is_closed,
        });
        ways.extend(itself);
        ways
    }

    /// The source file that an import path of an own package means.
    pub fn source(&self, spec: &str) -> Option<Source> {
        let home = self.folder(package(spec))?;
        let find = || self.source_of(&home, &self.ways(&home, spec));
        self.sources.get(spec, find)
    }

    /// The file that an import path of an own package means, also when that has no source. Then it is one that
    /// somebody has written with only declarations, or in JavaScript. This is for questions that need a list of
    /// all files anyway.
    pub fn file(&self, spec: &str) -> Option<Source> {
        let without_source = || {
            let home = self.folder(package(spec))?;
            let ways = self.ways(&home, spec);
            let at =
                |endings: &'static [_]| first(&home, &ways, |path| self.written_at(path, endings));
            // The compiler finds a script in a package, too, but does not read it.
            let script = || {
                Some(Source {
                    plain: false,
                    ..at(&SCRIPTS)?
                })
            };
            at(&DECLARATIONS).or_else(script)
        };
        let find = || self.source(spec).or_else(without_source);
        self.files.get(spec, find)
    }

    fn source_of(&self, home: &str, ways: &[Target]) -> Option<Source> {
        let built = |way: &Target| {
            // Most of the time nothing is built, and then not even the first folder is there.
            let first = way.path.split_once('/').map_or("", |(first, _)| first);
            is_declaration(&way.path)
                && self.disk.is_folder(&join(home, first))
                && self.disk.is_file(&join(home, &way.path))
        };
        // An entry can be source itself.
        if let Some(mut source) = first(home, ways, |path| self.source_at(path)) {
            source.plain &= !ways.iter().any(built);
            return Some(source);
        }
        let mut ways = ways.iter();
        let file = ways.find_map(|way| self.made_from(home, way, |path| self.source_at(path)))?;
        Some(Source { file, plain: false })
    }

    /// The file that this one was made from: `dist/types/a.d.ts` from `src/a.ts`.
    fn made_from(
        &self,
        home: &str,
        way: &Target,
        at: impl Fn(&str) -> Option<String>,
    ) -> Option<String> {
        // Most packages have only one of them. A path that leads out again does not need it.
        let leads_out = way.path.contains("..");
        let folders = ["src", "source", "lib"].map(|name| join(home, name));
        let folders = folders.iter();
        let folders = folders.filter(|folder| leads_out || self.disk.is_folder(folder));
        let folders: Vec<_> = folders.collect();
        let ends = std::iter::successors(Some(way.path.as_str()), |way| {
            way.split_once('/').map(|(_, rest)| rest)
        });
        let mut ends = ends.skip(usize::from(way.is_named));
        ends.find_map(|end| {
            let mut tries = folders.iter().map(|folder| join(folder, end));
            tries.find_map(|path| at(&path))
        })
    }

    /// The import paths that `"imports": {"#ui": "@acme/ui"}` stands for, in any package.
    pub fn renamed(&self, spec: &str) -> Vec<String> {
        if !spec.starts_with('#') {
            return Vec::new();
        }
        let homes = self.importing().iter();
        homes.flat_map(|home| self.renamed_in(home, spec)).collect()
    }

    /// The same in one package.
    fn renamed_in(&self, home: &str, spec: &str) -> Vec<String> {
        let targets = targets(&self.about(home), spec).into_iter();
        let targets = targets.map(|target| target.path);
        targets
            .filter(|path| !path.starts_with(['.', '#']))
            .collect()
    }

    /// Every path that an import path can lead to in the repository, without its ending: each one that a
    /// `package.json` names for it, built or not, and the source behind them. For a path like `#inner`
    /// those of all packages, because only the compiler knows whose it is.
    pub fn leads(&self, spec: &str) -> Arc<[String]> {
        self.leads.get(spec, || {
            let homes = match spec.starts_with('#') {
                true => self.importing().to_vec(),
                false => Vec::from_iter(self.folder(package(spec))),
            };
            let leads = homes.iter().flat_map(|home| self.leads_in(home, spec));
            leads.collect()
        })
    }

    fn leads_in(&self, home: &str, spec: &str) -> Vec<String> {
        let ways = self.ways(home, spec);
        let source = match spec.starts_with('#') {
            true => self.source_of(home, &ways),
            false => self.sources.get(spec, || self.source_of(home, &ways)),
        };
        let source = source.map(|source| source.file);
        let named = ways.iter().map(|way| join(home, &way.path));
        let all = named.chain(source).map(|path| bare(&path).to_owned());
        all.collect()
    }

    /// The files of which those can be made that `package.json` names for an import path: `src/index.js` for
    /// `dist/index.js`, also when it names `src/server.js` beside that.
    pub fn behind(&self, spec: &str) -> Vec<String> {
        let Some(home) = self.folder(package(spec)) else {
            return Vec::new();
        };
        let ways = self.ways(&home, spec);
        let named = ways.iter().filter(|way| way.is_named);
        let at = |path: &str| {
            let script = || self.written_at(path, &SCRIPTS);
            self.source_at(path).or_else(script)
        };
        let files = named.filter_map(|way| self.made_from(&home, way, at));
        files.collect()
    }

    /// The same for a path like `#inner` in this file. The next `package.json` above it says what that means.
    pub fn inner(&self, spec: &str, file: &ProjectPath) -> Vec<String> {
        let folder = self.disk.full(&file.folder());
        let mut above = upward(&folder);
        let home = above.find(|at| self.disk.is_file(&join(at, "package.json")));
        home.map_or(Vec::new(), |home| {
            let mut leads = self.leads_in(home, spec);
            // `"#ui": "@acme/ui"`
            for target in self.renamed_in(home, spec) {
                leads.extend(self.leads(&target).iter().cloned());
            }
            leads
        })
    }

    /// The file that an import path of an own package means, when the compiler has to be told that. Otherwise it would find
    /// nothing from one of these folders, or only what a build has made. `spec` is such a path without its ending, and the
    /// folders are those with files that have it.
    pub fn untold(
        &self,
        spec: &str,
        folders: impl IntoIterator<Item = ProjectPath>,
    ) -> Option<String> {
        let source = self.file(spec)?;
        let sees = |folder: &str| self.installed(package(spec), folder).is_some();
        let mut folders = folders.into_iter();
        // A link at the root serves everyone.
        let mut is_there =
            || sees(self.disk.root()) || folders.all(|folder| sees(&self.disk.full(&folder)));
        let is_found = source.plain && is_there();
        (!is_found).then_some(source.file)
    }
}

/// Entries of `paths` for import paths of own packages, each with the file that it means, see [`Own::untold`].
pub fn paths(files: &BTreeMap<String, String>) -> Paths {
    let paths = files.iter().flat_map(|(spec, file)| {
        let endings = match spec == package(spec) {
            true => BTreeSet::new(),
            false => endings(file),
        };
        let endings = endings.into_iter().chain([String::new()]);
        endings.map(move |ending| (format!("{spec}{ending}"), vec![file.clone()]))
    });
    paths.collect()
}

/// The endings with which an import can name this file: its own one, and that of what is made from it.
fn endings(file: &str) -> BTreeSet<String> {
    let own = file[bare(file).len()..].trim_start_matches(".d");
    [own.to_owned(), own.replacen('t', "j", 1), ".js".to_owned()].into()
}

/// The names, up to the ending, of the files that a path can stand for, whatever its own ending is.
fn without_ending(path: &ProjectPath) -> impl Iterator<Item = String> + use<> {
    let path = bare(path.as_str());
    let itself = (!path.is_empty()).then(|| format!("{path}."));
    itself.into_iter().chain([join(path, "index.")])
}

/// The first of these endings with which a file of this name is in the list.
fn listed_ending(
    files: &[ProjectPath],
    name: &str,
    endings: &[&'static str],
) -> Option<&'static str> {
    // The files with this name lie side by side.
    let first = files.partition_point(|file| file.as_str() < name);
    let near = files[first..].iter();
    let near = near.map_while(|file| file.as_str().strip_prefix(name));
    let is_there = |ending: &&&str| near.clone().any(|other| other == **ending);
    endings.iter().find(is_there).copied()
}

/// The first file that is found on one of these ways, and whether the compiler finds the same one by itself.
fn first(home: &str, ways: &[Target], at: impl Fn(&str) -> Option<String>) -> Option<Source> {
    let mut found = ways
        .iter()
        .filter_map(|way| Some((at(&join(home, &way.path))?, way.is_usual)));
    let (file, is_usual) = found.next()?;
    let plain = is_usual || found.any(|(other, is_usual)| is_usual && other == file);
    Some(Source { file, plain })
}

/// What a `package.json` gives for an import path.
fn targets(about: &About, spec: &str) -> Vec<Target> {
    let targets = about.targets.iter().filter_map(|(key, target)| {
        let path = if let Some((begin, end)) = key.split_once('*') {
            let star = spec.strip_prefix(begin)?.strip_suffix(end)?;
            target.path.replace('*', star)
        } else {
            let rest = spec.strip_prefix(key.as_str())?;
            (rest.is_empty() || key.ends_with('/')).then(|| target.path.clone() + rest)?
        };
        Some(Target {
            path,
            ..target.clone()
        })
    });
    targets.collect()
}

/// Reads what decides over import paths, with all conditions: `types` and `import` lead to files that
/// were made from the same source.
fn read(json: &Value) -> About {
    let name = json.get("name").and_then(Value::as_str).map(str::to_owned);
    let is_closed = json
        .get("exports")
        .is_some_and(|exports| !exports.is_null());
    let mut targets = Vec::new();
    if let Some(name) = &name {
        let mut exports = Vec::new();
        collect(name, &json["exports"], true, &mut exports);
        collect(name, &json["main"], !is_closed, &mut targets);
        // Beside `exports` the compiler does not look at `main`. That still says that `dist/index.cjs.js` was made
        // from `src/index.js`, but `src/server.js` is something else.
        let module = |target: &Target| {
            let file = disk::name(&target.path);
            file.split('.').next().map(str::to_owned)
        };
        let entries = exports.iter().filter(|(key, _)| key == name);
        let entries: HashSet<_> = entries.map(|(_, target)| module(target)).collect();
        if !entries.is_empty() {
            targets.retain(|(_, main)| entries.contains(&module(main)));
        }
        for key in ["types", "typings"] {
            collect(name, &json[key], !is_closed, &mut targets);
        }
        for key in ["module", "source", "tsconfig"] {
            collect(name, &json[key], false, &mut targets);
        }
        for (_, target) in &mut exports {
            // Here the compiler tries no endings.
            target.is_usual &= bare(&target.path) != target.path;
        }
        targets.extend(exports);
    }
    // These are for the files of the package itself, so it needs no name for them.
    collect("", &json["imports"], true, &mut targets);
    let entries = ["typings", "types", "main"].map(|key| json[key].as_str());
    let has_supplier = ["dependencies", "devDependencies"]
        .iter()
        .filter_map(|kind| json[kind].as_object())
        .flatten()
        .any(|(name, _)| is_supplier(name));
    let kinds = [
        "dependencies",
        "devDependencies",
        "peerDependencies",
        "optionalDependencies",
    ];
    let asked = kinds.iter().filter_map(|kind| json[kind].as_object());
    let asked = asked.flatten();
    let asked = asked.filter(|(_, version)| {
        // The other ones are folders of the repository.
        let version = version.as_str().unwrap_or_default();
        !["workspace:", "file:", "link:", "portal:"]
            .iter()
            .any(|kind| version.starts_with(kind))
    });
    About {
        dependencies: asked.map(|(name, _)| name.clone()).collect(),
        has_supplier,
        name,
        targets,
        entries: entries.into_iter().flatten().map(str::to_owned).collect(),
        is_closed,
        is_broken: false,
    }
}

fn collect(spec: &str, value: &Value, usual: bool, out: &mut Vec<(String, Target)>) {
    match value {
        Value::String(path) => {
            let target = Target {
                path: path.clone(),
                is_named: true,
                is_usual: usual,
            };
            out.push((spec.to_owned(), target));
        }
        Value::Array(several) => several
            .iter()
            .for_each(|one| collect(spec, one, usual, out)),
        Value::Object(entries) => {
            for (key, inner) in entries {
                match key.as_bytes().first() {
                    Some(b'.') => collect(&format!("{spec}{}", &key[1..]), inner, usual, out),
                    Some(b'#') => collect(key, inner, usual, out),
                    _ => collect(spec, inner, usual && is_usual(key), out),
                }
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use oma_code_core::testing::Project;

    use super::*;

    const UI: &str = r##"{"name": "@acme/ui", "types": "dist/index.d.ts",
        "exports": {
            ".": {"types": "./dist/index.d.ts", "import": "./dist/index.js"},
            "./parts/*": "./dist/parts/*.js",
            "./theme": ["./src/theme.ts"],
            "./shown": {"types": "./dist/shown.d.ts", "default": "./src/shown.ts"},
            "./ours": {"acme-source": "./src/ours.ts", "types@>=5": {"default": "./dist/ours.d.ts"}},
            "./both": {"browser": "./src/both.web.ts", "types@>=5": {"default": "./src/both.ts"}},
            "./older": {"types@<5": "./src/older.ts"},
            "./kinds/*": {"types": "./dist/kinds/*.d.ts"},
            "./script": "./script.js",
            "./old/": "./old/"},
        "imports": {"#inner": "./src/inner.ts"}}"##;

    fn files() -> Vec<(&'static str, &'static str)> {
        vec![
            ("package.json", r#"{"name": "acme"}"#),
            ("packages/ui/package.json", UI),
            ("packages/ui/src/index.ts", ""),
            ("packages/ui/src/parts/button.tsx", ""),
            ("packages/ui/src/theme.ts", ""),
            ("packages/ui/src/shown.ts", ""),
            ("packages/ui/dist/shown.d.ts", ""),
            ("packages/ui/src/ours.ts", ""),
            ("packages/ui/src/both.ts", ""),
            ("packages/ui/src/both.web.ts", ""),
            ("packages/ui/src/older.ts", ""),
            ("packages/ui/kinds/part.d.ts", ""),
            ("packages/ui/kinds/part.js", ""),
            ("packages/ui/script.js", ""),
            ("packages/ui/old/list.ts", ""),
            ("packages/ui/old/list/index.ts", ""),
            ("packages/ui/tools/index.ts", ""),
            (".gitignore", "made.*"),
            ("packages/ui/old/made.ts", ""),
            ("packages/ui/kinds/made.d.ts", ""),
            ("packages/ui/kinds/made.js", ""),
            (
                "packages/plain/package.json",
                r#"{"name": "plain", "source": "./index.ts", "types": "./kinds"}"#,
            ),
            ("packages/plain/index.ts", ""),
            ("packages/plain/part.d.ts", ""),
            (
                "packages/split/package.json",
                r#"{"name": "split", "source": "./src/index.ts"}"#,
            ),
            ("packages/split/src/index.ts", ""),
            ("packages/split/index.ts", ""),
            (
                "packages/closed/package.json",
                r#"{"name": "closed", "main": "./index.ts", "exports": {"./part": "./part.ts"}}"#,
            ),
            ("packages/closed/index.ts", ""),
            (
                "packages/outside/package.json",
                r#"{"name": "outside", "main": "../../shared/index.ts"}"#,
            ),
            ("shared/index.ts", ""),
            ("examples/deep/ui/package.json", r#"{"name": "@acme/ui"}"#),
            ("apps/web/package.json", "{ broken"),
        ]
    }

    /// Runs with the packages of this project, once before its files are listed and once after that.
    fn with_own(project: &Project, mut check: impl FnMut(&Disk, &Own)) {
        for is_listed in [false, true] {
            let context = project.context();
            let disk = Disk::new(&context);
            if is_listed {
                assert!(!disk.files().is_empty());
            }
            check(&disk, &Own::new(&disk));
        }
    }

    /// What the compiler is told about import paths, each with a file that has it.
    fn told(own: &Own, all: &[(&str, &str)]) -> Paths {
        let told = all.iter().filter_map(|(spec, file)| {
            let folder = ProjectPath::new(file).unwrap().folder();
            Some(((*spec).to_owned(), own.untold(spec, [folder])?))
        });
        paths(&told.collect())
    }

    #[test]
    fn what_others_get_of_a_package() {
        for (about, is_built) in [
            (r#""types": "./dist/index.d.ts""#, true),
            (r#""main": "./src/index.ts""#, false),
            // They can only import its files by their paths.
            (r#""private": true"#, false),
            (r#""exports": {"./*": "./dist/*.js"}"#, true),
            (r#""exports": {"./*": "./made/*.js"}"#, true),
            (r#""exports": {"./*": "./src/*.ts"}"#, false),
            (r#""exports": {"./*": "./src/*"}"#, false),
            (r#""exports": {"./part-*": "./src/part-*"}"#, false),
            // The source can lie in a folder that is called like one of a build.
            (r#""exports": {"./*": "./lib/*.js"}"#, false),
            (r#""exports": {"./*": "./src/lib/*"}"#, false),
            (r#""exports": {"./*": "./src/build/*"}"#, true),
            // Styles have no imports.
            (
                r#""exports": {".": "./src/index.ts", "./a.css": "./dist/a.css", "./*.css": "./dist/*.css"}"#,
                false,
            ),
            // The compiler takes the first one that is there.
            (
                r#""exports": {".": {"types": "./src/index.ts", "default": "./dist/index.js"}}"#,
                false,
            ),
            // This one is for the package itself.
            (
                r##""main": "./src/index.ts", "imports": {"#inner": "./dist/index.js"}"##,
                false,
            ),
        ] {
            let about = format!(r#"{{"name": "ui", {about}}}"#);
            let project = Project::new(&[
                ("package.json", &about),
                ("lib/cart.ts", ""),
                ("src/build/cart.d.ts", ""),
                ("src/index.ts", ""),
                ("src/lib/cart.ts", ""),
            ]);
            with_own(&project, |disk, own| {
                assert_eq!(own.is_built(disk.root()), is_built, "{about}");
            });
        }
    }

    #[test]
    fn a_package_without_a_name() {
        let json = serde_json::json!({"imports": {"#inner": {"default": "./src/inner.ts"}}});
        let about = read(&json);
        assert_eq!(about.name, None);
        assert_eq!(shown(&about), ["#inner ./src/inner.ts"]);
    }

    #[test]
    fn a_main_file_beside_exports() {
        let kept = |main: &str, exports: &str| {
            let text = format!(r#"{{"name": "ui", "main": "{main}", "exports": {exports}}}"#);
            let about = read(&serde_json::from_str(&text).unwrap());
            shown(&about).contains(&format!("ui {main}"))
        };
        let built = r#"{".": {"types": "./dist/a.d.ts", "import": "./dist/index.mjs"}}"#;
        assert!(kept("./src/index.js", built));
        assert!(kept(
            "./src/index.js",
            r#"{"require": "./dist/index.cjs.js"}"#
        ));
        assert!(!kept("./src/server.js", built));
        assert!(!kept("./src/server.js", r#""./dist/index.js""#));
        // These do not say what the name of the package means.
        assert!(kept("./src/server.js", r#"{"./part": "./dist/part.js"}"#));
        assert!(kept("./src/server.js", "null"));
    }

    fn shown(about: &About) -> Vec<String> {
        let targets = about.targets.iter();
        let targets = targets.map(|(key, target)| format!("{key} {}", target.path));
        targets.collect()
    }

    #[test]
    fn an_import_path_that_leads_elsewhere() {
        let asks = r#"{"name": "web", "dependencies": {"react": "19", "tools": "workspace:*"},
            "devDependencies": {"@acme/ui": "*"}}"#;
        let mut files = vec![
            ("package.json", r#"{"peerDependencies": {"vue": "3"}}"#),
            ("apps/web/package.json", asks),
            ("apps/web/node_modules/@acme/pack/index.d.ts", ""),
            ("packages/ui/package.json", UI),
        ];
        let file = ProjectPath::new("apps/web/src/a.ts").unwrap();
        with_own(&Project::new(&files), |_, own| {
            for spec in ["fs", "fs/promises", "node:test", "virtual:pages", "react"] {
                assert!(own.is_elsewhere(spec, &file), "{spec}");
            }
            for spec in ["vue/server", "@acme/pack/list"] {
                assert!(own.is_elsewhere(spec, &file), "{spec}");
            }
            for spec in ["./fs", "#fs", "@acme/ui", "tools", "@/fs", "svelte"] {
                assert!(!own.is_elsewhere(spec, &file), "{spec}");
            }
            assert!(!own.is_elsewhere("react", &ProjectPath::new("b.ts").unwrap()));
        });
        // Nobody knows the name of this one.
        files.push(("packages/new/package.json", "{"));
        with_own(&Project::new(&files), |_, own| {
            assert!(!own.is_elsewhere("react", &file) && own.is_elsewhere("fs", &file));
        });
    }

    #[test]
    fn the_package_of_an_import_path() {
        assert_eq!(package("@acme/ui/parts/button"), "@acme/ui");
        assert_eq!(package("@acme/ui"), "@acme/ui");
        assert_eq!(package("react/jsx-runtime"), "react");
        assert_eq!(package("react"), "react");
        for (spec, expected) in [
            ("@acme/ui/cart.js", "@acme/ui/cart"),
            ("chart.js/auto.d.ts", "chart.js/auto"),
            ("chart.js", "chart.js"),
            ("@acme/chart.js", "@acme/chart.js"),
            ("#cart.ts", "#cart.ts"),
        ] {
            assert_eq!(without_file_ending(spec), expected);
        }
    }

    #[test]
    fn the_endings_of_an_import_path() {
        for (file, expected) in [
            ("a.ts", ".js .ts"),
            ("a.tsx", ".js .jsx .tsx"),
            ("a.d.mts", ".js .mjs .mts"),
            ("a.cjs", ".cjs .js"),
        ] {
            assert_eq!(Vec::from_iter(endings(file)).join(" "), expected);
        }
    }

    #[test]
    fn where_a_build_puts_its_files() {
        for (says, expected, file, is_there) in [
            (
                r#""main": "./dist/index.js""#,
                "dist",
                "dist/deep/a.js",
                true,
            ),
            (
                r#""main": "./dist/index.js""#,
                "dist",
                "distant/a.js",
                false,
            ),
            (r#""main": "dist""#, "dist", "dist/index.cjs", true),
            (r#""main": "index.js""#, "index", "index.d.ts", true),
            (r#""main": "index.js""#, "index", "src/index.d.ts", false),
            (
                r#""main": "../../dist/ui/index.js""#,
                "../../dist/ui",
                "../../dist/ui/a.js",
                true,
            ),
            // These two are source.
            (
                r#""main": "./src/cart.js", "types": "src/cart.ts""#,
                "",
                "src/cart.js",
                false,
            ),
            (
                r#""exports": {"./*": "./*.js", "./parts/*": {"import": "./out/esm/*.js"}}"#,
                "out",
                "out/cjs/a.js",
                true,
            ),
        ] {
            let about = format!("{{\"name\": \"ui\", {says}}}");
            let files = [
                ("package.json", "{}"),
                ("packages/ui/package.json", about.as_str()),
                ("packages/ui/src/cart.ts", ""),
                ("packages/ui/src/cart.js", ""),
            ];
            with_own(&Project::new(&files), |disk, own| {
                let at = |path: &str| join(disk.root(), &format!("packages/ui/{path}"));
                let source = ProjectPath::new("packages/ui/src/cart.ts").unwrap();
                let outputs = own.outputs(&source);
                let places = expected.split_whitespace().map(at);
                assert_eq!(outputs, places.collect::<Vec<_>>(), "{says}");
                assert_eq!(is_output(&at(file), &outputs), is_there, "{says}: {file}");
            });
        }
    }

    #[test]
    fn the_source_of_an_import_path() {
        with_own(&Project::new(&files()), |disk, own| {
            for (spec, file, plain) in [
                ("@acme/ui", "packages/ui/src/index.ts", false),
                (
                    "@acme/ui/parts/button",
                    "packages/ui/src/parts/button.tsx",
                    false,
                ),
                ("@acme/ui/theme", "packages/ui/src/theme.ts", true),
                // The compiler takes the built file.
                ("@acme/ui/shown", "packages/ui/src/shown.ts", false),
                // It knows nothing of this condition.
                ("@acme/ui/ours", "packages/ui/src/ours.ts", false),
                ("@acme/ui/both", "packages/ui/src/both.ts", true),
                ("@acme/ui/older", "packages/ui/src/older.ts", false),
                // Only an import with an ending leads it here.
                ("@acme/ui/old/list", "packages/ui/old/list.ts", false),
                // These packages do not say that others can import it.
                ("@acme/ui/tools", "packages/ui/tools/index.ts", false),
                ("closed", "packages/closed/index.ts", false),
                // The compiler reads also what Git ignores.
                ("@acme/ui/old/made", "packages/ui/old/made.ts", false),
                // Two ways lead there, and the compiler knows one of them.
                ("plain", "packages/plain/index.ts", true),
                ("outside", "shared/index.ts", true),
                // Here it takes the other file.
                ("split", "packages/split/src/index.ts", false),
            ] {
                let source = Source {
                    file: join(disk.root(), file),
                    plain,
                };
                assert_eq!(own.source(spec), Some(source.clone()), "{spec}");
                assert_eq!(own.file(spec), Some(source), "{spec}");
            }
            assert_eq!(own.source("@acme/ui/gone"), None);
            assert_eq!(own.source("react"), None);
            for (spec, leads) in [
                ("@acme/ui/theme.js", ["src/theme", "theme"].as_slice()),
                (
                    "@acme/ui/parts/button",
                    &["dist/parts/button", "src/parts/button"],
                ),
                ("@acme/ui/gone", &["gone"]),
                ("#inner", &["src/inner"]),
                ("react", &[]),
            ] {
                let found = own.leads(spec);
                let has = |path: &&str| {
                    found.contains(&join(disk.root(), &format!("packages/ui/{path}")))
                };
                assert!(leads.iter().all(has), "{spec}: {found:?}");
                assert_eq!(found.is_empty(), leads.is_empty(), "{spec}: {found:?}");
            }
            let ui = own.folder("@acme/ui").unwrap();
            let inner = "#inner ./src/inner.ts".to_owned();
            assert!(shown(&own.about(&ui)).contains(&inner));
            assert!(own.about(&join(disk.root(), "apps/web")).name.is_none());
            // Only for the files of its own package such a path means something.
            for (file, count) in [
                ("packages/ui/src/index.ts", 1),
                ("packages/plain/index.ts", 0),
            ] {
                let found = own.inner("#inner", &ProjectPath::new(file).unwrap());
                let inner = join(disk.root(), "packages/ui/src/inner");
                assert_eq!(found, vec![inner; count], "{file}");
            }
        });
    }

    #[test]
    fn the_file_of_an_import_path_without_source() {
        with_own(&Project::new(&files()), |disk, own| {
            for (spec, file, plain) in [
                ("@acme/ui/kinds/part", "packages/ui/kinds/part.d.ts", false),
                ("plain/part", "packages/plain/part.d.ts", true),
                // The compiler finds it, but does not read it.
                ("@acme/ui/script", "packages/ui/script.js", false),
            ] {
                let file = join(disk.root(), file);
                assert_eq!(own.source(spec), None, "{spec}");
                assert_eq!(own.file(spec), Some(Source { file, plain }), "{spec}");
            }
            // A build has made these.
            assert_eq!(own.file("@acme/ui/kinds/made"), None);
            assert_eq!(own.file("@acme/ui/gone"), None);
            assert_eq!(own.file("react"), None);
        });
    }

    #[test]
    fn a_tool_that_brings_names_in() {
        let nuxt = r#"{"name": "shop", "devDependencies": {"nuxt": "workspace:*"}}"#;
        let project = Project::new(&[
            ("package.json", r#"{"name": "acme"}"#),
            ("apps/shop/package.json", nuxt),
            ("apps/shop/pages/cart.vue", ""),
            ("apps/plain/package.json", r#"{"private": true}"#),
            ("apps/plain/src/cart.ts", ""),
            ("tools/cart.ts", ""),
        ]);
        let file = |path| ProjectPath::new(path).unwrap();
        with_own(&project, |_, own| {
            for (path, is_supplied, app) in [
                ("apps/shop/pages/cart.vue", true, "apps/shop"),
                ("apps/plain/src/cart.ts", false, "apps/plain"),
                ("tools/cart.ts", false, ""),
            ] {
                assert_eq!(own.is_supplied(&file(path)), is_supplied, "{path}");
                assert_eq!(own.app(&file(path)).as_str(), app, "{path}");
            }
        });
        // `peerDependencies` and `optionalDependencies` do not trigger supplier detection.
        let peer_only = r#"{"name": "peer", "peerDependencies": {"nuxt": "4"}, "optionalDependencies": {"unplugin-auto-import": "1"}}"#;
        project.write("apps/plain/package.json", peer_only);
        with_own(&project, |_, own| {
            assert!(!own.is_supplied(&file("apps/plain/src/cart.ts")));
        });
        // The whole workspace asks for the tool.
        let root = r#"{"dependencies": {"unplugin-auto-import": "1"}}"#;
        project.write("package.json", root);
        with_own(&project, |_, own| {
            assert!(own.is_supplied(&file("apps/plain/src/cart.ts")));
        });
        for (package, wanted) in [
            ("nuxt", true),
            ("nuxt3", true),
            ("nuxt-nightly", true),
            ("nuxt-edge", true),
            ("@nuxt/kit", true),
            ("@nuxt/schema", true),
            ("nitropack", true),
            ("unplugin-auto-import", true),
            ("unplugin-vue-components", true),
            ("unimport", true),
            ("wxt", true),
            ("vue", false),
            ("next", false),
            ("react-native-nitro-modules", false),
            ("eslint-plugin-nuxt", false),
            ("eslint-plugin-auto-import", false),
            ("prettier-plugin-nuxt", false),
            ("stylelint-config-nuxt", false),
            ("@nuxt/eslint", false),
            ("my-nuxt-theme", false),
        ] {
            assert_eq!(is_supplier(package), wanted, "{package}");
        }
    }

    #[test]
    fn a_worktree_in_which_nothing_is_installed() {
        with_own(&Project::new(&files()), |disk, own| {
            let paths = told(
                own,
                &[
                    ("@acme/ui", "apps/web/a.ts"),
                    ("@acme/ui/kinds/part", "apps/web/a.ts"),
                    ("@acme/ui/gone", "apps/web/a.ts"),
                    ("react", "apps/web/a.ts"),
                ],
            );
            let entry = |spec: &str, file| (spec.to_owned(), vec![join(disk.root(), file)]);
            let expected = [
                entry("@acme/ui", "packages/ui/src/index.ts"),
                entry("@acme/ui/kinds/part", "packages/ui/kinds/part.d.ts"),
                entry("@acme/ui/kinds/part.js", "packages/ui/kinds/part.d.ts"),
                entry("@acme/ui/kinds/part.ts", "packages/ui/kinds/part.d.ts"),
            ];
            assert_eq!(paths, Paths::from(expected));
        });
    }

    #[test]
    fn a_package_that_comes_from_elsewhere() {
        let mut files = files();
        files.push(("node_modules/@acme/ui/index.d.ts", ""));
        with_own(&Project::new(&files), |_, own| {
            assert_eq!(own.folder("@acme/ui"), None);
        });
    }

    #[cfg(unix)]
    #[test]
    fn a_package_that_is_linked() {
        let project = Project::new(&files());
        let at = |path: &str| project.root().path().join(path);
        std::fs::create_dir_all(at("apps/web/node_modules/@acme")).unwrap();
        let link = at("apps/web/node_modules/@acme/ui");
        std::os::unix::fs::symlink("../../../../packages/ui", link).unwrap();
        let count = |spec: &str, file: &str| {
            let mut count = 0;
            with_own(&project, |_, own| {
                count = told(own, &[(spec, file)]).len();
            });
            count
        };
        // The compiler follows the link to a file that is source itself.
        assert_eq!(count("@acme/ui/theme", "apps/web/a.ts"), 0);
        // Another file does not see the link.
        assert_eq!(count("@acme/ui/theme", "apps/shop/a.ts"), 3);
        // Only a condition of its own names the source.
        assert_eq!(count("@acme/ui/ours", "apps/web/a.ts"), 3);
        // `package.json` names a file that nobody has built yet: the compiler would find nothing.
        assert_eq!(count("@acme/ui", "apps/web/a.ts"), 1);
        // When it is built, the compiler finds that and not the source.
        project.write("packages/ui/dist/index.d.ts", "");
        assert_eq!(count("@acme/ui", "apps/web/a.ts"), 1);
        // The link at the root counts more than a second package with this name.
        std::fs::create_dir_all(at("node_modules/@acme")).unwrap();
        let link = at("node_modules/@acme/ui");
        std::os::unix::fs::symlink("../../examples/deep/ui", link).unwrap();
        with_own(&project, |disk, own| {
            let folder = join(disk.root(), "examples/deep/ui");
            assert_eq!(own.folder("@acme/ui").as_deref(), Some(&*folder));
        });
    }
}
