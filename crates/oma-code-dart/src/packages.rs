//! Where the packages of a project lie, and the libraries of the SDK.

use std::cell::OnceCell;

use oma_code_core::parallel;
use rustc_hash::{FxHashMap, FxHashSet};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::paths;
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
    /// Folders whose place on the disk was looked up, because a link may lead elsewhere.
    looked_up: FxHashSet<&'a str>,
    /// The files this comes from.
    configs: Vec<F<'a>>,
    /// The libraries of the SDK that were asked for.
    sdk: FxHashMap<&'a str, Option<F<'a>>>,
    /// The `lib` folder of the SDK in the Flutter that wrote the configuration.
    flutter_sdk: Option<&'a str>,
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
            packages.folders.insert(
                world.arena.text(&package.name),
                world.arena.text(&paths::join(&root, lib)),
            );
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
        self.configs.extend(other.configs);
        self.flutter_sdk = self.flutter_sdk.or(other.flutter_sdk);
    }

    /// The `lib` folder of a package.
    pub fn folder(&mut self, world: &World<'a>, name: &str) -> Option<&'a str> {
        let Some((&name, &folder)) = self.folders.get_key_value(name) else {
            // Without `pub get` the packages of the project itself are still known.
            return world.own_packages().get(name).copied();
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
        let mut needs: FxHashMap<String, Vec<String>> = FxHashMap::default();
        for config in &self.configs {
            let graph = world.file(&paths::join(
                paths::folder(config.path),
                "package_graph.json",
            ));
            if let Ok(graph) = serde_json::from_str::<Graph>(world.text(graph)) {
                needs.extend(graph.packages.into_iter().map(|p| (p.name, p.dependencies)));
            }
        }
        let is_ours = |folder: &str| world.own(folder).is_some();
        let (ours, others): (Vec<_>, Vec<_>) =
            self.folders.iter().partition(|(_, folder)| is_ours(folder));
        let mut found: FxHashSet<&str> = ours.iter().map(|(name, _)| **name).collect();
        for (name, folder) in &others {
            if !needs.contains_key(**name) {
                // An older pub writes no graph.
                let pubspec = world.file(&paths::join(folder, "../pubspec.yaml"));
                needs.insert((**name).to_owned(), needs_in(&says(world, pubspec)));
            }
        }
        loop {
            let before = found.len();
            for (name, _) in &others {
                let leads = needs
                    .get(**name)
                    .is_some_and(|needs| needs.iter().any(|need| found.contains(need.as_str())));
                if leads {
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
    let needs = pubspec.as_ref().and_then(|says| says.get(key));
    let names = needs.into_iter().flat_map(|needs| needs.entries());
    names
        .filter_map(|(name, _)| name.text().map(str::to_owned))
        .collect()
}

/// These packages, and what they need, as far as packages of the project say it.
fn with_needs(world: &World, mut waiting: Vec<String>) -> FxHashSet<String> {
    let mut needed = FxHashSet::default();
    while let Some(name) = waiting.pop() {
        if let Some(lib) = world.own_packages().get(name.as_str())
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

/// The packages in the project, by the name in their pubspec.yaml.
pub fn own<'a>(world: &World<'a>) -> FxHashMap<&'a str, &'a str> {
    let files = world.files().iter();
    let pubspecs: Vec<_> = files.filter(|path| path.name() == "pubspec.yaml").collect();
    let context = world.context;
    let names = parallel(&pubspecs, |_, path| {
        let says = yaml::read(context.read(path).ok()?.as_str())?;
        says.value("name").map(str::to_owned)
    });
    let mut packages = FxHashMap::default();
    for (path, name) in pubspecs.into_iter().zip(names) {
        let Some(name) = name else { continue };
        let folder = paths::folder(world.own_file(path).path);
        let lib = world.arena.text(&paths::join(folder, "lib"));
        packages.entry(world.arena.text(&name)).or_insert(lib);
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
    /// For the package that a file lies in. Others see its `lib` folder, and nothing when it says `publish_to: none`.
    pub fn of<'a>(world: &World<'a>, file: F<'a>) -> Self {
        let Some((folder, pubspec)) = around(world, file) else {
            return Self::default();
        };
        let own = says(world, pubspec);
        let to = own.as_ref().and_then(|own| own.value("publish_to"));
        Outside {
            is_published: file.path[folder.len()..].starts_with("/lib/") && to != Some("none"),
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
fn config_of<'a>(world: &World<'a>, file: F<'a>) -> Option<F<'a>> {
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
    fn dependencies_in_a_pubspec() {
        let needs = |text: &str| needs_in(&yaml::read(text));
        let text = "name: a\ndependencies:\n  bloc: ^8.0.0\n# x: y\n\n  flutter:\n    sdk: flutter\n  # x: y\ndev_dependencies:\n  test: any\n";
        assert_eq!(needs(text), ["bloc", "flutter"]);
        assert_eq!(needs("dependencies:\r\n    bloc:\r\n"), ["bloc"]);
        assert!(needs("dev_dependencies:\n  bloc:\n").is_empty());
        assert!(needs("dependencies: [").is_empty());
    }
}
