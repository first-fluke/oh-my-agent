//! `ty`: the type checker, which works in this process for one question.
//!
//! It gets its settings and all places at once, and reads the files by itself. One place that it cannot answer does not
//! spoil the others.

use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::slice;
use std::sync::Arc;

use oma_code_core::{
    Context, Flag, OwnWork, Position, ProjectPath, Reason, Refusal, Severity, SourceText, Span,
    Unread, own_memory_mb,
};
use oma_code_memory::free_mb;
use oma_code_syntax::Outline;
use oma_code_ty::{About, File, Found, Known, Project, Settings};
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};

use crate::environment::{Installed, among_packages, is_among_links, real};
use crate::files::Files;
use crate::setup::{Setup, Temporary, unwritable};
use crate::tokens::{in_name, name_at};
use crate::typeshed;

/// The memory that `ty` needs for a question as a rule.
const USUAL_MB: u32 = 50;

/// What `ty` says about one of many things that it was asked, or why it could not.
pub type Said<T> = Result<T, String>;

/// A place in a file of the project, as an offset in its text.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Spot {
    pub path: ProjectPath,
    pub offset: usize,
}

impl Spot {
    pub fn new(path: &ProjectPath, offset: usize) -> Self {
        Self {
            path: path.clone(),
            offset,
        }
    }
}

/// What `ty` leads to.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Target {
    /// A name in a file of the project.
    Inside(Spot),
    /// A whole file of the project.
    Module(ProjectPath),
    /// In a package, or in the standard library. The files of the library have only a name, and [`Ty::keep`] puts them
    /// on the disk.
    Outside(PathBuf, Position),
}

impl Target {
    /// The file of the project that it leads to.
    pub fn path(&self) -> Option<&ProjectPath> {
        match self {
            Self::Inside(Spot { path, .. }) | Self::Module(path) => Some(path),
            Self::Outside(..) => None,
        }
    }
}

/// What is known about a value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Type {
    /// It is made from the class at this place, or is the class itself.
    Class(Target),
    /// It can have what was asked, whatever that is: nobody knows its type, or it is some module, a mock, or a
    /// `Mapping`, and every `TypedDict` is one.
    Any,
    /// A value that is declared as an `object` can be anything as well, but a class has nothing from it.
    Object,
    /// `ty` thinks that the program never comes here.
    Never,
    /// A function, or a type that stands for others.
    Other,
}

/// What `ty` says about a stretch of a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub span: Span,
    pub severity: Severity,
    pub code: Option<String>,
    pub message: String,
}

/// What `ty` has looked at for its answers.
#[derive(Debug, Default)]
pub struct Seen {
    /// The files that it was asked about, and the names at the places there.
    pub asked: BTreeSet<ProjectPath>,
    pub names: BTreeSet<String>,
    /// The files of the project in which it has followed imports.
    pub used: HashSet<ProjectPath>,
    /// All files of the project that it has read, each with the parts that it did not look at. Nothing when that says
    /// nothing, because others have a say in the answers as well.
    pub read: Option<Read>,
    /// Those of them that another thread has read on a guess. Perhaps `ty` did not need them.
    pub guessed: HashSet<ProjectPath>,
}

pub type Read = HashMap<ProjectPath, Vec<Range<usize>>>;

/// `ty` with a project in memory.
pub struct Ty<'c> {
    context: &'c Context,
    /// Its part of the memory that all questions share.
    _work: OwnWork,
    /// It goes only with this.
    project: Option<Project>,
    /// The texts with which it answers, as far as somebody has asked about them.
    opened: HashMap<ProjectPath, Arc<SourceText>>,
    /// The files that it has named.
    named: HashMap<File, Named>,
    /// The texts of files with the types of Python.
    types: RefCell<HashMap<PathBuf, Option<Arc<SourceText>>>>,
    /// The files and names that it was asked about.
    asked: BTreeSet<ProjectPath>,
    names: BTreeSet<String>,
    /// Where the names at these places are declared, as long as every file keeps its text.
    declared: HashMap<Spot, Said<Vec<Target>>>,
    /// The packages that it sees.
    installed: Option<Rc<Installed>>,
    /// They go when `ty` is gone.
    _temporary: Vec<Temporary>,
}

enum Named {
    Inside(ProjectPath),
    Outside(PathBuf),
    /// A file of the project that lies in the environment once more, and nobody knows which one.
    Copy(PathBuf),
}

impl<'c> Ty<'c> {
    /// Looks at the project, or at the part of it that this folder is.
    pub fn begin(
        context: &'c Context,
        folder: &ProjectPath,
        setup: Setup,
    ) -> Result<Self, Refusal> {
        Self::with(context, folder, setup, false)
    }

    /// The same for a `ty` that does one thing after the other, for whoever compares what it says about two texts.
    /// Otherwise, where types need each other in a circle, it depends on the fastest thread whether there
    /// is an error, and how `ty` words it. Many files take longer in this way.
    pub fn begin_steady(
        context: &'c Context,
        folder: &ProjectPath,
        setup: Setup,
    ) -> Result<Self, Refusal> {
        Self::with(context, folder, setup, true)
    }

    fn with(
        context: &'c Context,
        folder: &ProjectPath,
        mut setup: Setup,
        is_steady: bool,
    ) -> Result<Self, Refusal> {
        #[cfg(test)]
        crate::testing::may_ask_ty()?;
        Project::clear();
        let work = context.work(USUAL_MB)?;
        let environment = setup.environment.as_deref();
        let (root, reader) = (context.root().clone(), context.reader());
        let known = Known::new(move |file| {
            // Nobody else reads the packages, and these texts stay until the question has its answer.
            let path = root
                .relative(file)
                .filter(|_| among_packages(file).is_none())?;
            reader.read(&path).ok()
        });
        let settings = Settings {
            folder: in_unicode(&context.root().absolute(folder))?,
            environment: environment.map(in_unicode).transpose()?,
            known,
            own: setup.options["configuration"].take(),
            is_steady,
            is_brief: setup.is_brief,
            may_guess: setup.may_guess,
            limit_mb: context.limits().memory_mb,
            has_mb: own_memory_mb,
            free_mb,
        };
        Ok(Self {
            context,
            _work: work,
            project: Some(Project::begin(settings).map_err(failed)?),
            opened: HashMap::default(),
            named: HashMap::default(),
            types: RefCell::default(),
            asked: BTreeSet::new(),
            names: BTreeSet::new(),
            declared: HashMap::default(),
            installed: setup.installed,
            _temporary: setup.temporary,
        })
    }

    fn project(&mut self) -> &mut Project {
        self.project.as_mut().expect("nobody has dropped this")
    }

    /// What it has looked at for everything that it has answered so far.
    pub fn seen(&mut self) -> Result<Seen, Refusal> {
        if self.asked.is_empty() {
            return Ok(Seen::default());
        }
        let followed = self.project().followed().into_iter();
        let used = followed.filter_map(|file| in_project(self.context, Path::new(&file)));
        let used: HashSet<_> = used.collect();
        let mut guessed = HashSet::default();
        let read = self.project().read().map(|read| {
            let read = read.into_iter();
            let read = read.filter_map(|(file, read)| {
                let path = in_project(self.context, Path::new(&file))?;
                // Nobody follows an import on a guess.
                if read.is_guess && !used.contains(&path) {
                    guessed.insert(path.clone());
                }
                Some((path, read.left_out))
            });
            read.collect()
        });
        Ok(Seen {
            used,
            read,
            guessed,
            asked: self.asked.clone(),
            names: self.names.clone(),
        })
    }

    /// Reads the text that the places in this file mean. `ty` reads the file in the same way by itself.
    pub fn open(&mut self, path: &ProjectPath) -> Result<(), Refusal> {
        if !self.opened.contains_key(path) {
            self.opened.insert(path.clone(), self.context.read(path)?);
        }
        Ok(())
    }

    pub fn set_present(&mut self, path: &ProjectPath, present: bool) -> Result<(), Refusal> {
        let file = self.absolute(path)?;
        self.project().set_present(&file, present).map_err(failed)
    }

    /// Gives `ty` another text for a file than the one on the disk.
    pub fn write(&mut self, path: &ProjectPath, text: Arc<SourceText>) -> Result<(), Refusal> {
        let file = self.absolute(path)?;
        let written = self.project().write(&file, text.as_str());
        written.map_err(failed)?;
        self.declared.clear();
        self.opened.insert(path.clone(), text);
        Ok(())
    }

    /// Where the names at these places are declared. Imports on the way are followed, and the parameter of a test
    /// leads to the fixture that it asks for. A search comes to most places more than once, but `ty` is asked once.
    pub fn definitions(&mut self, spots: &[Spot]) -> Result<Vec<Said<Vec<Target>>>, Refusal> {
        let is_new = |spot: &&Spot| !self.declared.contains_key(spot);
        let new: BTreeSet<_> = spots.iter().filter(is_new).cloned().collect();
        if !new.is_empty() {
            let new = Vec::from_iter(new);
            let all = self.asked_definitions(&new)?;
            self.declared.extend(new.into_iter().zip(all));
        }
        Ok(spots
            .iter()
            .map(|spot| self.declared[spot].clone())
            .collect())
    }

    fn asked_definitions(&mut self, spots: &[Spot]) -> Result<Vec<Said<Vec<Target>>>, Refusal> {
        let mut all = self.about_places(About::Declaration, spots)?;
        self.go_on(spots, &mut all, |spot, declared| {
            // Only the second question knows fixtures and the source of a stub. For a name that is declared in its
            // own file alone, `ty` has asked itself.
            let is_itself =
                |target: &Target| matches!(target, Target::Inside(there) if there == spot);
            let is_elsewhere = |target: &Target| target.path() != Some(&spot.path);
            declared
                .iter()
                .any(|target| target.path().is_some_and(is_stub))
                || declared.iter().any(is_itself) && declared.iter().any(is_elsewhere)
        })?;
        // Many places lead to the same declaration.
        let mut known = HashMap::default();
        for targets in all.iter_mut().flatten() {
            targets.retain(|target| {
                let known = known.entry(target.clone());
                !*known.or_insert_with_key(|target| self.is_of_another(target))
            });
        }
        Ok(all)
    }

    /// Goes on to the source where a name is declared in a stub of Python or of a package.
    pub fn sources(
        &mut self,
        spots: &[Spot],
        all: &mut [Said<Vec<Target>>],
    ) -> Result<(), Refusal> {
        self.go_on(spots, all, |_, declared| {
            declared.iter().any(|target| target.path().is_none())
        })
    }

    /// Puts the files with the types of Python to where they stay, and leads there.
    pub fn keep(&self, all: &mut [Said<Vec<Target>>]) {
        for said in all {
            let kept = said.iter_mut().flatten().try_for_each(|target| {
                if let Target::Outside(file, _) = target
                    && let Some(text) = self.brought(file)
                {
                    *file = typeshed::keep(file, text.as_str())?;
                }
                Ok(())
            });
            if let Err(error) = kept {
                *said = Err(unwritable(&error));
            }
        }
    }

    /// Asks a second time where the declarations are like this.
    ///
    /// `ty` finds the source of a stub by the name of its module alone, and that can be another one with this name. So
    /// the source counts only when it belongs to the stub.
    fn go_on(
        &mut self,
        spots: &[Spot],
        all: &mut [Said<Vec<Target>>],
        has_more: impl Fn(&Spot, &[Target]) -> bool,
    ) -> Result<(), Refusal> {
        let places = all.iter().zip(spots).enumerate();
        let places = places.filter(|(_, (declared, spot))| {
            declared
                .as_ref()
                .is_ok_and(|declared| has_more(spot, declared))
        });
        let (places, spots): (Vec<_>, Vec<_>) =
            places.map(|(at, (_, spot))| (at, spot.clone())).unzip();
        if places.is_empty() {
            return Ok(());
        }
        let further = self.about_places(About::Definition, &spots)?;
        for (at, further) in places.into_iter().zip(further) {
            let (Ok(declared), Ok(further)) = (&all[at], further) else {
                continue;
            };
            if further.is_empty() {
                continue;
            }
            let is_known = |target: &&Target| {
                let name = target.path().map(module);
                declared
                    .iter()
                    .any(|known| known.path().map(module) == name)
            };
            let stub = declared
                .iter()
                .find(|target| target.path().is_none_or(is_stub));
            let other = further.iter().find(|target| !is_known(target));
            all[at] = match stub.zip(other) {
                None => Ok(further),
                Some((stub, other)) => match stub.path().zip(other.path()) {
                    Some((stub, other)) => Err(format!(
                        "nobody knows whether {stub} is the stub of {other}"
                    )),
                    None => continue,
                },
            };
        }
        Ok(())
    }

    /// For `ty` the first parameter of every method is the object, and what the method puts into it declares
    /// attributes of the class. In a static method it is something else.
    fn is_of_another(&self, target: &Target) -> bool {
        let Target::Inside(Spot { path, offset }) = target else {
            return false;
        };
        let Ok(text) = self.text(path) else {
            return false;
        };
        let before = text.as_str()[..*offset].trim_end().strip_suffix('.');
        let object = before.and_then(|before| before.rsplit(|c| !in_name(c)).next());
        if matches!(object, None | Some("self")) {
            return false;
        }
        let line = text.position(*offset).line();
        Outline::of(self.context, path).is_ok_and(|outline| {
            let mut methods = outline.all().iter();
            methods.any(|method| {
                method.flags.contains(&Flag::Static)
                    && (method.start_line..=method.end_line).contains(&line)
            })
        })
    }

    /// Where the types of the values at these places are declared.
    pub fn type_definitions(&mut self, spots: &[Spot]) -> Result<Vec<Said<Vec<Target>>>, Refusal> {
        self.about_places(About::Type, spots)
    }

    /// Does this target from [`type_definitions`](Self::type_definitions) say that the program never comes here?
    pub fn is_never(&self, target: &Target) -> bool {
        self.type_at(target.clone()) == Type::Never
    }

    /// What the values at these places are: several where it can be one or the other, and nothing for what is
    /// written nowhere, like the method `get` of a `TypedDict`.
    pub fn types(&mut self, spots: &[Spot]) -> Result<Vec<Said<Vec<Type>>>, Refusal> {
        let all = self.type_definitions(spots)?;
        let all = all.into_iter().map(|targets| {
            let targets = targets?.into_iter();
            Ok(targets.map(|target| self.type_at(target)).collect())
        });
        Ok(all.collect())
    }

    /// The modules that the names at these places stand for. Of `shop.cart.Cart` this alone leads from `cart` to its file.
    pub fn modules(&mut self, spots: &[Spot]) -> Result<Vec<Option<Target>>, Refusal> {
        let all = self.about_places(About::Type, spots)?;
        let all = all.into_iter().zip(spots).map(|(types, spot)| {
            let text = self.text(&spot.path).ok()?;
            let name = name_at(text.as_str(), spot.offset);
            types.ok()?.into_iter().find_map(|target| match target {
                // The range that `ty` gives is the whole file.
                Target::Inside(Spot { path, offset: 0 }) | Target::Module(path)
                    if is_called(Path::new(path.as_str()), name) =>
                {
                    Some(Target::Module(path))
                }
                Target::Outside(file, Position::START) if is_called(&file, name) => {
                    Some(Target::Outside(file, Position::START))
                }
                _ => None,
            })
        });
        Ok(all.collect())
    }

    /// What the declaration of a type says about its values.
    fn type_at(&self, target: Target) -> Type {
        let (text, offset, file) = match &target {
            Target::Module(_) => return Type::Any,
            Target::Inside(spot) => {
                let text = self.text(&spot.path).ok();
                (text, Some(spot.offset), None)
            }
            Target::Outside(path, at) => {
                let text = self.outside(path);
                let offset = text.as_ref().and_then(|text| text.offset(*at));
                (
                    text,
                    offset,
                    path.file_stem().and_then(|name| name.to_str()),
                )
            }
        };
        let (Some(text), Some(offset)) = (text, offset) else {
            return Type::Other;
        };
        let (before, name) = text.as_str().split_at(offset);
        let end = name.find(|c| !in_name(c));
        match (file.unwrap_or_default(), &name[..end.unwrap_or(name.len())]) {
            ("typing" | "typing_extensions", "Never" | "NoReturn") => Type::Never,
            // A mock can stand for anything. Its record of the calls has a type of its own.
            ("mock", "_Call" | "_CallList") => Type::Class(target),
            ("typing", "Any" | "Mapping")
            // `Unknown` is there, and only `ty` has it.
            | ("_internal", _)
            | ("builtins", "type")
            | ("types", "ModuleType")
            | ("mock", _) => Type::Any,
            ("builtins", "object") => Type::Object,
            _ if before.trim_end().ends_with("class") => Type::Class(target),
            _ => Type::Other,
        }
    }

    /// The classes in the brackets behind a class of the project. Of several that one can be it is the first, and
    /// those that `ty` is not sure about are missing.
    pub fn bases(&mut self, class: &Spot) -> Result<Said<Vec<Target>>, Refusal> {
        let mut bases = self.look(About::Bases, slice::from_ref(class))?;
        Ok(bases.pop().expect("one answer for each question"))
    }

    /// What is wrong in these files, each in the text that was opened last.
    pub fn diagnostics(
        &mut self,
        paths: &[ProjectPath],
    ) -> Result<Vec<Said<Vec<Finding>>>, Refusal> {
        for path in paths {
            self.open(path)?;
            self.asked.insert(path.clone());
        }
        let files = paths.iter().map(|path| self.absolute(path));
        let files = files.collect::<Result<Vec<_>, _>>()?;
        let reports = self.project().check(&files).map_err(failed)?;
        // It does not look at the time while it works.
        self.context.check()?;
        let reports = paths.iter().zip(reports).map(|(path, report)| {
            let text = &self.opened[path];
            let found = report?.into_iter().map(|found| finding(text, found));
            let found = found.collect::<Option<_>>();
            found.ok_or_else(|| other_text(path))
        });
        Ok(reports.collect())
    }

    fn about_places(
        &mut self,
        about: About,
        spots: &[Spot],
    ) -> Result<Vec<Said<Vec<Target>>>, Refusal> {
        for Spot { path, offset } in spots {
            self.open(path)?;
            if !self.asked.contains(path) {
                self.asked.insert(path.clone());
            }
            let name = name_at(self.opened[path].as_str(), *offset);
            if !self.names.contains(name) {
                self.names.insert(name.to_owned());
            }
        }
        self.look(about, spots)
    }

    fn look(&mut self, about: About, spots: &[Spot]) -> Result<Vec<Said<Vec<Target>>>, Refusal> {
        // The places file by file, and the number of each among the spots.
        let mut places: Vec<(String, Vec<u32>)> = Vec::new();
        let mut numbers: Vec<Vec<usize>> = Vec::new();
        let mut files = HashMap::default();
        for (number, Spot { path, offset }) in spots.iter().enumerate() {
            let file = match files.get(path) {
                Some(file) => *file,
                None => {
                    self.open(path)?;
                    places.push((self.absolute(path)?, vec![]));
                    numbers.push(vec![]);
                    files.insert(path, places.len() - 1);
                    places.len() - 1
                }
            };
            places[file].1.push(small(*offset));
            numbers[file].push(number);
        }
        let looked = self.project().look(about, &places).map_err(failed)?;
        // It does not look at the time while it works.
        self.context.check()?;
        for file in &looked.files {
            if !self.named.contains_key(file) {
                let named = named_by(self.context, self.installed.as_deref(), file);
                self.named.insert(file.clone(), named);
            }
        }
        let mut all = vec![Ok(vec![]); spots.len()];
        for (number, found) in numbers.into_iter().flatten().zip(looked.found) {
            all[number] = found.and_then(|found| {
                let targets = found.into_iter();
                let targets = targets.map(|Found(file, from, to)| {
                    self.target(&looked.files[file], from as usize..to as usize)
                });
                targets.collect()
            });
        }
        Ok(all)
    }

    /// A place as `ty` names it. No name is empty, so a stretch without any length means the file as a module.
    fn target(&self, file: &File, stretch: Range<usize>) -> Said<Target> {
        match &self.named[file] {
            Named::Inside(path) if stretch.is_empty() => Ok(Target::Module(path.clone())),
            Named::Inside(path) => {
                let text = self.text(path).map_err(|unread| unread.message)?;
                let offset = name_in(&text, stretch).ok_or_else(|| other_text(path))?;
                Ok(Target::Inside(Spot::new(path, offset)))
            }
            Named::Outside(file) => {
                let text = self.outside(file);
                let place = text.and_then(|text| {
                    let offset = name_in(&text, stretch)?;
                    Some(text.position(offset))
                });
                let unread = || format!("{} cannot be read, or has changed", file.display());
                Ok(Target::Outside(file.clone(), place.ok_or_else(unread)?))
            }
            Named::Copy(file) => {
                let file = file.display();
                Err(format!(
                    "nobody knows which file of the project is behind {file}"
                ))
            }
        }
    }

    /// The text of a file as `ty` has it.
    pub fn text(&self, path: &ProjectPath) -> Result<Arc<SourceText>, Unread> {
        match self.opened.get(path) {
            Some(text) => Ok(text.clone()),
            None => self.context.read(path),
        }
    }

    /// The text of a file that is not in the project.
    fn outside(&self, file: &Path) -> Option<Arc<SourceText>> {
        let text = self.brought(file);
        text.or_else(|| self.context.read_outside(file).ok())
    }

    /// The text of a file that `ty` brings along. All others have an absolute path.
    fn brought(&self, file: &Path) -> Option<Arc<SourceText>> {
        if file.is_absolute() {
            return None;
        }
        let mut texts = self.types.borrow_mut();
        let text = texts.entry(file.to_owned()).or_insert_with(|| {
            let text = oma_code_ty::types(file.to_str()?)?;
            Some(Arc::new(SourceText::new(text)))
        });
        text.clone()
    }

    /// Where a file of the project lies.
    fn absolute(&self, path: &ProjectPath) -> Result<String, Refusal> {
        in_unicode(&self.context.root().absolute(path))
    }
}

impl Drop for Ty<'_> {
    fn drop(&mut self) {
        if self.context.ends_with_question()
            && let Some(project) = self.project.take()
        {
            project.leave();
        }
    }
}

fn failed(why: String) -> Refusal {
    Refusal::new(Reason::EngineFailed, format!("`ty` {why}"))
}

/// A path as `ty` needs it.
fn in_unicode(path: &Path) -> Result<String, Refusal> {
    let text = path.to_str().map(str::to_owned);
    text.ok_or_else(|| failed(format!("cannot read {}: it is not Unicode", path.display())))
}

/// The file that `ty` means.
fn named_by(context: &Context, installed: Option<&Installed>, file: &File) -> Named {
    let file = match file {
        File::Types(name) => return Named::Outside(name.into()),
        File::Disk(file) => Path::new(file),
    };
    if is_among_links(file) || installed.is_some_and(|all| all.has_copy(file, context.root())) {
        return original(context, file).map_or_else(|| Named::Copy(file.into()), Named::Inside);
    }
    match in_project(context, file) {
        Some(path) => Named::Inside(path),
        None => Named::Outside(file.into()),
    }
}

/// The file of the project that a link or a copy was made from. A copy has the same name and the same text. Of several with
/// them the one counts that has the most folders with the same names around it.
fn original(context: &Context, copy: &Path) -> Option<ProjectPath> {
    let is_own = |path: &ProjectPath| {
        // setuptools leaves its own copies in `build/lib/` or `build/lib.<platform>/`.
        let folder = format!("/{}/", path.folder());
        let is_built = folder.contains("/build/lib/") || folder.contains("/build/lib.");
        let path = Path::new(path.as_str());
        !is_built && !is_among_links(path) && among_packages(path).is_none()
    };
    let behind = real(copy).ok().and_then(|file| in_project(context, &file));
    if let Some(path) = behind.filter(is_own) {
        return Some(path);
    }
    let text = context.read_outside(copy).ok()?;
    let expected = normalize_newlines(text.as_str());
    let alike = |path: &ProjectPath| {
        let names = copy.iter().rev().map(OsStr::to_str);
        let own = path.as_str().rsplit('/').map(Some);
        own.zip(names).take_while(|(own, name)| own == name).count()
    };
    let mut same = Files::new(context).all().ok()?;
    same.retain(|path| {
        let has_text = || {
            context
                .read(path)
                .is_ok_and(|own| normalize_newlines(own.as_str()) == expected)
        };
        alike(path) > 0 && is_own(path) && has_text()
    });
    same.sort_by_key(alike);
    let path = same.pop()?;
    let is_only = same.last().is_none_or(|next| alike(next) < alike(&path));
    is_only.then_some(path)
}

/// Is this the file of a module with this name?
fn is_called(file: &Path, name: &str) -> bool {
    let module = file.with_extension("");
    module.ends_with(name) || module.ends_with(Path::new(name).join("__init__"))
}

fn normalize_newlines(text: &str) -> Cow<'_, str> {
    if text.contains("\r\n") {
        Cow::Owned(text.replace("\r\n", "\n"))
    } else {
        Cow::Borrowed(text)
    }
}

pub fn is_stub(path: &ProjectPath) -> bool {
    path.name().ends_with(".pyi")
}

/// The path of a module, which a stub has in common with its source. The stubs of `shop` can lie beside it in `shop-stubs`.
fn module(path: &ProjectPath) -> String {
    let (path, _) = path.as_str().rsplit_once('.').unwrap_or_default();
    let path = path.strip_suffix("/__init__").unwrap_or(path);
    format!("{path}/").replace("-stubs/", "/")
}

/// The path of a file in the project. What is installed is no part of it, although it can lie in its folder.
fn in_project(context: &Context, file: &Path) -> Option<ProjectPath> {
    if among_packages(file).is_some() {
        return None;
    }
    let root = context.root();
    // It can be spelled in another way than the root, through a link for example.
    root.relative(file)
        .or_else(|| root.locate(file.to_str()?).ok())
}

/// Where the name stands in what `ty` gives as a declaration. For an attribute that is all of `self.total`.
fn name_in(text: &SourceText, declared: Range<usize>) -> Option<usize> {
    let to = declared.end;
    let declared = text.as_str().get(declared)?;
    let is_part = |c: char| in_name(c) || c.is_whitespace() || c == '.';
    let name = match declared.rsplit_once('.') {
        Some((_, name)) if declared.chars().all(is_part) => name.trim_start(),
        _ => declared,
    };
    Some(to - name.len())
}

/// About a place that is not in the text that was read for the question.
fn other_text(path: &ProjectPath) -> String {
    format!("{path} changed while the question was answered")
}

fn finding(text: &SourceText, found: oma_code_ty::Finding) -> Option<Finding> {
    let (from, to) = (found.from as usize, found.to as usize);
    // These are places in the text.
    text.as_str().get(from..to)?;
    Some(Finding {
        span: text.span(from, to),
        severity: match found.severity {
            oma_code_ty::Severity::Error => Severity::Error,
            oma_code_ty::Severity::Warning => Severity::Warning,
            oma_code_ty::Severity::Info => Severity::Info,
            oma_code_ty::Severity::Hint => Severity::Hint,
        },
        code: found.code,
        message: found.message,
    })
}

/// No text is so long that its offsets need more.
fn small(offset: usize) -> u32 {
    u32::try_from(offset).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use std::process::{Stdio, exit};
    use std::time::Duration;

    use oma_code_core::testing::{Project, helper, work};
    use oma_code_core::{Limits, own_folder, with_room};
    use serde_json::{Value, json};

    use super::*;
    use crate::testing::path;

    fn inside(targets: &Said<Vec<Target>>) -> Vec<(&str, usize)> {
        let targets = targets.as_ref().unwrap().iter();
        let spots = targets.filter_map(|target| match target {
            Target::Inside(spot) => Some((spot.path.as_str(), spot.offset)),
            Target::Module(_) | Target::Outside(..) => None,
        });
        spots.collect()
    }

    fn begun(context: &Context) -> Ty<'_> {
        Ty::begin(context, &ProjectPath::root(), setup(json!({}))).unwrap()
    }

    fn setup(options: Value) -> Setup {
        Setup {
            options,
            environment: None,
            installed: None,
            is_brief: false,
            may_guess: false,
            temporary: vec![],
        }
    }

    #[test]
    fn questions_and_their_answers() {
        let model = "def total(): ...\n";
        let shop = "'🚀é', (lambda: total()); from model import total as sum; len\n";
        let project = Project::new(&[("model.py", model), ("the shop/größe.py", shop)]);
        let context = project.context();
        let mut ty = begun(&context);
        let shop_path = path("the shop/größe.py");
        let at = |name: &str| Spot::new(&shop_path, shop.find(name).unwrap());
        let places = [at("total"), at("sum"), at("len"), at("lambda"), at("model")];
        let found = ty.definitions(&places).unwrap();
        assert_eq!(inside(&found[0]), []);
        // The model is found from its neighbour folder only because that is the root.
        assert_eq!(inside(&found[1]), [("model.py", 4)]);
        let Ok([Target::Outside(file, _)]) = found[2].as_deref() else {
            panic!("`len` is declared in the standard library: {:?}", found[2]);
        };
        assert!(file.ends_with("builtins.pyi"), "{file:?}");
        assert_eq!(found[3], Ok(vec![]));
        assert_eq!(found[4], Ok(vec![Target::Module(path("model.py"))]));
    }

    /// `ty` is asked about each of them once, and again when a file has another text.
    #[test]
    fn places_that_come_again() {
        let project = Project::new(&[
            ("cart.py", "size = 1\n"),
            ("shop.py", "from cart import size\nsize\n"),
        ]);
        let context = project.context();
        let mut ty = begun(&context);
        let [first, second] = [17, 22].map(|offset| Spot::new(&path("shop.py"), offset));
        let found = ty
            .definitions(&[second.clone(), first, second.clone()])
            .unwrap();
        for found in &found {
            assert_eq!(inside(found), [("cart.py", 0)]);
        }
        assert_eq!((found.len(), ty.declared.len()), (3, 2));
        let text = SourceText::new("\nsize = 1\n");
        ty.write(&path("cart.py"), Arc::new(text)).unwrap();
        let found = ty.definitions(&[second]).unwrap();
        assert_eq!(inside(&found[0]), [("cart.py", 1)]);
    }

    /// They are on the disk as soon as an answer names them.
    #[test]
    fn types_that_were_never_written() {
        let modules = "abc ast bisect calendar cmath code codecs copy csv datetime decimal difflib dis enum \
                       fractions getpass glob gzip heapq hmac";
        let lines = modules.split(' ').map(|name| {
            let uses = format!("{name}; ").repeat(8);
            format!("import {name}\n{uses}\n")
        });
        let text: String = lines.collect();
        let project = Project::new(&[("a.py", &text)]);
        let ends = text.match_indices([';', '\n']).map(|(end, _)| end);
        let ends = ends.filter(|end| text[..*end].ends_with(in_name));
        let spots: Vec<_> = ends.map(|end| Spot::new(&path("a.py"), end - 1)).collect();
        assert_eq!(spots.len(), 20 * 9);
        let ask = || {
            let context = project.context();
            let mut ty = begun(&context);
            let mut found = ty.definitions(&spots).unwrap();
            ty.keep(&mut found);
            found
        };
        let found = ask();
        let lasting = own_folder().unwrap().join("types");
        for (spot, found) in spots.iter().zip(&found) {
            let Ok([Target::Outside(file, _)]) = found.as_deref() else {
                panic!("{found:?} for {}", &text[..=spot.offset]);
            };
            assert!(file.starts_with(&lasting) && file.exists(), "{file:?}");
        }
        assert_eq!(ask(), found);
    }

    #[test]
    fn nothing_was_asked() {
        let project = Project::new(&[("a.py", "")]);
        let context = project.context();
        assert_eq!(begun(&context).seen().unwrap().used, HashSet::default());
    }

    #[test]
    fn original_matches_crlf_and_real_build_paths() {
        let lf = "def total():\n    return 1\n";
        let crlf = "def total():\r\n    return 1\r\n";
        let project = Project::new(&[
            ("src/shop/cart.py", crlf),
            ("build/lib/shop/cart.py", lf),
            ("build/lib.linux-x86_64-cpython-312/shop/cart.py", lf),
            ("src/build/library.py", lf),
            ("src/build/lib.py", lf),
        ]);
        let wheel = Temporary::new(|dir| {
            std::fs::create_dir_all(dir.join("shop"))?;
            std::fs::create_dir_all(dir.join("build"))?;
            std::fs::write(dir.join("shop/cart.py"), lf)?;
            std::fs::write(dir.join("build/library.py"), crlf)?;
            std::fs::write(dir.join("build/lib.py"), lf)?;
            std::fs::write(dir.join("shop/other.py"), "def other():\n    return 2\n")
        })
        .unwrap();
        let context = project.context();
        assert_eq!(
            original(&context, &wheel.path().join("shop/cart.py")),
            Some(path("src/shop/cart.py"))
        );
        assert_eq!(
            original(&context, &wheel.path().join("build/library.py")),
            Some(path("src/build/library.py"))
        );
        assert_eq!(
            original(&context, &wheel.path().join("build/lib.py")),
            Some(path("src/build/lib.py"))
        );
        assert_eq!(
            original(&context, &wheel.path().join("shop/other.py")),
            None
        );
    }

    /// The answers are only as good as this list, so another `ty` must not word it otherwise.
    #[test]
    fn files_in_which_imports_were_followed() {
        let shop = "from two import cart\nfrom three import Cart\ncart.size\n";
        let project = Project::new(&[
            ("the `shop`/größe.py", shop),
            (
                "two.py",
                "import four\nfrom three import Cart\ncart = Cart()\n",
            ),
            ("three.py", "import four\nclass Cart:\n    size = 1\n"),
            ("four.py", ""),
        ]);
        let shop_path = path("the `shop`/größe.py");
        let ask = |options| {
            let context = project.context();
            let mut ty = Ty::begin(&context, &ProjectPath::root(), setup(options)).unwrap();
            let size = Spot::new(&shop_path, shop.find("size").unwrap());
            let found = ty.definitions(&[size]).unwrap();
            assert_eq!(inside(&found[0]), [("three.py", 28)]);
            ty.seen().unwrap()
        };
        let seen = ask(json!({}));
        assert_eq!(seen.asked, [shop_path.clone()].into());
        assert_eq!(seen.names, ["size".to_owned()].into());
        assert_eq!(
            seen.used,
            HashSet::from_iter([shop_path.clone(), path("two.py")])
        );
        // Another line names a file for which the project has settings.
        let settings = "[[overrides]]\ninclude = ['two.py']\nrules = { all = 'warn' }\n";
        project.write("ty.toml", settings);
        assert_eq!(ask(json!({})).used, seen.used);
    }

    #[test]
    fn what_is_known_about_values() {
        let text = "from typing import Any\nfrom unittest.mock import Mock\n\
                    class Base: ...\nclass Cart(Base, dict): ...\nclass Item(Cart): ...\n\
                    class Far: ...\n\
                    def f(any: Any, no, mock: Mock, all: object, one: Cart, two: Item | Far, new: type[Cart]):\n    \
                    [any, no, mock, all, one, two, new, Cart, f]\n    \
                    mock.call_args_list[0].kwargs.get('x')\n    return\n    one\n";
        let project = Project::new(&[("a.py", text)]);
        let context = project.context();
        let mut ty = begun(&context);
        let spot = |offset| Spot::new(&path("a.py"), offset);
        let class = |name: &str| {
            let at = text.find(&format!("class {name}")).unwrap() + "class ".len();
            Type::Class(Target::Inside(spot(at)))
        };
        let list = text.find("[any").unwrap();
        let mut say = |name: &str| {
            let at = match name {
                "" => text.rfind("one").unwrap(),
                _ => list + text[list..].find(name).unwrap(),
            };
            ty.types(&[spot(at)]).unwrap().remove(0).unwrap()
        };
        for name in ["any", "no", "mock"] {
            assert_eq!(say(name), [Type::Any], "{name}");
        }
        assert!(matches!(
            say("call_args_list").as_slice(),
            [Type::Class(Target::Outside(..))]
        ));
        assert_eq!(say("all"), [Type::Object]);
        for name in ["one", "new", "Cart"] {
            assert_eq!(say(name), [class("Cart")], "{name}");
        }
        assert_eq!(say("two"), [class("Item"), class("Far")]);
        assert_eq!(say("f]"), [Type::Other]);
        assert_eq!(say(""), [Type::Never]);

        let mut bases = |name| {
            let Type::Class(Target::Inside(class)) = class(name) else {
                panic!("it is in the project");
            };
            ty.bases(&class).unwrap().unwrap()
        };
        let [Target::Inside(base), Target::Outside(dict, _)] = &bases("Cart")[..] else {
            panic!("there are two");
        };
        assert_eq!(class("Base"), Type::Class(Target::Inside(base.clone())));
        assert!(dict.ends_with("builtins.pyi"), "{dict:?}");
        assert_eq!(bases("Item").len(), 1);
    }

    #[test]
    fn the_name_in_a_declaration() {
        let text = SourceText::new("é; self.total = 1\nself . size, a[b.c]\n");
        let name = |line, start, end| {
            let at = |character| text.from_lsp(line, character);
            let at = name_in(&text, at(start)?..at(end)?)?;
            Some(text.position(at).column())
        };
        assert_eq!(name(0, 3, 13), Some(9));
        assert_eq!(name(0, 8, 13), Some(9));
        assert_eq!(name(1, 0, 11), Some(8));
        assert_eq!(name(1, 13, 19), Some(14));
        assert_eq!(name(9, 0, 1), None);
    }

    /// More places than a thread takes at a time.
    #[test]
    fn many_questions_at_a_time() {
        let text: String = (0..2500).map(|n| format!("name{n:04} = {n}\n")).collect();
        let project = Project::new(&[("a.py", &text)]);
        let context = project.context();
        let mut ty = begun(&context);
        let places = text.match_indices("name");
        let places: Vec<_> = places
            .map(|(offset, _)| Spot::new(&path("a.py"), offset))
            .collect();
        let found = ty.definitions(&places).unwrap();
        let found = found.iter().flat_map(inside).map(|(_, offset)| offset);
        assert!(found.eq(places.iter().map(|place| place.offset)));
        assert_eq!(ty.definitions(&[]).unwrap(), []);
    }

    /// The process of a question that takes far longer than its limits.
    #[test]
    fn a_question_with_limits() {
        let Some(work) = work() else {
            return;
        };
        let usual = Limits::default();
        let limits = match work.as_str() {
            // The libraries of Python alone need more.
            "little memory" => Limits {
                memory_mb: 25,
                ..usual
            },
            _ => Limits {
                time: Duration::from_millis(20),
                ..usual
            },
        };
        let text: String = (0..40_000).map(|n| format!("name{n} = {n}\n")).collect();
        let project = Project::new(&[("a.py", &text)]);
        let context = project.context_with(limits);
        context.guard(|refusal| {
            println!("\n{:?}", refusal.reason);
            exit(0);
        });
        let names = text.match_indices("name").map(|(offset, _)| offset);
        let spots = names.map(|offset| Spot::new(&path("a.py"), offset));
        let spots = Vec::from_iter(spots);
        let said = with_room(|| {
            // On a slow computer the time can be over already.
            let mut ty = Ty::begin(&context, &ProjectPath::root(), setup(json!({})))?;
            ty.definitions(&spots)
        });
        match said {
            Ok(found) => println!("\nall {}", found.len()),
            Err(refusal) => println!("\n{:?}", refusal.reason),
        }
    }

    /// An answer never has less in it because of a limit: there is a refusal.
    #[test]
    fn limits_of_a_question() {
        for (work, said) in [
            ("little memory", "MemoryLimit"),
            ("little time", "TimeLimit"),
        ] {
            let mut question = helper("ty::tests::a_question_with_limits", work);
            let output = question.stderr(Stdio::null()).output().unwrap();
            let all = String::from_utf8(output.stdout).unwrap();
            assert!(all.contains(&format!("\n{said}\n")), "{work}: {all}");
        }
    }

    #[test]
    fn texts_that_are_not_on_the_disk() {
        let project = Project::new(&[("a.py", "size: int = 1\n"), ("b.py", "")]);
        let context = project.context();
        let mut ty = begun(&context);
        let b = path("b.py");
        let mut say = |text: &str| {
            ty.write(&b, Arc::new(SourceText::new(text))).unwrap();
            let mut found = ty.diagnostics(std::slice::from_ref(&b)).unwrap();
            found.remove(0).unwrap()
        };
        assert_eq!(say("from a import size\n'é🚀'; x: int = size\n"), []);
        let found = say("from a import size\n'é🚀'; x: str = size\n");
        let [found] = found.as_slice() else {
            panic!("there is one error: {found:?}");
        };
        assert_eq!(found.span.from, Position::new(2, 16).unwrap());
        assert_eq!(found.span.to, Position::new(2, 20).unwrap());
        assert_eq!(found.severity, Severity::Error);
        assert_eq!(found.code.as_deref(), Some("invalid-assignment"));
        assert_eq!(say("x = 1\n"), []);
    }

    #[test]
    fn settings_that_nobody_can_work_with() {
        let config = "[environment]\npython = 'nowhere'\n";
        let project = Project::new(&[("a.py", "a = 1\n"), ("ty.toml", config)]);
        let context = project.context();
        let begin = |options| {
            let begun = Ty::begin(&context, &ProjectPath::root(), setup(options));
            begun.map(drop).unwrap_err()
        };
        let refusal = begin(json!({}));
        assert_eq!(refusal.reason, Reason::EngineFailed);
        assert!(refusal.message.contains("ty.toml"), "{}", refusal.message);
        // An option that does not exist is a mistake of ours and never passes in silence.
        let options = json!({ "configuration": { "environment": { "pyton": "." } } });
        let refusal = begin(options);
        assert!(refusal.message.contains("pyton"), "{}", refusal.message);
    }

    #[test]
    fn a_file_that_is_not_there() {
        let project = Project::new(&[]);
        let context = project.context();
        let refusal = begun(&context).open(&path("a.py")).unwrap_err();
        assert_eq!(refusal.reason, Reason::NoSuchFile);
    }

    #[test]
    fn what_is_installed_is_not_the_project() {
        let project = Project::new(&[("a.py", ""), (".venv/lib/site-packages/b.py", "")]);
        let context = project.context();
        let is_inside = |file: &str| {
            let file = context.root().absolute(&path(file));
            let file = File::Disk(file.to_str().unwrap().to_owned());
            matches!(named_by(&context, None, &file), Named::Inside(_))
        };
        assert!(is_inside("a.py"));
        assert!(!is_inside(".venv/lib/site-packages/b.py"));
        let types = named_by(&context, None, &File::Types("stdlib/abc.pyi".to_owned()));
        assert!(matches!(types, Named::Outside(file) if file == Path::new("stdlib/abc.pyi")));
    }
}
