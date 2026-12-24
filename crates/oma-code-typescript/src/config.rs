//! Which project does a file belong to, and what do its imports mean there? Read from `tsconfig.json`.
//!
//! The compiler reads a config itself when it gets one. But to tell which files belong to a project it lists
//! all folders of it, and a question can touch every project of a repository. So the patterns are matched
//! here, by the rules of the compiler (`tsconfigparsing.go`, `vfsmatch.go`); a test compares both.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::rc::Rc;
use std::str::Chars;

use oma_code_core::ProjectPath;
use serde_json::{Map, Value};

use crate::disk::{self, Disk, folder, join, upward};

/// Options with a word as value, for which upper and lower case are the same.
const WORDS: [&str; 5] = [
    "jsx",
    "module",
    "moduleDetection",
    "moduleResolution",
    "target",
];

/// All other options that decide where an import leads and how a file is read.
const VALUES: [&str; 19] = [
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
    "paths",
    "preserveSymlinks",
    "resolveJsonModule",
    "resolvePackageJsonExports",
    "resolvePackageJsonImports",
    "rootDirs",
    "strict",
    "strictNullChecks",
];

/// In a config it stands for the folder of the project, also when another config is extended.
const CONFIG_DIR: &str = "${configDir}";

/// An import path or a pattern of them, and the absolute paths it stands for.
pub type Paths = BTreeMap<String, Vec<String>>;

/// What a config says together with those that it extends.
#[derive(Debug, Default)]
pub struct Config {
    /// Files that belong to it whatever the patterns say.
    files: HashSet<String>,
    include: Vec<Pattern>,
    exclude: Vec<Pattern>,
    references: Vec<String>,
    /// Do JavaScript files belong to it?
    scripts: bool,
    options: Map<String, Value>,
    paths: Paths,
    meaning: String,
}

impl Config {
    /// Where `paths` and `baseUrl` lead.
    pub fn paths(&self) -> &Paths {
        &self.paths
    }

    /// The same text for projects in which an import leads to the same file. They can be looked at as one.
    pub fn meaning(&self) -> &str {
        &self.meaning
    }

    /// An option of the compiler, with an absolute path where it has one.
    pub fn option(&self, name: &str) -> Option<&Value> {
        self.options.get(name)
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
    options: Map<String, Value>,
    /// The folder of the config that wrote the option `paths`.
    paths_in: String,
}

/// The configs that a question came across.
pub struct Configs<'d> {
    disk: &'d Disk<'d>,
    /// All configs of the repository.
    all: Vec<ProjectPath>,
    /// Does the disk tell `A.ts` from `a.ts`?
    exact: bool,
    written: RefCell<HashMap<String, Written>>,
    configs: RefCell<HashMap<String, Rc<Config>>>,
    owners: RefCell<HashMap<ProjectPath, Option<Rc<str>>>>,
}

impl<'d> Configs<'d> {
    /// `files` are all files of the repository.
    pub fn new(disk: &'d Disk<'d>, exact: bool, files: &[ProjectPath]) -> Self {
        let is_config = |path: &&ProjectPath| {
            let name = path.name();
            let begins = name.starts_with("tsconfig") || name.starts_with("jsconfig");
            begins && path.extension() == Some("json")
        };
        Self {
            disk,
            all: files.iter().filter(is_config).cloned().collect(),
            exact,
            written: RefCell::default(),
            configs: RefCell::default(),
            owners: RefCell::default(),
        }
    }

    /// Every config of the repository, whether a file belongs to it or not.
    pub fn all(&self) -> impl Iterator<Item = String> {
        self.all.iter().map(|path| self.disk.full(path))
    }

    /// The config of the project that a file belongs to: the nearest one that contains it, also by way of
    /// `references`; else the nearest one; nothing when there is none at all.
    pub fn of(&self, file: &ProjectPath) -> Option<Rc<str>> {
        if let Some(known) = self.owners.borrow().get(file) {
            return known.clone();
        }
        let full = self.disk.full(file);
        let above = || {
            upward(&full).skip(1).filter_map(|folder| {
                let configs = ["tsconfig.json", "jsconfig.json"].map(|name| join(folder, name));
                configs.into_iter().find(|config| self.disk.is_file(config))
            })
        };
        let owner = above()
            .find_map(|config| self.holder(config, &full))
            .or_else(|| above().next())
            .map(Rc::from);
        let mut owners = self.owners.borrow_mut();
        owners.entry(file.clone()).or_insert(owner).clone()
    }

    /// The config that contains a file: this one, or one that it refers to.
    fn holder(&self, config: String, file: &str) -> Option<String> {
        let (mut seen, mut queue) = (HashSet::new(), VecDeque::from([config]));
        while let Some(path) = queue.pop_front() {
            if !seen.insert(path.clone()) {
                continue;
            }
            if self.contains(&path, file) {
                return Some(path);
            }
            queue.extend(self.read(&path).references.iter().cloned());
        }
        None
    }

    /// Does a file, given by its absolute path, belong to a config?
    pub fn contains(&self, config: &str, file: &str) -> bool {
        let config = self.read(config);
        if config.files.contains(&self.spelling(file)) {
            return true;
        }
        let ending = &file[disk::bare(file).len()..];
        let readable = ending.contains("ts") || (config.scripts && !ending.is_empty());
        let fits = |patterns: &[Pattern]| patterns.iter().any(|one| one.fits(file, self.exact));
        readable && fits(&config.include) && !fits(&config.exclude)
    }

    fn spelling(&self, path: &str) -> String {
        if self.exact {
            path.to_owned()
        } else {
            path.to_lowercase()
        }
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
        let options = finish_options(written.options, home, &written.paths_in);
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
        let patterns = |texts: Vec<String>, includes| {
            let patterns = texts.iter().map(|text| absolute(text, home));
            patterns
                .filter_map(|text| Pattern::new(&text, includes))
                .collect()
        };
        let files = written.files.unwrap_or_default();
        Config {
            files: files
                .iter()
                .map(|file| self.spelling(&absolute(file, home)))
                .collect(),
            include: patterns(include, true),
            exclude: patterns(exclude, false),
            references: written.references,
            scripts: switch("allowJs")
                .or(switch("checkJs"))
                .unwrap_or(disk::name(path) == "jsconfig.json"),
            meaning: meaning(&options),
            paths: paths(&options),
            options,
        }
    }

    /// Reads a config and those that it extends. What it says itself counts more, and of several that it
    /// extends the last one. `way` are the configs that led here.
    fn written(&self, path: &str, way: &mut Vec<String>) -> Written {
        if let Some(known) = self.written.borrow().get(path) {
            return known.clone();
        }
        let raw = self.disk.text(path).map(|text| object(text.as_str()));
        let raw = raw.unwrap_or_default();
        let home = folder(path).unwrap_or_default();
        let mut out = Written::default();

        let extends = match raw.get("extends") {
            Some(Value::Array(several)) => several.as_slice(),
            Some(one) => std::slice::from_ref(one),
            None => &[],
        };
        way.push(path.to_owned());
        for base in extends.iter().filter_map(Value::as_str) {
            let Some(base) = self.extended(base, home).filter(|base| !way.contains(base)) else {
                continue;
            };
            let base = self.written(&base, way);
            out.files = base.files.or(out.files);
            out.include = base.include.or(out.include);
            out.exclude = base.exclude.or(out.exclude);
            if base.options.contains_key("paths") {
                out.paths_in = base.paths_in;
            }
            out.options.extend(base.options);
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
        if let Some(Value::Array(entries)) = raw.get("references") {
            let paths = entries
                .iter()
                .filter_map(|entry| entry.get("path")?.as_str());
            let configs = paths.map(|to| match to.ends_with(".json") {
                true => join(home, to),
                false => join(home, &format!("{to}/tsconfig.json")),
            });
            out.references = configs.collect();
        }
        if let Some(Value::Object(own)) = raw.get("compilerOptions") {
            if own.contains_key("paths") {
                home.clone_into(&mut out.paths_in);
            }
            let mut own = own.clone();
            each_path(&mut own, |text| in_folder(text, home));
            out.options.extend(own);
        }
        let mut known = self.written.borrow_mut();
        known.insert(path.to_owned(), out.clone());
        out
    }

    /// The config that `extends` means: a path, or one in an installed package.
    fn extended(&self, base: &str, home: &str) -> Option<String> {
        let first = |tries: &[String]| tries.iter().find(|path| self.disk.is_file(path)).cloned();
        if disk::is_absolute(base) || base.starts_with("./") || base.starts_with("../") {
            let path = join(home, base);
            return first(&[path.clone(), path + ".json"]);
        }
        upward(home).find_map(|folder| {
            let path = join(folder, &format!("node_modules/{base}"));
            let inside = format!("{path}/tsconfig.json");
            first(&[path.clone(), path + ".json", inside])
        })
    }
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

/// Changes the options that are paths, except for `paths`, which can depend on `baseUrl`.
fn each_path(options: &mut Map<String, Value>, change: impl Fn(&str) -> String) {
    for name in ["baseUrl", "outDir", "declarationDir", "rootDirs"] {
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

fn finish_options(
    mut options: Map<String, Value>,
    home: &str,
    paths_in: &str,
) -> Map<String, Value> {
    each_path(&mut options, |text| absolute(text, home));
    // Up to version 6 `paths` began at `baseUrl`, also when two configs wrote them.
    let base = options.get("baseUrl").and_then(Value::as_str);
    let base = base.unwrap_or(paths_in).to_owned();
    if let Some(Value::Object(paths)) = options.get_mut("paths") {
        for target in paths.values_mut().filter_map(Value::as_array_mut).flatten() {
            let text = target.as_str().unwrap_or_default();
            let folder = if is_config_dir(text) { home } else { &base };
            *target = absolute(text, folder).into();
        }
    }
    options
}

fn paths(options: &Map<String, Value>) -> Paths {
    let mut out = Paths::new();
    if let Some(Value::String(base)) = options.get("baseUrl") {
        // Version 7 finds nothing by `baseUrl` any more. Its message says to write this instead.
        out.insert("*".to_owned(), vec![join(base, "*")]);
    }
    if let Some(Value::Object(written)) = options.get("paths") {
        for (spec, targets) in written {
            let targets = targets.as_array().into_iter().flatten();
            let targets = targets.filter_map(Value::as_str).map(str::to_owned);
            out.insert(spec.clone(), targets.collect());
        }
    }
    out
}

fn meaning(options: &Map<String, Value>) -> String {
    let words = WORDS.iter().filter_map(|name| {
        let word = options.get(*name)?.as_str()?.to_lowercase();
        Some(((*name).to_owned(), word.into()))
    });
    let values = VALUES.iter().filter_map(|name| {
        let value = options.get(*name)?.clone();
        Some(((*name).to_owned(), value))
    });
    let base = options.get("baseUrl").cloned().unwrap_or_default();
    let base = std::iter::once(("baseUrl".to_owned(), base));
    Value::Object(words.chain(values).chain(base).collect()).to_string()
}

/// A pattern of `include` or `exclude`, one part for each folder.
#[derive(Debug)]
struct Pattern {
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
        Some(Self { parts, includes })
    }

    fn fits(&self, full: &str, exact: bool) -> bool {
        self.fits_from(&self.parts, full.trim_start_matches('/'), exact)
    }

    fn fits_from(&self, parts: &[String], path: &str, exact: bool) -> bool {
        if path.is_empty() {
            return parts.iter().all(|part| part == "**");
        }
        let Some((part, further)) = parts.split_first() else {
            // What lies in an excluded folder is excluded, too.
            return !self.includes;
        };
        let (name, inside) = path.split_once('/').unwrap_or((path, ""));
        let hidden = self.includes && name.starts_with('.');
        let package = self.includes && is_package_folder(name);
        if part == "**" {
            return self.fits_from(further, path, exact)
                || !hidden && !package && self.fits_from(parts, inside, exact);
        }
        if part.contains(['*', '?']) {
            let hidden = hidden && part.starts_with(['*', '?']);
            let minified = name.ends_with(".min.js") && !part.contains(".min.");
            if hidden || package || self.includes && minified {
                return false;
            }
        }
        fits_name(part, name, exact) && self.fits_from(further, inside, exact)
    }
}

fn is_package_folder(name: &str) -> bool {
    ["node_modules", "bower_components", "jspm_packages"]
        .iter()
        .any(|folder| name.eq_ignore_ascii_case(folder))
}

/// One name against one part of a pattern: `*` is any text, `?` one character.
fn fits_name(pattern: &str, name: &str, exact: bool) -> bool {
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

/// JSON as configs are written: with comments, and with commas behind the last item. Empty when the text
/// is something else.
fn object(text: &str) -> Map<String, Value> {
    match serde_json::from_str(&plain(text)) {
        Ok(Value::Object(object)) => object,
        _ => Map::new(),
    }
}

/// The text without comments, and without commas in front of a closing bracket.
fn plain(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut comma = None;
    let mut rest = text;
    while let Some(sign) = rest.chars().next() {
        let from = |end: &str| rest.find(end).unwrap_or(rest.len());
        let length = match sign {
            '/' if rest.starts_with("//") => {
                rest = &rest[from("\n")..];
                continue;
            }
            '/' if rest.starts_with("/*") => {
                rest = rest.get(from("*/") + 2..).unwrap_or_default();
                continue;
            }
            '"' => {
                let mut escaped = false;
                let end = rest[1..].find(|sign| {
                    let ends = sign == '"' && !escaped;
                    escaped = sign == '\\' && !escaped;
                    ends
                });
                end.map_or(rest.len(), |end| end + 2)
            }
            _ => sign.len_utf8(),
        };
        if !sign.is_whitespace() {
            if let (Some(at), ']' | '}') = (comma.take(), sign) {
                out.replace_range(at..=at, " ");
            }
            comma = (sign == ',').then_some(out.len());
        }
        out.push_str(&rest[..length]);
        rest = &rest[length..];
    }
    out
}

#[cfg(test)]
mod tests {
    use oma_code_core::testing::Project;
    use serde_json::json;

    use super::*;
    use crate::api::{Api, Request};

    /// Files with every ending, in every place that patterns treat in a special way.
    const FILES: [&str; 27] = [
        "src/a.ts",
        "src/a.d.mts",
        "src/b.tsx",
        "src/c.js",
        "src/c.min.js",
        "src/deep/d.cts",
        "src/deep/deeper/e.ts",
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
            ("g.json", r#"{"files": ["o.ts", "src/.hidden.ts"]}"#),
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
        let mut files = configs.to_vec();
        files.extend(FILES.map(|path| (path, "export {}")));
        let project = Project::new(&files);
        let context = project.context();
        let disk = Disk::new(&context);
        let mut api = Api::start(&context).unwrap();
        let on_disk = |_: &str| None::<&str>;
        let about = Request::<Value>::new("initialize", &Value::Null);
        let about = api.ask(&about, on_disk).unwrap();
        let exact = about["useCaseSensitiveFileNames"].as_bool().unwrap();
        let read = Configs::new(&disk, exact, &[]);
        for (config, text) in configs {
            let config = join(disk.root(), config);
            let request = Request::<Value>::new("parseConfigFile", &json!({ "file": config }));
            let expected = api.ask(&request, on_disk).unwrap();
            let mut expected: Vec<_> = expected["fileNames"]
                .as_array()
                .unwrap()
                .iter()
                .map(|file| disk.inside(file.as_str().unwrap()).unwrap().to_string())
                .collect();
            let mut found = FILES.map(str::to_owned).to_vec();
            found.retain(|file| read.contains(&config, &join(disk.root(), file)));
            expected.sort();
            found.sort();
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
        ]);
        let context = project.context();
        let disk = Disk::new(&context);
        let configs = Configs::new(&disk, true, &[]);
        for (file, config) in [
            ("apps/web/src/a.ts", "apps/web/tsconfig.app.json"),
            ("apps/web/vite.config.ts", "apps/web/tsconfig.node.json"),
            // By way of the references of the config at the top.
            ("apps/shared/a.ts", "apps/web/tsconfig.app.json"),
            // No config contains it: the nearest one counts.
            ("apps/web/test/a.ts", "apps/web/tsconfig.json"),
            ("lib/src/a.ts", "lib/tsconfig.json"),
            ("lib/test/a.ts", "lib/tsconfig.json"),
            ("scripts/a.js", "scripts/jsconfig.json"),
            ("a.ts", "tsconfig.json"),
        ] {
            assert_eq!(owner(&configs, file), config, "{file}");
        }
        let project = Project::new(&[("a.ts", "")]);
        let context = project.context();
        let disk = Disk::new(&context);
        assert_eq!(owner(&Configs::new(&disk, true, &[]), "a.ts"), "none");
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
        let configs = Configs::new(&disk, true, &[]);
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
        let configs = Configs::new(&disk, true, &[]);
        let [a, b, c, d] = ["a", "b", "c", "d"]
            .map(|name| configs.read(&join(disk.root(), &format!("{name}.json"))));
        assert_eq!(a.meaning(), b.meaning());
        assert_ne!(a.meaning(), c.meaning());
        assert_ne!(a.meaning(), d.meaning());
        assert_eq!(d.option("strict"), Some(&true.into()));
    }

    #[test]
    fn json_with_comments() {
        for (text, plain_text) in [
            (r#"{"a": "//", /* x, */ "b": 1,}"#, r#"{"a":"//","b":1}"#),
            ("{\"a\": [1, 2, // three\n ] , }", r#"{"a":[1,2]}"#),
            (r#"{"a\"/*": "\\", "b": "é"}"#, r#"{"a\"/*":"\\","b":"é"}"#),
        ] {
            assert_eq!(Value::Object(object(text)).to_string(), plain_text);
        }
        for wrong in ["", "[1]", "{", "{\"a\": \"", "/*", "/", "{\"a\": tru}"] {
            assert_eq!(object(wrong), Map::new(), "{wrong}");
        }
    }
}
