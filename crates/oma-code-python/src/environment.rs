//! Where the modules come from that a file imports: packages that are installed for it, and packages that the
//! repository has itself.

use std::cell::{OnceCell, RefCell};
use std::collections::HashMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::{env, fs, io};

use oma_code_core::{ProjectPath, Refusal};
use toml::Table;

use crate::around::Around;
use crate::files::{Files, Module};
use crate::settings;
use crate::setup::Step;
use crate::tokens::{Kind, Tokens};

/// The usual names of an environment beside the files it is for.
const NAMES: [&str; 2] = [".venv", "venv"];

/// An environment with installed packages.
#[derive(Debug, PartialEq, Eq)]
pub struct Installed {
    pub folder: PathBuf,
    /// Where its packages lie.
    pub sites: Vec<PathBuf>,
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
        let inside = real(folder).ok();
        for (site, _) in &sites {
            links.read(site, inside.as_deref());
        }
        Some(Self {
            folder: folder.to_path_buf(),
            is_virtual,
            home: setting(&["home"]).map(str::to_owned),
            version: version.or_else(|| sites.iter().find_map(|(_, version)| version.clone())),
            sites: sites.into_iter().map(|(site, _)| site).collect(),
            linked: links.linked,
            hooked: links.hooked,
        })
    }

    /// Is a module with this name installed?
    pub fn has(&self, name: &str) -> bool {
        let file = format!("{name}.py");
        let mut sites = self.sites.iter();
        sites.any(|site| site.join(name).is_dir() || site.join(&file).is_file())
    }
}

/// The folders for packages in an environment, with the version of Python where the path has it.
fn sites(folder: &Path) -> Vec<(PathBuf, Option<String>)> {
    let version = |name: &str| {
        let version = name.strip_prefix("python");
        let version = version.or_else(|| name.strip_prefix("pypy"));
        version.map(str::to_owned)
    };
    let libraries = entries(&folder.join("lib"), version).into_iter();
    let mut sites: Vec<_> = libraries
        .map(|(library, version)| (library.join("site-packages"), Some(version)))
        .collect();
    // As on Windows.
    sites.push((folder.join("Lib").join("site-packages"), None));
    sites.retain(|(site, _)| site.is_dir());
    sites
}

/// What lies in a folder and counts by its name, with what the name says, in the order of the names. Nothing when
/// the folder cannot be read.
fn entries<T>(folder: &Path, by_name: impl Fn(&str) -> Option<T>) -> Vec<(PathBuf, T)> {
    let all = fs::read_dir(folder).into_iter().flatten().flatten();
    let counting = all.map(|entry| entry.file_name()).filter_map(|name| {
        let said = by_name(&name.to_string_lossy())?;
        Some((name, said))
    });
    let mut counting: Vec<_> = counting.collect();
    counting.sort_by(|(one, _), (other, _)| one.cmp(other));
    let counting = counting.into_iter();
    counting
        .map(|(name, said)| (folder.join(name), said))
        .collect()
}

#[derive(Default)]
struct Links {
    linked: Vec<PathBuf>,
    hooked: Vec<PathBuf>,
}

/// The two kinds of files that lead to a package elsewhere.
enum Link {
    Path,
    Hook,
}

impl Link {
    fn by_name(name: &str) -> Option<Self> {
        if name.ends_with(".pth") {
            Some(Self::Path)
        } else {
            (name.starts_with("__editable__") && name.ends_with(".py")).then_some(Self::Hook)
        }
    }
}

impl Links {
    fn read(&mut self, site: &Path, environment: Option<&Path>) {
        // Everything else in there are the packages, and that can be hundreds.
        for (file, link) in entries(site, Link::by_name) {
            let text = fs::read_to_string(&file).unwrap_or_default();
            let (found, known) = match link {
                Link::Path => (linked(&text), &mut self.linked),
                Link::Hook => (hooked(&text), &mut self.hooked),
            };
            for folder in found {
                // What lies in the environment came from elsewhere, also as a link.
                if let Ok(folder) = real(&site.join(folder))
                    && folder.is_dir()
                    && !environment.is_some_and(|inside| folder.starts_with(inside))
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
    /// Those that come before all others for these files.
    pub first: Vec<PathBuf>,
}

/// Adds a number to the group with this key.
fn put<K: PartialEq>(groups: &mut Vec<(K, Vec<usize>)>, key: K, number: usize) {
    match groups.iter_mut().find(|(known, _)| *known == key) {
        Some((_, numbers)) => numbers.push(number),
        None => groups.push((key, vec![number])),
    }
}

impl<'f> Environments<'f> {
    pub fn new(files: &'f Files<'f>) -> Self {
        Self::with(files, |name| env::var_os(name))
    }

    pub fn with(files: &'f Files<'f>, variable: fn(&str) -> Option<OsString>) -> Self {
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
    pub fn groups(
        &self,
        files: &[ProjectPath],
        step: Step,
    ) -> Result<Vec<(Modules, Vec<usize>)>, Refusal> {
        if files.is_empty() {
            return Ok(vec![]);
        }
        let mut environments = Vec::new();
        for (number, path) in files.iter().enumerate() {
            put(&mut environments, self.of(path), number);
        }
        let root = self.files.context.root();
        let roots = settings::roots(self.files);
        let mut groups = Vec::new();
        for (installed, numbers) in environments {
            let own = match installed.as_deref() {
                Some(installed) if self.has_own(installed) => {
                    [&installed.linked[..], &installed.hooked].concat()
                }
                // No package of the repository is installed.
                _ => {
                    let files = numbers.iter().map(|number| &files[*number]);
                    let sources = self.sources(files, &roots)?;
                    sources.iter().map(|folder| root.absolute(folder)).collect()
                }
            };
            let shown = installed.as_deref().filter(|_| step == Step::Real);
            let is_behind =
                |folder: &&PathBuf| shown.is_none_or(|installed| installed.linked.contains(folder));
            let (behind, before): (Vec<_>, Vec<_>) = own.iter().partition(is_behind);
            let inside = |folders: Vec<&PathBuf>| {
                let folders = folders.into_iter();
                folders
                    .filter_map(|folder| root.relative(folder))
                    .collect::<Vec<_>>()
            };
            let before = [inside(before), roots.clone()].concat();
            let around = Around::new(self.files, before, inside(behind), shown);
            let mut parts = Vec::new();
            for number in numbers {
                put(&mut parts, around.first(&files[number]), number);
            }
            groups.extend(parts.into_iter().map(|(first, numbers)| {
                let modules = Modules {
                    installed: installed.clone(),
                    own: own.clone(),
                    first,
                };
                (modules, numbers)
            }));
        }
        Ok(groups)
    }

    /// Has somebody installed a package of the repository in this environment?
    fn has_own(&self, installed: &Installed) -> bool {
        let mut own = installed.linked.iter().chain(&installed.hooked);
        own.any(|folder| self.files.context.root().relative(folder).is_some())
    }

    /// The folders from which modules are imported, as the build settings say it.
    ///
    /// Where a package has its tests beside its modules, everybody would see them, and the tests of one package hide
    /// those of the others. So such a folder counts only when it alone has a module that a file needs and does
    /// not find near itself.
    fn sources<'p>(
        &self,
        files: impl Iterator<Item = &'p ProjectPath>,
        roots: &[ProjectPath],
    ) -> Result<Vec<ProjectPath>, Refusal> {
        let (mut sources, mut flat) = (Vec::new(), Vec::new());
        for package in self.packages()? {
            for source in &package.sources {
                if *source != package.folder {
                    sources.push(source.clone());
                } else if !source.is_root() {
                    // The root of the project is seen anyway.
                    flat.push(source);
                }
            }
        }
        if flat.is_empty() {
            return Ok(sources);
        }
        let tree = self.files.tree()?;
        for path in files {
            let Ok(tokens) = self.files.tokens(path) else {
                continue;
            };
            let imports = tokens.imports().iter().filter(|import| import.dots == 0);
            for (module, _) in imports.flat_map(|import| tokens.modules(import)) {
                if !tree.has(&module) {
                    continue;
                }
                let known = roots.iter().map(|root| tree.end(root, &module)).max();
                let known = known.flatten();
                if known > Some(Module::Folder) {
                    continue;
                }
                // The folder `core` around a package `core` is no package yet.
                let mut owners = flat.iter().filter(|flat| tree.end(flat, &module) > known);
                if let (Some(owner), None) = (owners.next(), owners.next())
                    && !(known.is_none() && path.is_within(owner))
                    && !sources.contains(owner)
                {
                    sources.push((*owner).clone());
                }
            }
        }
        Ok(sources)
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

    /// The modules of files that see the same ones.
    fn modules(environments: &Environments, files: &[&str]) -> Modules {
        let files: Vec<_> = files.iter().map(|file| path(file)).collect();
        let mut groups = environments.groups(&files, Step::Hidden).unwrap();
        assert_eq!(groups.len(), 1, "{groups:?}");
        groups.remove(0).0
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
        let modules = modules(&environments, &["main.py"]);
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
            ("four/tests/test_four.py", "import four, server\n"),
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
            ("apps/api/setup.py", "from setuptools import setup\n"),
            ("apps/api/server.py", ""),
            ("apps/api/tests/test_server.py", "import server\n"),
            (
                "use.py",
                "import four, tests.util\nfrom three.a import b\nfrom .two import c\n",
            ),
        ]);
        let context = project.context();
        let files = Files::new(&context);
        let environments = Environments::with(&files, nothing);
        let own = |file: &str| {
            let modules = modules(&environments, &[file]);
            assert_eq!(modules.installed, None);
            shown(&project, &modules.own)
        };
        let always = ["five/py", "one/src", "six/source", "two/lib"];
        // Both have `tests`, so nobody can say whose are meant.
        assert_eq!(own("use.py"), [&always[..], &["four", "three"]].concat());
        // In the root `four` is only the folder around the module.
        assert_eq!(
            own("four/tests/test_four.py"),
            [&always[..], &["four", "apps/api"]].concat()
        );
        // The nearest folder with this module is found without us.
        assert_eq!(own("apps/api/tests/test_server.py"), always);
        assert_eq!(own("one/src/one/__init__.py"), always);
    }
}
