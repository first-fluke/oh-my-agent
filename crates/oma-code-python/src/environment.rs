//! Where the modules come from that a file imports: packages that are installed for it, and packages that the
//! repository has itself.

use std::cell::{OnceCell, RefCell};
use std::collections::HashMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::{env, fs, io};

use oma_code_core::{Language, ProjectPath, Refusal};
use toml::Table;

use crate::files::Files;
use crate::tokens::{Kind, Tokens};

/// The usual names of an environment beside the files it is for.
const NAMES: [&str; 2] = [".venv", "venv"];

/// An environment with installed packages.
#[derive(Debug, PartialEq, Eq)]
pub struct Installed {
    pub folder: PathBuf,
    /// Made with `venv`, `virtualenv` or `uv`: not where the interpreter itself is installed.
    pub is_virtual: bool,
    /// The folder of the interpreter it was made with. The source of the standard library lies near it.
    pub home: Option<String>,
    pub version: Option<String>,
    /// Packages that are installed as a link to their source: folders in a `.pth` file, which `ty` reads.
    pub linked: Vec<PathBuf>,
    /// The same, but known only to a hook that Python runs at its start. `ty` runs nothing.
    pub hooked: Vec<PathBuf>,
}

impl Installed {
    /// Reads an environment. Nothing when there are no packages in this folder.
    fn at(folder: &Path) -> Option<Self> {
        let sites = sites(folder);
        if sites.is_empty() {
            return None;
        }
        let config = fs::read_to_string(folder.join("pyvenv.cfg"));
        let is_virtual = config.is_ok();
        let config = config.unwrap_or_default();
        let setting = |names: &[&str]| {
            config.lines().find_map(|line| {
                let (name, value) = line.split_once('=')?;
                names.contains(&name.trim()).then(|| value.trim())
            })
        };
        let version = setting(&["version_info", "version"]).map(|version| {
            let parts: Vec<_> = version.split('.').take(2).collect();
            parts.join(".")
        });
        let mut links = Links::default();
        for (site, _) in &sites {
            links.read(site, folder);
        }
        Some(Self {
            folder: folder.to_path_buf(),
            is_virtual,
            home: setting(&["home"]).map(str::to_owned),
            version: version.or_else(|| sites.into_iter().find_map(|(_, version)| version)),
            linked: links.linked,
            hooked: links.hooked,
        })
    }
}

/// The folders for packages in an environment, with the version of Python where the path has it.
fn sites(folder: &Path) -> Vec<(PathBuf, Option<String>)> {
    let mut sites = Vec::new();
    for entry in entries(&folder.join("lib")) {
        let name = entry.file_name().unwrap_or_default().to_string_lossy();
        let version = name
            .strip_prefix("python")
            .or_else(|| name.strip_prefix("pypy"));
        if let Some(version) = version {
            sites.push((entry.join("site-packages"), Some(version.to_owned())));
        }
    }
    // As on Windows.
    sites.push((folder.join("Lib").join("site-packages"), None));
    sites.retain(|(site, _)| site.is_dir());
    sites
}

/// What lies in a folder, in the order of the names. Nothing when it cannot be read.
fn entries(folder: &Path) -> Vec<PathBuf> {
    let entries = fs::read_dir(folder).into_iter().flatten().flatten();
    let mut paths: Vec<_> = entries.map(|entry| entry.path()).collect();
    paths.sort();
    paths
}

#[derive(Default)]
struct Links {
    linked: Vec<PathBuf>,
    hooked: Vec<PathBuf>,
}

impl Links {
    fn read(&mut self, site: &Path, environment: &Path) {
        for file in entries(site) {
            let name = file.file_name().unwrap_or_default().to_string_lossy();
            let is_hook = name.starts_with("__editable__") && name.ends_with(".py");
            if !is_hook && !name.ends_with(".pth") {
                continue;
            }
            let text = fs::read_to_string(&file).unwrap_or_default();
            let found = if is_hook {
                hooked(&text)
            } else {
                linked(&text)
            };
            let known = if is_hook {
                &mut self.hooked
            } else {
                &mut self.linked
            };
            for folder in found {
                // What lies in the environment came from elsewhere, also as a link.
                if let Ok(folder) = real(&site.join(folder))
                    && folder.is_dir()
                    && !real(environment).is_ok_and(|inside| folder.starts_with(inside))
                    && !known.contains(&folder)
                {
                    known.push(folder);
                }
            }
        }
    }
}

/// The folders in a `.pth` file. Its other lines are code that Python runs at its start.
fn linked(text: &str) -> Vec<PathBuf> {
    let lines = text.lines().map(str::trim_end);
    let folders = lines.filter(|line| {
        let is_code = line.starts_with("import ") || line.starts_with("import\t");
        !(line.is_empty() || line.starts_with('#') || is_code)
    });
    folders.map(PathBuf::from).collect()
}

/// The hook of setuptools has a table: the name of each package and the folder where it lies. Its modules
/// are imported from the folder around that one.
fn hooked(text: &str) -> Vec<PathBuf> {
    let tokens = Tokens::of(text);
    let texts = (0..tokens.len()).filter(|token| tokens.kind(*token) == Some(Kind::Text));
    let folders = texts.filter_map(|token| {
        let written = text[tokens.content(token)].replace("\\\\", "\\");
        let package = Path::new(&written);
        let folder = package.is_absolute().then(|| package.parent())??;
        Some(folder.to_path_buf())
    });
    folders.collect()
}

/// The path without links, in the form in which programs on Windows understand it.
fn real(path: &Path) -> io::Result<PathBuf> {
    let real = path.canonicalize()?;
    let plain = real.to_str().and_then(|text| text.strip_prefix(r"\\?\"));
    Ok(match plain {
        Some(plain) if plain.as_bytes().get(1) == Some(&b':') => PathBuf::from(plain),
        _ => real,
    })
}

/// A folder of the repository that is a package with build settings of its own.
#[derive(Debug, PartialEq, Eq)]
struct Package {
    folder: ProjectPath,
    /// The folders from which its modules are imported. This can be the folder itself: then the tests and
    /// all else that lies beside the modules can be imported as well.
    sources: Vec<ProjectPath>,
}

/// All environments that a question has to do with.
pub struct Environments<'f> {
    files: &'f Files<'f>,
    variable: fn(&str) -> Option<OsString>,
    active: OnceCell<Option<Rc<Installed>>>,
    beside: RefCell<HashMap<PathBuf, Option<Rc<Installed>>>>,
    packages: OnceCell<Vec<Package>>,
}

/// Where some files get their modules from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Modules {
    pub installed: Option<Rc<Installed>>,
    /// Folders from which packages of the repository are imported.
    pub own: Vec<PathBuf>,
}

impl<'f> Environments<'f> {
    pub fn new(files: &'f Files<'f>) -> Self {
        Self::with(files, |name| env::var_os(name))
    }

    fn with(files: &'f Files<'f>, variable: fn(&str) -> Option<OsString>) -> Self {
        Self {
            files,
            variable,
            active: OnceCell::new(),
            beside: RefCell::default(),
            packages: OnceCell::new(),
        }
    }

    /// The nearest environment above a file, also above the root of the project; without one that of the
    /// shell, and at last that of the Python on the path.
    pub fn of(&self, path: &ProjectPath) -> Option<Rc<Installed>> {
        let file = self.files.context.root().absolute(path);
        let above = file.ancestors().skip(1);
        above
            .map(|folder| self.beside(folder))
            .find(Option::is_some)
            .unwrap_or_else(|| self.active())
    }

    fn beside(&self, folder: &Path) -> Option<Rc<Installed>> {
        let known = self.beside.borrow().get(folder).cloned();
        known.unwrap_or_else(|| {
            let names = NAMES.iter().map(|name| folder.join(name));
            let found = names
                .filter(|folder| folder.join("pyvenv.cfg").is_file())
                .find_map(|folder| Installed::at(&folder))
                .map(Rc::new);
            let mut known = self.beside.borrow_mut();
            known.insert(folder.to_path_buf(), found.clone());
            found
        })
    }

    fn active(&self) -> Option<Rc<Installed>> {
        let find = || {
            let named = ["VIRTUAL_ENV", "CONDA_PREFIX"].iter().filter_map(|name| {
                let folder = (self.variable)(name).filter(|folder| !folder.is_empty())?;
                Installed::at(Path::new(&folder))
            });
            named.map(Rc::new).next().or_else(|| {
                let path = (self.variable)("PATH")?;
                env::split_paths(&path).find_map(|folder| {
                    let program = format!("python3{}", env::consts::EXE_SUFFIX);
                    let program = folder.join(program).canonicalize().ok()?;
                    let mut above = program.ancestors().skip(1).take(2);
                    above.find_map(Installed::at).map(Rc::new)
                })
            })
        };
        self.active.get_or_init(find).clone()
    }

    /// Puts files together that see the same modules, by their numbers. Each group needs a `ty` of its own.
    pub fn groups(&self, files: &[ProjectPath]) -> Result<Vec<(Modules, Vec<usize>)>, Refusal> {
        let mut groups = Vec::<((Option<Rc<Installed>>, Option<ProjectPath>), Vec<usize>)>::new();
        for (number, path) in files.iter().enumerate() {
            let installed = self.of(path);
            let is_linked = installed
                .as_deref()
                .is_some_and(|found| self.has_own(found));
            let around = if is_linked { None } else { self.around(path)? };
            let key = (installed, around);
            match groups.iter_mut().find(|(known, _)| *known == key) {
                Some((_, numbers)) => numbers.push(number),
                None => groups.push((key, vec![number])),
            }
        }
        let groups = groups.into_iter().map(|(_, numbers)| {
            let files: Vec<_> = numbers
                .iter()
                .map(|number| files[*number].clone())
                .collect();
            Ok((self.modules(&files)?, numbers))
        });
        groups.collect()
    }

    /// Has somebody installed a package of the repository in this environment?
    fn has_own(&self, installed: &Installed) -> bool {
        let mut own = installed.linked.iter().chain(&installed.hooked);
        own.any(|folder| self.files.context.root().relative(folder).is_some())
    }

    /// What `ty` must know to find the packages of the repository from these files. The first of them is the one
    /// that the question is about.
    pub fn modules(&self, files: &[ProjectPath]) -> Result<Modules, Refusal> {
        let mut own = Vec::new();
        let mut seen = Vec::<Rc<Installed>>::new();
        for path in files {
            let installed = self.of(path).filter(|installed| !seen.contains(installed));
            seen.extend(installed);
        }
        for folder in seen
            .iter()
            .flat_map(|found| found.linked.iter().chain(&found.hooked))
        {
            if !own.contains(folder) {
                own.push(folder.clone());
            }
        }
        if !seen.iter().any(|installed| self.has_own(installed)) {
            // No package of the repository is installed.
            for folder in self.sources(files)? {
                own.push(self.files.context.root().absolute(&folder));
            }
        }
        Ok(Modules {
            installed: files.first().and_then(|path| self.of(path)),
            own,
        })
    }

    /// The folders from which modules are imported, as the build settings say it.
    ///
    /// Of the packages whose folder has its tests beside its modules only those count that a file here needs: the one
    /// around the asked file, and those that alone have a module that one of the files imports. The tests of
    /// all packages would hide each other.
    fn sources(&self, files: &[ProjectPath]) -> Result<Vec<ProjectPath>, Refusal> {
        let mut sources = Vec::new();
        for package in self.packages()? {
            let named = package
                .sources
                .iter()
                .filter(|source| **source != package.folder);
            sources.extend(named.cloned());
        }
        let flat: Vec<_> = self.flat()?.cloned().collect();
        let around = match files.first() {
            Some(asked) => self.around(asked)?,
            None => None,
        };
        let mut chosen: Vec<_> = around.into_iter().collect();
        if flat.len() > chosen.len() {
            let owners = self.owners(&flat)?;
            for path in files {
                let Ok(tokens) = self.files.tokens(path) else {
                    continue;
                };
                for import in tokens.imports().iter().filter(|import| import.dots == 0) {
                    let from = import.module.first().copied();
                    let plain = import.names.iter().filter_map(|(parts, _)| parts.first());
                    let first: Vec<_> = match from {
                        Some(first) => vec![first],
                        None => plain.copied().collect(),
                    };
                    for first in first {
                        if let Some([owner]) = owners.get(tokens.text(first)).map(Vec::as_slice)
                            && !chosen.contains(owner)
                        {
                            chosen.push(owner.clone());
                        }
                    }
                }
            }
        }
        sources.extend(chosen);
        Ok(sources)
    }

    /// The packages that have their modules directly in their folder. The root of the project is seen anyway.
    fn flat(&self) -> Result<impl Iterator<Item = &ProjectPath>, Refusal> {
        let flat = self.packages()?.iter().filter(|package| {
            !package.folder.is_root() && package.sources.contains(&package.folder)
        });
        Ok(flat.map(|package| &package.folder))
    }

    /// The nearest of them around a file.
    fn around(&self, path: &ProjectPath) -> Result<Option<ProjectPath>, Refusal> {
        let around = self.flat()?.filter(|folder| path.is_within(folder));
        let nearest = around.max_by_key(|folder| folder.as_str().len());
        Ok(nearest.cloned())
    }

    /// The modules that lie directly in one of these folders, with all folders that have them.
    fn owners(
        &self,
        folders: &[ProjectPath],
    ) -> Result<HashMap<String, Vec<ProjectPath>>, Refusal> {
        let mut owners = HashMap::<String, Vec<ProjectPath>>::new();
        for path in self.files.all()? {
            if Language::of(&path) != Some(Language::Python) {
                continue;
            }
            for folder in folders.iter().filter(|folder| path.is_within(folder)) {
                let inside = &path.as_str()[folder.as_str().len() + 1..];
                let first = inside.split(['/', '.']).next().unwrap_or_default();
                let owners = owners.entry(first.to_owned()).or_default();
                if owners.last() != Some(folder) {
                    owners.push(folder.clone());
                }
            }
        }
        Ok(owners)
    }

    fn packages(&self) -> Result<&[Package], Refusal> {
        if let Some(known) = self.packages.get() {
            return Ok(known);
        }
        let mut packages = Vec::<Package>::new();
        for path in self.files.all()? {
            let is_package = match path.name() {
                "pyproject.toml" | "setup.cfg" | "setup.py" => self.is_package(&path),
                _ => false,
            };
            let folder = path.folder();
            if is_package && packages.last().is_none_or(|last| last.folder != folder) {
                let sources = self.layout(&folder);
                packages.push(Package { folder, sources });
            }
        }
        Ok(self.packages.get_or_init(|| packages))
    }

    /// Does this file say how its folder is built?
    fn is_package(&self, path: &ProjectPath) -> bool {
        let Ok(text) = self.files.context.read(path) else {
            return false;
        };
        let text = text.as_str();
        let tables = ["[project]", "[build-system]", "[metadata]", "[tool.poetry]"];
        let mut lines = text.lines().map(str::trim_end);
        match path.name() {
            "setup.py" => text.contains("setuptools") || text.contains("distutils"),
            _ => lines.any(|line| tables.contains(&line)),
        }
    }

    /// The folders from which the modules of a package are imported: what its build settings say, else `src`,
    /// else its folder.
    fn layout(&self, folder: &ProjectPath) -> Vec<ProjectPath> {
        let settings = folder.join("pyproject.toml").expect("a name is a path");
        let settings = self.files.table(&settings).unwrap_or_default();
        let is_folder = |path: &ProjectPath| self.files.context.root().absolute(path).is_dir();
        let mut sources = Vec::new();
        for named in named_sources(&settings) {
            if let Ok(source) = folder.join(&named)
                && is_folder(&source)
                && !sources.contains(&source)
            {
                sources.push(source);
            }
        }
        if !sources.is_empty() {
            return sources;
        }
        let source = folder.join("src").expect("a name is a path");
        let is_module = ["__init__.py", "__init__.pyi"].iter().any(|name| {
            let file = source.join(name).expect("a name is a path");
            self.files.context.root().absolute(&file).is_file()
        });
        if is_folder(&source) && !is_module {
            vec![source]
        } else {
            vec![folder.clone()]
        }
    }
}

/// The folders that the build settings of a package name as the place of its modules.
fn named_sources(settings: &Table) -> Vec<String> {
    let at = |keys: &[&str]| {
        let (first, rest) = keys.split_first()?;
        let mut value = settings.get("tool")?.get(first)?;
        for key in rest {
            value = value.get(key)?;
        }
        Some(value)
    };
    let one = |keys: &[&str]| at(keys).and_then(toml::Value::as_str).map(str::to_owned);
    let many = |keys: &[&str]| {
        let list = at(keys).and_then(toml::Value::as_array);
        list.map(Vec::as_slice).unwrap_or_default()
    };
    let text = |value: &toml::Value| value.as_str().map(str::to_owned);
    let mut named = Vec::new();
    let found = many(&["setuptools", "packages", "find", "where"]);
    named.extend(found.iter().filter_map(text));
    named.extend(one(&["setuptools", "package-dir", ""]));
    named.extend(one(&["pdm", "build", "package-dir"]));
    named.extend(one(&["uv", "build-backend", "module-root"]));
    named.extend(one(&["maturin", "python-source"]));
    let packages = many(&["poetry", "packages"]).iter();
    named.extend(packages.map(|package| {
        let from = package.get("from").and_then(toml::Value::as_str);
        from.unwrap_or(".").to_owned()
    }));
    let packages = many(&["hatch", "build", "targets", "wheel", "packages"]);
    named.extend(packages.iter().filter_map(text).map(|package| {
        // This one names the package itself.
        let package = package.trim_end_matches('/');
        let folder = package.rsplit_once('/').map_or(".", |(folder, _)| folder);
        folder.to_owned()
    }));
    named
}

#[cfg(test)]
mod tests {
    use oma_code_core::testing::Project;

    use super::*;
    use crate::testing::{environment, path, site};

    fn nothing(_: &str) -> Option<OsString> {
        None
    }

    fn shown(project: &Project, own: &[PathBuf]) -> Vec<String> {
        let inside = own.iter().map(|folder| project.root().relative(folder));
        inside.map(|path| path.unwrap().to_string()).collect()
    }

    #[test]
    fn the_nearest_environment_counts() {
        let project = Project::new(&[("apps/api/src/main.py", ""), ("apps/web/main.py", "")]);
        environment(&project, "apps/api/venv", "a.pth", "");
        environment(&project, ".venv", "a.pth", "");
        project.write("apps/web/.venv/pyvenv.cfg", "home = nowhere\n");
        let context = project.context();
        let files = Files::new(&context);
        let environments = Environments::with(&files, nothing);
        let folder = |file: &str| {
            let installed = environments.of(&path(file)).unwrap();
            let folder = context.root().relative(&installed.folder).unwrap();
            folder.to_string()
        };
        assert_eq!(folder("apps/api/src/main.py"), "apps/api/venv");
        // One without a place for packages is none.
        assert_eq!(folder("apps/web/main.py"), ".venv");
        let installed = environments.of(&path("a.py")).unwrap();
        assert_eq!(installed.version.as_deref(), Some("3.12"));
        assert_eq!(installed.home.as_deref(), Some("/somewhere/bin"));
    }

    #[test]
    fn the_environment_of_the_shell() {
        let project = Project::new(&[("one/a.py", "")]);
        environment(&project, "active", "a.pth", "");
        let context = project
            .context_in(oma_code_core::Root::open(&project.root().path().join("one")).unwrap());
        let files = Files::new(&context);
        thread_local!(static ACTIVE: RefCell<OsString> = RefCell::default());
        ACTIVE.set(project.root().path().join("active").into_os_string());
        let environments = Environments::with(&files, |name| {
            (name == "VIRTUAL_ENV").then(|| ACTIVE.with_borrow(OsString::clone))
        });
        let installed = environments.of(&path("a.py")).unwrap();
        assert!(installed.folder.ends_with("active"));
        assert!(
            Environments::with(&files, nothing)
                .of(&path("a.py"))
                .is_none()
        );
        // Without any, that of the Python on the path.
        let python = format!("active/bin/python3{}", env::consts::EXE_SUFFIX);
        project.write(&python, "");
        ACTIVE.set(project.root().path().join("active/bin").into_os_string());
        let environments = Environments::with(&files, |name| {
            (name == "PATH").then(|| ACTIVE.with_borrow(OsString::clone))
        });
        let installed = environments.of(&path("a.py")).unwrap();
        assert!(installed.folder.ends_with("active"));
    }

    #[test]
    fn packages_that_are_installed_as_links() {
        let project = Project::new(&[
            ("packages/a/src/a/__init__.py", ""),
            ("packages/b/b/__init__.py", ""),
            ("packages/c/pyproject.toml", "[project]\n"),
            ("main.py", ""),
        ]);
        let root = project.root().path().to_path_buf();
        let inside = |path: &str| root.join(path).display().to_string();
        let links = format!(
            "import os; os.system('')\n# packages\n{}\n{}\n../../../../nothing\n",
            inside("packages/a/src"),
            inside(".venv/src/vendored"),
        );
        environment(&project, ".venv", "links.pth", &links);
        project.write(".venv/src/vendored/v.py", "");
        let hook = format!("MAPPING = {{'b': {:?}}}\n", inside("packages/b/b"));
        project.write(
            &format!("{}/__editable___b_finder.py", site(".venv")),
            &hook,
        );
        let context = project.context();
        let files = Files::new(&context);
        let environments = Environments::with(&files, nothing);
        let modules = environments.modules(&[path("main.py")]).unwrap();
        assert_eq!(
            shown(&project, &modules.own),
            ["packages/a/src", "packages/b"]
        );
        let installed = modules.installed.unwrap();
        assert!(installed.is_virtual);
        assert_eq!(shown(&project, &installed.linked), ["packages/a/src"]);
    }

    #[test]
    fn packages_that_are_not_installed() {
        let project = Project::new(&[
            ("pyproject.toml", "[tool.black]\n"),
            ("one/pyproject.toml", "[project]\nname = 'one'\n"),
            ("one/src/one/__init__.py", ""),
            (
                "two/pyproject.toml",
                "[build-system]\n[tool.setuptools.packages.find]\nwhere = ['lib']\n",
            ),
            ("two/lib/two.py", ""),
            ("three/setup.py", "from setuptools import setup\n"),
            ("three/three/__init__.py", ""),
            ("three/tests/util.py", ""),
            ("four/setup.cfg", "[metadata]\n"),
            ("four/four.py", ""),
            ("four/tests/util.py", ""),
            (
                "five/pyproject.toml",
                "[tool.poetry]\npackages = [{ include = 'five', from = 'py' }, { include = 'x' }]\n",
            ),
            ("five/py/five/__init__.py", ""),
            (
                "six/pyproject.toml",
                "[project]\n[tool.hatch.build.targets.wheel]\npackages = ['source/six']\n",
            ),
            ("six/source/six/__init__.py", ""),
            ("seven/pyproject.toml", "[project\n"),
            (
                "use.py",
                "import four, tests.util\nfrom three.a import b\nfrom .two import c\n",
            ),
        ]);
        let context = project.context();
        let files = Files::new(&context);
        let environments = Environments::with(&files, nothing);
        let own = |file: &str| {
            let modules = environments.modules(&[path(file)]).unwrap();
            assert_eq!(modules.installed, None);
            shown(&project, &modules.own)
        };
        let always = ["five/py", "one/src", "six/source", "two/lib"];
        // Both have `tests`, so nobody can say whose are meant.
        assert_eq!(own("use.py"), [&always[..], &["four", "three"]].concat());
        assert_eq!(own("four/tests/util.py"), [&always[..], &["four"]].concat());
        assert_eq!(own("one/src/one/__init__.py"), always);
    }
}
