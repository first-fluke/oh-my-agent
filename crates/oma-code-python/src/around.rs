//! Modules that a file finds near itself.
//!
//! `ty` searches for a module in the folders that count for all files, and only then above the importing one. When
//! several packages of a repository have a module `tests.utils`, all of them get the first one, and so they
//! do with `from .utils import a`, which `ty` turns into `tests.utils` where a folder above has a name like
//! `my-app`. Python and pytest begin near the file.

use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap};
use std::iter;
use std::path::PathBuf;

use oma_code_core::ProjectPath;

use crate::environment::Installed;
use crate::files::{Files, Module, joined};

pub struct Around<'f> {
    files: &'f Files<'f>,
    /// The folders of the project that count for all files, in the order of the search. The installed packages
    /// come behind so many of them.
    seen: (Vec<ProjectPath>, usize),
    /// Those of a `ty` that sees them.
    installed: Option<&'f Installed>,
    /// What was found for the files of a folder, by the module as an import writes it: folders that can come first.
    /// Files that lie together import much the same.
    known: RefCell<HashMap<ProjectPath, HashMap<String, Vec<ProjectPath>>>>,
}

impl<'f> Around<'f> {
    pub fn new(
        files: &'f Files<'f>,
        before: Vec<ProjectPath>,
        behind: Vec<ProjectPath>,
        installed: Option<&'f Installed>,
    ) -> Self {
        let module = |folder: &ProjectPath| files.folders.module(folder, &[]);
        let is_package = |folder: &ProjectPath| module(folder) == Some(Module::Package);
        let mut seen = before;
        seen.retain(|folder| !is_package(folder));
        let count = seen.len();
        seen.extend(behind);
        Self {
            files,
            seen: (seen, count),
            installed,
            known: RefCell::default(),
        }
    }

    /// The folders that have to come first for a file, because it means a module there and `ty` would take
    /// another one with the same name.
    pub fn first(&self, path: &ProjectPath) -> Vec<PathBuf> {
        let Ok(tokens) = self.files.tokens(path) else {
            return vec![];
        };
        let folder = path.folder();
        let above = iter::successors(Some(folder.clone()), |folder| {
            (!folder.is_root()).then(|| folder.folder())
        });
        let above: Vec<_> = above.collect();
        let mut known = self.known.borrow_mut();
        let known = known.entry(folder).or_default();
        let mut first = BTreeSet::new();
        for import in tokens.imports() {
            for (module, names) in tokens.modules(import) {
                let written = ".".repeat(import.dots) + &module.join(".");
                let found = known.entry(written).or_insert_with(|| {
                    let folders = match import.dots.checked_sub(1) {
                        Some(up) => self.relative(&above, up, &module).into_iter().collect(),
                        None => self.hidden(&above, &module),
                    };
                    folders.into_iter().cloned().collect()
                });
                let is_meant = |folder: &&ProjectPath| {
                    import.dots > 0 || self.has(folder, &module, &names, import.star)
                };
                first.extend(found.iter().find(is_meant).cloned());
            }
        }
        // All of them lie above the file, and the nearest one is the last.
        let root = self.files.context.root();
        let first = first.iter().rev();
        first.map(|folder| root.absolute(folder)).collect()
    }

    /// The nearest folders with the module, as far as `ty` does not come to it.
    fn hidden<'a>(&self, above: &'a [ProjectPath], module: &[&str]) -> Vec<&'a ProjectPath> {
        let folders = &self.files.folders;
        // What lies in a package is imported through it.
        let with_module = above.iter().filter(|folder| {
            folders.module(folder, module).is_some()
                && folders.module(folder, &[]) != Some(Module::Package)
        });
        with_module
            .take_while(|folder| self.is_hidden(folder, module))
            .collect()
    }

    /// The folder from which `ty` counts the names of the packages above a file, if a relative import leads to
    /// another module in this way.
    fn relative<'a>(
        &self,
        above: &'a [ProjectPath],
        up: usize,
        module: &[&str],
    ) -> Option<&'a ProjectPath> {
        let is_name = |folder: &&ProjectPath| {
            let mut name = folder.name().chars();
            let first = name.next();
            first.is_some_and(|first| first.is_alphabetic() || first == '_')
                && name.all(|other| other.is_alphanumeric() || other == '_')
        };
        let names = above.iter().take_while(is_name).count();
        let position = |folder| above[..=names].iter().position(|one| one == folder);
        let begins = self.seen.0.iter().find_map(position).or_else(|| {
            above[..=names].iter().position(|folder| {
                ["pyproject.toml", "ty.toml"].iter().any(|name| {
                    let file = folder.join(name).expect("a name is a path");
                    self.files.context.root().absolute(&file).is_file()
                })
            })
        });
        let Some(depth) = begins else {
            // Here `ty` can say no name at all.
            return Some(&above[names]);
        };
        let below = above[..depth].iter().rev().map(ProjectPath::name);
        let mut parts: Vec<_> = below.take(depth.checked_sub(up)?).collect();
        parts.extend(module);
        let is_hidden = !parts.is_empty() && self.is_hidden(&above[depth], &parts);
        is_hidden.then_some(&above[depth])
    }

    /// Does `ty` find another module with this name, and not the one in this folder?
    fn is_hidden(&self, folder: &ProjectPath, module: &[&str]) -> bool {
        let (seen, count) = &self.seen;
        let found = self.files.folders.find(seen, module);
        !found.is_empty() && !found.contains(&joined(folder, module))
            || !seen[..*count].contains(folder)
                && self.installed.is_some_and(|found| found.has(module[0]))
    }

    /// Has the module in this folder what an import takes from it? The `__init__.py` in `tests/shop` is not
    /// meant by `from shop import Cart`.
    fn has(&self, folder: &ProjectPath, module: &[&str], names: &[&str], star: bool) -> bool {
        let folders = &self.files.folders;
        let is_module = |name| {
            let parts = [module, &[name]].concat();
            folders.module(folder, &parts).is_some()
        };
        if names.iter().copied().any(is_module) {
            return true;
        }
        let file = match folders.module(folder, module) {
            Some(Module::File) => "",
            Some(Module::Package) => "/__init__",
            Some(Module::Folder) | None => return false,
        };
        let path = joined(folder, module) + file;
        let mut tokens = [".py", ".pyi"].iter().filter_map(|ending| {
            let path = ProjectPath::new(&(path.clone() + ending)).ok()?;
            self.files.tokens(&path).ok()
        });
        tokens.any(|tokens| {
            if names.is_empty() && !star {
                return module.len() > 1 || tokens.len() > 0;
            }
            star || tokens.imports().iter().any(|import| import.star)
                || (0..tokens.len()).any(|token| names.contains(&tokens.text(token)))
        })
    }
}

#[cfg(test)]
mod tests {
    use oma_code_core::testing::Project;

    use super::*;
    use crate::environment::Environments;
    use crate::setup::Step;
    use crate::testing::{environment, path};

    /// Which folders come first for each of these files.
    fn first(project: &Project, step: Step, files: &[&str]) -> Vec<String> {
        let context = project.context();
        let read = Files::new(&context);
        let environments = Environments::with(&read, |_| None);
        let paths: Vec<_> = files.iter().map(|file| path(file)).collect();
        let mut all = vec![String::new(); files.len()];
        for (modules, numbers) in environments.groups(&paths, step).unwrap() {
            let first = modules.first.iter();
            let first = first.map(|folder| context.root().relative(folder).unwrap().to_string());
            let first = first.collect::<Vec<_>>().join(" ");
            for number in numbers {
                all[number] = first.clone();
            }
        }
        all
    }

    const MAKE: &str = "def make(): ...\n";

    #[test]
    fn packages_with_equal_tests() {
        let project = Project::new(&[
            ("tests/__init__.py", ""),
            ("tests/utils.py", MAKE),
            (
                "tests/a.py",
                "from tests.utils import make\nfrom .utils import make\n",
            ),
            ("packages/my-lib/pyproject.toml", "[project]\n"),
            ("packages/my-lib/src/lib/__init__.py", ""),
            ("packages/my-lib/tests/__init__.py", ""),
            ("packages/my-lib/tests/utils.py", MAKE),
            (
                "packages/my-lib/tests/a.py",
                "from tests.utils import make\n",
            ),
            ("packages/my-lib/tests/b.py", "from .utils import make\n"),
            (
                "packages/my-lib/tests/c.py",
                "import os, lib\nfrom lib import x\n",
            ),
            ("packages/my-lib/tests/d.py", "import tests.utils\n"),
            ("packages/plain/tests/__init__.py", ""),
            ("packages/plain/tests/utils.py", MAKE),
            (
                "packages/plain/tests/a.py",
                "from tests.utils import make\n",
            ),
            // This is `packages.plain.tests.utils` for `ty`.
            ("packages/plain/tests/b.py", "from .utils import make\n"),
        ]);
        let files = [
            "tests/a.py",
            "packages/my-lib/tests/a.py",
            "packages/my-lib/tests/b.py",
            "packages/my-lib/tests/c.py",
            "packages/my-lib/tests/d.py",
            "packages/plain/tests/a.py",
            "packages/plain/tests/b.py",
        ];
        let my_lib = "packages/my-lib";
        assert_eq!(
            first(&project, Step::Hidden, &files),
            ["", my_lib, my_lib, "", my_lib, "packages/plain", ""]
        );
    }

    /// The folder `tests` is no package here, and has a folder with the name of the package that is tested.
    #[test]
    fn only_a_module_that_has_the_name_is_meant() {
        let project = Project::new(&[
            ("src/shop/__init__.py", "from .cart import Cart\n"),
            ("src/shop/cart.py", "class Cart: ...\n"),
            ("tests/shop/__init__.py", ""),
            ("tests/shop/data.py", "one = 1\n"),
            (
                "tests/shop/a.py",
                "import shop\nfrom shop import Cart\nfrom shop.cart import *\n",
            ),
            ("tests/shop/b.py", "from shop.data import one\n"),
            ("tests/shop/c.py", "from shop import data\n"),
            ("tests/shop/d.py", "import shop.data\n"),
        ]);
        let files = ["a", "b", "c", "d"].map(|name| format!("tests/shop/{name}.py"));
        let files = files.each_ref().map(String::as_str);
        // When the package has no such module, `ty` looks near the file by itself.
        assert_eq!(first(&project, Step::Hidden, &files), ["", "", "tests", ""]);
    }

    #[test]
    fn folders_without_any_settings() {
        let project = Project::new(&[
            ("tool-a/shop/__init__.py", ""),
            ("tool-a/shop/one.py", MAKE),
            ("tool-a/shop/two.py", "from .one import make\n"),
            (
                "tool-a/shop/in/three.py",
                "from ..one import make\nfrom ....one import make\n",
            ),
            ("tool-a/four.py", "import shop.one\nfrom shop import one\n"),
            ("tool-b/shop/one.py", MAKE),
        ]);
        let files = ["shop/two.py", "shop/in/three.py", "four.py"];
        let files = files.map(|name| format!("tool-a/{name}"));
        let files = files.each_ref().map(String::as_str);
        // Without a `pyproject.toml` nothing says where the names of the packages begin.
        assert_eq!(
            first(&project, Step::Hidden, &files),
            ["tool-a", "tool-a", ""]
        );
    }

    /// Some packages install their tests by mistake.
    #[test]
    fn a_package_with_the_same_name() {
        let project = Project::new(&[
            ("app/pyproject.toml", ""),
            ("app/tests/utils.py", MAKE),
            ("app/tests/a.py", "from tests.utils import make\n"),
            ("app/tests/b.py", "from other.utils import make\n"),
        ]);
        environment(&project, ".venv", "tests/__init__.py", "");
        let files = ["app/tests/a.py", "app/tests/b.py"];
        assert_eq!(first(&project, Step::Hidden, &files), ["", ""]);
        assert_eq!(first(&project, Step::Real, &files), ["app", ""]);
    }

    #[test]
    fn a_folder_that_the_project_names() {
        let project = Project::new(&[
            ("ty.toml", "[environment]\nroot = ['./code', 'lib']\n"),
            ("code/utils.py", MAKE),
            ("lib/a.py", "from utils import make\n"),
            ("scripts/utils.py", MAKE),
            ("scripts/a.py", "from utils import make\n"),
        ]);
        let files = ["lib/a.py", "scripts/a.py"];
        assert_eq!(first(&project, Step::Hidden, &files), ["", "scripts"]);
    }
}
