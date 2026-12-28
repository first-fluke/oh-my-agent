//! Where the modules come from that a file imports: packages that are installed for it, and packages that the
//! repository has itself.

use std::borrow::Borrow;
use std::cell::{OnceCell, RefCell};
use std::collections::BTreeSet;
use std::collections::hash_map::Entry;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::{env, fs, io};

use oma_code_core::uri::to_path;
use oma_code_core::{ProjectPath, Refusal, Root, parallel};
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};
use toml::Table;

use crate::around::Around;
use crate::files::{Files, Module, PACKAGE, module_at, tool};
use crate::missing::Missing;
use crate::settings;
use crate::setup::Step;
use crate::tokens::{Kind, Tokens};
use crate::ty::{self, Seen};
use crate::walk::{About, Unsure, Walk};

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
    /// The first parts of the names of all files and folders among the packages.
    pub names: HashSet<String>,
    /// Those that were copied here from the project.
    pub copied: OnceCell<HashSet<String>>,
    /// The same as `names` for each folder in which somebody has looked for a module.
    pub listed: RefCell<HashMap<PathBuf, HashSet<String>>>,
}

/// Where a search ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum End {
    /// At a file or package that does not have the rest. Nobody looks elsewhere for it.
    Before,
    /// At the module.
    There,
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
            names: links.names,
            copied: OnceCell::new(),
            listed: RefCell::default(),
        })
    }

    /// Is a module with this name installed?
    pub fn has(&self, name: &str) -> bool {
        self.names.contains(name)
    }

    /// Where a search for `a.b` through the installed packages ends. Nothing when it goes on: there is no `a`, or only a
    /// plain folder without `b`.
    pub fn finds(&self, module: &[&str]) -> Option<End> {
        if !self.has(module.first()?) {
            return None;
        }
        let module_in = |folder: &Path, name: &str| {
            let list = || {
                let names = entries(folder, |entry| first_name(entry).map(str::to_owned));
                names.into_iter().map(|(_, name)| name).collect()
            };
            let mut listed = self.listed.borrow_mut();
            let names: &HashSet<_> = listed.entry(folder.to_owned()).or_insert_with(list);
            // One that is compiled has another ending, and stubs can lie in `a-stubs`.
            let find = || module_at(&folder.join(name)).unwrap_or(Module::File);
            names.contains(name).then(find)
        };
        let ends = self.sites.iter().filter_map(|site| {
            let mut folder = site.clone();
            let mut end = None;
            for (number, name) in module.iter().enumerate() {
                let is_last = number + 1 == module.len();
                match module_in(&folder, name) {
                    None => return end,
                    Some(Module::Folder) if is_last => return end,
                    Some(_) if is_last => return Some(End::There),
                    Some(Module::File) => return Some(End::Before),
                    Some(Module::Package) => end = Some(End::Before),
                    Some(Module::Folder) => {}
                }
                folder.push(name);
            }
            None
        });
        ends.max()
    }

    /// Is this file a copy of one of the project?
    pub fn has_copy(&self, file: &Path, root: &Root) -> bool {
        let first = among_packages(file).and_then(|path| path.iter().next());
        let name = first.and_then(OsStr::to_str).and_then(first_name);
        name.is_some_and(|name| self.is_copied(name, root))
    }

    /// Was the module with this name copied here from the project? Then nobody means another one than that of the
    /// project.
    pub fn is_copied(&self, name: &str, root: &Root) -> bool {
        let find = || {
            let is_package = |entry: &str| entry.ends_with(".dist-info").then_some(());
            let packages = self.sites.iter().flat_map(|site| entries(site, is_package));
            let ours = packages.filter_map(|(folder, ())| {
                let text = |file: &str| fs::read_to_string(folder.join(file)).unwrap_or_default();
                let from = serde_json::from_str::<serde_json::Value>(&text("direct_url.json"));
                let from = to_path(from.ok()?.get("url")?.as_str()?)?;
                root.relative(&from).map(|_| text("RECORD"))
            });
            let mut names = HashSet::default();
            for record in ours {
                let files = record
                    .lines()
                    .filter_map(|line| line.split(['/', ',']).next());
                names.extend(files.filter_map(first_name).map(str::to_owned));
            }
            names
        };
        self.copied.get_or_init(find).contains(name)
    }
}

/// Does this path lie among the packages of an environment? Then this is where it begins there.
pub fn among_packages(path: &Path) -> Option<&Path> {
    let is_site = |name: &OsStr| name == "site-packages" || name == "dist-packages";
    let mut above = path.ancestors();
    let site = above.find(|folder| folder.file_name().is_some_and(is_site))?;
    path.strip_prefix(site).ok()
}

/// The name by which a file or folder among the packages is imported. Nothing for what is no module: a link to the
/// sources of `shop` can be called `shop.pth`.
fn first_name(entry: &str) -> Option<&str> {
    let (name, endings) = entry.split_once('.').unwrap_or((entry, ""));
    let ending = endings.rsplit('.').next().unwrap_or_default();
    let is_module = matches!(ending, "" | "py" | "pyi" | "pyc" | "so" | "pyd");
    is_module.then(|| name.strip_suffix("-stubs").unwrap_or(name))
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
fn entries<T>(folder: &Path, mut by_name: impl FnMut(&str) -> Option<T>) -> Vec<(PathBuf, T)> {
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
    names: HashSet<String>,
}

/// The two kinds of files that lead to a package elsewhere.
enum Link {
    Path,
    Hook,
}

impl Link {
    fn by_name(name: &str) -> Option<Self> {
        let is_hook = ["__editable__", "_editable_impl_"]
            .iter()
            .any(|start| name.starts_with(start) && name.ends_with(".py"));
        if name.ends_with(".pth") {
            Some(Self::Path)
        } else {
            is_hook.then_some(Self::Hook)
        }
    }
}

impl Links {
    fn read(&mut self, site: &Path, environment: Option<&Path>) {
        // Everything else in there are the packages, and that can be hundreds.
        let by_name = |name: &str| {
            self.names.extend(first_name(name).map(str::to_owned));
            Link::by_name(name)
        };
        for (file, link) in entries(site, by_name) {
            let text = fs::read_to_string(&file).unwrap_or_default();
            let (found, known) = match link {
                Link::Path => (linked(&text), &mut self.linked),
                Link::Hook => (hooked(&text), &mut self.hooked),
            };
            for folder in found {
                // What lies in the environment came from elsewhere, also as a link.
                if let Ok(folder) = real(&site.join(folder))
                    && folder.is_dir()
                    && !is_among_links(&folder)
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

/// The hook of setuptools has two tables: the folder of each package behind its name, and the same for each folder in
/// them without an `__init__.py`. That of the package `editables` has the file of each package or module behind its name.
/// A module is searched from as many folders above as its name has parts. Where the folder is called otherwise, no search
/// comes to it.
fn hooked(text: &str) -> Vec<PathBuf> {
    let tokens = Tokens::of(text);
    let texts = (0..tokens.len()).filter(|token| tokens.kind(*token) == Some(Kind::Text));
    let mut module = PathBuf::new();
    let folders = texts.filter_map(|token| {
        let written = text[tokens.content(token)].replace("\\\\", "\\");
        let place = Path::new(&written);
        if !place.is_absolute() {
            module = written.split('.').collect();
            return None;
        }
        let file = written.strip_suffix(".py").map(Path::new);
        let place = match file {
            Some(file) if file.ends_with("__init__") => file.parent()?,
            Some(file) => file,
            None => place,
        };
        let is_found = place.ends_with(&module);
        let folder = is_found.then(|| place.ancestors().nth(module.iter().count()))??;
        Some(folder.to_path_buf())
    });
    folders.collect()
}

/// Does this lie in the folder where setuptools makes a link to each file of a package? It does so in its strict mode.
pub fn is_among_links(path: &Path) -> bool {
    let mut parts = path.components();
    parts.any(|part| {
        part.as_os_str()
            .to_string_lossy()
            .starts_with("__editable__.")
    })
}

/// The path without links, in the form in which programs on Windows understand it.
pub fn real(path: &Path) -> io::Result<PathBuf> {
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

/// The packages of the project, and the files that say where they are.
struct Packages {
    settings: Rc<[ProjectPath]>,
    all: Rc<[Package]>,
}

/// All environments that a question has to do with.
pub struct Environments<'f> {
    files: &'f Files<'f>,
    variable: fn(&str) -> Option<OsString>,
    active: OnceCell<Option<Rc<Installed>>>,
    beside: RefCell<HashMap<PathBuf, Option<Rc<Installed>>>>,
    packages: RefCell<Option<Packages>>,
    about: About,
    /// Files in which nothing is asked but what the names of the question mean.
    plain: HashSet<ProjectPath>,
    /// The files in which some `ty` has followed imports.
    used: RefCell<HashSet<ProjectPath>>,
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

/// In which order `ty` searches the folders.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Order {
    /// In the same one for all files, as it is right for most of them. So one `ty` is enough.
    Shared,
    /// For each file first in those that it needs.
    Own,
}

/// The rounds of a question about names. What one cannot answer is asked again in a later one.
///
/// First without the installed packages: that answers most questions, and costs a small part of the time. At last once more
/// what only then turned out to need another order of the folders.
pub const ROUNDS: [(Step, Order); 4] = [
    (Step::Hidden, Order::Shared),
    (Step::Hidden, Order::Own),
    (Step::Real, Order::Own),
    (Step::Real, Order::Own),
];

/// The round in which a place is asked again. Nothing when none can help.
pub fn next_round(round: usize, needs_order: bool, is_open: bool) -> Option<usize> {
    let real = ROUNDS.iter().position(|(step, _)| *step == Step::Real);
    let next = if needs_order {
        round + 1
    } else {
        real.filter(|real| is_open && round < *real)?
    };
    (next < ROUNDS.len()).then_some(next)
}

/// Files that have the same environment.
pub struct Alike<'f> {
    installed: Option<Rc<Installed>>,
    /// Folders from which packages of the repository are imported.
    own: Vec<PathBuf>,
    /// Where their imports lead.
    pub around: Rc<Around<'f>>,
    /// The numbers of the files.
    pub numbers: Vec<usize>,
}

/// Files that can share a `ty`.
pub struct Group<'f> {
    pub modules: Modules,
    /// The numbers of the files, each as often as somebody asks about it, and the files themselves.
    pub numbers: Vec<usize>,
    files: BTreeSet<ProjectPath>,
    pub around: Rc<Around<'f>>,
    /// The folders that come before all others.
    first: Vec<ProjectPath>,
}

impl Group<'_> {
    pub fn missing(&self) -> Missing<'_> {
        Missing::new(&self.around)
    }
}

/// What can mean something else than `ty` has said.
pub struct Checked {
    pub unsure: HashMap<ProjectPath, Unsure>,
    /// For these files it can help when other folders come first.
    pub again: HashSet<ProjectPath>,
    /// It depends on files that were read on a guess. So it is right only when `ty` needed them, and nobody knows that.
    pub is_guess: bool,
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
            packages: RefCell::default(),
            about: About::default(),
            plain: HashSet::default(),
            used: RefCell::default(),
        }
    }

    /// Says what the question is about. In some files its names only stand for themselves, so no other import counts
    /// there, and more files can share a `ty`.
    pub fn about(mut self, about: About, plain: HashSet<ProjectPath>) -> Self {
        (self.about, self.plain) = (about, plain);
        self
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

    /// Puts files together that have the same environment, for a `ty` that begins in this folder. What they import is read
    /// from the texts in `view`.
    pub fn alike<'v>(
        &self,
        view: &'v Files<'v>,
        files: &[ProjectPath],
        folder: &ProjectPath,
        step: Step,
    ) -> Result<Vec<Alike<'v>>, Refusal> {
        if files.is_empty() {
            return Ok(vec![]);
        }
        let mut environments = Vec::<(_, Vec<_>)>::new();
        for (number, path) in files.iter().enumerate() {
            let installed = self.of(path);
            match environments
                .iter_mut()
                .find(|(known, _)| *known == installed)
            {
                Some((_, numbers)) => numbers.push(number),
                None => environments.push((installed, vec![number])),
            }
        }
        let root = self.files.context.root();
        let search = settings::folders(self.files, folder);
        let named = [&search.further[..], &search.roots].concat();
        let mut all = Vec::new();
        for (installed, numbers) in environments {
            let mut own = match installed.as_deref() {
                Some(installed) if self.has_own(installed) => {
                    [&installed.linked[..], &installed.hooked].concat()
                }
                // No package of the repository is installed.
                _ => {
                    let files = numbers.iter().map(|number| &files[*number]);
                    let sources = self.sources(view, files, &named)?;
                    sources.iter().map(|folder| root.absolute(folder)).collect()
                }
            };
            // `ty` searches in the roots by itself. One in which it also has to search for another reason is none any more.
            own.retain(|folder| {
                let folder = root.relative(folder);
                folder.is_none_or(|folder| !search.roots.contains(&folder))
            });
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
            let seen = [inside(before), inside(behind)];
            let around = Around::new(view, folder.clone(), &search, seen, installed.clone(), step);
            all.push(Alike {
                installed,
                own,
                around: Rc::new(around),
                numbers,
            });
        }
        Ok(all)
    }

    /// Puts files together that see the same modules when `ty` begins in this folder. Each group needs one of its own.
    /// What they import is read from the texts in `view`.
    pub fn groups<'v>(
        &self,
        view: &'v Files<'v>,
        files: &[ProjectPath],
        folder: &ProjectPath,
        (step, order): (Step, Order),
    ) -> Result<Vec<Group<'v>>, Refusal> {
        let alike = self.alike(view, files, folder, step)?;
        Ok(self.groups_of(alike, files, order))
    }

    /// The same for files that are already put together by their environments.
    pub fn groups_of<'v>(
        &self,
        alike: Vec<Alike<'v>>,
        files: &[ProjectPath],
        order: Order,
    ) -> Vec<Group<'v>> {
        let root = self.files.context.root();
        let mut groups = Vec::new();
        for alike in alike {
            let Alike {
                installed,
                own,
                around,
                numbers,
            } = alike;
            let paths: BTreeSet<_> = numbers.iter().map(|number| &files[*number]).collect();
            let used = self.used.borrow();
            // One order for all goes by their own imports. Whether it is right shows afterwards.
            let used = (order == Order::Own).then_some(&*used);
            let walk = Walk::new(&around, self.starts(&paths), &self.about, used, None);
            let mut firsts = walk.first();
            let shared = (order == Order::Shared).then(|| walk.shared(&firsts));
            let mut here = Vec::<Group>::new();
            let mut known = HashMap::default();
            for path in paths {
                let first = firsts.remove(path).unwrap_or_default();
                let first = shared.clone().unwrap_or(first);
                let same = here.iter().position(|group| group.first == first);
                let group = same.unwrap_or_else(|| {
                    let absolute = first.iter().map(|folder| root.absolute(folder));
                    here.push(Group {
                        modules: Modules {
                            installed: installed.clone(),
                            own: own.clone(),
                            first: absolute.collect(),
                        },
                        numbers: vec![],
                        files: BTreeSet::new(),
                        around: Rc::clone(&around),
                        first,
                    });
                    here.len() - 1
                });
                here[group].files.insert(path.clone());
                known.insert(path, group);
            }
            for number in numbers {
                here[known[&files[number]]].numbers.push(number);
            }
            groups.extend(here);
        }
        groups
    }

    /// Before `ty` has said which imports it follows all of them count, except in the plain files.
    fn starts<'p, F: Borrow<ProjectPath> + 'p>(
        &self,
        files: impl IntoIterator<Item = &'p F>,
    ) -> impl Iterator<Item = (ProjectPath, bool)> {
        let files = files.into_iter().map(Borrow::borrow);
        files.map(|path| (path.clone(), !self.plain.contains(path)))
    }

    /// What can lead elsewhere in the files of a group, as far as their own imports tell it before `ty` is asked.
    pub fn unsure(&self, group: &Group) -> HashMap<ProjectPath, Unsure> {
        let starts = self.starts(&group.files);
        let used = Some(&HashSet::default());
        let walk = Walk::new(&group.around, starts, &self.about, used, None);
        walk.unsure(&group.first)
    }

    /// Looks at what the `ty` for a group has `seen`: which of its imports lead elsewhere than they mean?
    pub fn check(&self, group: &Group, seen: Seen) -> Checked {
        let about = About {
            names: &self.about.names | &seen.names,
            ..self.about
        };
        let files = &group.files | &seen.asked;
        let unsure = |read: Option<&ty::Read>| {
            let starts = files.iter().map(|path| (path.clone(), false));
            let walk = Walk::new(&group.around, starts, &about, Some(&seen.used), read);
            walk.unsure(&group.first)
        };
        let read = seen.read.as_ref();
        let all = unsure(read);
        // More files can only make more of it unsure.
        let is_guess = !all.is_empty() && !seen.guessed.is_empty() && {
            let read = read.into_iter().flatten();
            let read = read.filter(|(path, _)| !seen.guessed.contains(*path));
            let read = read.map(|(path, left_out)| (path.clone(), left_out.clone()));
            all != unsure(Some(&read.collect()))
        };
        let unsure = all;
        let mut used = self.used.borrow_mut();
        used.extend(seen.used);
        let mut again = HashSet::default();
        if !unsure.is_empty() {
            let walk = Walk::new(
                &group.around,
                self.starts(unsure.keys()),
                &about,
                Some(&used),
                // In another order `ty` reads other files.
                None,
            );
            again = walk.changed(&group.first);
        }
        Checked {
            unsure,
            again,
            is_guess,
        }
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
        view: &Files,
        files: impl Iterator<Item = &'p ProjectPath>,
        roots: &[ProjectPath],
    ) -> Result<Vec<ProjectPath>, Refusal> {
        let packages = self.packages()?;
        let (mut sources, mut flat) = (Vec::new(), Vec::new());
        for package in &*packages {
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
        // Many files import the same.
        let mut known = HashMap::default();
        for path in files {
            let Ok(tokens) = view.tokens(path) else {
                continue;
            };
            let imports = tokens.imports().iter().filter(|import| import.dots == 0);
            for (module, _) in imports.flat_map(|import| tokens.modules(import)) {
                let (is_nowhere, owner) = match known.entry(module.join(".")) {
                    Entry::Occupied(known) => *known.get(),
                    Entry::Vacant(new) => *new.insert(self.owner(&module, roots, &flat)?),
                };
                if let Some(owner) = owner
                    && !(is_nowhere && path.is_within(owner))
                    && !sources.contains(owner)
                {
                    sources.push(owner.clone());
                }
            }
        }
        Ok(sources)
    }

    /// Whether these roots have nothing for a module, and the only one of these packages that has more for it than they have.
    fn owner<'p>(
        &self,
        module: &[&str],
        roots: &[ProjectPath],
        packages: &[&'p ProjectPath],
    ) -> Result<(bool, Option<&'p ProjectPath>), Refusal> {
        let mut known = None;
        for root in roots {
            known = known.max(self.files.end(root, module)?);
        }
        let mut owners = Vec::new();
        if known <= Some(Module::Folder) {
            for package in packages {
                // The folder `core` around a package `core` is no package yet.
                if self.files.end(package, module)? > known {
                    owners.push(*package);
                }
            }
        }
        let owner = match owners[..] {
            [owner] => Some(owner),
            _ => None,
        };
        Ok((known.is_none(), owner))
    }

    fn packages(&self) -> Result<Rc<[Package]>, Refusal> {
        let settings = self.files.settings()?;
        if let Some(known) = &*self.packages.borrow()
            && Rc::ptr_eq(&known.settings, &settings)
        {
            return Ok(known.all.clone());
        }
        // All of these are read below, or found missing. One after the other that would take longer than everything else here.
        let around = settings.iter().map(ProjectPath::folder);
        let around: BTreeSet<_> = around
            .flat_map(|folder| PACKAGE.map(|name| folder.join(name)))
            .flatten()
            .collect();
        let context = self.files.context;
        parallel(&Vec::from_iter(around), |_, path| drop(context.read(path)));
        let mut packages = Vec::<Package>::new();
        for path in &*settings {
            let folder = path.folder();
            if self.is_package(path) && packages.last().is_none_or(|last| last.folder != folder) {
                let sources = layout(self.files, &folder);
                packages.push(Package { folder, sources });
            }
        }
        let all: Rc<[_]> = packages.into();
        let known = Packages {
            settings,
            all: all.clone(),
        };
        self.packages.replace(Some(known));
        Ok(all)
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
}

/// The folders from which the modules of a package are imported: what its build settings say, else `src`, else its
/// folder.
pub fn layout(files: &Files, folder: &ProjectPath) -> Vec<ProjectPath> {
    let settings = folder.join("pyproject.toml").expect("a name is a path");
    let settings = files.table(&settings).unwrap_or_default();
    let root = files.context.root();
    let is_folder = |path: &ProjectPath| root.absolute(path).is_dir();
    let mut named = named_sources(&settings);
    for file in ["setup.cfg", "setup.py"] {
        let file = folder.join(file).expect("a name is a path");
        let of_all = |(name, folder): (String, String)| name.is_empty().then_some(folder);
        named.extend(files.package_dirs(&file).into_iter().filter_map(of_all));
    }
    let mut sources = Vec::new();
    for named in named {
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
    let is_module = || {
        ["__init__.py", "__init__.pyi"].iter().any(|name| {
            let file = source.join(name).expect("a name is a path");
            root.absolute(&file).is_file()
        })
    };
    if is_folder(&source) && !is_module() {
        vec![source]
    } else {
        vec![folder.clone()]
    }
}

/// The folders that the build settings of a package name as the place of its modules.
fn named_sources(settings: &Table) -> Vec<String> {
    let text = |value: &toml::Value| value.as_str().map(str::to_owned);
    let one = |at: &[&str]| tool(settings, at).and_then(text);
    let many = |at: &[&str]| {
        let list = tool(settings, at).and_then(toml::Value::as_array);
        list.map(Vec::as_slice).unwrap_or_default()
    };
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
    let packages = many(&["hatch", "build", "targets", "wheel", "packages"]).iter();
    let packages = packages.chain(many(&["scikit-build", "wheel", "packages"]));
    named.extend(packages.filter_map(text).map(|package| {
        // These name the package itself.
        let package = package.trim_end_matches('/');
        let folder = package.rsplit_once('/').map_or(".", |(folder, _)| folder);
        folder.to_owned()
    }));
    named
}

#[cfg(test)]
mod tests {
    use oma_code_core::testing::Project;
    use oma_code_core::uri;

    use super::*;
    use crate::testing::{environment, path, site};

    fn nothing(_: &str) -> Option<OsString> {
        None
    }

    /// The modules of files that see the same ones.
    fn modules(view: &Files, environments: &Environments, files: &[&str]) -> Modules {
        let files: Vec<_> = files.iter().map(|file| path(file)).collect();
        let mut groups = environments
            .groups(
                view,
                &files,
                &ProjectPath::root(),
                (Step::Hidden, Order::Own),
            )
            .unwrap();
        assert_eq!(groups.len(), 1);
        groups.remove(0).modules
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
            ("packages/b/b/texts/b.txt", ""),
            ("packages/c/pyproject.toml", "[project]\n"),
            ("packages/d/shared/d/__init__.py", ""),
            ("packages/e/source/__init__.py", ""),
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
        let hook = format!(
            "MAPPING: dict[str, str] = {{'b': {:?}, 'shared.d': {:?}, 'e': {:?}}}\n\
             NAMESPACES: dict[str, list[str]] = {{'b.texts': [{:?}], 'shared': []}}\n",
            inside("packages/b/b"),
            inside("packages/d/shared/d"),
            // No search for its name comes to this folder.
            inside("packages/e/source"),
            inside("packages/b/b/texts"),
        );
        project.write(
            &format!("{}/__editable___b_finder.py", site(".venv")),
            &hook,
        );
        let context = project.context();
        let files = Files::new(&context);
        let environments = Environments::with(&files, nothing);
        let modules = modules(&files, &environments, &["main.py"]);
        assert_eq!(
            shown(&project, &modules.own),
            ["packages/a/src", "packages/b", "packages/d"]
        );
        let installed = modules.installed.unwrap();
        assert!(installed.is_virtual);
        assert_eq!(shown(&project, &installed.linked), ["packages/a/src"]);
    }

    /// hatchling and pdm-backend can use a hook of the package `editables`. It names the files.
    #[test]
    fn packages_that_editables_links() {
        let project = Project::new(&[
            ("packages/a/src/a/__init__.py", ""),
            ("packages/b/b.py", ""),
            ("packages/c/source/__init__.py", ""),
            ("main.py", ""),
        ]);
        let place = |path: &str| project.root().path().join(path).display().to_string();
        let hook = format!(
            "from editables.redirector import RedirectingFinder as F\nF.install()\n\
             F.map_module('a', {:?})\nF.map_module('b', {:?})\nF.map_module('c', {:?})",
            place("packages/a/src/a/__init__.py"),
            place("packages/b/b.py"),
            place("packages/c/source/__init__.py"),
        );
        environment(&project, ".venv", "_editable_impl_a.py", &hook);
        let context = project.context();
        let files = Files::new(&context);
        let environments = Environments::with(&files, nothing);
        let modules = modules(&files, &environments, &["main.py"]);
        assert_eq!(
            shown(&project, &modules.own),
            ["packages/a/src", "packages/b"]
        );
    }

    /// In its strict mode setuptools makes a folder with links to all files of a package. That is no place of its own.
    #[test]
    fn packages_that_are_a_folder_of_links() {
        let project = Project::new(&[
            ("shop/pyproject.toml", "[project]\n"),
            ("shop/src/shop/cart.py", ""),
            ("shop/build/__editable__.shop-1.0/shop/cart.py", ""),
            ("main.py", ""),
        ]);
        let tree = "shop/build/__editable__.shop-1.0";
        let tree = project.root().path().join(tree).display().to_string();
        environment(&project, ".venv", "__editable__.shop-1.0.pth", &tree);
        let context = project.context();
        let files = Files::new(&context);
        let environments = Environments::with(&files, nothing);
        let modules = modules(&files, &environments, &["main.py"]);
        assert_eq!(shown(&project, &modules.own), ["shop/src"]);
    }

    #[test]
    fn modules_that_are_installed() {
        let project = Project::new(&[]);
        let other = project.root().path().with_extension("other");
        for file in [
            "package/__init__.py",
            "package/part.py",
            "file.py",
            "plain/deep/x.py",
            "plain/quick.abi3.so",
            "fast.cpython-312-darwin.so",
            "typed-stubs/__init__.pyi",
            "shop/__init__.py",
            "linked.pth",
        ] {
            environment(&project, ".venv", file, "");
        }
        let address = |folder: &Path| {
            let from = serde_json::json!({ "url": uri::from_path(folder) });
            from.to_string()
        };
        let here = address(&project.root().path().join("packages/shop"));
        for (package, from, record) in [
            (
                "shop-1.0",
                here,
                "shop/__init__.py,sha256=x,0\nshop_tools.py,,\n",
            ),
            ("package-1.0", address(&other), "package/__init__.py,,\n"),
            ("file-1.0", "{}".to_owned(), "file.py,,\n"),
        ] {
            let file = |name| format!("{package}.dist-info/{name}");
            environment(&project, ".venv", &file("direct_url.json"), &from);
            environment(&project, ".venv", &file("RECORD"), record);
        }
        let installed = Installed::at(&project.root().path().join(".venv")).unwrap();
        for (module, found) in [
            ("package", Some(End::There)),
            ("package.part", Some(End::There)),
            // It is a package, and nobody looks elsewhere for what it does not have.
            ("package.gone", Some(End::Before)),
            ("package.gone.x", Some(End::Before)),
            ("package.part.x", Some(End::Before)),
            ("file", Some(End::There)),
            ("file.x", Some(End::Before)),
            // Others can have more of a plain folder.
            ("plain", None),
            ("plain.deep", None),
            ("plain.deep.x", Some(End::There)),
            ("plain.gone", None),
            // These have no source.
            ("plain.quick", Some(End::There)),
            ("fast", Some(End::There)),
            ("typed", Some(End::There)),
            // This one is only a link.
            ("linked", None),
            ("linked.x", None),
            ("gone", None),
        ] {
            let parts: Vec<_> = module.split('.').collect();
            assert_eq!(installed.finds(&parts), found, "{module}");
        }
        // Only two of them come from this project.
        for (name, is_copied) in [
            ("shop", true),
            ("shop_tools", true),
            ("package", false),
            ("file", false),
            ("gone", false),
        ] {
            assert_eq!(
                installed.is_copied(name, project.root()),
                is_copied,
                "{name}"
            );
        }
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
            (
                "eight/pyproject.toml",
                "[project]\n[tool.scikit-build]\nwheel.packages = ['code/eight']\n",
            ),
            ("eight/code/eight/__init__.py", ""),
            (
                "nine/setup.cfg",
                "[metadata]\n[options]\npackage_dir =\n    = lib\npackages = find:\n",
            ),
            ("nine/lib/nine.py", ""),
            (
                "ten/setup.py",
                "from setuptools import setup\nsetup(package_dir={'': 'lib'}, name='ten')\n",
            ),
            ("ten/lib/ten.py", ""),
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
            let modules = modules(&files, &environments, &[file]);
            assert_eq!(modules.installed, None);
            shown(&project, &modules.own)
        };
        let always = [
            "eight/code",
            "five/py",
            "nine/lib",
            "one/src",
            "six/source",
            "ten/lib",
            "two/lib",
        ];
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
