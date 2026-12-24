//! What a project says about `ty`, in `ty.toml` or in `[tool.ty]` of `pyproject.toml`.

use std::path::{Path, PathBuf};

use ignore::gitignore::{Gitignore, GitignoreBuilder};
use oma_code_core::ProjectPath;
use toml::{Table, Value};

use crate::files::{Files, Module};

/// The settings that hold for a file: the nearest ones above it. In a repository with several apps each can
/// have its own, and `ty check` runs there.
#[derive(Debug)]
pub struct Settings {
    pub folder: ProjectPath,
    include: Option<Gitignore>,
    exclude: Option<Gitignore>,
}

impl Settings {
    /// Without any in the project this is its root, and `ty` looks above it for more.
    pub fn of(files: &Files, path: &ProjectPath) -> Self {
        let mut folder = path.folder();
        loop {
            if let Some(options) = options(files, &folder) {
                let source = options.get("src");
                let patterns = |name| patterns(source?.get(name)?.as_array()?);
                return Self {
                    folder,
                    include: patterns("include"),
                    exclude: patterns("exclude"),
                };
            }
            if folder.is_root() {
                return Self {
                    folder,
                    include: None,
                    exclude: None,
                };
            }
            folder = folder.folder();
        }
    }

    /// Does the project not want to hear about this file? `ty check` skips it, but a server says all the
    /// same what it thinks about a file that is opened.
    pub fn leaves_out(&self, path: &ProjectPath) -> bool {
        let inside = Path::new(path.as_str());
        let inside = inside.strip_prefix(self.folder.as_str()).unwrap_or(inside);
        // What is said about a folder holds for everything in it.
        let named = |patterns: &Gitignore| {
            let mut above = inside.ancestors().enumerate();
            above.any(|(above, part)| patterns.matched(part, above > 0).is_ignore())
        };
        self.include.as_ref().is_some_and(|include| !named(include))
            || self.exclude.as_ref().is_some_and(named)
    }
}

/// The folders in which `ty` searches for a module before it looks anywhere else.
#[derive(Debug, Default)]
pub struct Folders {
    /// Further ones that the project names. They come first.
    pub further: Vec<ProjectPath>,
    /// Its own folder, and some usual ones when it names none.
    pub roots: Vec<ProjectPath>,
    /// Those that the project names and that lie elsewhere.
    pub outside: Vec<PathBuf>,
}

pub fn folders(files: &Files, root: &ProjectPath) -> Folders {
    let environment = options(files, root).and_then(|mut options| options.remove("environment"));
    let mut outside = Vec::new();
    let mut named = |key| {
        let mut inside = Vec::new();
        for folder in environment.as_ref()?.get(key)?.as_array()? {
            let Some(folder) = folder.as_str() else {
                continue;
            };
            let project = files.context.root();
            let there = root.join(folder).ok();
            match there.or_else(|| project.relative(Path::new(folder))) {
                Some(folder) => inside.push(folder),
                None => outside.push(project.absolute(root).join(folder)),
            }
        }
        Some(inside)
    };
    let usual = || {
        let project = files.table(&root.join("pyproject.toml").expect("a name is a path"));
        let name = project.as_ref().and_then(|project| {
            let name = project.get("project")?.get("name")?;
            name.as_str()
        });
        let folder = files.context.root().absolute(root);
        let folder = folder.file_name().map(|name| name.to_string_lossy());
        let name = name.or(folder.as_deref()).unwrap_or_default();
        let mut roots = vec![];
        for (folder, inside) in [("src", ""), (name, name), ("python", "")] {
            // A folder with the name of the project counts when there is one more in it, and no package does.
            if let (Ok(folder), Ok(inside)) =
                (root.join(folder), root.join(&format!("{folder}/{inside}")))
                && files.context.root().absolute(&inside).is_dir()
                && files.folders.module(&folder, &[]) != Some(Module::Package)
                && folder != *root
                && !roots.contains(&folder)
            {
                roots.push(folder);
            }
        }
        roots.push(root.clone());
        roots
    };
    let further = named("extra-paths").unwrap_or_default();
    let roots = named("root").unwrap_or_else(usual);
    Folders {
        further,
        roots,
        outside,
    }
}

/// The options for `ty` in a folder. A `ty.toml` counts more than a `pyproject.toml`.
fn options(files: &Files, folder: &ProjectPath) -> Option<Table> {
    let table = |name| files.table(&folder.join(name).expect("a name is a path"));
    match table("ty.toml") {
        Some(options) => Some((*options).clone()),
        None => {
            let project = table("pyproject.toml")?;
            project.get("tool")?.get("ty")?.as_table().cloned()
        }
    }
}

/// They mean nearly the same as those of Git, but begin at the folder of the settings.
fn patterns(written: &[Value]) -> Option<Gitignore> {
    let mut all = GitignoreBuilder::new("");
    for pattern in written.iter().filter_map(Value::as_str) {
        let (not, pattern) = match pattern.strip_prefix('!') {
            Some(pattern) => ("!", pattern),
            None => ("", pattern),
        };
        let pattern = pattern.strip_prefix("./").unwrap_or(pattern);
        // An absolute path is of no use in a project that several people have. It is left out, so more files
        // are looked at. One that cannot be understood stops `ty`, and then it tells.
        if !pattern.starts_with('/') {
            let _ = all.add_line(None, &format!("{not}/{pattern}"));
        }
    }
    all.build().ok()
}

#[cfg(test)]
mod tests {
    use oma_code_core::testing::Project;

    use super::*;
    use crate::testing::path;

    #[test]
    fn the_nearest_settings_count() {
        let project = Project::new(&[
            ("ty.toml", ""),
            ("pyproject.toml", "[tool.ty.src]\nexclude = ['a.py']\n"),
            ("apps/api/pyproject.toml", "[tool.ty.rules]\n"),
            ("apps/web/pyproject.toml", "[tool.black]\n"),
        ]);
        let context = project.context();
        let files = Files::new(&context);
        let folder = |file: &str| Settings::of(&files, &path(file)).folder.to_string();
        assert_eq!(folder("apps/api/src/a.py"), "apps/api");
        assert_eq!(folder("apps/web/src/a.py"), folder("a.py"));
        assert!(Settings::of(&files, &path("a.py")).folder.is_root());
        // The file `ty.toml` hides those in `pyproject.toml`.
        assert!(!Settings::of(&files, &path("a.py")).leaves_out(&path("a.py")));
    }

    #[test]
    fn folders_in_which_ty_searches() {
        let named =
            "[environment]\nroot = ['./lib', '.']\nextra-paths = ['../more', '../../else']\n";
        for (files, further, roots) in [
            (&[("a.py", "")][..], "", "app"),
            (
                &[("src/a.py", ""), ("python/b.py", "")],
                "",
                "app/src app/python app",
            ),
            // They are packages themselves.
            (
                &[("src/__init__.py", ""), ("python/__init__.pyi", "")],
                "",
                "app",
            ),
            // The folder has the name of the project, and one more inside.
            (&[("app/app/a.py", "")], "", "app/app app"),
            (&[("app/a.py", "")], "", "app"),
            (
                &[
                    ("pyproject.toml", "[project]\nname = 'shop'\n"),
                    ("shop/shop/a.py", ""),
                    ("app/app/a.py", ""),
                ],
                "",
                "app/shop app",
            ),
            (
                &[("ty.toml", named), ("src/a.py", "")],
                "more",
                "app/lib app",
            ),
        ] {
            let files = files
                .iter()
                .map(|(file, text)| (format!("app/{file}"), *text));
            let files: Vec<_> = files.collect();
            let files: Vec<_> = files.iter().map(|(file, text)| (&**file, *text)).collect();
            let project = Project::new(&files);
            let context = project.context();
            let shown = |folders: &[ProjectPath]| {
                let folders: Vec<_> = folders.iter().map(ProjectPath::as_str).collect();
                folders.join(" ")
            };
            let found = folders(&Files::new(&context), &path("app"));
            assert_eq!(shown(&found.further), further, "{files:?}");
            assert_eq!(shown(&found.roots), roots, "{files:?}");
            let app = project.root().path().join("app");
            let outside = (!further.is_empty()).then(|| app.join("../../else"));
            assert_eq!(found.outside, Vec::from_iter(outside), "{files:?}");
        }
    }

    #[test]
    fn files_that_a_project_leaves_out() {
        let settings = "[src]\ninclude = ['./src/', 'tests']\n\
                        exclude = ['src/gen', '**/old', 'src/*_pb2.py', '!src/good_pb2.py', '/src']\n";
        let project = Project::new(&[("app/ty.toml", settings)]);
        let context = project.context();
        let files = Files::new(&context);
        let settings = Settings::of(&files, &path("app/src/a.py"));
        let left_out = |file: &str| settings.leaves_out(&path(&format!("app/{file}")));
        for file in [
            "src/a.py",
            "src/b/gen/a.py",
            "tests/a.py",
            "src/good_pb2.py",
        ] {
            assert!(!left_out(file), "{file}");
        }
        for file in [
            "src/gen/a.py",
            "src/b/old/a.py",
            "src/a_pb2.py",
            "a.py",
            "b/src/a.py",
        ] {
            assert!(left_out(file), "{file}");
        }
    }
}
