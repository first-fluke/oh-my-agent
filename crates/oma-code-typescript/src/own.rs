//! Packages of the repository itself: which file does an import path like `@scope/name/part` mean when
//! nothing is installed or built?
//!
//! Where packages are installed there is a link in `node_modules`, and the compiler follows it. A new
//! worktree has none, and often `package.json` names only files that a build has yet to make. Both are
//! answered from the `package.json` files of the repository: such an import path gets the source file it
//! stands for, as an entry of `paths` in the config that exists only for the question.

use std::cell::{OnceCell, RefCell};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::rc::Rc;

use oma_code_core::ProjectPath;
use serde_json::Value;

use crate::config::Paths;
use crate::disk::{Disk, bare, folder, join, upward};

/// Endings of files with source, in the order in which they are tried.
const SOURCES: [&str; 4] = ["ts", "tsx", "mts", "cts"];

/// What a `package.json` says about import paths.
#[derive(Debug, Default)]
pub struct About {
    pub name: Option<String>,
    /// An import path, and a file or a pattern that some condition gives it. Both can have a `*`.
    pub targets: Vec<(String, String)>,
    /// The packages that it takes from elsewhere.
    pub dependencies: HashSet<String>,
    /// It is there, and nobody can read it.
    pub is_broken: bool,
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
    names: OnceCell<HashMap<String, Vec<String>>>,
    /// The folders of those that have `imports`, for paths like `#inner`.
    importing: OnceCell<Vec<Rc<str>>>,
    /// The folders of those that nobody can read.
    nameless: OnceCell<Vec<Rc<str>>>,
    folders: RefCell<HashMap<String, Option<Rc<str>>>>,
    /// By folder, each `node_modules` that a file in it can use, the nearest first.
    modules: RefCell<HashMap<String, Rc<[String]>>>,
    abouts: RefCell<HashMap<String, Rc<About>>>,
    sources: RefCell<HashMap<String, Option<Source>>>,
}

/// The package that an import path begins with: `@scope/name` of `@scope/name/part`.
pub fn package(spec: &str) -> &str {
    let parts = if spec.starts_with('@') { 2 } else { 1 };
    let end = spec.match_indices('/').nth(parts - 1);
    end.map_or(spec, |(at, _)| &spec[..at])
}

/// Modules that Node has built in.
const BUILT_IN: &str = " assert async_hooks buffer child_process cluster console constants crypto dgram \
    diagnostics_channel dns domain events fs http http2 https inspector module net os path perf_hooks \
    process punycode querystring readline repl stream string_decoder sys test timers tls trace_events \
    tty url util v8 vm wasi worker_threads zlib ";

fn is_declaration(path: &str) -> bool {
    [".d.ts", ".d.mts", ".d.cts"]
        .iter()
        .any(|ending| path.ends_with(ending))
}

impl<'d> Own<'d> {
    pub fn new(disk: &'d Disk<'d>) -> Self {
        Self {
            disk,
            names: OnceCell::new(),
            importing: OnceCell::new(),
            nameless: OnceCell::new(),
            folders: RefCell::default(),
            modules: RefCell::default(),
            abouts: RefCell::default(),
            sources: RefCell::default(),
        }
    }

    /// What the `package.json` in a folder says; nothing when there is none.
    pub fn about(&self, folder: &str) -> Rc<About> {
        if let Some(known) = self.abouts.borrow().get(folder) {
            return known.clone();
        }
        let file = join(folder, "package.json");
        let is_broken = self.disk.is_file(&file);
        let text = is_broken.then(|| self.disk.text(&file).ok()).flatten();
        let json = text.and_then(|text| serde_json::from_str(text.as_str()).ok());
        let about = Rc::new(json.as_ref().map(read).unwrap_or(About {
            is_broken,
            ..About::default()
        }));
        let mut abouts = self.abouts.borrow_mut();
        abouts.insert(folder.to_owned(), about.clone());
        about
    }

    /// The folder in which a package of this repository lies; nothing for all others.
    pub fn folder(&self, package: &str) -> Option<Rc<str>> {
        if package.starts_with('#') {
            // This is something that a package calls so for itself. And colours look like it.
            return None;
        }
        if let Some(known) = self.folders.borrow().get(package) {
            return known.clone();
        }
        let folder = self.look(package).map(Rc::from);
        let mut folders = self.folders.borrow_mut();
        folders.insert(package.to_owned(), folder.clone());
        folder
    }

    fn look(&self, package: &str) -> Option<String> {
        let installed = join(self.disk.root(), &format!("node_modules/{package}"));
        if self.disk.is_folder(&installed) {
            // A link leads to a package of the repository. What really lies there comes from elsewhere.
            return self.linked(&installed);
        }
        self.names().get(package)?.first().cloned()
    }

    /// The folder of the repository that a link in `node_modules` leads to.
    fn linked(&self, installed: &str) -> Option<String> {
        let to = self.disk.link(installed)?;
        let packed = to.as_str().split('/').any(|part| part == "node_modules");
        (!packed).then(|| self.disk.full(&to))
    }

    /// Every folder of the repository with a `package.json`.
    fn packages(&self) -> impl Iterator<Item = ProjectPath> {
        let files = self.disk.files().iter();
        let packages = files.filter(|path| path.name() == "package.json");
        packages.map(ProjectPath::folder)
    }

    /// The folders of all packages by name, those nearer to the root first.
    fn names(&self) -> &HashMap<String, Vec<String>> {
        self.names.get_or_init(|| {
            let mut names: HashMap<String, Vec<String>> = HashMap::new();
            let mut packages: Vec<_> = self.packages().collect();
            packages.sort_by_cached_key(|at| (at.as_str().matches('/').count(), at.clone()));
            for at in packages {
                let at = self.disk.full(&at);
                if let Some(name) = &self.about(&at).name {
                    names.entry(name.clone()).or_default().push(at);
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

    /// The folders in which the package around a file has what others get from it, by its `package.json`.
    pub fn outputs(&self, file: &ProjectPath) -> Vec<String> {
        let folder = self.disk.full(&file.folder());
        let mut above = self.above(&folder);
        let Some(home) = above.find(|at| self.about(at).name.is_some()) else {
            return Vec::new();
        };
        let about = self.about(home);
        let targets = about.targets.iter();
        let targets = targets.filter(|(key, target)| !key.starts_with('#') && target.contains('.'));
        let folders = targets.map(|(_, target)| {
            // `./dist/parts/*.js`
            let begin = target.split('*').next().unwrap_or_default();
            join(
                home,
                begin.rsplit_once('/').map_or("", |(folder, _)| folder),
            )
        });
        folders.collect()
    }

    /// The folders of the packages whose `package.json` is like this.
    fn folders(&self, is: impl Fn(&About) -> bool) -> Vec<Rc<str>> {
        let homes = self.packages().map(|home| self.disk.full(&home));
        homes
            .filter(|home| is(&self.about(home)))
            .map(Rc::from)
            .collect()
    }

    fn importing(&self) -> &[Rc<str>] {
        self.importing.get_or_init(|| {
            self.folders(|about| about.targets.iter().any(|(key, _)| key.starts_with('#')))
        })
    }

    /// The folders of the packages that can have this name, because nobody can read what they are called.
    pub fn nameless(&self, package: &str) -> &[Rc<str>] {
        let nameless = self
            .nameless
            .get_or_init(|| self.folders(|about| about.is_broken));
        let installed = || join(self.disk.root(), &format!("node_modules/{package}"));
        if nameless.is_empty() || self.disk.is_folder(&installed()) {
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
                let mut folders = self.folders.borrow_mut();
                folders.entry(name.to_owned()).or_insert(Some(home.into()));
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

    fn modules(&self, folder: &str) -> Rc<[String]> {
        if let Some(known) = self.modules.borrow().get(folder) {
            return known.clone();
        }
        let modules = self.above(folder).map(|at| join(at, "node_modules"));
        let modules: Rc<[_]> = modules.filter(|at| self.disk.is_folder(at)).collect();
        let mut all = self.modules.borrow_mut();
        all.insert(folder.to_owned(), modules.clone());
        modules
    }

    /// The file with source that a path stands for, whatever its ending is, or a folder.
    fn source_at(&self, path: &str) -> Option<String> {
        let path = self.disk.inside(bare(path))?;
        let itself = (path != ProjectPath::root()).then(|| format!("{path}."));
        let mut names = itself.into_iter().chain([join(path.as_str(), "index.")]);
        names.find_map(|name| {
            let ending = self.listed_ending(&name);
            let ending = ending.or_else(|| self.ending_on_disk(&name))?;
            Some(join(self.disk.root(), &(name + ending)))
        })
    }

    /// The ending of a file with source that has this name, when all files are listed already.
    fn listed_ending(&self, name: &str) -> Option<&'static str> {
        let files = self.disk.listing(self.disk.root())?;
        // The files with this name lie side by side.
        let first = files.partition_point(|file| file.as_str() < name);
        let near = files[first..].iter();
        let near = near.map_while(|file| file.as_str().strip_prefix(name));
        let is_there = |ending: &&&str| near.clone().any(|other| other == **ending);
        SOURCES.iter().find(is_there).copied()
    }

    /// The same without a list. That has no files with source that Git ignores, but the compiler reads them.
    fn ending_on_disk(&self, name: &str) -> Option<&'static str> {
        let full = join(self.disk.root(), name);
        // Nearly every file that is not there lies in a folder that is not there either.
        folder(&full).filter(|folder| self.disk.is_folder(folder))?;
        let mut endings = SOURCES.into_iter();
        endings.find(|ending| self.disk.is_file(&format!("{full}{ending}")))
    }

    /// What an import path stands for in the package that lies in this folder: paths from there, and
    /// whether `package.json` names them. The one that it says itself comes last.
    pub fn ways(&self, home: &str, spec: &str) -> Vec<(String, bool)> {
        let named = targets(&self.about(home), spec).into_iter();
        let named = named.map(|way| (join("", &way), true));
        let inside = &spec[package(spec).len()..];
        let itself = (!spec.starts_with('#')).then(|| (inside.trim_matches('/').to_owned(), false));
        named.chain(itself).collect()
    }

    /// The source file that an import path of an own package means.
    pub fn source(&self, spec: &str) -> Option<Source> {
        if let Some(known) = self.sources.borrow().get(spec) {
            return known.clone();
        }
        let home = self.folder(package(spec))?;
        let source = self.source_of(&home, &self.ways(&home, spec));
        let mut sources = self.sources.borrow_mut();
        sources.insert(spec.to_owned(), source.clone());
        source
    }

    fn source_of(&self, home: &str, ways: &[(String, bool)]) -> Option<Source> {
        let built = |(way, _): &(String, bool)| {
            // Most of the time nothing is built, and then not even the first folder is there.
            let first = way.split_once('/').map_or("", |(first, _)| first);
            is_declaration(way)
                && self.disk.is_folder(&join(home, first))
                && self.disk.is_file(&join(home, way))
        };
        // An entry can be source itself.
        let source = ways
            .iter()
            .find_map(|(way, _)| self.source_at(&join(home, way)));
        if let Some(file) = source {
            let plain = !ways.iter().any(built);
            return Some(Source { file, plain });
        }
        // `dist/types/a.d.ts` was made from `src/a.ts`, or from `a.ts`.
        let made_from = |(way, named): &(String, bool)| {
            let ends = std::iter::successors(Some(way.as_str()), |way| {
                way.split_once('/').map(|(_, rest)| rest)
            });
            ends.skip(usize::from(*named)).find_map(|end| {
                let folders = ["src", "source", "lib", ""];
                let mut tries = folders.iter().map(|at| format!("{at}/{end}"));
                tries.find_map(|path| self.source_at(&join(home, &path)))
            })
        };
        let file = ways.iter().find_map(made_from)?;
        Some(Source { file, plain: false })
    }

    /// The import paths that `"imports": {"#ui": "@acme/ui"}` stands for, in any package.
    pub fn renamed(&self, spec: &str) -> Vec<String> {
        if !spec.starts_with('#') {
            return Vec::new();
        }
        let homes = self.importing().iter();
        let targets = homes.flat_map(|home| targets(&self.about(home), spec));
        let elsewhere = |target: &String| !target.starts_with(['.', '#']);
        targets.filter(elsewhere).collect()
    }

    /// Every path that an import path can lead to in the repository, without its ending: each one that a
    /// `package.json` names for it, built or not, and the source behind them. For a path like `#inner`
    /// those of all packages, because only the compiler knows whose it is.
    pub fn leads(&self, spec: &str) -> Vec<String> {
        let is_inner = spec.starts_with('#');
        let homes = match is_inner {
            true => self.importing().to_vec(),
            false => Vec::from_iter(self.folder(package(spec))),
        };
        homes
            .iter()
            .flat_map(|home| self.leads_in(home, spec))
            .collect()
    }

    fn leads_in(&self, home: &str, spec: &str) -> Vec<String> {
        let ways = self.ways(home, spec);
        let source = match spec.starts_with('#') {
            true => self.source_of(home, &ways),
            false => self.source(spec),
        };
        let source = source.map(|source| source.file);
        let named = ways.iter().map(|(way, _)| join(home, way));
        let all = named.chain(source).map(|path| bare(&path).to_owned());
        all.collect()
    }

    /// The same for a path like `#inner` in this file. The next `package.json` above it says what that means.
    pub fn inner(&self, spec: &str, file: &ProjectPath) -> Vec<String> {
        let folder = self.disk.full(&file.folder());
        let mut above = upward(&folder);
        let home = above.find(|at| self.disk.is_file(&join(at, "package.json")));
        home.map_or(Vec::new(), |home| {
            let mut leads = self.leads_in(home, spec);
            // `"#ui": "@acme/ui"`
            let renamed = targets(&self.about(home), spec).into_iter();
            let renamed = renamed.filter(|target| !target.starts_with(['.', '#']));
            leads.extend(renamed.flat_map(|target| self.leads(&target)));
            leads
        })
    }

    /// Entries of `paths` for the import paths of own packages that the compiler would not find, or find
    /// only as built files. `specs` are such import paths without their endings, and the files with them.
    pub fn paths(&self, specs: &BTreeMap<String, BTreeSet<ProjectPath>>) -> Paths {
        let mut out = Paths::new();
        for (spec, files) in specs {
            let Some(source) = self.source(spec) else {
                continue;
            };
            let name = package(spec);
            let folders: BTreeSet<_> = files.iter().map(ProjectPath::folder).collect();
            let sees = |folder: &str| self.installed(name, folder).is_some();
            // A link at the root serves everyone.
            let there = sees(self.disk.root())
                || folders.iter().all(|folder| sees(&self.disk.full(folder)));
            if !(there && source.plain) {
                out.insert(format!("{spec}.js"), vec![source.file.clone()]);
                out.insert(spec.clone(), vec![source.file]);
            }
        }
        out
    }
}

/// What a `package.json` gives for an import path.
fn targets(about: &About, spec: &str) -> Vec<String> {
    let targets = about.targets.iter().filter_map(|(key, target)| {
        if let Some((begin, end)) = key.split_once('*') {
            let star = spec.strip_prefix(begin)?.strip_suffix(end)?;
            return Some(target.replace('*', star));
        }
        let rest = spec.strip_prefix(key.as_str())?;
        (rest.is_empty() || key.ends_with('/')).then(|| target.clone() + rest)
    });
    targets.collect()
}

/// Reads what decides over import paths, with all conditions: `types` and `import` lead to files that
/// were made from the same source.
fn read(json: &Value) -> About {
    let name = json.get("name").and_then(Value::as_str).map(str::to_owned);
    let mut targets = Vec::new();
    if let Some(name) = &name {
        let keys = [
            "main", "module", "types", "typings", "exports", "source", "tsconfig",
        ];
        for key in keys {
            collect(name, &json[key], &mut targets);
        }
    }
    // These are for the files of the package itself, so it needs no name for them.
    collect("", &json["imports"], &mut targets);
    let kinds = [
        "dependencies",
        "devDependencies",
        "peerDependencies",
        "optionalDependencies",
    ];
    let asked = kinds.iter().filter_map(|kind| json[kind].as_object());
    let asked = asked.flatten().filter(|(_, version)| {
        // The other ones are folders of the repository.
        let version = version.as_str().unwrap_or_default();
        !["workspace:", "file:", "link:", "portal:"]
            .iter()
            .any(|kind| version.starts_with(kind))
    });
    About {
        dependencies: asked.map(|(name, _)| name.clone()).collect(),
        name,
        targets,
        is_broken: false,
    }
}

fn collect(spec: &str, value: &Value, out: &mut Vec<(String, String)>) {
    match value {
        Value::String(target) => out.push((spec.to_owned(), target.clone())),
        Value::Array(several) => several.iter().for_each(|one| collect(spec, one, out)),
        Value::Object(entries) => {
            for (key, inner) in entries {
                match key.as_bytes().first() {
                    Some(b'.') => collect(&format!("{spec}{}", &key[1..]), inner, out),
                    Some(b'#') => collect(key, inner, out),
                    _ => collect(spec, inner, out),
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
            "./shown": {"types": "./dist/shown.d.ts", "source": "./src/shown.ts"},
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
            ("packages/ui/old/list.ts", ""),
            ("packages/ui/old/list/index.ts", ""),
            ("packages/ui/tools/index.ts", ""),
            (".gitignore", "made.ts"),
            ("packages/ui/old/made.ts", ""),
            ("packages/plain/package.json", r#"{"name": "plain"}"#),
            ("packages/plain/index.ts", ""),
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

    fn specs(all: &[(&str, &str)]) -> BTreeMap<String, BTreeSet<ProjectPath>> {
        let mut specs: BTreeMap<_, BTreeSet<_>> = BTreeMap::new();
        for (spec, file) in all {
            let files = specs.entry((*spec).to_owned()).or_default();
            files.insert(ProjectPath::new(file).unwrap());
        }
        specs
    }

    #[test]
    fn a_package_without_a_name() {
        let json = serde_json::json!({"imports": {"#inner": {"default": "./src/inner.ts"}}});
        let About { name, targets, .. } = read(&json);
        assert_eq!(name, None);
        assert_eq!(
            targets,
            [("#inner".to_owned(), "./src/inner.ts".to_owned())]
        );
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
                ("@acme/ui/old/list", "packages/ui/old/list.ts", true),
                ("@acme/ui/tools", "packages/ui/tools/index.ts", true),
                // The compiler reads also what Git ignores.
                ("@acme/ui/old/made", "packages/ui/old/made.ts", true),
                ("plain", "packages/plain/index.ts", true),
            ] {
                let file = join(disk.root(), file);
                assert_eq!(own.source(spec), Some(Source { file, plain }), "{spec}");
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
            let about = own.about(&ui);
            let inner = ("#inner".to_owned(), "./src/inner.ts".to_owned());
            assert!(about.targets.contains(&inner));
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
    fn a_worktree_in_which_nothing_is_installed() {
        with_own(&Project::new(&files()), |disk, own| {
            let paths = own.paths(&specs(&[
                ("@acme/ui", "apps/web/a.ts"),
                ("@acme/ui/gone", "apps/web/a.ts"),
                ("react", "apps/web/a.ts"),
            ]));
            let source = vec![join(disk.root(), "packages/ui/src/index.ts")];
            let expected = ["@acme/ui", "@acme/ui.js"].map(|spec| (spec.into(), source.clone()));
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
                count = own.paths(&specs(&[(spec, file)])).len();
            });
            count
        };
        // The compiler follows the link to a file that is source itself.
        assert_eq!(count("@acme/ui/theme", "apps/web/a.ts"), 0);
        // Another file does not see the link.
        assert_eq!(count("@acme/ui/theme", "apps/shop/a.ts"), 2);
        // `package.json` names a file that nobody has built yet: the compiler would find nothing.
        assert_eq!(count("@acme/ui", "apps/web/a.ts"), 2);
        // When it is built, the compiler finds that and not the source.
        project.write("packages/ui/dist/index.d.ts", "");
        assert_eq!(count("@acme/ui", "apps/web/a.ts"), 2);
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
