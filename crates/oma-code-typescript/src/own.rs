//! Packages of the repository itself: which file does an import path like `@scope/name/part` mean when
//! nothing is installed or built?
//!
//! Where packages are installed there is a link in `node_modules`, and the compiler follows it. A new
//! worktree has none, and often `package.json` names only files that a build has yet to make. Both are
//! answered from the `package.json` files of the repository: such an import path gets the source file it
//! stands for, as an entry of `paths` in the config that exists only for the question.

use std::cell::{OnceCell, RefCell};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::rc::Rc;

use oma_code_core::ProjectPath;
use serde_json::Value;

use crate::config::Paths;
use crate::disk::{Disk, bare, join, upward};

/// Endings of files with source, in the order in which they are tried.
const SOURCES: [&str; 8] = [
    ".ts",
    ".tsx",
    ".mts",
    ".cts",
    "/index.ts",
    "/index.tsx",
    "/index.mts",
    "/index.cts",
];

/// What a `package.json` says about import paths.
#[derive(Debug, Default)]
pub struct About {
    pub name: Option<String>,
    /// An import path, and a file or a pattern that some condition gives it. Both can have a `*`.
    pub targets: Vec<(String, String)>,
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
    /// Every `package.json` of the repository.
    packages: Vec<ProjectPath>,
    names: OnceCell<HashMap<String, Vec<String>>>,
    folders: RefCell<HashMap<String, Option<Rc<str>>>>,
    abouts: RefCell<HashMap<String, Rc<About>>>,
}

/// The package that an import path begins with: `@scope/name` of `@scope/name/part`.
pub fn package(spec: &str) -> &str {
    let parts = if spec.starts_with('@') { 2 } else { 1 };
    let end = spec.match_indices('/').nth(parts - 1);
    end.map_or(spec, |(at, _)| &spec[..at])
}

fn is_declaration(path: &str) -> bool {
    [".d.ts", ".d.mts", ".d.cts"]
        .iter()
        .any(|ending| path.ends_with(ending))
}

impl<'d> Own<'d> {
    pub fn new(disk: &'d Disk<'d>, packages: Vec<ProjectPath>) -> Self {
        Self {
            disk,
            packages,
            names: OnceCell::new(),
            folders: RefCell::default(),
            abouts: RefCell::default(),
        }
    }

    /// What the `package.json` in a folder says; nothing when there is none.
    pub fn about(&self, folder: &str) -> Rc<About> {
        if let Some(known) = self.abouts.borrow().get(folder) {
            return known.clone();
        }
        let file = join(folder, "package.json");
        let there = self.disk.is_file(&file);
        let text = there.then(|| self.disk.text(&file)).flatten();
        let json = text.and_then(|text| serde_json::from_str(text.as_str()).ok());
        let about = Rc::new(json.as_ref().map(read).unwrap_or_default());
        let mut abouts = self.abouts.borrow_mut();
        abouts.insert(folder.to_owned(), about.clone());
        about
    }

    /// The folder in which a package of this repository lies; nothing for all others.
    pub fn folder(&self, package: &str) -> Option<Rc<str>> {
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

    /// The folders of all packages by name, those nearer to the root first.
    fn names(&self) -> &HashMap<String, Vec<String>> {
        self.names.get_or_init(|| {
            let mut names: HashMap<String, Vec<String>> = HashMap::new();
            let mut packages: Vec<_> = self.packages.iter().map(ProjectPath::folder).collect();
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

    /// Does a file in this folder find the package in a `node_modules`?
    fn is_installed(&self, package: &str, folder: &str) -> bool {
        let inside = format!("node_modules/{package}");
        upward(folder)
            .take_while(|at| at.len() >= self.disk.root().len())
            .any(|at| self.disk.is_folder(&join(at, &inside)))
    }

    /// The file with source that a path stands for, whatever its ending is, or a folder.
    fn source_at(&self, path: &str) -> Option<String> {
        let mut tries = SOURCES.iter().map(|ending| bare(path).to_owned() + ending);
        tries.find(|path| self.disk.is_file(path))
    }

    /// The source file that an import path of an own package means.
    pub fn source(&self, spec: &str) -> Option<Source> {
        let name = package(spec);
        let home = self.folder(name)?;
        let inside = spec[name.len()..].trim_matches('/');
        let about = self.about(&home);
        let named = about.targets.iter().filter_map(|(key, target)| {
            if let Some((begin, end)) = key.split_once('*') {
                let star = spec.strip_prefix(begin)?.strip_suffix(end)?;
                return Some(target.replace('*', star));
            }
            let rest = spec.strip_prefix(key.as_str())?;
            (rest.is_empty() || key.ends_with('/')).then(|| target.clone() + rest)
        });
        let mut ways: Vec<_> = named.map(|way| join("", &way)).collect();
        let built = |way: &String| is_declaration(way) && self.disk.is_file(&join(&home, way));
        let built = ways.iter().any(built);
        ways.push(inside.to_owned());

        // An entry can be source itself.
        if let Some(file) = ways
            .iter()
            .find_map(|way| self.source_at(&join(&home, way)))
        {
            let plain = !built;
            return Some(Source { file, plain });
        }
        // `dist/types/a.d.ts` was made from `src/a.ts`, or from `a.ts`.
        let made_from = |(number, way): (usize, &String)| {
            let named = number + 1 < ways.len();
            let ends = std::iter::successors(Some(way.as_str()), |way| {
                way.split_once('/').map(|(_, rest)| rest)
            });
            ends.skip(usize::from(named)).find_map(|end| {
                let folders = ["src", "source", "lib", ""];
                let mut tries = folders.iter().map(|at| format!("{at}/{end}"));
                tries.find_map(|path| self.source_at(&join(&home, &path)))
            })
        };
        let file = ways.iter().enumerate().find_map(made_from)?;
        Some(Source { file, plain: false })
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
            let sees = |folder: &str| self.is_installed(name, folder);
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

/// Reads what decides over import paths, with all conditions: `types` and `import` lead to files that
/// were made from the same source.
fn read(json: &Value) -> About {
    let name = json.get("name").and_then(Value::as_str).map(str::to_owned);
    let mut targets = Vec::new();
    if let Some(name) = &name {
        for key in ["main", "module", "types", "typings", "exports", "source"] {
            collect(name, &json[key], &mut targets);
        }
    }
    // These are for the files of the package itself, so it needs no name for them.
    collect("", &json["imports"], &mut targets);
    About { name, targets }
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
            "./old/": "./old/"},
        "imports": {"#inner": "./src/inner.ts"}}"##;

    fn files() -> Vec<(&'static str, &'static str)> {
        vec![
            ("package.json", r#"{"name": "acme"}"#),
            ("packages/ui/package.json", UI),
            ("packages/ui/src/index.ts", ""),
            ("packages/ui/src/parts/button.tsx", ""),
            ("packages/ui/src/theme.ts", ""),
            ("packages/ui/old/list.ts", ""),
            ("packages/ui/tools/index.ts", ""),
            ("packages/plain/package.json", r#"{"name": "plain"}"#),
            ("packages/plain/index.ts", ""),
            ("examples/deep/ui/package.json", r#"{"name": "@acme/ui"}"#),
            ("apps/web/package.json", "{ broken"),
        ]
    }

    /// Runs with the packages of this project.
    fn with_own(project: &Project, check: impl FnOnce(&Disk, &Own)) {
        let context = project.context();
        let disk = Disk::new(&context);
        let packages = [
            "examples/deep/ui",
            "packages/ui",
            "packages/plain",
            "apps/web",
            ".",
        ];
        let packages = packages.map(|at| ProjectPath::new(&format!("{at}/package.json")).unwrap());
        check(&disk, &Own::new(&disk, packages.to_vec()));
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
        let About { name, targets } = read(&json);
        assert_eq!(name, None);
        assert_eq!(
            targets,
            [("#inner".to_owned(), "./src/inner.ts".to_owned())]
        );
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
                ("@acme/ui/old/list", "packages/ui/old/list.ts", true),
                ("@acme/ui/tools", "packages/ui/tools/index.ts", true),
                ("plain", "packages/plain/index.ts", true),
            ] {
                let file = join(disk.root(), file);
                assert_eq!(own.source(spec), Some(Source { file, plain }), "{spec}");
            }
            assert_eq!(own.source("@acme/ui/gone"), None);
            assert_eq!(own.source("react"), None);
            let ui = own.folder("@acme/ui").unwrap();
            let about = own.about(&ui);
            let inner = ("#inner".to_owned(), "./src/inner.ts".to_owned());
            assert!(about.targets.contains(&inner));
            assert!(own.about(&join(disk.root(), "apps/web")).name.is_none());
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
