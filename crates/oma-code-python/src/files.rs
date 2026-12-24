//! The files of a question, each read once.

use std::cell::{OnceCell, RefCell};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::rc::Rc;

use oma_code_core::{Context, Found, Language, ProjectPath, Refusal, Unread};
use oma_code_syntax::Outline;
use toml::Table;

use crate::tokens::{Tokens, in_name};

pub struct Files<'c> {
    pub context: &'c Context,
    tokens: RefCell<HashMap<ProjectPath, Rc<Tokens>>>,
    outlines: RefCell<HashMap<ProjectPath, Rc<Outline>>>,
    tree: OnceCell<Tree>,
    own_names: OnceCell<HashSet<String>>,
    pub folders: Folders<'c>,
}

/// What an import can find in the project, wherever it lies.
#[derive(Debug, Default)]
pub struct Tree {
    /// By their paths, without an ending.
    modules: HashMap<String, Module>,
    /// The folders that have a module with this name.
    folders: HashMap<String, Vec<String>>,
    /// The files that say how packages are built.
    settings: Vec<ProjectPath>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Module {
    /// A folder with Python in it, but without an `__init__.py`. Several folders can be one package together.
    Folder,
    /// `a.py`
    File,
    /// `a/__init__.py`
    Package,
}

impl Tree {
    fn new(files: &[ProjectPath]) -> Self {
        let mut tree = Self::default();
        for path in files {
            if ["pyproject.toml", "setup.cfg", "setup.py"].contains(&path.name()) {
                tree.settings.push(path.clone());
            }
            if Language::of(path) != Some(Language::Python) {
                continue;
            }
            let (path, _) = path.as_str().rsplit_once('.').unwrap_or_default();
            if path == "__init__" {
                tree.add("", Module::Package);
            } else if let Some(folder) = path.strip_suffix("/__init__") {
                tree.add(folder, Module::Package);
            } else {
                tree.add(path, Module::File);
            }
        }
        tree
    }

    fn add(&mut self, path: &str, module: Module) {
        if let Some(known) = self.modules.get_mut(path) {
            *known = module.max(*known);
            return;
        }
        self.modules.insert(path.to_owned(), module);
        let (folder, name) = path.rsplit_once('/').unwrap_or(("", path));
        let folders = self.folders.entry(name.to_owned()).or_default();
        folders.push(folder.to_owned());
        if !folder.is_empty() {
            self.add(folder, Module::Folder);
        }
    }

    /// Can `a.b` be something in the project, wherever it lies?
    pub fn has(&self, parts: &[&str]) -> bool {
        let folders = parts.first().and_then(|first| self.folders.get(*first));
        let mut folders = folders.into_iter().flatten();
        folders.any(|folder| self.follow(folder.clone(), parts).is_some())
    }

    /// Can `a.b.c` mean the file `b.py` or `b/c.py` of the root, or something in it? Once a project is installed, its
    /// modules can have more in front: `ansible_collections.our.own.plugins.cart` is `plugins/cart.py`.
    fn has_end_of(&self, parts: &[&str]) -> bool {
        let ends = (1..parts.len()).map(|at| self.follow(String::new(), &parts[at..]));
        ends.max().flatten() > Some(Module::Folder)
    }

    /// Where the search for `a.b` in this folder ends: at the first file or package, also when there is no
    /// `b` in it, or else at a folder `a/b`.
    pub fn end(&self, folder: &ProjectPath, parts: &[&str]) -> Option<Module> {
        self.follow(folder.as_str().to_owned(), parts)
    }

    fn follow(&self, mut path: String, parts: &[&str]) -> Option<Module> {
        let mut end = None;
        for part in parts {
            push(&mut path, part);
            end = self.modules.get(&path).copied();
            if end != Some(Module::Folder) {
                break;
            }
        }
        end
    }
}

/// The folders of the project as they are on the disk. Each is listed when somebody asks for it: a walk through
/// the whole project would cost more than the rest of a question about definitions.
pub struct Folders<'c> {
    context: &'c Context,
    known: RefCell<HashMap<String, Rc<Folder>>>,
}

/// What lies in one of them.
#[derive(Debug, Default)]
struct Folder {
    /// The names of the files with code, without their endings.
    files: HashSet<String>,
    folders: HashSet<String>,
}

impl<'c> Folders<'c> {
    fn new(context: &'c Context) -> Self {
        Self {
            context,
            known: RefCell::default(),
        }
    }

    /// What `a.b` leads to when it is searched in this folder.
    pub fn module(&self, folder: &ProjectPath, parts: &[&str]) -> Option<Module> {
        let mut path = folder.as_str().to_owned();
        for part in parts {
            self.at(&path, part)?;
            push(&mut path, part);
        }
        match path.rsplit_once('/') {
            Some((folder, name)) => self.at(folder, name),
            None if path.is_empty() => {
                let has_init = self.listed("").files.contains("__init__");
                Some(if has_init {
                    Module::Package
                } else {
                    Module::Folder
                })
            }
            None => self.at("", &path),
        }
    }

    /// Where a search through these folders finds `a.b`: one path, or several folders that are one package
    /// together. The first file or package `a` hides all others, also when there is no `b` in it.
    pub fn find(&self, folders: &[ProjectPath], parts: &[&str]) -> Vec<String> {
        let mut found: Vec<_> = folders.iter().map(|folder| joined(folder, &[])).collect();
        for part in parts {
            let mut next = Vec::new();
            for mut path in found {
                let module = self.at(&path, part);
                push(&mut path, part);
                match module {
                    Some(Module::Folder) => next.push(path),
                    Some(Module::File | Module::Package) => {
                        next = vec![path];
                        break;
                    }
                    None => {}
                }
            }
            found = next;
        }
        found
    }

    fn at(&self, folder: &str, name: &str) -> Option<Module> {
        let around = self.listed(folder);
        let is_folder = around.folders.contains(name);
        let mut path = folder.to_owned();
        push(&mut path, name);
        if is_folder && self.listed(&path).files.contains("__init__") {
            Some(Module::Package)
        } else if around.files.contains(name) {
            Some(Module::File)
        } else {
            is_folder.then_some(Module::Folder)
        }
    }

    fn listed(&self, path: &str) -> Rc<Folder> {
        if let Some(known) = self.known.borrow().get(path) {
            return known.clone();
        }
        let mut folder = Folder::default();
        // What cannot be listed has nothing that `ty` could read.
        let on_disk = ProjectPath::new(path).map(|path| self.context.root().absolute(&path));
        let entries = on_disk.ok().and_then(|folder| fs::read_dir(folder).ok());
        for entry in entries.into_iter().flatten().flatten() {
            let name = entry.file_name();
            let Some(name) = name.to_str() else { continue };
            match name.rsplit_once('.') {
                Some((name, "py" | "pyi")) => {
                    folder.files.insert(name.to_owned());
                }
                // No import can name a folder with a dot.
                Some(_) => {}
                None => {
                    let kind = entry.file_type();
                    let is_link = kind.as_ref().is_ok_and(fs::FileType::is_symlink);
                    if kind.is_ok_and(|kind| kind.is_dir()) || is_link && entry.path().is_dir() {
                        folder.folders.insert(name.to_owned());
                    }
                }
            }
        }
        let folder = Rc::new(folder);
        let mut known = self.known.borrow_mut();
        known.insert(path.to_owned(), folder.clone());
        folder
    }
}

/// The path of a module without its ending.
pub fn joined(folder: &ProjectPath, parts: &[&str]) -> String {
    let mut path = folder.as_str().to_owned();
    parts.iter().for_each(|part| push(&mut path, part));
    path
}

fn push(path: &mut String, part: &str) {
    if !path.is_empty() {
        path.push('/');
    }
    path.push_str(part);
}

impl<'c> Files<'c> {
    pub fn new(context: &'c Context) -> Self {
        Self {
            context,
            tokens: RefCell::default(),
            outlines: RefCell::default(),
            tree: OnceCell::new(),
            own_names: OnceCell::new(),
            folders: Folders::new(context),
        }
    }

    pub fn tokens(&self, path: &ProjectPath) -> Result<Rc<Tokens>, Unread> {
        if let Some(known) = self.tokens.borrow().get(path) {
            return Ok(known.clone());
        }
        let tokens = Tokens::new(self.context.read(path)?);
        Ok(self.keep(path, tokens))
    }

    /// What a file declares.
    pub fn outline(&self, path: &ProjectPath) -> Result<Rc<Outline>, Refusal> {
        if let Some(known) = self.outlines.borrow().get(path) {
            return Ok(known.clone());
        }
        let outline = Rc::new(Outline::of(self.context, path)?);
        let mut known = self.outlines.borrow_mut();
        known.insert(path.clone(), outline.clone());
        Ok(outline)
    }

    /// A file with settings. Nothing when it is not there or has another form.
    pub fn table(&self, path: &ProjectPath) -> Option<Table> {
        self.context.read(path).ok()?.as_str().parse().ok()
    }

    /// Takes tokens that somebody else has read already.
    pub fn keep(&self, path: &ProjectPath, tokens: Tokens) -> Rc<Tokens> {
        let tokens = Rc::new(tokens);
        let mut known = self.tokens.borrow_mut();
        known.entry(path.clone()).or_insert(tokens).clone()
    }

    /// All files of the project.
    pub fn all(&self) -> Result<Vec<ProjectPath>, Refusal> {
        // A folder that cannot be listed is named by the search for the name of the question.
        Ok(match self.context.files()? {
            Found::Complete(all) => all.into_items(),
            Found::Incomplete(some) => some.into_items(),
        })
    }

    /// Does the import that this token belongs to lead out of the project? What it names is nowhere in it then.
    pub fn is_foreign(&self, tokens: &Tokens, token: usize) -> Result<bool, Refusal> {
        let Some(import) = tokens.import_at(token).filter(|import| import.dots == 0) else {
            return Ok(false);
        };
        let mut names = import.names.iter();
        let named = names.find(|(parts, alias)| parts.contains(&token) || *alias == Some(token));
        let named = named.map_or(&[][..], |(parts, _)| parts);
        let parts = import.module.iter().chain(named);
        let parts: Vec<_> = parts.map(|part| tokens.text(*part)).collect();
        let Some(first) = parts.first() else {
            return Ok(false);
        };
        let tree = self.tree()?;
        let is_here = tree.has(&parts) || tree.has_end_of(&parts);
        Ok(!is_here && !self.own_names()?.contains(&first.to_lowercase()))
    }

    /// The names of the packages that are made here. Their folders can be called otherwise, as with
    /// `package-dir = {"shop" = "source"}`.
    fn own_names(&self) -> Result<&HashSet<String>, Refusal> {
        if let Some(known) = self.own_names.get() {
            return Ok(known);
        }
        let mut names = HashSet::new();
        let tree = self.tree()?;
        for path in &tree.settings {
            let Ok(text) = self.context.read(path) else {
                continue;
            };
            for line in text.as_str().lines() {
                let key = line.split('=').next().unwrap_or_default().trim();
                if matches!(key, "name" | "package-dir" | "package_dir") {
                    let words = line.split(|c| !in_name(c) && !matches!(c, '-' | '.'));
                    names.extend(words.map(|word| word.replace(['-', '.'], "_").to_lowercase()));
                }
            }
        }
        if tree.modules.get("") == Some(&Module::Package) {
            let folder = self.context.root().path().file_name();
            names.extend(folder.map(|name| name.to_string_lossy().to_lowercase()));
        }
        Ok(self.own_names.get_or_init(|| names))
    }

    pub fn tree(&self) -> Result<&Tree, Refusal> {
        if let Some(known) = self.tree.get() {
            return Ok(known);
        }
        let tree = Tree::new(&self.all()?);
        Ok(self.tree.get_or_init(|| tree))
    }
}

#[cfg(test)]
mod tests {
    use oma_code_core::testing::Project;

    use super::*;

    #[test]
    fn imports_that_lead_out_of_the_project() {
        let project = Project::new(&[
            ("src/shop/__init__.py", ""),
            ("docs/django/pages.py", ""),
            ("src/google/ours/a.pyi", ""),
            ("texts/f.txt", ""),
        ]);
        let context = project.context();
        let files = Files::new(&context);
        for (line, name, is_foreign) in [
            ("from shop import Cart", "Cart", false),
            ("from shop.gone import Cart", "Cart", false),
            ("import shop.gone as gone", "gone", false),
            ("from . import django", "django", false),
            // Only a folder has the same name.
            ("from django.urls import path", "path", true),
            ("from django import urls", "urls", true),
            ("from django import pages", "pages", false),
            ("from google.cloud import a", "a", true),
            ("from google.ours import a as b", "b", false),
            ("import texts", "texts", true),
            ("import os.path", "path", true),
        ] {
            let tokens = Tokens::of(line);
            let token = tokens.at(line.rfind(name).unwrap()).unwrap();
            assert_eq!(files.is_foreign(&tokens, token), Ok(is_foreign), "{line}");
        }
    }

    /// What is installed can be called otherwise than the folders here, or have more in front.
    #[test]
    fn imports_that_have_another_name_than_their_folder() {
        for (files, line, is_foreign) in [
            (
                &["plugins/tools/cart.py"][..],
                "from all.our.plugins.tools.cart import Cart",
                false,
            ),
            (
                &["plugins/tools/cart.py"],
                "from all.our.plugins.tools import cart as Cart",
                false,
            ),
            (
                &["plugins/tools/cart.py"],
                "from all.our.plugins.tools import Cart",
                true,
            ),
            (
                &["plugins/tools/cart.py"],
                "from all.our.tools.cart import Cart",
                true,
            ),
            // The project itself is a package.
            (
                &["__init__.py", "cart.py"],
                "from shop.cart import Cart",
                false,
            ),
            (&["source/__init__.py"], "from shop import Cart", true),
            (
                &["source/__init__.py", "pyproject.toml"],
                "from shop import Cart",
                false,
            ),
            (
                &["source/__init__.py", "setup.py"],
                "from shop import Cart",
                false,
            ),
            (
                &["source/__init__.py", "setup.py"],
                "from other import Cart",
                true,
            ),
        ] {
            let text = |file: &&'static str| match *file {
                "pyproject.toml" => (*file, "[project]\nname = 'Shop'\n"),
                "setup.py" => (*file, "setup(\n    package_dir={'shop': 'source'},\n)\n"),
                _ => (*file, ""),
            };
            let texts: Vec<_> = files.iter().map(text).collect();
            let project = Project::new(&texts);
            let context = project.context();
            let tokens = Tokens::of(line);
            let token = tokens.at(line.rfind("Cart").unwrap()).unwrap();
            let found = Files::new(&context).is_foreign(&tokens, token);
            assert_eq!(found, Ok(is_foreign), "{line} {files:?}");
        }
        let project = Project::new(&[("__init__.py", "")]);
        let context = project.context();
        let folder = context.root().path().file_name().unwrap().to_owned();
        let folder = folder.to_string_lossy().to_lowercase();
        assert!(Files::new(&context).own_names().unwrap().contains(&folder));
    }

    #[test]
    fn where_a_search_finds_a_module() {
        let project = Project::new(&[
            ("a/one/__init__.py", ""),
            ("a/one/x.py", ""),
            ("a/two/x.py", ""),
            ("a/three/x.py", ""),
            ("b/one/y.py", ""),
            ("b/two/y.pyi", ""),
            ("b/three.py", ""),
        ]);
        let context = project.context();
        let files = Files::new(&context);
        let folders = ["a", "b"].map(|folder| ProjectPath::new(folder).unwrap());
        for (module, found) in [
            ("one.x", &["a/one/x"][..]),
            // The package is found, and nobody looks for another one.
            ("one.y", &[]),
            ("two", &["a/two", "b/two"]),
            ("two.y", &["b/two/y"]),
            // A file counts more than a folder without an `__init__.py`.
            ("three", &["b/three"]),
            ("four", &[]),
        ] {
            let parts: Vec<_> = module.split('.').collect();
            assert_eq!(files.folders.find(&folders, &parts), found, "{module}");
        }
        let [a, b] = folders;
        let module = |folder, parts: &[&str]| files.folders.module(folder, parts);
        assert_eq!(module(&a, &["one", "x"]), Some(Module::File));
        assert_eq!(module(&a, &["one", "y"]), None);
        assert_eq!(module(&a, &["gone", "y"]), None);
        assert_eq!(module(&a, &["one"]), Some(Module::Package));
        assert_eq!(module(&a, &[]), Some(Module::Folder));
        assert_eq!(module(&ProjectPath::root(), &[]), Some(Module::Folder));
        project.write("__init__.py", "");
        let later = Files::new(&context);
        let root = later.folders.module(&ProjectPath::root(), &[]);
        assert_eq!(root, Some(Module::Package));
        let tree = files.tree().unwrap();
        assert_eq!(tree.end(&a, &["one", "y"]), Some(Module::Package));
        assert_eq!(tree.end(&a, &["two", "y"]), None);
        assert_eq!(tree.end(&b, &["two"]), Some(Module::Folder));
        assert!(Module::Folder < Module::File);
    }

    #[test]
    fn a_file_is_read_once() {
        let project = Project::new(&[("a.py", "a")]);
        let context = project.context();
        let files = Files::new(&context);
        let path = ProjectPath::new("a.py").unwrap();
        let first = files.tokens(&path).unwrap();
        assert!(Rc::ptr_eq(&first, &files.keep(&path, Tokens::of("b"))));
        assert!(files.tokens(&ProjectPath::new("b.py").unwrap()).is_err());
    }
}
