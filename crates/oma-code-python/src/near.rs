//! What a question about a few files knows of the others.
//!
//! To list all files of a large project takes much longer than the rest of such a question. What somebody has added to Git
//! stands in its index, wherever it lies. What nobody has added yet is asked for by its name, where an import leads.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::iter;
use std::rc::Rc;
use std::sync::Arc;

use oma_code_core::{Context, Index, ProjectPath, Refusal};

use crate::files::{ENDINGS, Folders, Module, PACKAGE, Tree, inside, is_code, items, joined};

pub struct Near<'c> {
    context: &'c Context,
    folders: Rc<Folders<'c>>,
    /// The files that the question is about, by their folders.
    asked: RefCell<BTreeMap<ProjectPath, ProjectPath>>,
    index: RefCell<Arc<Index>>,
    tree: RefCell<Option<Rc<Tree>>>,
}

impl<'c> Near<'c> {
    /// Nothing without a repository, or when nobody can read its index.
    pub fn new(
        context: &'c Context,
        folders: Rc<Folders<'c>>,
        asked: &[ProjectPath],
    ) -> Option<Self> {
        let near = Self {
            context,
            folders,
            asked: RefCell::default(),
            index: RefCell::new(context.index(asked)?),
            tree: RefCell::default(),
        };
        near.remember(asked);
        Some(near)
    }

    fn remember(&self, asked: &[ProjectPath]) -> bool {
        let mut known = self.asked.borrow_mut();
        let before = known.len();
        for path in asked {
            known.entry(path.folder()).or_insert_with(|| path.clone());
        }
        known.len() > before
    }

    /// The question is about these files as well.
    pub fn add(&self, asked: &[ProjectPath]) {
        // They can lie in another repository.
        if self.remember(asked)
            && let Some(index) = self.context.index(&self.asked())
        {
            self.index.replace(index);
            self.tree.take();
        }
    }

    fn asked(&self) -> Vec<ProjectPath> {
        self.asked.borrow().values().cloned().collect()
    }

    /// The folders of a package `a.b` as the files of the question find it in the folders above them.
    pub fn called(&self, package: &[&str]) -> Vec<String> {
        let mut called = Vec::new();
        for folder in self.asked.borrow().keys() {
            let above = iter::successors(Some(folder.clone()), |folder| {
                (!folder.is_root()).then(|| folder.folder())
            });
            for folder in above {
                let there = self.folders.module(&folder, package);
                if matches!(there, Some(Module::Folder | Module::Package)) {
                    called.push(joined(&folder, package));
                }
            }
        }
        called
    }

    /// In how many folders the files of the question lie. With each one more, somebody has to look once more for what is near.
    pub fn count(&self) -> usize {
        self.asked.borrow().len()
    }

    /// Every file that says how a package is built.
    pub fn settings(&self) -> Result<Vec<ProjectPath>, Refusal> {
        Ok(items(self.context.named(&PACKAGE, &self.asked())?))
    }

    /// The files with Python that somebody has added to Git. Some can be gone from the disk.
    pub fn code(&self) -> Vec<ProjectPath> {
        let index = self.index.borrow();
        let code = index.paths().filter(|path| is_code(path));
        code.flat_map(ProjectPath::new).collect()
    }

    /// What an import can find among these.
    pub fn tree(&self) -> Rc<Tree> {
        let mut known = self.tree.borrow_mut();
        let make = || Rc::new(Tree::new(self.index.borrow().paths()));
        known.get_or_insert_with(make).clone()
    }

    /// Where the search for `a.b` in this folder ends, see [`Tree::end`](crate::files::Tree::end).
    pub fn end(&self, folder: &ProjectPath, parts: &[&str]) -> Result<Option<Module>, Refusal> {
        let (mut path, mut end) = (folder.as_str().to_owned(), None);
        for part in parts {
            path = inside(&path, part);
            end = self.module(&path)?;
            if end != Some(Module::Folder) {
                break;
            }
        }
        Ok(end)
    }

    /// What the list of all files would have at this path without an ending. The disk tells it, but not what Git ignores.
    pub fn module(&self, path: &str) -> Result<Option<Module>, Refusal> {
        let (folder, name) = path.rsplit_once('/').unwrap_or(("", path));
        if path.is_empty() {
            return Ok(self.has_file("__init__")?.then_some(Module::Package));
        }
        Ok(match self.folders.at(folder, name) {
            None => None,
            Some(Module::Package) if self.has_file(&inside(path, "__init__"))? => {
                Some(Module::Package)
            }
            Some(Module::Package | Module::File)
                if name != "__init__" && self.has_file(path)? =>
            {
                Some(Module::File)
            }
            Some(_) => self.has_code(path)?.then_some(Module::Folder),
        })
    }

    /// Is there a file with Python at this path without an ending, and Git does not ignore it?
    fn has_file(&self, path: &str) -> Result<bool, Refusal> {
        for ending in ENDINGS {
            if let Ok(path) = ProjectPath::new(&format!("{path}.{ending}"))
                && self.context.lists(&path)?
            {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Does Python lie somewhere in this folder?
    fn has_code(&self, folder: &str) -> Result<bool, Refusal> {
        let Ok(folder) = ProjectPath::new(folder) else {
            return Ok(false);
        };
        let root = self.context.root().path();
        if !root.join(folder.as_str()).is_dir() {
            return Ok(false);
        }
        let index = self.index.borrow();
        let mut code = index.inside(folder.as_str()).filter(|path| is_code(path));
        if code.any(|path| root.join(path).is_file()) {
            return Ok(true);
        }
        let files = items(self.context.files_in(&folder)?);
        Ok(files.iter().any(|path| is_code(path.as_str())))
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use oma_code_core::testing::{Project, git, looks};
    use oma_code_core::{Checked, Engine, Place, Why};

    use super::*;
    use crate::definition::{definition, states};
    use crate::diagnostics::diagnostics;
    use crate::files::Files;
    use crate::testing::{at, parts, path};
    use crate::ty::Target;

    /// A project in which somebody has added all but the `new` files to Git.
    fn project(added: &[(&str, &str)], new: &[(&str, &str)]) -> Project {
        let project = Project::new(added);
        git(&project, "", "init -q");
        git(&project, "", "add .");
        for (path, text) in new {
            project.write(path, text);
        }
        project
    }

    /// In which files these names are declared. Nobody may list all files for that, and whoever does it has to find the same.
    fn lead(project: &Project, places: &[(&str, &str)]) -> Vec<String> {
        let places = places.iter().map(|(file, line)| at(project, file, line));
        let places: Vec<Place> = places.collect();
        let asked: Vec<_> = places.iter().map(|place| place.path.clone()).collect();
        let context = project.context();
        let found = states(&Files::about(&context, &asked), &places).unwrap();
        assert!(!context.is_listed());
        let expected = states(&Files::new(&context), &places).unwrap();
        for (found, expected) in iter::zip(&found, &expected) {
            assert_eq!(found.targets, expected.targets);
            assert_eq!(found.open, expected.open);
        }
        let shown = found.iter().map(|state| {
            let paths = state.targets.iter().map(|target| match target {
                Target::Outside(..) => "~",
                target => target.path().unwrap().as_str(),
            });
            let open = state.open.iter().map(|(why, _)| match why {
                Why::Missing => "missing",
                _ => "open",
            });
            Vec::from_iter(paths.chain(open)).join(" ")
        });
        shown.collect()
    }

    /// What lies at a path is what the list of all files would have there.
    #[test]
    fn the_same_as_in_the_list_of_all_files() {
        let project = project(
            &[
                (".gitignore", "gen/\nmade.py\n"),
                ("both/a.py", ""),
                ("both/a/__init__.py", ""),
                ("far/deep/below/a.py", ""),
                ("gone/a.py", ""),
                ("shop/__init__.py", ""),
                ("shop/cart.py", ""),
                ("shop/cart/none.txt", ""),
                ("shop/gone.py", ""),
                ("shop/data/a.json", ""),
                ("stub/only.pyi", ""),
            ],
            &[
                ("shop/data/new/b.json", ""),
                ("shop/gen/b.py", ""),
                ("shop/hidden/made.py", ""),
                ("shop/late/__init__.py", ""),
                ("shop/late/c.py", ""),
                ("shop/made.py", ""),
                ("shop/new.py", ""),
                ("shop/plain/deep/d.py", ""),
                ("top.py", ""),
            ],
        );
        for gone in ["gone/a.py", "shop/gone.py"] {
            fs::remove_file(project.root().path().join(gone)).unwrap();
        }
        let context = project.context();
        let near = Files::about(&context, &[path("top.py")]);
        let all = [
            "both.a",
            "both.a.b",
            "far",
            "far.deep",
            "far.deep.below.a",
            "far.none",
            "gone",
            "gone.a",
            "none",
            "shop",
            "shop.__init__",
            "shop.cart",
            "shop.cart.none",
            "shop.data",
            "shop.data.new",
            "shop.gen",
            "shop.gen.b",
            "shop.gone",
            "shop.hidden",
            "shop.hidden.made",
            "shop.late",
            "shop.late.c",
            "shop.made",
            "shop.new",
            "shop.plain",
            "shop.plain.deep",
            "shop.plain.deep.d",
            "stub.only",
            "top",
        ];
        let folders = [
            "",
            "both",
            "far",
            "far/deep",
            "shop",
            "shop/late",
            "shop/plain",
        ];
        let ends = |files: &Files| {
            let all = all.iter().flat_map(|module| {
                let parts: Vec<_> = module.split('.').collect();
                let ends = folders.iter().filter_map(move |folder| {
                    let inside = folder.split('/').filter(|part| !part.is_empty());
                    let count = inside.clone().count();
                    let is_inside =
                        parts.len() > count && inside.eq(parts[..count].iter().copied());
                    let folder = ProjectPath::new(folder).unwrap_or_else(|_| ProjectPath::root());
                    is_inside
                        .then(|| (*module, count, files.end(&folder, &parts[count..]).unwrap()))
                });
                ends.collect::<Vec<_>>()
            });
            all.collect::<Vec<_>>()
        };
        let found = ends(&near);
        assert!(!context.is_listed());
        assert_eq!(found, ends(&Files::new(&context)));
        assert!(found.contains(&("shop.new", 1, Some(Module::File))));
        assert!(found.contains(&("shop.late", 1, Some(Module::Package))));
        assert!(found.contains(&("shop.plain.deep", 1, Some(Module::Folder))));
        for module in ["gone", "shop.data", "shop.hidden", "shop.made"] {
            assert!(found.contains(&(module, 0, None)) || found.contains(&(module, 1, None)));
        }
    }

    /// The tests of a package lie beside its modules, so it counts only when it alone has a module.
    #[test]
    fn modules_beside_the_settings_of_a_package() {
        let project = project(
            &[
                (".gitignore", "made.py\n"),
                ("app/main.py", "import old, new, made, data, late, gone\n"),
                ("libs/gen/pyproject.toml", "[project]\nname = 'gen'\n"),
                ("libs/own/pyproject.toml", "[project]\nname = 'own'\n"),
                ("libs/own/data/a.json", ""),
                ("libs/own/gone.py", ""),
                ("libs/own/old.py", ""),
            ],
            &[
                ("libs/gen/made.py", ""),
                ("libs/later/late.py", ""),
                ("libs/later/pyproject.toml", "[project]\nname = 'later'\n"),
                ("libs/own/new.py", ""),
            ],
        );
        fs::remove_file(project.root().path().join("libs/own/gone.py")).unwrap();
        let line = "import old, new, made, data, late, gone";
        let places = ["old", "new", "late", "made", "data", "gone"];
        let places = places.map(|name| line.replace(name, &format!("|{name}")));
        let places = places.each_ref().map(|line| ("app/main.py", &**line));
        let found = lead(&project, &places);
        let expected = ["libs/own/old.py", "libs/own/new.py", "libs/later/late.py"];
        assert_eq!(found[..3], expected);
        assert_eq!(found[3..], ["app/main.py missing"; 3]);
    }

    /// Whoever writes the settings of a package above a file makes a package of it.
    #[test]
    fn new_settings_above_a_file() {
        let added = [
            ("libs/deep/own/src/shop/cart.py", ""),
            ("libs/deep/own/tests/a.py", "import shop.cart\n"),
            ("libs/other.py", ""),
        ];
        let settings = ("libs/deep/own/pyproject.toml", "[project]\nname = 'shop'\n");
        let place = [("libs/deep/own/tests/a.py", "import shop.|cart")];
        let found = lead(&project(&added, &[]), &place);
        assert_eq!(found, ["libs/deep/own/tests/a.py missing"]);
        let found = lead(&project(&added, &[settings]), &place);
        assert_eq!(found, ["libs/deep/own/src/shop/cart.py"]);
    }

    #[test]
    fn new_modules_of_a_package() {
        let project = project(
            &[
                ("shop/__init__.py", ""),
                ("shop/cart.py", ""),
                (
                    "main.py",
                    "import shop.cart\nshop.new.make\nimport other.cart\nother.new.make\n",
                ),
            ],
            &[
                ("other/__init__.py", ""),
                ("other/cart.py", "from . import new\n"),
                ("other/new.py", "def make(): ...\n"),
                ("shop/new.py", "def make(): ...\n"),
            ],
        );
        let places = [
            ("main.py", "shop.|new.make"),
            ("main.py", "shop.new.|make"),
            ("main.py", "other.|new.make"),
            ("main.py", "other.new.|make"),
        ];
        let found = lead(&project, &places);
        assert_eq!(
            found,
            ["shop/new.py", "shop/new.py", "other/new.py", "other/new.py"]
        );
    }

    #[test]
    fn new_conftest_between_the_test_and_the_root() {
        let make = "def make(): ...\n";
        let test = "from stock import make\n";
        let project = project(
            &[
                ("stock.py", make),
                ("app/other.py", ""),
                ("tests/deep/test_a.py", test),
                ("tests/near/test_a.py", test),
            ],
            &[
                (
                    "tests/conftest.py",
                    "import sys\nsys.path.insert(0, 'app')\n",
                ),
                ("app/stock.py", make),
                ("tests/near/stock.py", make),
            ],
        );
        let places =
            ["tests/deep/test_a.py", "tests/near/test_a.py"].map(|file| (file, "import |make"));
        assert_eq!(
            lead(&project, &places),
            ["app/stock.py", "tests/near/stock.py"]
        );
    }

    /// A file can put a folder in front in which somebody has just written a module.
    #[test]
    fn a_new_module_in_a_folder_that_a_file_puts_in_front() {
        let begin = "import sys\nsys.path.insert(0, 'tools')\n";
        let project = project(
            &[
                (
                    "app/a.py",
                    &format!("{begin}from cart import load\nfrom only import make\n"),
                ),
                ("app/cart.py", "def load(): ...\n"),
                ("tools/other.py", ""),
            ],
            &[
                ("tools/cart.py", "def load(): ...\n"),
                ("tools/only.py", "def make(): ...\n"),
            ],
        );
        let places = [("app/a.py", "import |load"), ("app/a.py", "import |make")];
        assert_eq!(lead(&project, &places), ["tools/cart.py", "tools/only.py"]);
    }

    /// When nobody can read which folder that is, it can be any one that has the module, also with a new one in an old folder.
    #[test]
    fn a_new_module_behind_a_folder_that_nobody_can_read() {
        let project = project(
            &[
                (
                    "a.py",
                    "import sys\nsys.path.insert(0, far)\nfrom cart import load\n",
                ),
                ("app/other.py", ""),
                ("cart.py", "def load(): ...\n"),
            ],
            &[("app/cart.py", "def load(): ...\n")],
        );
        let place = at(&project, "a.py", "import |load");
        let (_, open) = parts(definition(&project.context(), &[place]).unwrap());
        let open: Vec<_> = open.iter().map(|open| open.message.as_str()).collect();
        assert_eq!(open, ["`cart` can be cart.py or app/cart.py here"]);
    }

    /// The later looks are at files elsewhere, and what lies near them counts as well. Before that nobody comes by the new
    /// settings, because they lie in an old folder far away.
    #[test]
    fn a_look_at_other_files() {
        let test = "import cart\ncart.total\ncart.gone\n";
        let project = project(
            &[
                ("a.py", "import cart\n"),
                ("libs/deep/own/src/cart.py", "total = 1\n"),
                ("libs/deep/own/tests/b.py", ""),
            ],
            &[("libs/deep/own/pyproject.toml", "[project]\nname = 'cart'\n")],
        );
        let context = project.context();
        let asked = [("a.py", None), ("libs/deep/own/tests/b.py", Some(test))];
        let found = looks(&asked, |first, next| diagnostics(&context, first, next));
        let (checked, open) = parts(found.unwrap());
        assert!(!context.is_listed());
        assert_eq!(open, []);
        let codes = checked.into_iter().map(|checked| match checked {
            Checked::Analysed(found) => found.into_iter().filter_map(|one| one.code).collect(),
            Checked::Excluded => panic!("nothing leaves it out"),
        });
        let codes: Vec<Vec<_>> = codes.collect();
        assert_eq!(codes, [["import-not-found"], ["missing-attribute"]]);

        // A search for uses must find even the settings in the far folder.
        let place = at(&project, "a.py", "import |cart");
        let (found, open) = parts(
            crate::Python
                .meanings(&project.context(), &[place])
                .unwrap(),
        );
        assert!(open.is_empty());
        assert_eq!(
            crate::testing::shown(&found[0]),
            "libs/deep/own/src/cart.py:1:1"
        );
    }
}
