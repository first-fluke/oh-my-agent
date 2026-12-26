//! Which files the options of the analyzer leave out.
//!
//! The answer is that of `dart analyze` in the folder of the package, by the rules of the project's own version of Dart.
//! A package here is a folder that `pub get` was run for, or a member of a workspace; files outside of all packages
//! belong to the project as a whole. A folder that only has a `pubspec.yaml`, like a template, is a part of the package
//! around it.

use std::iter::Peekable;
use std::rc::Rc;
use std::str::Chars;
use std::sync::LazyLock;

use oma_code_core::Position;
use regex::Regex;
use rustc_hash::FxHashMap;

use crate::packages::{self, Packages};
use crate::paths;
use crate::project::Project;
use crate::world::{F, World};
use crate::yaml::{self, Node};

pub struct Settings<'w, 'a> {
    world: &'w World<'a>,
    /// The version of Dart, like 3 and 14.
    pub dart: (u32, u32),
    /// The configurations that were made up for packages without their packages.
    pub made: Vec<F<'a>>,
    folders: FxHashMap<&'a str, Rc<Folder<'a>>>,
    /// By the numbers of the file and of the package configuration, which leads to the options that it includes.
    options: FxHashMap<(u32, Option<u32>), Rc<Options<'a>>>,
    /// By the number of the package configuration.
    projects: FxHashMap<Option<u32>, Project<'w, 'a>>,
}

/// What counts for the files in a folder. Most of it comes from the folders above.
#[derive(Clone, Default)]
pub struct Folder<'a> {
    /// The nearest `analysis_options.yaml`.
    pub options: Option<F<'a>>,
    /// The nearest `.dart_tool/package_config.json`: written by `pub get`, or made up for a package without its
    /// packages.
    pub config: Option<F<'a>>,
    /// The nearest that `pub get` wrote.
    installed: Option<F<'a>>,
    /// The nearest `pubspec.yaml`.
    pub pubspec: Option<F<'a>>,
    /// Nobody has loaded the packages that this one names, so the analyzer would only say that it knows none of them:
    /// a sentence about it.
    pub is_bare: Option<Rc<str>>,
    /// Such a package for which nothing can be made up, so nobody knows its language: a sentence about it.
    pub is_closed: Option<Rc<str>>,
    /// The packages that the options which count here include, and that nobody has installed: nobody knows the
    /// lints then.
    pub options_lack: Vec<String>,
    rules: Vec<Rc<Rule<'a>>>,
    plugin: Option<Rc<str>>,
    is_left_out: bool,
}

/// What an `analysis_options.yaml` says together with those that it includes.
struct Options<'a> {
    rules: Vec<Rc<Rule<'a>>>,
    /// The plugin of the old kind, under `analyzer`. There can be only one.
    plugin: Option<Rc<str>>,
    /// Plugins of the new kind, and where the file names them or the options that do.
    plugins: Option<(Position, String)>,
    /// The packages that these options include, and that nobody has installed.
    lacks: Vec<String>,
}

/// A pattern of files that are left out.
struct Rule<'a> {
    /// Where its paths begin.
    folder: &'a str,
    pattern: Regex,
}

impl Rule<'_> {
    /// The folder itself is never meant, also not by `**`.
    fn matches(&self, path: &str) -> bool {
        let below = path.strip_prefix(self.folder);
        let inside = below.and_then(|below| below.strip_prefix('/'));
        inside.is_some_and(|inside| self.pattern.is_match(inside))
    }
}

impl<'w, 'a> Settings<'w, 'a> {
    pub fn new(world: &'w World<'a>, dart: (u32, u32)) -> Self {
        Settings {
            world,
            dart,
            made: Vec::new(),
            folders: FxHashMap::default(),
            options: FxHashMap::default(),
            projects: FxHashMap::default(),
        }
    }

    pub fn leaves_out(&mut self, file: F<'a>) -> bool {
        let folder = self.folder(paths::folder(file.path));
        folder.is_left_out || is_left_out(&folder, file.path)
    }

    /// What counts in a folder, given by its absolute path.
    pub fn folder(&mut self, path: &str) -> Rc<Folder<'a>> {
        if let Some(known) = self.folders.get(path) {
            return known.clone();
        }
        let mut folder = if path.is_empty() {
            Folder::default()
        } else {
            (*self.folder(paths::folder(path))).clone()
        };
        let world = self.world;
        let here = |name: &str| {
            let file = world.file(&format!("{path}/{name}"));
            world.source(file).map(|_| file)
        };
        let options = here("analysis_options.yaml");
        let config = here(".dart_tool/package_config.json");
        let pubspec = here("pubspec.yaml");
        folder.options = options.or(folder.options);
        folder.installed = config.or(folder.installed);
        folder.config = config.or(folder.config);
        folder.pubspec = pubspec.or(folder.pubspec);
        let says = pubspec.and_then(|file| yaml::read(world.text(file)));
        let mut made = None;
        if pubspec.is_some() {
            let says = says.as_ref();
            folder.is_bare = says.and_then(|says| self.is_bare(says, path, folder.installed));
            folder.is_closed = None;
            // A package without its packages has no entry in a configuration, and neither has one inside of it.
            let has_none = folder.is_bare.is_some() || folder.config != folder.installed;
            if let Some(says) = says.filter(|_| has_none) {
                // An uninstalled package must not inherit packages from an enclosing one: those may be other
                // versions, or packages that this one does not depend on.
                let installed = folder.installed.filter(|_| folder.is_bare.is_none());
                match self.make_config(says, path, installed) {
                    Ok(file) => {
                        made = Some(file);
                        folder.config = made;
                    }
                    Err(why) => {
                        let bare = folder.is_bare.as_deref();
                        folder.is_closed = bare.map(|bare| format!("{bare}{why}").into());
                    }
                }
            }
        }

        let is_root = path == world.root();
        if is_root || world.is_inside(path) {
            let resolution = says.as_ref().and_then(|says| says.value("resolution"));
            let is_member = config.is_none() && resolution == Some("workspace");
            if is_root || is_member || config.or(made).is_some() {
                self.begin(&mut folder, path, is_member);
            } else {
                folder.is_left_out |= is_left_out(&folder, path);
                if let Some(options) = options {
                    self.add(&mut folder, options);
                }
            }
        }
        let folder = Rc::new(folder);
        self.folders.insert(world.arena.text(path), folder.clone());
        folder
    }

    /// Here begins a package. A pattern for its folder does not count: somebody asks about it.
    fn begin(&mut self, folder: &mut Folder<'a>, path: &str, is_member: bool) {
        folder.rules.clear();
        folder.plugin = None;
        folder.is_left_out = false;
        folder.options_lack.clear();
        // Since Dart 3.9 the options of a workspace count for its members, also when they have their own.
        let is_shared = is_member && self.dart >= (3, 9);
        let workspace = folder.config.filter(|_| is_shared);
        let shared = workspace.and_then(|config| {
            let tool = paths::folder(config.path);
            self.folder(paths::folder(tool)).options
        });
        if let Some(shared) = shared {
            self.add(folder, shared);
        }
        // Two versions overlook options that lie between a workspace and its member.
        let sees_all = !is_shared || self.dart >= (3, 11);
        let options = folder.options.filter(|own| Some(*own) != shared);
        if let Some(options) = options.filter(|own| sees_all || paths::folder(own.path) == path) {
            self.add(folder, options);
        }
        folder.rules.retain(|rule| !rule.matches(path));
    }

    /// Options count in their folder and in all below it.
    fn add(&mut self, folder: &mut Folder<'a>, options: F<'a>) {
        let options = self.options(options, folder.config);
        // Such a folder is analysed for itself, and nothing from above counts: before Dart 3.5 every one with options,
        // and since Dart 3.6 one with another plugin.
        let has_other = self.dart >= (3, 6) && options.plugin != folder.plugin;
        if has_other || self.dart < (3, 5) {
            folder.rules.clear();
            folder.plugin.clone_from(&options.plugin);
            folder.options_lack.clear();
        }
        folder.rules.extend(options.rules.iter().cloned());
        folder.options_lack.extend(options.lacks.iter().cloned());
    }

    fn options(&mut self, file: F<'a>, config: Option<F<'a>>) -> Rc<Options<'a>> {
        let key = (file.id, config.map(|config| config.id));
        if let Some(known) = self.options.get(&key) {
            return known.clone();
        }
        let mut all = Vec::new();
        self.with_included(file, config, &mut Vec::new(), &mut all);
        // An included file of a package that nobody has installed is not found: then nobody knows the lints.
        let packages = &self.project(config).packages;
        let mut lacks = Vec::new();
        for says in &all {
            if let Some(include) = says.get("include") {
                for address in names(include) {
                    lacks.extend(packages.lacks(address).map(str::to_owned));
                }
            }
        }
        let analyzer = || all.iter().filter_map(|says| says.get("analyzer"));
        let excluded = analyzer().filter_map(|analyzer| analyzer.get("exclude")?.list());
        let patterns = excluded.flatten().filter_map(Node::text);
        let patterns = patterns.flat_map(|pattern| expressions(pattern, self.dart));
        // Also in options that were included, paths begin in the folder of this file.
        let folder = paths::folder(file.path);
        // The analyzer does not get past a broken one. Since Dart 3.12 it does not work with such options at all.
        let rules = patterns.map_while(|pattern| {
            Some(Rc::new(Rule {
                folder,
                pattern: pattern?,
            }))
        });
        let mut plugin = analyzer().filter_map(|analyzer| names(analyzer.get("plugins")?).next());
        let named = all.iter().filter_map(|says| says.get("plugins"));
        let named = named
            .flat_map(Node::entries)
            .filter_map(|(name, _)| name.text());
        let mut plugins = Vec::new();
        for name in named.filter(|name| *name != "dependency_overrides") {
            if !plugins.contains(&name) {
                plugins.push(name);
            }
        }
        let own = all.last().filter(|_| !plugins.is_empty());
        let place = own.map(|own| own.get("plugins").or(own.get("include")).unwrap_or(own));
        let options = Rc::new(Options {
            rules: rules.collect(),
            plugin: plugin.next().map(Rc::from),
            plugins: place.map(|place| (place.at, plugins.join(", "))),
            lacks,
        });
        self.options.insert(key, options.clone());
        options
    }

    /// What a file says, behind everything that the options say which it includes. One that is missing or broken says
    /// nothing, and the analyzer goes on without it.
    fn with_included(
        &mut self,
        file: F<'a>,
        config: Option<F<'a>>,
        seen: &mut Vec<F<'a>>,
        all: &mut Vec<Node>,
    ) {
        if seen.contains(&file) {
            return;
        }
        seen.push(file);
        let Some(says) = yaml::read(self.world.text(file)) else {
            return;
        };
        if let Some(include) = says.get("include") {
            for address in names(include) {
                if let Some(included) = self.project(config).find(address, file) {
                    self.with_included(included, config, seen, all);
                }
            }
        }
        all.push(says);
    }

    /// The files as those see them who have these packages.
    pub fn project(&mut self, config: Option<F<'a>>) -> &mut Project<'w, 'a> {
        let world = self.world;
        let number = config.map(|config| config.id);
        self.projects.entry(number).or_insert_with(|| {
            let packages = config.map_or_else(Packages::default, |c| Packages::read(world, c));
            Project::new(world, packages)
        })
    }

    /// Plugins that check more than the analyzer does, in the options that count for a folder: where they are named,
    /// and their names. An SDK before Dart 3.10 does not know them.
    pub fn plugins(&mut self, folder: &Folder<'a>) -> Option<(F<'a>, Position, String)> {
        let file = folder.options.filter(|_| self.dart >= (3, 10))?;
        let options = self.options(file, folder.config);
        let (at, names) = options.plugins.as_ref()?;
        Some((file, *at, names.clone()))
    }

    /// Makes up what `pub get` would write for the package in a folder. Or else says why nobody can know it, as an end
    /// of the sentence about the package.
    fn make_config(
        &mut self,
        says: &Node,
        path: &str,
        installed: Option<F<'a>>,
    ) -> Result<F<'a>, String> {
        let world = self.world;
        let at = format!("{path}/.dart_tool/package_config.json");
        // One that is there stays. The one of a member lies in the folder of its workspace.
        let is_taken = world.source(world.file(&at)).is_some()
            || says.value("resolution") == Some("workspace");
        let name = says.value("name").filter(|_| !is_taken);
        let name = name.ok_or_else(String::new)?;
        let Some(oldest) = oldest_dart(says) else {
            let why = "; its pubspec.yaml does not say under `sdk` which language it is written in";
            return Err(why.to_owned());
        };
        // Dart 3 does not take a package for a language before 2.12.
        if oldest > self.dart || oldest < (2, 12) {
            let ((major, minor), (runs, its)) = (oldest, self.dart);
            return Err(format!(
                "; its `sdk` begins at Dart {major}.{minor}, which Dart {runs}.{its} does not take"
            ));
        }
        let text = packages::configuration(world, installed, name, path, oldest);
        let file = world.make(&at, &text);
        self.made.push(file);
        Ok(file)
    }

    /// See [`Folder::is_bare`]; for the package in a folder, by what its `pubspec.yaml` says.
    fn is_bare(&mut self, says: &Node, path: &str, config: Option<F<'a>>) -> Option<Rc<str>> {
        let packages = &self.project(config).packages;
        let lib = paths::join(path, "lib");
        if says.value("name").and_then(|name| packages.has(name)) == Some(&lib) {
            return None;
        }
        // The packages of one around it can be enough.
        let needs = ["dependencies", "dev_dependencies"].map(|key| says.get(key));
        let needs = needs.into_iter().flatten().flat_map(Node::entries);
        let needs: Vec<_> = needs.filter_map(|(name, _)| name.text()).collect();
        if needs.iter().all(|name| packages.has(name).is_some()) {
            return None;
        }
        let program = if needs.contains(&"flutter") {
            "flutter"
        } else {
            "dart"
        };
        let place = match self.world.own(path) {
            Some(folder) => format!("in {folder}"),
            None => "for this project".to_owned(),
        };
        let message = format!("the packages are not installed: run `{program} pub get` {place}");
        Some(message.into())
    }
}

/// The oldest Dart that a package takes, by its `pubspec.yaml`. It is written in the language of that one.
pub fn oldest_dart(pubspec: &Node) -> Option<(u32, u32)> {
    lowest(pubspec.get("environment")?.value("sdk")?)
}

/// The first two numbers of the oldest version that a constraint like `^3.1.0` or `>=2.19.0 <4.0.0` allows.
fn lowest(constraint: &str) -> Option<(u32, u32)> {
    static BOUND: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?:^|\^|>=?)\s*(\d+)\.(\d+)\.\d+").expect("valid regex"));
    let numbers = BOUND.captures(constraint.trim())?;
    Some((numbers[1].parse().ok()?, numbers[2].parse().ok()?))
}

fn is_left_out(folder: &Folder, path: &str) -> bool {
    let name = &path[paths::folder(path).len()..];
    name.starts_with("/.") || folder.rules.iter().any(|rule| rule.matches(path))
}

/// The names in a value that is one name, a list of them, or a map with them as its keys.
fn names(node: &Node) -> impl Iterator<Item = &str> {
    let list = node.list().unwrap_or_default().iter();
    let keys = node.entries().iter().map(|(key, _)| key);
    std::iter::once(node)
        .chain(list)
        .chain(keys)
        .filter_map(Node::text)
}

/// What a pattern of Dart's package `glob` means. One for everything in a folder means the folder as well. Nothing: it
/// is broken.
fn expressions(pattern: &str, dart: (u32, u32)) -> Vec<Option<Regex>> {
    // A pattern with a slash in front has the path of no file in the folder.
    if pattern.starts_with('/') {
        return Vec::new();
    }
    // Since then `**/` can also mean no folder at all.
    let none_is_some = dart >= (3, 14);
    let parts: Vec<_> = pattern.split('/').filter(|part| !part.is_empty()).collect();
    let mut patterns = vec![parts.join("/")];
    if let [folders @ .., "**"] = parts.as_slice()
        && !folders.is_empty()
    {
        patterns.push(folders.join("/"));
    }
    let expressions = patterns.iter().map(|pattern| {
        let begin = if cfg!(windows) { "(?is)^" } else { "(?s)^" };
        let mut into = begin.to_owned();
        sequence(
            &mut pattern.chars().peekable(),
            &mut into,
            none_is_some,
            false,
        )?;
        into.push('$');
        Regex::new(&into).ok()
    });
    expressions.collect()
}

/// Translates until the end, or in a choice until the end of an option. Nothing: this is no pattern.
fn sequence(
    from: &mut Peekable<Chars>,
    into: &mut String,
    none_is_some: bool,
    is_option: bool,
) -> Option<()> {
    let mut at_folder = true;
    while let Some(&next) = from.peek() {
        if is_option && matches!(next, ',' | '}') {
            break;
        }
        from.next();
        let was_at_folder = std::mem::replace(&mut at_folder, false);
        match next {
            '*' if from.next_if_eq(&'*').is_none() => into.push_str("[^/]*"),
            '*' if none_is_some && was_at_folder && from.next_if_eq(&'/').is_some() => {
                into.push_str("(?:.*/)?");
                at_folder = true;
            }
            '*' => into.push_str(".*"),
            '?' => into.push_str("[^/]"),
            '[' => characters(from, into)?,
            '{' => {
                into.push_str("(?:");
                let mut options = 1;
                loop {
                    sequence(from, into, none_is_some, true)?;
                    match from.next()? {
                        ',' => into.push('|'),
                        _ if options > 1 => break,
                        _ => return None,
                    }
                    options += 1;
                }
                into.push(')');
            }
            ']' | '(' | ')' | '}' => return None,
            _ => {
                let literal = if next == '\\' { from.next()? } else { next };
                at_folder = literal == '/';
                into.push_str(&quoted(literal));
            }
        }
    }
    Some(())
}

/// A character that means itself in a regular expression.
fn quoted(literal: char) -> String {
    regex::escape(literal.encode_utf8(&mut [0; 4]))
}

/// The characters in brackets. A slash is never one of them.
fn characters(from: &mut Peekable<Chars>, into: &mut String) -> Option<()> {
    if from.peek() == Some(&']') {
        return None;
    }
    let others = from.next_if(|c| matches!(c, '!' | '^')).is_some();
    let one = |from: &mut Peekable<Chars>| {
        let _escape = from.next_if_eq(&'\\');
        from.next().filter(|c| others || *c != '/')
    };
    into.push_str(if others { "[^/" } else { "[" });
    while from.next_if_eq(&']').is_none() {
        let first = one(from)?;
        into.push_str(&quoted(first));
        if from.next_if_eq(&'-').is_none() {
            continue;
        }
        if from.peek() == Some(&']') {
            into.push_str(&quoted('-'));
        } else {
            let last = one(from).filter(|last| first <= *last)?;
            into.push('-');
            into.push_str(&quoted(last));
        }
    }
    into.push_str(if others { "]" } else { "&&[^/]]" });
    Some(())
}

#[cfg(test)]
mod tests;
