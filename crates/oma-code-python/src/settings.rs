//! What a project says about `ty`, in `ty.toml` or in `[tool.ty]` of `pyproject.toml`.

use std::path::Path;

use ignore::gitignore::{Gitignore, GitignoreBuilder};
use oma_code_core::ProjectPath;
use toml::{Table, Value};

use crate::files::Files;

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

/// The folders of the project in which `ty` searches for a module before it looks anywhere else, in this order:
/// those that the project names, or its root and some usual ones. A folder that is not there does no harm.
pub fn roots(files: &Files) -> Vec<ProjectPath> {
    let root = ProjectPath::root();
    let environment = options(files, &root).and_then(|mut options| options.remove("environment"));
    let named = |key| {
        let folders = environment.as_ref()?.get(key)?.as_array()?.iter();
        let folders = folders.filter_map(|folder| root.join(folder.as_str()?).ok());
        Some(folders.collect::<Vec<_>>())
    };
    let usual = || {
        let project = files.table(&root.join("pyproject.toml").expect("a name is a path"));
        let name = project.as_ref().and_then(|project| {
            let name = project.get("project")?.get("name")?;
            name.as_str()
        });
        let folders = [Some("src"), name, Some("python"), Some(".")].into_iter();
        let folders = folders.flatten().filter_map(|name| root.join(name).ok());
        folders.collect()
    };
    let mut roots = named("extra-paths").unwrap_or_default();
    roots.extend(named("root").unwrap_or_else(usual));
    roots
}

/// The options for `ty` in a folder. A `ty.toml` counts more than a `pyproject.toml`.
fn options(files: &Files, folder: &ProjectPath) -> Option<Table> {
    let table = |name| files.table(&folder.join(name).expect("a name is a path"));
    table("ty.toml").or_else(|| match table("pyproject.toml")?.remove("tool")? {
        Value::Table(mut tool) => match tool.remove("ty")? {
            Value::Table(options) => Some(options),
            _ => None,
        },
        _ => None,
    })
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
