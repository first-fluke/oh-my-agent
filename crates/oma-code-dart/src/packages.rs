//! Where the packages of a project lie, and the libraries of the SDK.

use std::cell::OnceCell;

use oma_code_core::{ProjectPath, parallel};
use rustc_hash::{FxHashMap, FxHashSet};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::paths;
use crate::sdk::numbers;
use crate::settings::oldest_dart;
use crate::syntax::skip;
use crate::world::{F, World};
use crate::yaml;

/// `.dart_tool/package_config.json`, which `pub get` writes.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Config {
    packages: Vec<Package>,
    flutter_root: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Package {
    name: String,
    root_uri: String,
    package_uri: Option<String>,
    language_version: Option<String>,
}

/// `.dart_tool/package_graph.json` beside it.
#[derive(Deserialize)]
struct Graph {
    packages: Vec<Needs>,
}

#[derive(Deserialize)]
struct Needs {
    name: String,
    #[serde(default)]
    dependencies: Vec<String>,
}

/// `libraries.json` of an SDK: for each platform its libraries.
#[derive(Deserialize)]
struct Platform {
    #[serde(default)]
    libraries: FxHashMap<String, SdkLibrary>,
}

#[derive(Deserialize)]
struct SdkLibrary {
    #[serde(default)]
    uri: serde_json::Value,
}

/// The packages that one project sees.
#[derive(Default)]
pub struct Packages<'a> {
    /// The `lib` folder of each package.
    folders: FxHashMap<&'a str, &'a str>,
    /// The version of Dart that each package is written for.
    versions: FxHashMap<&'a str, (u32, u32)>,
    /// Folders whose place on the disk was looked up, because a link may lead elsewhere.
    looked_up: FxHashSet<&'a str>,
    /// The files this comes from.
    configs: Vec<F<'a>>,
    /// The libraries of the SDK that were asked for.
    sdk: FxHashMap<&'a str, Option<F<'a>>>,
    /// The `lib` folder of the SDK in the Flutter that wrote the configuration.
    flutter_sdk: Option<&'a str>,
    /// What each package needs.
    needs: OnceCell<FxHashMap<String, Vec<String>>>,
    /// Packages that need one of the project, themselves or through others.
    back: OnceCell<FxHashSet<&'a str>>,
}

impl<'a> Packages<'a> {
    pub fn read(world: &World<'a>, config: F<'a>) -> Self {
        let mut packages = Self {
            configs: vec![config],
            ..Self::default()
        };
        // A file that is broken counts as none: its packages are not found then, and the answer says so.
        let Ok(content) = serde_json::from_str::<Config>(world.text(config)) else {
            return packages;
        };
        for package in content.packages {
            let from = paths::folder(config.path);
            let root = paths::from_uri(&package.root_uri)
                .unwrap_or_else(|| paths::join(from, &paths::decoded(&package.root_uri)));
            let lib = package.package_uri.as_deref().unwrap_or("lib/");
            let name = world.arena.text(&package.name);
            let folder = world.arena.text(&paths::join(&root, lib));
            packages.folders.insert(name, folder);
            if let Some(version) = package.language_version {
                packages.versions.insert(name, numbers(&version));
            }
        }
        if let Some(flutter) = content.flutter_root.as_deref().and_then(paths::from_uri) {
            let folder = paths::join(&flutter, "bin/cache/dart-sdk/lib");
            packages.flutter_sdk = Some(world.arena.text(&folder));
        }
        packages
    }

    /// Do the two never name different folders for one package?
    fn agree(&self, other: &Self) -> bool {
        self.folders.is_empty() == other.folders.is_empty()
            && other
                .folders
                .iter()
                .all(|(name, folder)| self.folders.get(name).is_none_or(|own| own == folder))
    }

    fn add(&mut self, other: Self) {
        for (name, folder) in other.folders {
            self.folders.entry(name).or_insert(folder);
        }
        self.versions.extend(other.versions);
        self.configs.extend(other.configs);
        self.flutter_sdk = self.flutter_sdk.or(other.flutter_sdk);
    }

    /// The `lib` folder of a package.
    pub fn folder(&mut self, world: &World<'a>, name: &str) -> Option<&'a str> {
        let Some((&name, &folder)) = self.folders.get_key_value(name) else {
            // Without `pub get` the packages of the project itself are still known.
            return world.own_packages().folder(name);
        };
        if !self.looked_up.insert(name) {
            return Some(folder);
        }
        // Through a link, the same file can have two paths.
        let real = world.context.root().locate(folder);
        let folder = match real {
            Ok(inside) => world.own_file(&inside).path,
            Err(_) => folder,
        };
        self.folders.insert(name, folder);
        Some(folder)
    }

    /// The package that a file belongs to, as this project calls it, and its `lib` folder.
    pub fn home(&self, file: F<'a>) -> Option<(&'a str, &'a str)> {
        let holds = |folder: &str| {
            let inside = file.path.strip_prefix(folder);
            inside.is_some_and(|rest| rest.starts_with('/'))
        };
        let homes = self.folders.iter().filter(|(_, folder)| holds(folder));
        let nearest = homes.max_by_key(|(_, folder)| folder.len());
        nearest.map(|(&name, &folder)| (name, folder))
    }

    /// The version of Dart whose language a file is written in. The file can name one for itself. Else its package decides,
    /// by what `pub get` wrote about it, or by what that would write. All the rest is written for the SDK.
    pub fn version_of(&self, world: &World<'a>, file: F<'a>) -> (u32, u32) {
        let named = named_version(world.text(file));
        let known = named.or_else(|| self.version_of_package(world, file));
        known.unwrap_or_else(|| {
            let version = self.sdk(world).map(|lib| paths::join(lib, "../version"));
            version.map_or((0, 0), |path| numbers(world.text(world.file(&path))))
        })
    }

    fn version_of_package(&self, world: &World<'a>, file: F<'a>) -> Option<(u32, u32)> {
        if self.in_sdk(world, file).is_some() {
            return None;
        }
        // Also in the tests of a package, which do not lie in its `lib` folder.
        let all = self.folders.iter();
        let all = all.map(|(name, lib)| (paths::folder(lib), name));
        let around_it = all.filter(|(root, _)| paths::is_within(file.path, root));
        let nearest = around_it.max_by_key(|(root, _)| root.len());
        let own = around(world, file);
        match (nearest, own) {
            // A package that the configuration does not know can lie in one that it knows.
            (Some((root, name)), _) if own.is_none_or(|(own, _)| own.len() <= root.len()) => {
                self.versions.get(name).copied()
            }
            (_, Some((_, pubspec))) => {
                let says = says(world, pubspec);
                Some(says.as_ref().and_then(oldest_dart).unwrap_or_default())
            }
            _ => None,
        }
    }

    /// The folder that this project has for a package, if it has one.
    pub fn has(&self, name: &str) -> Option<&'a str> {
        self.folders.get(name).copied()
    }

    /// The package that an address names, when nobody has installed it. Only what `pub get` wrote counts: without
    /// it the analyzer knows the packages of the project itself as little as any other.
    pub fn lacks<'t>(&self, address: &'t str) -> Option<&'t str> {
        let (name, _) = address.strip_prefix("package:")?.split_once('/')?;
        self.has(name).is_none().then_some(name)
    }

    /// The packages that one needs, by what `pub get` wrote.
    pub fn needs(&self, world: &World<'a>, name: &str) -> &[String] {
        let all = self.needs.get_or_init(|| self.find_needs(world));
        all.get(name).map_or(&[], Vec::as_slice)
    }

    fn find_needs(&self, world: &World<'a>) -> FxHashMap<String, Vec<String>> {
        let mut needs = FxHashMap::default();
        for config in &self.configs {
            let graph = world.file(&paths::join(
                paths::folder(config.path),
                "package_graph.json",
            ));
            if let Ok(graph) = serde_json::from_str::<Graph>(world.text(graph)) {
                needs.extend(graph.packages.into_iter().map(|p| (p.name, p.dependencies)));
            }
        }
        for (name, folder) in &self.folders {
            if !needs.contains_key(*name) {
                // An older pub writes no graph.
                let pubspec = world.file(&paths::join(folder, "../pubspec.yaml"));
                needs.insert((*name).to_owned(), needs_in(&says(world, pubspec)));
            }
        }
        needs
    }

    /// Can a package outside of the project export something of ours? Only when it needs, itself or through others, a
    /// package that lies in the project.
    pub fn leads_back(&self, world: &World<'a>, file: F<'a>) -> bool {
        let Some((home, _)) = self.home(file) else {
            return false;
        };
        let back = self.back.get_or_init(|| self.find_back(world));
        back.contains(home)
    }

    fn find_back(&self, world: &World<'a>) -> FxHashSet<&'a str> {
        let is_ours = |folder: &str| world.own(folder).is_some();
        let (ours, others): (Vec<_>, Vec<_>) =
            self.folders.iter().partition(|(_, folder)| is_ours(folder));
        let mut found: FxHashSet<&str> = ours.iter().map(|(name, _)| **name).collect();
        loop {
            let before = found.len();
            for (name, _) in &others {
                let mut needs = self.needs(world, name).iter();
                if needs.any(|need| found.contains(need.as_str())) {
                    found.insert(name);
                }
            }
            if found.len() == before {
                found.retain(|name| others.iter().any(|(other, _)| *other == name));
                return found;
            }
        }
    }

    /// The `lib` folder of the SDK.
    fn sdk(&self, world: &World<'a>) -> Option<&'a str> {
        world
            .named_sdk()
            .or(self.flutter_sdk)
            .or_else(|| world.found_sdk())
    }

    /// The path of a file in the SDK, the same for every copy of it. Flutter brings one with its engine.
    pub fn in_sdk(&self, world: &World<'a>, file: F<'a>) -> Option<&'a str> {
        let copies = [self.has("sky_engine"), self.sdk(world)];
        let inside = |folder: &str| file.path.strip_prefix(folder)?.strip_prefix('/');
        copies.into_iter().flatten().find_map(inside)
    }

    /// The file of `dart:name`.
    pub fn sdk_library(&mut self, world: &World<'a>, name: &str) -> Option<F<'a>> {
        if let Some(&known) = self.sdk.get(name) {
            return known;
        }
        // Flutter brings the libraries of the SDK once more, with `dart:ui` among them.
        let engine = self.folder(world, "sky_engine");
        let found = engine
            .and_then(|folder| {
                let list = world.file(&paths::join(folder, "_embedder.yaml"));
                Some((folder, embedded(world.text(list), name)?))
            })
            .map(|(folder, path)| world.file(&paths::join(folder, path)))
            .filter(|file| world.source(file).is_some());
        let found = found.or_else(|| {
            let folder = self.sdk(world)?;
            let usual = world.file(&format!("{folder}/{name}/{name}.dart"));
            if world.source(usual).is_some() {
                return Some(usual);
            }
            let list = world.file(&format!("{folder}/libraries.json"));
            let paths = listed(world.text(list), name);
            let mut files = paths
                .iter()
                .map(|path| world.file(&paths::join(folder, path)));
            files.find(|file| world.source(file).is_some())
        });
        self.sdk.insert(world.arena.text(name), found);
        found
    }
}

/// What `pub get` would write for a package in `folder`: the package itself, behind the packages of `installed` if any.
pub fn configuration<'a>(
    world: &World<'a>,
    installed: Option<F<'a>>,
    name: &str,
    folder: &str,
    (major, minor): (u32, u32),
) -> String {
    let mut config = installed
        .and_then(|file| serde_json::from_str::<Value>(world.text(file)).ok())
        .filter(|config| config["packages"].is_array())
        .unwrap_or_else(|| json!({ "configVersion": 2, "packages": [] }));
    if let Some(packages) = config["packages"].as_array_mut() {
        packages.retain(|package| package["name"] != name);
        // Their addresses begin in the folder of the file that they stand in.
        let from = installed.map_or("", |file| paths::folder(file.path));
        for package in packages.iter_mut() {
            let root = package["rootUri"].as_str();
            if let Some(root) = root.filter(|root| paths::from_uri(root).is_none()) {
                let root = paths::join(from, &paths::decoded(root));
                package["rootUri"] = paths::to_uri(&root).into();
            }
        }
        packages.push(json!({
            "name": name,
            "rootUri": paths::to_uri(folder),
            "packageUri": "lib/",
            "languageVersion": format!("{major}.{minor}"),
        }));
    }
    config.to_string()
}

/// What a `pubspec.yaml` says. One that is broken or not there says nothing.
fn says<'a>(world: &World<'a>, pubspec: F<'a>) -> Option<yaml::Node> {
    yaml::read(world.text(pubspec))
}

/// The packages that one needs, by its `pubspec.yaml`.
fn needs_in(pubspec: &Option<yaml::Node>) -> Vec<String> {
    listed_in(pubspec, "dependencies")
}

fn listed_in(pubspec: &Option<yaml::Node>, key: &str) -> Vec<String> {
    let needs = entries(pubspec, key);
    needs.map(|(name, _)| name.to_owned()).collect()
}

/// The names in a part of a `pubspec.yaml`, and what it says about each.
fn entries<'n>(
    pubspec: &'n Option<yaml::Node>,
    key: &str,
) -> impl Iterator<Item = (&'n str, &'n yaml::Node)> {
    let part = pubspec.as_ref().and_then(|says| says.get(key));
    let entries = part.into_iter().flat_map(yaml::Node::entries);
    entries.filter_map(|(name, says)| Some((name.text()?, says)))
}

/// These packages, and what they need, as far as packages of the project say it.
fn with_needs(world: &World, mut waiting: Vec<String>) -> FxHashSet<String> {
    let mut needed = FxHashSet::default();
    while let Some(name) = waiting.pop() {
        if let Some(lib) = world.own_packages().folder(&name)
            && !needed.contains(&name)
        {
            let pubspec = world.file(&paths::join(lib, "../pubspec.yaml"));
            waiting.extend(needs_in(&says(world, pubspec)));
        }
        needed.insert(name);
    }
    needed
}

/// The folder of the package that a file lies in, and its `pubspec.yaml`.
pub fn around<'a>(world: &World<'a>, file: F<'a>) -> Option<(&'a str, F<'a>)> {
    let folders = std::iter::successors(Some(paths::folder(file.path)), |folder| {
        Some(paths::folder(folder)).filter(|folder| !folder.is_empty())
    });
    let mut pubspecs =
        folders.map(|folder| (folder, world.file(&format!("{folder}/pubspec.yaml"))));
    pubspecs.find(|(_, file)| world.source(file).is_some())
}

/// The version in a line like `// @dart=3.14`. It counts when only comments stand in front of it.
fn named_version(text: &str) -> Option<(u32, u32)> {
    let bytes = text.as_bytes();
    let is_script = text.starts_with("#!");
    let mut at = if is_script {
        skip::line_end(bytes, 0)
    } else {
        0
    };
    loop {
        at = text.len() - text[at..].trim_start().len();
        if bytes.get(at) != Some(&b'/') {
            return None;
        }
        let end = skip::comment(bytes, at)??;
        let line = text[at..end].strip_prefix("//").map(str::trim);
        let named = line.and_then(|line| line.strip_prefix("@dart"));
        let named = named.and_then(|named| named.trim_start().strip_prefix('='));
        if let Some((major, minor)) = named.and_then(|version| version.trim().split_once('.'))
            && let (Ok(major), Ok(minor)) = (major.parse(), minor.parse())
        {
            return Some((major, minor));
        }
        at = end;
    }
}

/// Can a library beside `from` import this file? It sees all of its own package, and the `lib` folders of those that its
/// package needs.
pub fn can_import<'a>(world: &World<'a>, from: F<'a>, file: F<'a>) -> bool {
    let (Some((own, pubspec)), Some((home, other))) = (around(world, from), around(world, file))
    else {
        return true;
    };
    if own == home {
        return true;
    }
    let (own, other) = (says(world, pubspec), says(world, other));
    let needs = ["dependencies", "dev_dependencies"].map(|key| listed_in(&own, key));
    let name = other.as_ref().and_then(|other| other.value("name"));
    file.path[home.len()..].starts_with("/lib/")
        && name.is_some_and(|name| with_needs(world, needs.concat()).contains(name))
}

/// The path of `dart:name` in `_embedder.yaml`, where a line is like `"dart:async": "async/async.dart"`.
fn embedded<'t>(list: &'t str, name: &str) -> Option<&'t str> {
    list.lines().find_map(|line| {
        let rest = line.trim().strip_prefix("\"dart:")?.strip_prefix(name)?;
        rest.strip_prefix("\": \"")?.strip_suffix('"')
    })
}

/// The paths of `dart:name` in `libraries.json`; those for WebAssembly last.
fn listed(list: &str, name: &str) -> Vec<String> {
    // Beside the platforms there are comments, which are text.
    let Ok(all) = serde_json::from_str::<FxHashMap<String, serde_json::Value>>(list) else {
        return Vec::new();
    };
    let mut paths: Vec<String> = all
        .into_values()
        .filter_map(|platform| serde_json::from_value::<Platform>(platform).ok())
        .filter_map(|mut platform| platform.libraries.remove(name))
        .flat_map(|library| match library.uri {
            serde_json::Value::String(path) => vec![path],
            serde_json::Value::Array(paths) => paths
                .into_iter()
                .filter_map(|path| path.as_str().map(str::to_owned))
                .collect(),
            _ => Vec::new(),
        })
        .collect();
    paths.sort_by_key(|path| (path.contains("wasm"), path.clone()));
    paths.dedup();
    paths
}

/// Can others have this package? `pub` publishes none that says `publish_to: none`, and none without a version.
fn is_published(pubspec: &yaml::Node) -> bool {
    pubspec.value("publish_to") != Some("none") && pubspec.value("version").is_some()
}

/// The packages in the project.
#[derive(Default)]
pub struct OwnPackages<'a> {
    pub all: Vec<Own<'a>>,
    /// For a search across all files, every package must be known up front.
    pub folders: FxHashMap<&'a str, &'a str>,
    /// For definitions, the possible homes of a name in the walk's order.
    candidates: FxHashMap<String, Vec<Candidate<'a>>>,
}

struct Candidate<'a> {
    lib: &'a str,
    text: &'a str,
    valid: OnceCell<bool>,
}

impl<'a> OwnPackages<'a> {
    pub fn folder(&self, name: &str) -> Option<&'a str> {
        if let Some(lib) = self.folders.get(name) {
            return Some(lib);
        }
        // A later duplicate key or malformed value invalidates the entire document.
        let candidates = self.candidates.get(name)?;
        let found = candidates.iter().find(|candidate| {
            *candidate.valid.get_or_init(|| {
                yaml::read(candidate.text).is_some_and(|doc| doc.value("name") == Some(name))
            })
        });
        found.map(|candidate| candidate.lib)
    }
}

/// A package in the project, as its `pubspec.yaml` describes it.
pub struct Own<'a> {
    pub name: &'a str,
    pub folder: &'a str,
    /// The packages that it needs, and those that only its tests and tools need.
    pub needs: Vec<Need<'a>>,
    pub needs_too: Vec<Need<'a>>,
    pub is_published: bool,
}

/// A package that another one needs.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Need<'a> {
    pub name: &'a str,
    /// It is known to come from a server or from an SDK. One from a folder or a repository can need whatever lies there.
    pub is_hosted: bool,
}

impl<'a> Need<'a> {
    /// One of which only the name is known.
    pub fn of(name: &'a str) -> Self {
        Need {
            name,
            is_hosted: false,
        }
    }
}

/// Definitions need only a few package names, but any manifest can supply one.
fn for_definition<'a>(world: &World<'a>) -> OwnPackages<'a> {
    let context = world.context;
    let paths: Vec<_> = world.near.iter().map(|place| place.path.clone()).collect();
    let files = crate::world::found(context.named(&["pubspec.yaml"], &paths));
    let read = parallel(&files, |_, path| {
        let text = context.read(path).ok()?;
        let (name, valid) = possible_name(text.as_str())?;
        Some((name, valid, text))
    });
    let mut packages = OwnPackages::default();
    for (path, result) in files.iter().zip(read) {
        let Some((name, valid, text)) = result else {
            continue;
        };
        let folder = paths::folder(world.own_file(path).path);
        let candidate = Candidate {
            lib: world.arena.text(&paths::join(folder, "lib")),
            text: world.arena.keep(text).as_str(),
            valid,
        };
        packages.candidates.entry(name).or_default().push(candidate);
    }
    packages
}

fn possible_name(text: &str) -> Option<(String, OnceCell<bool>)> {
    if let Some(name) = yaml::first_name(text) {
        return Some((name, OnceCell::new()));
    }
    let name = yaml::read(text)?.value("name")?.to_owned();
    Some((name, OnceCell::from(true)))
}

pub fn own<'a>(world: &World<'a>) -> OwnPackages<'a> {
    if !world.near.is_empty() {
        return for_definition(world);
    }
    let context = world.context;
    let pubspecs: Vec<_> = world
        .files()
        .iter()
        .filter(|path| path.name() == "pubspec.yaml")
        .collect();
    let need_links = !world.top_level_only;
    let read = parallel(&pubspecs, |_, path| {
        let read = |path: &ProjectPath| yaml::read(context.read(path).ok()?.as_str());
        let says = read(path);
        let value = |key| says.as_ref()?.value(key);
        let name = value("name")?.to_owned();
        // A top-level name needs the package folders, but no graph of possible programs.
        if !need_links {
            return Some((name, None));
        }
        let overrides = path.folder().join("pubspec_overrides.yaml").ok();
        let overrides = overrides.and_then(|path| read(&path));
        let listed = |says, key| -> Vec<(String, bool)> {
            let needs = entries(says, key).map(|(name, how)| {
                let is_hosted = ["path", "git"].iter().all(|way| how.get(way).is_none());
                (name.to_owned(), is_hosted)
            });
            needs.collect()
        };
        let needs = [
            listed(&says, "dependencies"),
            listed(&says, "dependency_overrides"),
            listed(&overrides, "dependency_overrides"),
        ];
        let needs = [needs.concat(), listed(&says, "dev_dependencies")];
        Some((name, Some((needs, says.as_ref().is_some_and(is_published)))))
    });
    let mut packages = OwnPackages::default();
    for (path, read) in pubspecs.into_iter().zip(read) {
        let Some((name, details)) = read else {
            continue;
        };
        let name = world.arena.text(&name);
        let folder = paths::folder(world.own_file(path).path);
        let lib = world.arena.text(&paths::join(folder, "lib"));
        packages.folders.entry(name).or_insert(lib);
        let Some((needs, is_published)) = details else {
            continue;
        };
        let [needs, needs_too] = needs.map(|needs| {
            let needs = needs.into_iter().map(|(name, is_hosted)| Need {
                name: world.arena.text(&name),
                is_hosted,
            });
            needs.collect()
        });
        packages.all.push(Own {
            name,
            folder,
            needs,
            needs_too,
            is_published,
        });
    }
    packages
}

/// Which packages outside of the project can need the one that is asked about, and pass on what it declares. Only one that
/// is not there makes this a question.
#[derive(Default)]
pub struct Outside {
    is_published: bool,
    /// What the package needs itself, also through others of the project. None of them needs it in turn.
    needed: FxHashSet<String>,
}

impl Outside {
    /// For the package that a file lies in. Others see its `lib` folder, and nothing when it cannot be published.
    pub fn of<'a>(world: &World<'a>, file: F<'a>) -> Self {
        let Some((folder, pubspec)) = around(world, file) else {
            return Self::default();
        };
        let own = says(world, pubspec);
        let is_in_lib = file.path[folder.len()..].starts_with("/lib/");
        Outside {
            is_published: is_in_lib && own.as_ref().is_none_or(is_published),
            needed: with_needs(world, needs_in(&own)),
        }
    }

    /// Can a package with this name need the asked one?
    pub fn can_need_it(&self, name: &str) -> bool {
        self.is_published && !self.needed.contains(name)
    }
}

/// Which packages count for which file.
///
/// A project resolves every import on its way with its own package configuration: an example may use a published copy
/// of a package that lies beside it. So each file is seen by the project it belongs to. Projects that agree about all
/// their packages count as one, because then they share all that is found out.
#[derive(Default)]
pub struct Choices {
    /// The number of the packages, by configuration; without one for files outside of every project.
    numbers: FxHashMap<Option<u32>, usize>,
}

impl Choices {
    /// For all files that will be asked about.
    pub fn new<'a>(world: &World<'a>, files: &[F<'a>]) -> (Self, Vec<Packages<'a>>) {
        let mut choices = Self::default();
        let mut all: Vec<Packages<'a>> = Vec::new();
        for file in files {
            let config = config_of(world, file);
            let key = config.map(|config| config.id);
            if choices.numbers.contains_key(&key) {
                continue;
            }
            let packages = config.map_or_else(Packages::default, |c| Packages::read(world, c));
            let same = all.iter().position(|other| other.agree(&packages));
            let number = same.unwrap_or(all.len());
            match same {
                Some(number) => all[number].add(packages),
                None => all.push(packages),
            }
            choices.numbers.insert(key, number);
        }
        (choices, all)
    }

    /// The number of the packages that count for a file.
    pub fn of<'a>(&self, world: &World<'a>, file: F<'a>) -> Option<usize> {
        let config = config_of(world, file).map(|config| config.id);
        self.numbers.get(&config).copied()
    }
}

/// Does Flutter say where it lies, for the project of this file?
pub fn name_sdk<'a>(world: &World<'a>, file: F<'a>) -> bool {
    config_of(world, file).is_some_and(|config| world.text(config).contains("\"flutterRoot\""))
}

/// The nearest package configuration above a file, also above the root: a workspace has one for all its packages.
pub fn config_of<'a>(world: &World<'a>, file: F<'a>) -> Option<F<'a>> {
    let mut folder = paths::folder(file.path);
    while !folder.is_empty() {
        let config = world.file(&format!("{folder}/.dart_tool/package_config.json"));
        if world.source(config).is_some() {
            return Some(config);
        }
        folder = paths::folder(folder);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::syntax::arena::Arena;
    use crate::testing::Sources;

    #[test]
    fn lists_of_libraries() {
        let yaml = "embedded_libs:\n  \"dart:async\": \"async/async.dart\"\n  \"dart:ui\": \"ui/ui.dart\"\n";
        assert_eq!(embedded(yaml, "ui"), Some("ui/ui.dart"));
        assert_eq!(embedded(yaml, "u"), None);
        let json = r#"{"comment:0": "text", "none": {}, "wasm": {"libraries": {"core": {"uri": "wasm/core.dart"}}},
            "vm": {"include": [], "libraries": {"core": {"uri": "core/core.dart", "patches": ["a.dart"]}}},
            "web": {"libraries": {"html": {"uri": ["html/a.dart", "html/b.dart"]}, "odd": {}}}}"#;
        assert_eq!(listed(json, "core"), ["core/core.dart", "wasm/core.dart"]);
        assert_eq!(listed(json, "html"), ["html/a.dart", "html/b.dart"]);
        assert!(listed(json, "odd").is_empty());
        assert!(listed("no json", "core").is_empty());
    }

    #[test]
    fn the_version_that_a_file_is_written_for() {
        let config = r#"{"packages": [
            {"name": "a", "rootUri": "../", "languageVersion": "3.14"},
            {"name": "b", "rootUri": "../b", "languageVersion": "3.10"}, {"name": "e", "rootUri": "../e"}]}"#;
        let pubspec = "name: any\nenvironment:\n  sdk: '>=3.15.0 <4.0.0'\n";
        let files = [
            (".dart_tool/package_config.json", config),
            ("pubspec.yaml", pubspec),
            ("b/pubspec.yaml", pubspec),
            ("c/pubspec.yaml", pubspec),
            ("d/pubspec.yaml", "name: d\n"),
            ("lib/own.dart", "// @dart=3.15\n"),
            ("../sdk/version", "3.16.0-1.0.beta\n"),
        ];
        let sources = Sources::new(&files);
        let (arena, context) = (Arena::default(), sources.context());
        let world = World::new(&arena, &context, None, Some(&sources.absolute("sdk")));
        let config = world.file(&sources.absolute("app/.dart_tool/package_config.json"));
        let packages = Packages::read(&world, config);
        for (path, version) in [
            // By the configuration, also where the package is not a library.
            ("lib/a.dart", (3, 14)),
            ("test/a.dart", (3, 14)),
            ("b/bin/b.dart", (3, 10)),
            // It does not know these packages.
            ("c/lib/c.dart", (3, 15)),
            ("d/lib/d.dart", (0, 0)),
            ("lib/own.dart", (3, 15)),
            // Nobody says it, so it is the one of the SDK.
            ("e/lib/e.dart", (3, 16)),
            ("../f.dart", (3, 16)),
            ("../sdk/lib/core/core.dart", (3, 16)),
        ] {
            let file = world.file(&sources.absolute(&format!("app/{path}")));
            assert_eq!(packages.version_of(&world, file), version, "{path}");
        }
    }

    #[test]
    fn a_version_that_a_file_names() {
        for (text, version) in [
            ("// @dart=2.19\nimport 'a.dart';", Some((2, 19))),
            (
                "#!/usr/bin/env dart\n/* a /* b */ */ // c\n//@dart = 3.14 \r\nint a = 1;",
                Some((3, 14)),
            ),
            ("/// @dart=2.19\nint a = 1;", None),
            ("// @dart=2.19 and more\nint a = 1;", None),
            ("/* // @dart=2.19 */ int a = 1; // @dart=2.19", None),
            ("import 'a.dart';\n// @dart=2.19\n", None),
            ("/* @dart=2.19", None),
            ("// @dart=2", None),
            ("", None),
        ] {
            assert_eq!(named_version(text), version, "{text}");
        }
    }

    #[test]
    fn a_name_can_be_first_or_later() {
        for text in [
            "name: kit\nversion: 1.0.0",
            "# intro\nname: \"k\\x69t\"",
            "description: &a kit\nname: *a",
            "{version: 1, name: kit}",
        ] {
            let (name, _) = possible_name(text).unwrap();
            assert_eq!(name, "kit");
            assert_eq!(yaml::read(text).unwrap().value("name"), Some("kit"));
        }
    }

    #[test]
    fn only_a_valid_manifest_can_win_a_duplicate_name() {
        let mut packages = OwnPackages::default();
        let examples = [
            ("bad", "name: kit\nx: ["),
            ("also_bad", "name: kit\nx: {y: 1, y: 2}"),
            ("duplicate", "name: kit\nname: box\n"),
            ("second_doc", "name: kit\n---\nname: box\n"),
            ("first", "description: &key kit\nname: *key\n"),
            ("last", "name: kit\n"),
        ];
        for (lib, text) in examples {
            let (name, valid) = possible_name(text).unwrap();
            let candidate = Candidate { lib, text, valid };
            packages.candidates.entry(name).or_default().push(candidate);
        }
        assert_eq!(packages.folder("unknown"), None);
        assert_eq!(packages.folder("kit"), Some("first"));
        assert!(
            packages.candidates["kit"]
                .last()
                .unwrap()
                .valid
                .get()
                .is_none()
        );
    }

    #[test]
    fn dependencies_in_a_pubspec() {
        let needs = |text: &str| needs_in(&yaml::read(text));
        let text = "name: a\ndependencies:\n  bloc: ^8.0.0\n# x: y\n\n  flutter:\n    sdk: flutter\n  # x: y\ndev_dependencies:\n  test: any\n";
        assert_eq!(needs(text), ["bloc", "flutter"]);
        assert_eq!(needs("dependencies:\r\n    bloc:\r\n"), ["bloc"]);
        assert!(needs("dev_dependencies:\n  bloc:\n").is_empty());
        assert!(needs("dependencies: [").is_empty());
    }
}
