//! Where the name of a question stands, as far as the text alone tells: in which files, under which other names,
//! and at which places it could mean what was asked. What it does mean there is for `ty`.

use std::cell::LazyCell;
use std::collections::{BTreeMap, BTreeSet};
use std::iter;
use std::ops::Range;
use std::rc::Rc;

use oma_code_core::{
    Answer, Found, Language, Open, ProjectPath, Reason, Refusal, Symbol, SymbolKind, Why, Word,
    parallel,
};
use rustc_hash::FxHashSet as HashSet;

use crate::environment::Environments;
use crate::files::Files;
use crate::fixtures::{can_ask, fixture_name};
use crate::kin::Kin;
use crate::named::Named;
use crate::search_path::{self, Changing};
use crate::tokens::{Import, Kind, Role, Tokens, in_name};
use crate::ty::Spot;

/// What a question is about.
#[derive(Debug)]
pub struct Asked {
    pub name: String,
    /// Every place that declares it, the asked one first: the forms of an overload, a getter with its setter,
    /// and the same in the stub of the module.
    pub declared: Vec<Spot>,
    pub scope: Scope,
    /// The members that override it, and those that it overrides.
    pub kin: Kin,
    pub is_class: bool,
    pub is_function: bool,
    /// pytest gives it to every test that has a parameter with this name.
    pub fixture: Option<String>,
    /// Why uses can be somewhere else.
    pub open: Vec<Open>,
}

/// How other places reach what was asked.
#[derive(Debug, PartialEq, Eq)]
pub enum Scope {
    /// By an import, or through the module.
    Module,
    /// It is a file as a whole: by each import that names it, and by each name that stands for it then.
    File(Whole),
    /// Through a value of its class.
    Member(Owner),
    /// By name only in a call: `f(total=1)`.
    Parameter,
    /// Not at all: it is known only in its function.
    Local,
}

/// The files that a question is about as a whole.
#[derive(Debug, PartialEq, Eq)]
pub struct Whole {
    /// The paths of their modules, without an ending.
    modules: Vec<String>,
    /// The folders of the packages among them. What lies in one can name it with dots alone.
    packages: Vec<ProjectPath>,
}

impl Whole {
    /// The names that they have themselves.
    fn names(&self) -> impl Iterator<Item = &str> {
        let names = self.modules.iter().map(|module| last_of(module));
        names.filter(|name| !name.is_empty())
    }
}

/// The class of a member.
#[derive(Debug, PartialEq, Eq)]
pub struct Owner {
    pub name: String,
    declared: Vec<Spot>,
    /// A `TypedDict`: its members are the keys of a dictionary.
    pub is_dictionary: bool,
}

impl Owner {
    /// Every place that declares the class.
    pub fn declared(&self) -> &[Spot] {
        &self.declared
    }
}

impl Asked {
    pub fn new(files: &Files, symbol: &Symbol) -> Result<Self, Refusal> {
        let path = &symbol.place.path;
        let outline = files.outline(path)?;
        let tokens = files.tokens(path)?;
        let offset = tokens.source().offset(symbol.place.at).ok_or_else(|| {
            let message = format!("{path} has no place {}", symbol.place.at);
            Refusal::new(Reason::NoSymbol, message)
        })?;
        // The parameters of a function are in no outline, and no variable of a loop is. About these and about
        // all that stands in a function the question knows nothing but the place.
        let mut all = outline.all().iter();
        let known = all.find(|one| one.place == symbol.place);
        let (owner, _) = known
            .and_then(|known| known.name.rsplit_once('/'))
            .unwrap_or_default();
        let is_around = |one: &&Symbol| {
            one.place != symbol.place
                && (one.start_line..=one.end_line).contains(&symbol.place.at.line())
        };
        let mut around = outline.all().iter().filter(is_around);
        let mut spots = vec![Spot::new(path, offset)];
        let scope = if let Some(class) = around
            .clone()
            .find(|one| one.kind == SymbolKind::Class && one.name == owner)
        {
            Scope::Member(Owner {
                name: class.own_name.clone(),
                declared: declared(files, path, &class.name),
                is_dictionary: is_dictionary(&tokens, &class.own_name, &mut vec![]),
            })
        } else if tokens.role(offset) == Role::Parameter {
            spots.extend(other_parameters(files, &spots[0])?);
            Scope::Parameter
        } else if around.any(|one| matches!(one.kind, SymbolKind::Function | SymbolKind::Method)) {
            Scope::Local
        } else {
            Scope::Module
        };
        if let Some(known) = known
            && scope != Scope::Local
        {
            spots.extend(declared(files, path, &known.name));
        }
        let (mut fixture, mut open) = (None, Vec::new());
        if let Some(asked) = tokens.at(offset)
            && let Some(name) = fixture_name(&tokens, asked)
        {
            if tokens.kind(name) == Some(Kind::Text) {
                let content = tokens.content(name);
                spots.push(Spot::new(path, content.start));
                fixture = Some(tokens.source().as_str()[content].to_owned());
            } else {
                fixture = Some(tokens.text(name).to_owned());
            }
            if name != asked && tokens.kind(name) != Some(Kind::Text) {
                let at = tokens.source().position(tokens.range(name).start);
                let message = "nobody knows here by which name the tests ask for it".to_owned();
                open.push(Open::at(path.clone(), at, Why::Text, message));
            }
        }
        let mut seen = BTreeSet::new();
        spots.retain(|spot| seen.insert(spot.clone()));
        Ok(Self {
            name: symbol.own_name.clone(),
            declared: spots,
            scope,
            kin: Kin::default(),
            is_class: symbol.kind == SymbolKind::Class,
            is_function: tokens
                .at(offset)
                .is_some_and(|name| tokens.before(name) == "def"),
            fixture,
            open,
        })
    }

    /// These files as a whole, each with its other half.
    pub fn files(files: &Files, asked: &[ProjectPath]) -> Self {
        let (mut modules, mut packages) = (BTreeSet::new(), BTreeSet::new());
        for path in asked {
            for path in halves(files, path).iter().chain([path]) {
                modules.insert(module_of(path));
                if is_package(path) {
                    packages.insert(path.folder());
                }
            }
        }
        Self {
            name: String::new(),
            declared: vec![],
            scope: Scope::File(Whole {
                modules: modules.into_iter().collect(),
                packages: packages.into_iter().collect(),
            }),
            kin: Kin::default(),
            is_class: false,
            is_function: false,
            fixture: None,
            open: vec![],
        }
    }

    pub fn is_member(&self) -> bool {
        matches!(self.scope, Scope::Member(_))
    }

    /// Is this module one of the files that are asked about as a whole?
    pub fn is_file(&self, module: &str) -> bool {
        self.modules().iter().any(|one| one == module)
    }

    /// The same for the module of a file of the project.
    pub fn is_whole(&self, path: &ProjectPath) -> bool {
        self.is_file(&module_of(path))
    }

    /// Does one of them lie in the package that this file makes?
    fn is_in_package_of(&self, path: &ProjectPath) -> bool {
        let package = module_of(path);
        let mut above = self.modules().iter();
        let folder = |module: &str| {
            module
                .rsplit_once('/')
                .map_or(0, |(folder, _)| folder.len())
        };
        is_package(path)
            && above.any(|module| !module.is_empty() && module[..folder(module)] == package)
    }

    /// The names with which a search begins.
    pub fn names(&self) -> BTreeSet<String> {
        match &self.scope {
            Scope::File(whole) => whole.names().map(str::to_owned).collect(),
            _ => iter::once(&self.name)
                .chain(&self.fixture)
                .cloned()
                .collect(),
        }
    }

    /// The modules that are asked about as a whole.
    pub fn modules(&self) -> &[String] {
        match &self.scope {
            Scope::File(whole) => &whole.modules,
            _ => &[],
        }
    }

    /// The folders of the packages among them.
    fn packages(&self) -> &[ProjectPath] {
        match &self.scope {
            Scope::File(whole) => &whole.packages,
            _ => &[],
        }
    }

    /// Does this place declare the asked one, or one that overrides it?
    pub fn declares(&self, spot: &Spot) -> bool {
        self.declared.contains(spot) || self.kin.below.places.contains(spot)
    }

    /// Does this file?
    pub fn is_declared_in(&self, path: &ProjectPath) -> bool {
        self.declared.iter().any(|spot| spot.path == *path) || self.kin.below.is_in(path)
    }

    /// Does this class have the asked member, or one that overrides it?
    pub fn owns(&self, class: &Spot) -> bool {
        matches!(&self.scope, Scope::Member(owner) if owner.declared.contains(class))
            || self.kin.below.classes.contains(class)
    }

    /// The classes in a file that do.
    pub fn owners_in(&self, path: &ProjectPath) -> impl Iterator<Item = &Spot> {
        let own = match &self.scope {
            Scope::Member(owner) => &owner.declared[..],
            _ => &[],
        };
        let own = own.iter().filter(move |class| class.path == *path);
        own.chain(self.kin.below.classes_in(path))
    }

    /// Is a class called like one of them?
    fn is_owner(&self, name: &str) -> bool {
        matches!(&self.scope, Scope::Member(owner) if owner.name == name)
            || self.kin.below.names.contains(name)
    }

    /// Could a standard module hide the file that declares the requested name?
    pub fn hidden_by(&self, module: &str) -> bool {
        if self.scope != Scope::Module
            || !crate::around::can_hide_standard(module.split('.').next().unwrap_or_default())
        {
            return false;
        }
        let module = module.replace('.', "/");
        self.declared
            .iter()
            .any(|spot| std::path::Path::new(module_path(&spot.path)).ends_with(&module))
    }
}

/// The path of a file without its ending, or that of the package.
pub fn module_path(path: &ProjectPath) -> &str {
    let (stem, _) = path.as_str().rsplit_once('.').unwrap_or_default();
    stem.strip_suffix("/__init__").unwrap_or(stem)
}

fn is_package(path: &ProjectPath) -> bool {
    path.name().starts_with("__init__.")
}

/// The same path, and nothing for the package that is the project itself.
fn module_of(path: &ProjectPath) -> String {
    if is_package(path) {
        path.folder().as_str().to_owned()
    } else {
        module_path(path).to_owned()
    }
}

fn parts_of(path: &ProjectPath) -> Vec<&str> {
    module_path(path).split('/').collect()
}

/// The files that can be the other half of a module: `cart.pyi` of `cart.py`. The stubs of `shop` can lie beside it in
/// `shop-stubs`.
fn halves(files: &Files, path: &ProjectPath) -> Vec<ProjectPath> {
    let folders = &files.folders;
    let (stem, ending) = path.as_str().rsplit_once('.').unwrap_or_default();
    let twin = if ending == "pyi" { "py" } else { "pyi" };
    let twin = ProjectPath::new(&format!("{stem}.{twin}"));
    let mut halves = Vec::from_iter(twin);
    let module = stem.strip_suffix("/__init__").unwrap_or(stem);
    let parts: Vec<_> = module.split('/').collect();
    for (at, part) in parts.iter().enumerate() {
        let source = part.strip_suffix("-stubs").map(str::to_owned);
        let other = source.unwrap_or_else(|| format!("{part}-stubs"));
        let (before, behind) = (&parts[..at], &parts[at + 1..]);
        if folders.listed(&before.join("/")).has(&other) {
            let module = [before, &[&other], behind].concat().join("/");
            halves.extend(folders.files_of(&module));
        }
    }
    halves
}

/// Every place where a file or its other half declares this name.
pub fn declared(files: &Files, path: &ProjectPath, name: &str) -> Vec<Spot> {
    let mut spots = Vec::new();
    for path in [path].into_iter().chain(&halves(files, path)) {
        // Most files have no other half.
        if let (Ok(outline), Ok(tokens)) = (files.outline(path), files.tokens(path)) {
            let same = outline.all().iter().filter(|one| one.name == name);
            let offsets = same.filter_map(|one| tokens.source().offset(one.place.at));
            spots.extend(offsets.map(|offset| Spot::new(path, offset)));
        }
    }
    spots
}

/// The same parameter in the other forms of its function: those of an overload, and that in the stub.
fn other_parameters(files: &Files, parameter: &Spot) -> Result<Vec<Spot>, Refusal> {
    let path = &parameter.path;
    let tokens = files.tokens(path)?;
    let function = tokens.at(parameter.offset).and_then(|token| {
        let function = tokens.function(tokens.bracket(token)?)?;
        let at = tokens.source().position(tokens.range(function).start);
        Some((tokens.text(token), at))
    });
    let Some((name, at)) = function else {
        return Ok(vec![]);
    };
    let outline = files.outline(path)?;
    let function = outline.all().iter().find(|one| one.place.at == at);
    let mut others = Vec::new();
    for form in function.map_or(vec![], |function| declared(files, path, &function.name)) {
        let tokens = files.tokens(&form.path)?;
        let function = tokens.at(form.offset);
        let mut all = tokens.with_parameter(name);
        let same = all.find(|(name, _)| Some(*name) == function);
        others.extend(same.map(|(_, token)| Spot::new(&form.path, tokens.range(token).start)));
    }
    Ok(others)
}

/// Is this class a `TypedDict`, also through another one in its file?
fn is_dictionary(tokens: &Tokens, class: &str, seen: &mut Vec<String>) -> bool {
    if seen.iter().any(|known| known == class) {
        return false;
    }
    seen.push(class.to_owned());
    let mut declared = (0..tokens.len())
        .filter(|token| tokens.is(*token, class) && tokens.role_of(*token) == Role::Declared);
    let bases = declared.next().map(|class| tokens.bases(class));
    let mut bases = bases.into_iter().flatten().flatten();
    bases.any(|base| tokens.is(base, "TypedDict") || is_dictionary(tokens, tokens.text(base), seen))
}

/// A place with the name that can mean what was asked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mention {
    pub spot: Spot,
    pub token: usize,
    pub look: Look,
}

/// A name in a path. When several pieces give the text, keep the joined path and the position of the
/// name in it. The spot is always that of the name as written in the file.
#[derive(Debug)]
pub struct InPath {
    pub mention: Mention,
    pub joined: Option<(Rc<str>, usize)>,
}

/// What a place looks like.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Look {
    /// A name in the code.
    Name,
    /// Between quotes in square brackets, where a type can stand: `Mapped["list[Cart]"]`.
    Type,
    /// Between quotes elsewhere: a type like `def make() -> "Cart"`, or any other text.
    Quoted,
    /// Between quotes in square brackets, as the key of a dictionary or an `Enum`: `Colour["RED"]`.
    Key,
    /// In `__all__`, or in `__slots__` or `__match_args__` of the class.
    Listed,
    /// The dots alone name the package: `from . import total`.
    Dots,
    /// In the body of a class that does not have its own yet, so it means that of the module: `total = total`.
    Module,
    /// The text says which member of a value is meant: `getattr(cart, "total")`, or `cart.get("total")` where the
    /// class is a `TypedDict`.
    Member,
    /// In a decorator in a class, which can mean a field of it: `@field_validator("total")`.
    Decorator,
    /// The text asks pytest for a fixture: `usefixtures("cart")`.
    Request,
    /// A test can get it and ask for the fixture with this name: `@pytest.fixture(params=["cart"])`.
    Value,
    /// The text says where it is, and something looks for it when the program runs: `patch("shop.cart.total")`.
    Text,
}

/// Everything that a search finds before `ty` is asked.
#[derive(Debug, Default)]
pub struct Mentions {
    /// The files in which a use can stand, the asked one first.
    pub files: Vec<ProjectPath>,
    pub all: Vec<Mention>,
    /// Where an import gives another name: `go` in `from shop import start as go`.
    pub renamed: Vec<Spot>,
    /// The name of the question, and all that imports give it.
    pub names: BTreeSet<String>,
    /// The files that declare one of these names or import it.
    pub modules: Vec<ProjectPath>,
    /// Files where one of these always stands for itself, and never behind a dot or in a text.
    pub plain: HashSet<ProjectPath>,
    pub open: Vec<Open>,
    /// Names behind a dot in other texts that can be the whole path of something. Nobody has looked yet where it leads.
    pub paths: Vec<InPath>,
    /// Files with a possible setting, including keyword arguments and paths to the proxy.
    pub settings: Vec<ProjectPath>,
    /// Where a text names one of the asked files among other words.
    pub named: Vec<Spot>,
}

/// Functions that find an attribute by its name.
const BY_NAME: [&str; 12] = [
    "getattr",
    "setattr",
    "hasattr",
    "delattr",
    "attrgetter",
    "methodcaller",
    "getattr_static",
    "__getattribute__",
    "__getattr__",
    "__setattr__",
    "__delattr__",
    // Of `pytest-mock`.
    "spy",
];
/// Methods of a dictionary whose first argument is a key.
const BY_KEY: [&str; 3] = ["get", "pop", "setdefault"];
/// Functions that take the names of fixtures: two of pytest, and two that packages add.
const BY_FIXTURE: [&str; 4] = ["usefixtures", "getfixturevalue", "lazy_fixture", "lf"];
/// Functions that take the name of a class where it can not be imported, most of them of SQLAlchemy and Django.
const BY_CLASS: [&str; 6] = [
    "ForwardRef",
    "relationship",
    "ForeignKey",
    "OneToOneField",
    "ManyToManyField",
    "get_model",
];

impl Mentions {
    /// Also says which other members belong to the asked one, because the same files have the name.
    pub fn find(
        files: &Files,
        asked: &mut Asked,
        environments: &Environments,
    ) -> Result<Self, Refusal> {
        let mut out = Self::default();
        for spot in &asked.declared {
            if !out.files.contains(&spot.path) {
                out.files.push(spot.path.clone());
            }
        }
        if asked.scope == Scope::Local {
            return Ok(out);
        }
        let mut search = Search {
            files,
            asked,
            names: BTreeSet::new(),
            seen: BTreeMap::new(),
            renamed: BTreeSet::new(),
        };
        out.open = search.run()?;
        files.context.has_seen_all();
        let kin = Kin::find(files, asked, &search.seen, environments)?;
        let Search {
            names,
            seen,
            renamed,
            ..
        } = search;
        asked.kin = kin;
        let search = Search {
            files,
            asked,
            names,
            seen,
            renamed,
        };
        out.open.extend_from_slice(&asked.open);
        out.modules = search.modules();
        let modules = out.modules.iter().map(|path| parts_of(path));
        let modules: Vec<_> = modules.collect();
        let named = Named::new(files, asked);
        let is_setting = asked.scope == Scope::Module
            && asked.name.chars().any(char::is_uppercase)
            && !asked.name.chars().any(char::is_lowercase);
        for (path, tokens) in &search.seen {
            let text = tokens.source().as_str();
            if is_setting && (text.contains("settings") || text.contains("django")) {
                out.settings.push(path.clone());
            }
            let before = out.all.len();
            search.look(path, tokens, &modules, (&mut out.all, &mut out.paths));
            out.named.extend(named.find(path, tokens));
            // `import_module(f"{SHOP}.cart")` has no place with the name.
            let is_loading = matches!(asked.scope, Scope::File(_)) && !tokens.loaded().is_empty();
            let is_needed = out.all.len() > before || is_loading || asked.kin.below.is_in(path);
            if is_needed && !out.files.contains(path) {
                out.files.push(path.clone());
            }
            let mut here = out.all[before..].iter();
            let is_plain = |mention: &Mention| match mention.look {
                Look::Name => {
                    matches!(tokens.role_of(mention.token), Role::Name | Role::Import)
                }
                look => look == Look::Listed,
            };
            if here.all(is_plain) {
                out.plain.insert(path.clone());
            }
            if !tokens.is_sound() {
                let message = format!(
                    "{path} has a bracket or a text without an end, so a use in it can be missing"
                );
                out.open
                    .push(Open::file(path.clone(), Why::Syntax, message));
            }
        }
        out.renamed = search.renamed.into_iter().collect();
        out.names = search.names;
        Ok(out)
    }
}

struct Search<'f> {
    files: &'f Files<'f>,
    asked: &'f Asked,
    /// The name of the question, and all that imports give it.
    names: BTreeSet<String>,
    seen: BTreeMap<ProjectPath, Rc<Tokens>>,
    renamed: BTreeSet<Spot>,
}

impl Search<'_> {
    /// Reads every file with the name. An import can give it another one, and then other files know it only by that.
    fn run(&mut self) -> Result<Vec<Open>, Refusal> {
        let context = self.files.context;
        let mut open = Vec::new();
        let mut fresh = self.asked.names();
        loop {
            let found = match self.files_with(&fresh)? {
                Found::Complete(all) => all.into_items(),
                Found::Incomplete(some) => {
                    open.extend_from_slice(some.open());
                    some.into_items()
                }
            };
            let paths = found.into_iter();
            let paths: Vec<_> = paths.filter(|path| !self.seen.contains_key(path)).collect();
            let read = parallel(&paths, |_, path| context.read(path).map(Tokens::new));
            for (path, tokens) in paths.into_iter().zip(read) {
                let tokens = self.files.keep(&path, tokens?);
                self.seen.insert(path, tokens);
            }
            self.names.extend(fresh);
            fresh = self.new_names()?;
            if fresh.is_empty() {
                break;
            }
        }
        open.sort_by(|a, b| a.path.cmp(&b.path));
        open.dedup();
        Ok(open)
    }

    /// The files with any of these names. There can be some too many, but none too few. The first look into all files also
    /// says which of them can change where Python looks for modules.
    fn files_with(&self, names: &BTreeSet<String>) -> Answer<Vec<ProjectPath>> {
        let changing = &self.files.changing;
        let is_first = changing.get().is_none();
        let words = names.iter().map(|name| Word::new(name, Language::Python));
        let words: Vec<_> = words.collect();
        let packages = self.asked.packages();
        // In a file that is not readable as text everywhere, only names in ASCII can be found for sure.
        let is_sure = names.iter().all(|name| name.is_ascii());
        let looked = self.files.context.scan(Language::Python, |path, text| {
            let is_strange = !is_sure && !text.is_exact();
            let text = text.as_str();
            let is_ours = words.iter().any(|word| word.is_in(text))
                || packages.iter().any(|package| path.is_within(package)) && has_dots(text);
            let is_changing = is_first && search_path::is_changing(text);
            (is_ours || is_changing || is_strange).then_some((is_ours, is_changing, is_strange))
        })?;
        looked.and_then(|looked| {
            let paths = |is_so: fn(&(bool, bool, bool)) -> bool| {
                let some = looked.iter().filter(move |(_, found)| is_so(found));
                some.map(|(path, _)| path.clone())
            };
            changing.get_or_init(|| Changing::new(paths(|(_, is_changing, _)| *is_changing)));
            let open = paths(|(.., is_strange)| *is_strange).map(|path| {
                let message = format!("{path} is not in UTF-8, so names in it can be missing");
                Open::file(path, Why::Unread, message)
            });
            Ok(Found::new(
                paths(|(is_ours, ..)| *is_ours).collect(),
                open.collect(),
            ))
        })
    }

    /// The names that imports give to one of ours.
    fn new_names(&mut self) -> Result<BTreeSet<String>, Refusal> {
        let mut fresh = BTreeSet::new();
        let is_file = matches!(self.asked.scope, Scope::File(_));
        if self.asked.scope != Scope::Module && !is_file {
            return Ok(fresh);
        }
        for (path, tokens) in &self.seen {
            let imports = tokens.imports().iter();
            // `import shop.cart as cart` gives a name to a file.
            for import in imports.filter(|import| is_file || import.is_from()) {
                for (parts, alias) in &import.names {
                    let Some(alias) = *alias else { continue };
                    if self.names.contains(tokens.text(parts[parts.len() - 1]))
                        && !self.files.is_foreign(tokens, alias)?
                    {
                        self.renamed
                            .insert(Spot::new(path, tokens.range(alias).start));
                        let name = tokens.text(alias);
                        if !self.names.contains(name) {
                            fresh.insert(name.to_owned());
                        }
                    }
                }
            }
        }
        Ok(fresh)
    }

    /// The files that have one of the names.
    fn modules(&self) -> Vec<ProjectPath> {
        let has_name = |path: &ProjectPath, tokens: &Tokens| {
            self.asked.declared.iter().any(|spot| spot.path == *path)
                || self.names.iter().any(|name| imports(tokens, name))
        };
        let seen = self.seen.iter();
        let files = seen.filter(|(path, tokens)| has_name(path, tokens));
        files.map(|(path, _)| path.clone()).collect()
    }

    /// Finds the places in one file.
    fn look(
        &self,
        path: &ProjectPath,
        tokens: &Tokens,
        modules: &[Vec<&str>],
        (all, paths): (&mut Vec<Mention>, &mut Vec<InPath>),
    ) {
        let declared = self.asked.declared.iter();
        let declared: Vec<_> = declared.filter(|spot| spot.path == *path).collect();
        let is_declaring = self.asked.is_declared_in(path) || self.asked.is_in_package_of(path);
        // Does it stand in the class that has the member?
        let is_inside = |token| {
            let class = tokens.class_around(token).filter(|_| is_declaring);
            let class = class.map(|class| Spot::new(path, tokens.range(class).start));
            class.is_some_and(|class| self.asked.owns(&class))
        };
        let decorators: Vec<_> = if self.asked.scope == Scope::Parameter {
            let functions = declared.iter().filter_map(|spot| {
                let bracket = tokens.bracket(tokens.at(spot.offset)?)?;
                tokens.function(bracket)
            });
            functions.map(|name| tokens.decorators(name)).collect()
        } else {
            vec![]
        };
        if !self.asked.packages().is_empty() {
            let imports = tokens.imports().iter();
            let dots = imports.filter(|import| import.is_from() && import.module.is_empty());
            all.extend(dots.map(|import| {
                let token = import.all.start + 1;
                Mention {
                    spot: Spot::new(path, tokens.range(token).start),
                    token,
                    look: Look::Dots,
                }
            }));
        }
        let can_be_behind = match &self.asked.scope {
            Scope::Module | Scope::File(_) => true,
            Scope::Member(owner) => !owner.is_dictionary,
            Scope::Parameter | Scope::Local => false,
        };
        let mut known = BTreeMap::new();
        for token in 0..tokens.len() {
            let mention = |offset, look| Mention {
                spot: Spot::new(path, offset),
                token,
                look,
            };
            match tokens.kind(token) {
                Some(Kind::Name) => {
                    let name = tokens.text(token);
                    if self.names.contains(name) && self.can_mean(tokens, token, name, is_declaring)
                    {
                        all.push(mention(tokens.range(token).start, Look::Name));
                    }
                }
                Some(Kind::Text) => {
                    let content = tokens.content(token);
                    let text = &tokens.source().as_str()[content.clone()];
                    // Once for the whole text, because a table between quotes can have a name in each of its lines.
                    let is_type = LazyCell::new(|| !tokens.is_bytes(token) && is_type(text));
                    for name in self
                        .names
                        .iter()
                        .filter(|name| text.contains(name.as_str()))
                    {
                        let word = Word::new(name, Language::Python);
                        let look_of_text = self.look_of(tokens, token, name, text, is_inside);
                        for at in word.places(text) {
                            // Behind a dot, a type begins with something that the file knows.
                            let first = first_before(text, at);
                            let can_be_type =
                                self.is_reached(text, (at, name), || is_inside(token)) && *is_type;
                            let is_known = can_be_type && {
                                let first = first.unwrap_or(name);
                                *known.entry(first).or_insert_with(|| knows(tokens, first))
                            };
                            let mut decorators = decorators.iter();
                            let look = if decorators.any(|all| all.contains(&token))
                                && can_be_parameter(text, at)
                            {
                                Look::Text
                            } else if let Some(look) = look_of_text {
                                look
                            } else if self.is_way_to_it(modules, text, (at, name)) {
                                Look::Text
                            } else {
                                if can_be_behind
                                    && self.can_begin(text, at)
                                    && !tokens.is_bytes(token)
                                {
                                    paths.push(InPath {
                                        mention: mention(content.start + at, Look::Text),
                                        joined: None,
                                    });
                                }
                                let of = subscripted(tokens, token);
                                match of.map(|of| tokens.kind(of) == Some(Kind::Name)) {
                                    // `Mapped["Cart"]`
                                    Some(true) if is_known || can_be_type && first.is_none() => {
                                        Look::Type
                                    }
                                    None if is_known => Look::Quoted,
                                    // `carts()["Cart"]` is the key of something.
                                    _ => continue,
                                }
                            };
                            all.push(mention(content.start + at, look));
                        }
                    }
                }
                Some(Kind::Sign)
                    if can_be_behind
                        && tokens.is(token, "(")
                        && token > 0
                        && tokens.kind(token - 1) == Some(Kind::Name) =>
                {
                    self.joined(tokens, token, path, paths);
                }
                _ => {}
            }
        }
    }

    /// A path in the first argument of a call, such as `patch('shop.cart' '.cart.size')`.
    fn joined(&self, tokens: &Tokens, open: usize, path: &ProjectPath, paths: &mut Vec<InPath>) {
        let first = open + 1;
        let Some(pieces) = pieces(tokens, first) else {
            return;
        };
        let source = tokens.source().as_str();
        let mut text = String::new();
        for piece in &pieces {
            let part = &source[piece.clone()];
            if !part.chars().all(|c| c == '.' || in_name(c)) {
                return;
            }
            text.push_str(part);
        }
        if !text.contains('.') || !is_dotted(&text) {
            return;
        }
        let text = Rc::<str>::from(text);
        let can_be_first = matches!(self.asked.scope, Scope::File(_)) && !tokens.is(first, "{");
        let mut start = 0;
        let mut pieces = pieces.into_iter();
        let Some(mut piece) = pieces.next() else {
            return;
        };
        let mut at = 0;
        for (count, name) in text.split('.').enumerate() {
            while at >= start + piece.len() {
                start += piece.len();
                let Some(next) = pieces.next() else { return };
                piece = next;
            }
            // Only point at names that are written in one piece.
            if self.names.contains(name)
                && at + name.len() <= start + piece.len()
                && (count > 0 || can_be_first)
            {
                let mention = Mention {
                    spot: Spot::new(path, piece.start + at - start),
                    token: first,
                    look: Look::Text,
                };
                paths.push(InPath {
                    mention,
                    joined: Some((Rc::clone(&text), count)),
                });
            }
            at += name.len() + 1;
        }
    }

    /// Can a name in the code mean what was asked?
    fn can_mean(&self, tokens: &Tokens, token: usize, name: &str, is_declaring: bool) -> bool {
        let role = tokens.role_of(token);
        if role == Role::Parameter {
            // An import can give a fixture another name.
            let mut fixture = self.asked.fixture.iter();
            return fixture.any(|asked| name == asked || name != self.asked.name);
        }
        match &self.asked.scope {
            // Each name in `import shop.cart as kart` stands for a file.
            Scope::File(_) => match role {
                Role::Import | Role::Attribute => true,
                // `from .cart import total` in a package gives it the name `cart` as well.
                Role::Name => is_declaring || imports(tokens, name),
                _ => false,
            },
            Scope::Module => match role {
                // `total` in `import total.a` is a module.
                Role::Import => tokens.import_at(token).is_some_and(|import| {
                    import.is_from() && import.names.iter().any(|(parts, _)| parts[0] == token)
                }),
                Role::Name => is_declaring || imports(tokens, name),
                Role::Attribute => true,
                _ => false,
            },
            Scope::Member(owner) => match role {
                // `total` in `class Film(Movie, total=False)` is for whatever makes the class.
                Role::Argument => {
                    let bracket = tokens.bracket(token);
                    bracket.is_some_and(|bracket| !tokens.has_bases(bracket))
                }
                Role::Attribute => !owner.is_dictionary,
                _ => false,
            },
            Scope::Parameter => role == Role::Argument && !tokens.in_pattern(token),
            Scope::Local => false,
        }
    }

    /// What a text is that has a name in it. Nothing for one that needs more to tell, or that means nothing.
    fn look_of(
        &self,
        tokens: &Tokens,
        token: usize,
        name: &str,
        text: &str,
        is_inside: impl Fn(usize) -> bool,
    ) -> Option<Look> {
        let is_name = text == name;
        let bracket = tokens.bracket(token);
        let called = bracket
            .filter(|bracket| tokens.is(*bracket, "("))
            .map(|bracket| tokens.before(bracket));
        let list = tokens.text(tokens.statement(token));
        if self.asked.fixture.is_some() {
            if is_name && called.is_some_and(|called| BY_FIXTURE.contains(&called)) {
                return Some(Look::Request);
            }
            if text.split(',').any(|one| one.trim() == name) && can_ask(tokens, token) {
                return Some(Look::Value);
            }
        }
        match &self.asked.scope {
            Scope::Module | Scope::File(_) if is_name && list == "__all__" => {
                return Some(Look::Listed);
            }
            // `import_module("cart")`
            Scope::File(_) if tokens.names_module(token) => return Some(Look::Text),
            Scope::Module
                if is_name
                    && self.asked.is_class
                    && called.is_some_and(|called| BY_CLASS.contains(&called)) =>
            {
                return Some(Look::Text);
            }
            Scope::Member(_) if is_name && matches!(list, "__slots__" | "__match_args__") => {
                return is_inside(token).then_some(Look::Listed);
            }
            Scope::Member(owner) if owner.is_dictionary => {
                return key(tokens, token, called).filter(|_| is_name);
            }
            // `Colour["RED"]`
            Scope::Member(_)
                if is_name
                    && subscripted(tokens, token)
                        .is_some_and(|of| self.asked.is_owner(tokens.text(of))) =>
            {
                return Some(Look::Key);
            }
            _ => {}
        }
        if is_name && subscripted(tokens, token).is_some_and(|of| tokens.is(of, "__dict__")) {
            return Some(Look::Member);
        }
        let is_found_by_name = called.is_some_and(|called| {
            // `patch.object(cart, "total")`, `cart.__dict__.pop("total")`
            let of = tokens.text(bracket.unwrap_or_default().saturating_sub(3));
            BY_NAME.contains(&called)
                || of == "patch" && called == "object"
                || of == "__dict__" && BY_KEY.contains(&called)
        });
        if self.asked.scope == Scope::Parameter {
            return None;
        }
        // `attrgetter("cart.total")`
        let can_be_part = !is_name && self.asked.is_member() && is_dotted(text);
        if !is_found_by_name {
            // `patch("shop.cart.total")`, where `cart` is an object.
            if can_be_part && bracket.is_some_and(|bracket| is_patched(tokens, bracket)) {
                return Some(Look::Text);
            }
            let is_decorator = tokens.is(tokens.statement(token), "@");
            let can_be_field = self.asked.is_member() && self.asked.fixture.is_none();
            return (is_name && is_decorator && can_be_field).then_some(Look::Decorator);
        }
        is_name
            .then_some(Look::Member)
            .or(can_be_part.then_some(Look::Text))
    }

    /// Does `shop.engine.ignite` lead to what was asked? A module that has it stands in front of the name, or its
    /// class. Django knows `Order` in `shop/models.py` as `shop.Order`.
    fn is_way_to_it(&self, modules: &[Vec<&str>], text: &str, (at, name): (usize, &str)) -> bool {
        // A path can begin with a file: `cart` in `cart.total`.
        if let Scope::File(whole) = &self.asked.scope
            && at == 0
        {
            let is_path = text.len() > name.len() && is_dotted(text);
            return is_path && whole.names().any(|own| own == name);
        }
        way_before(text, at).is_some_and(|way| match &self.asked.scope {
            Scope::File(whole) => {
                let own = whole
                    .modules
                    .iter()
                    .filter_map(|path| path.rsplit_once('/'));
                let mut above = own.filter(|(_, last)| *last == name);
                above.any(|(above, _)| above.split('/').collect::<Vec<_>>().ends_with(&way))
                    || modules.iter().any(|module| module.ends_with(&way))
            }
            Scope::Module => modules.iter().any(|module| {
                module.ends_with(&way)
                    || self.asked.is_class && way.len() == 1 && module.contains(&way[0])
            }),
            Scope::Member(_) => way.last().is_some_and(|class| self.asked.is_owner(class)),
            Scope::Parameter | Scope::Local => false,
        })
    }

    /// Can the path that ends with this name begin with a module of the project?
    fn can_begin(&self, text: &str, at: usize) -> bool {
        let is_there = |way: Vec<&str>| {
            let tree = self.files.tree();
            tree.is_ok_and(|tree| tree.around(&[], way[0]).next().is_some())
        };
        way_before(text, at).is_some_and(is_there)
    }

    /// If this text is a type, can it mean what was asked? A member stands behind its class, as in `list[Cart.Status]`.
    /// Only in the body of the class it can do without.
    fn is_reached(
        &self,
        text: &str,
        (at, name): (usize, &str),
        is_inside: impl FnOnce() -> bool,
    ) -> bool {
        match &self.asked.scope {
            Scope::Module => true,
            // No type is a file. But `cart.Cart` begins with one.
            Scope::File(_) => text[at + name.len()..].starts_with('.'),
            Scope::Member(_) => text[..at].ends_with('.') || self.asked.is_class && is_inside(),
            Scope::Parameter | Scope::Local => false,
        }
    }
}

/// The complete first argument, when it joins plain texts or begins with the name of the module.
/// A template without braces has no tokens. Check the gaps as well so none of its text is lost.
fn pieces(tokens: &Tokens, first: usize) -> Option<Vec<Range<usize>>> {
    let source = tokens.source().as_str();
    let mut begin = tokens.range(first - 1).end;
    let mut at = first;
    let mut pieces = Vec::new();
    if tokens.is(first, "{") && tokens.is(first + 1, "__name__") && tokens.is(first + 2, "}") {
        let end = tokens.range(first).start;
        let prefix = &source[tokens.next_code(begin..end)..end];
        let quotes = prefix.trim_start_matches(['f', 'F', 'r', 'R']);
        let field = tokens.range(first).end..tokens.range(first + 2).start;
        if !prefix.contains(['f', 'F'])
            || !matches!(quotes, "'" | "\"" | "'''" | "\"\"\"")
            || source[field].trim() != "__name__"
        {
            return None;
        }
        let rest = tokens.piece(tokens.range(first + 2).end)?;
        if !source[rest.clone()].starts_with('.') || !source[rest.end..].starts_with(quotes) {
            return None;
        }
        begin = rest.end + quotes.len();
        at += 3;
        pieces.extend([tokens.range(first + 1), rest]);
    } else if tokens.kind(first) != Some(Kind::Text)
        || tokens.kind(first + 1) != Some(Kind::Text) && !tokens.is(first + 1, "+")
    {
        return None;
    }
    loop {
        tokens.kind(at)?;
        let end = tokens.range(at).start;
        if tokens.next_code(begin..end) != end {
            return None;
        }
        if matches!(tokens.text(at), ")" | ",") {
            return Some(pieces);
        }
        if tokens.is(at, "+") && tokens.kind(at + 1) == Some(Kind::Text) {
            begin = tokens.range(at).end;
            at += 1;
            continue;
        }
        if tokens.kind(at) != Some(Kind::Text) || tokens.is_bytes(at) {
            return None;
        }
        pieces.push(tokens.content(at));
        begin = tokens.range(at).end;
        at += 1;
    }
}

/// The places between quotes where a type can have this name.
pub fn quoted(path: &ProjectPath, tokens: &Tokens, name: &str) -> Vec<Spot> {
    let word = Word::new(name, Language::Python);
    let mut places = Vec::new();
    for token in (0..tokens.len()).filter(|token| tokens.kind(*token) == Some(Kind::Text)) {
        let content = tokens.content(token);
        let text = &tokens.source().as_str()[content.clone()];
        if word.is_in(text) && !tokens.is_bytes(token) && is_type(text) {
            let found = word.places(text).map(|at| content.start + at);
            places.extend(found.map(|offset| Spot::new(path, offset)));
        }
    }
    places
}

/// Does a file get this name from another one?
pub fn imports(tokens: &Tokens, name: &str) -> bool {
    let has = |import: &Import| {
        import.star
            || import.names.iter().any(|(parts, alias)| {
                let bound = alias.unwrap_or(parts[0]);
                tokens.is(bound, name)
            })
    };
    tokens.imports().iter().any(has)
}

/// Does this name stand for something in a file?
pub fn knows(tokens: &Tokens, name: &str) -> bool {
    let stands = |token| matches!(tokens.role_of(token), Role::Name | Role::Declared);
    imports(tokens, name) || (0..tokens.len()).any(|token| tokens.is(token, name) && stands(token))
}

/// The key of a `TypedDict`, or of any other dictionary.
fn key(tokens: &Tokens, token: usize, called: Option<&str>) -> Option<Look> {
    let (before, behind) = (tokens.before(token), tokens.text(token + 1));
    let bracket = tokens.bracket(token);
    match before {
        "[" if behind == "]" && subscripted(tokens, token).is_some() => return Some(Look::Key),
        "(" if called.is_some_and(|called| BY_KEY.contains(&called)) => return Some(Look::Member),
        _ => {}
    }
    let is_literal = behind == ":" && bracket.is_some_and(|bracket| tokens.is(bracket, "{"));
    let is_searched = behind == "in" || behind == "not" && tokens.is(token + 2, "in");
    (is_literal || is_searched).then_some(Look::Text)
}

/// Can this be the bracket of the `patch` that replaces something for a test? A client has one as well, and it takes no
/// such path.
fn is_patched(tokens: &Tokens, bracket: usize) -> bool {
    let name = |back: usize| bracket.checked_sub(back).map_or("", |at| tokens.text(at));
    let is_patch = match name(1) {
        "patch" => true,
        "dict" | "multiple" => name(3) == "patch",
        _ => false,
    };
    let is_mock = |name: &str| name.contains("mock");
    let mut imports = tokens.imports().iter();
    is_patch
        && (is_mock(name(3))
            || is_mock(name(5))
            || imports.any(|import| import.all.clone().any(|at| is_mock(tokens.text(at)))))
}

/// What stands in front of the brackets of `carts["total"]`. Nothing for those of a list.
fn subscripted(tokens: &Tokens, token: usize) -> Option<usize> {
    let bracket = tokens.bracket(token)?;
    let of = bracket.checked_sub(1)?;
    let has_value = match tokens.kind(of)? {
        Kind::Name => !matches!(
            tokens.text(of),
            "in" | "return" | "and" | "or" | "not" | "is" | "else" | "if" | "yield"
        ),
        _ => matches!(tokens.text(of), ")" | "]"),
    };
    (tokens.is(bracket, "[") && has_value).then_some(of)
}

/// Can the decorator of a function mean its parameter: `@get("/carts/{total}")`, `@parametrize("size, total", [])`,
/// `@option("--total")`?
fn can_be_parameter(text: &str, at: usize) -> bool {
    let before = text[..at].trim_end();
    before.is_empty() || before.ends_with(['{', '<', ':', '-', ','])
}

/// Does every module have it, like `__file__` and `__name__`?
pub fn is_usual(name: &str) -> bool {
    name.len() > 4 && name.starts_with("__") && name.ends_with("__")
}

/// Is a text nothing else than a path like `shop.cart.total` or `shop.cart:total`?
pub fn is_dotted(text: &str) -> bool {
    text.split(['.', ':'])
        .all(|part| !part.is_empty() && part.chars().all(in_name))
}

/// Does a text have an import from dots alone, like `from . import cart`? There can be some too many, but none too few.
fn has_dots(text: &str) -> bool {
    text.match_indices("import").any(|(at, _)| {
        let before = text[..at].trim_end_matches(|c: char| c.is_whitespace() || c == '\\');
        let is_between = |c: char| c.is_whitespace() || matches!(c, '.' | '\\');
        before.ends_with('.') && before.trim_end_matches(is_between).ends_with("from")
    })
}

/// The last name of a path without an ending.
fn last_of(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// What stands before a name in `shop.engine.ignite` or `shop.engine:ignite`. Nothing for a text of another form.
fn way_before(text: &str, at: usize) -> Option<Vec<&str>> {
    let before = text[..at].strip_suffix(['.', ':'])?;
    is_dotted(text).then(|| before.split(['.', ':']).collect())
}

/// The first name of the ones that dots join with the one at this place: `shop` in `list[shop.cart.Cart]`.
fn first_before(text: &str, at: usize) -> Option<&str> {
    let before = text[..at].rsplit(|c| !in_name(c) && c != '.').next()?;
    before.split_once('.').map(|(first, _)| first)
}

/// Could this be a type between quotes? In a sentence two words follow each other with nothing but a space between them.
fn is_type(text: &str) -> bool {
    // A route like `/schema/openapi.json` cannot be a type. A slash inside a
    // type can belong to a literal or to the metadata of `Annotated`.
    if text.trim_start().starts_with('/') {
        return false;
    }
    let words = text.split_whitespace().collect::<Vec<_>>();
    words.windows(2).all(|pair| {
        !(pair[0].ends_with(in_name) && pair[1].starts_with(in_name))
            || pair.iter().any(|word| {
                matches!(
                    *word,
                    "if" | "else" | "or" | "and" | "not" | "in" | "is" | "for" | "lambda"
                )
            })
    })
}

#[cfg(test)]
mod tests {
    use oma_code_core::testing::Project;
    use oma_code_core::{Flag, Place, Position};

    use super::*;
    use crate::testing::path;

    /// What `# |` says about a line has to be what a search finds there: `cart.total  # |Name`. `|` in the code marks
    /// what the question is about.
    fn check(files: &[(&str, &str)]) {
        let mut symbol = None;
        let mut expected = Vec::new();
        let plain = files.iter().map(|(file, text)| {
            let mut code = String::new();
            for (line, number) in text.lines().zip(1..) {
                let (line, looks) = line.split_once("  # |").unwrap_or((line, ""));
                let looks = looks.split_whitespace();
                expected.extend(looks.map(|look| format!("{file}:{number} {look}")));
                if let Some((before, behind)) = line.split_once('|') {
                    symbol = Some((path(file), code.len() + before.len()));
                    code += before;
                    code += behind;
                } else {
                    code += line;
                }
                code.push('\n');
            }
            (*file, code)
        });
        let plain: Vec<_> = plain.collect();
        let plain: Vec<_> = plain.iter().map(|(file, code)| (*file, &**code)).collect();
        let project = Project::new(&plain);
        let context = project.context();
        let read = Files::new(&context);
        let (path, offset) = symbol.expect("a mark");
        let mut asked = Asked::new(&read, &symbol_at(&read, path, offset)).unwrap();
        let mentions = Mentions::find(&read, &mut asked, &Environments::new(&read)).unwrap();
        assert_eq!(mentions.open, []);
        let mut found: Vec<_> = mentions
            .all
            .iter()
            .map(|mention| {
                let tokens = read.tokens(&mention.spot.path).unwrap();
                let line = tokens.source().position(mention.spot.offset).line();
                format!("{}:{line} {:?}", mention.spot.path, mention.look)
            })
            .collect();
        found.sort();
        expected.sort();
        assert_eq!(found, expected);
        for mention in &mentions.all {
            assert!(mentions.files.contains(&mention.spot.path), "{mention:?}");
        }
    }

    fn symbol_at(files: &Files, path: ProjectPath, offset: usize) -> Symbol {
        let tokens = files.tokens(&path).unwrap();
        let at = tokens.source().position(offset);
        let outline = files.outline(&path).unwrap();
        let known = outline.all().iter().find(|one| one.place.at == at);
        known.cloned().unwrap_or_else(|| {
            let name = tokens.text(tokens.at(offset).unwrap()).to_owned();
            Symbol {
                own_name: name.clone(),
                name,
                kind: SymbolKind::Variable,
                start_line: at.line(),
                end_line: at.line(),
                place: Place { path, at },
                flags: [Flag::Local].into(),
            }
        })
    }

    /// Looks for a name that this file declares.
    fn find(read: &Files, file: &str, name: &str) -> Mentions {
        let tokens = read.tokens(&path(file)).unwrap();
        let offset = tokens.source().as_str().find(name).unwrap();
        let mut asked = Asked::new(read, &symbol_at(read, path(file), offset)).unwrap();
        Mentions::find(read, &mut asked, &Environments::new(read)).unwrap()
    }

    /// In a file with another encoding only names in ASCII are sure to be found.
    #[test]
    fn a_file_in_another_encoding() {
        let project = Project::new(&[("shop.py", "def 합계(): ...\ndef total(): ...\n")]);
        // A call of the first one in CP949.
        let old = project.root().path().join("old.py");
        std::fs::write(old, b"\xC7\xD5\xB0\xE8()\n").unwrap();
        let context = project.context();
        let strange = "old.py is not in UTF-8, so names in it can be missing";
        for (name, needed) in [("합계", vec![strange]), ("total", vec![])] {
            let open = find(&Files::new(&context), "shop.py", name).open;
            let open: Vec<_> = open.iter().map(|open| &*open.message).collect();
            assert_eq!(open, needed);
        }
    }

    /// The look into all files for a name also tells which of them change where Python looks for modules.
    #[test]
    fn files_that_change_where_python_looks() {
        let files = [
            ("shop.py", "def total(): ...\n"),
            (
                "tests/conftest.py",
                "import sys\nsys.path.insert(0, 'app')\n",
            ),
            ("tests/test_a.py", "import sys\nprint(sys.argv)\n"),
        ];
        let project = Project::new(&files);
        let context = project.context();
        let read = Files::new(&context);
        find(&read, "shop.py", "total");
        let changing = read.changing.get().unwrap();
        let found = files.map(|(file, _)| changing.has(&path(file)));
        assert_eq!(found, [false, true, false]);
        let names = ["shop", "conftest", "test_a"].map(|name| changing.has_name(name));
        assert_eq!(names, [false, true, false]);
    }

    #[test]
    fn a_name_of_a_module() {
        check(&[
            (
                "shop.py",
                "def |total(): ...\n__all__ = ['total']  # |Listed\ntotal()  # |Name\n",
            ),
            (
                "app.py",
                r"
from shop import total  # |Name
import total.a
total  # |Name
cart.total  # |Name
make(total=1)
def f(total): ...
one: 'dict[str, total]'  # |Quoted
Mapped['total']  # |Type
Mapped['dict[str, cart.total]']  # |Type
Mapped['a total of 3']
one: b'total'
Mapped[b'total'], cast(rb'list[total]', one), {b'total': B'total'}
patch(b'shop.total')  # |Text
carts()['total'], carts['a']['total']
['total', 'a total of 3', 'totals']  # |Quoted
getattr(shop, 'total')  # |Member
patch('shop.total')  # |Text
patch('app:total')  # |Text
patch('other.total')
patch('.total')  # |Quoted
Mapped['shop.total'], Mapped['cart.total'], Mapped['other.total']  # |Text Type
",
            ),
            // Here it is something else, as far as it is no attribute. What `__all__` means is for `ty`.
            (
                "far.py",
                "from away import more\ntotal, more.total  # |Name\n__all__ = ['total']  # |Listed\n",
            ),
        ]);
    }

    #[test]
    fn a_class_that_a_library_looks_for() {
        check(&[
            ("shop/models.py", "class |Order: ...\n"),
            (
                "app.py",
                r"
relationship('Order', back_populates='cart')  # |Text
ForeignKey(to='shop.Order')  # |Text
USED = 'shop.Order'  # |Text
ForeignKey('order.id'), ForeignKey('away.Order')
get('Order')
",
            ),
        ]);
        check(&[
            ("shop/models.py", "def |total(): ...\n"),
            ("app.py", "relationship('total')\nUSED = 'shop.total'\n"),
        ]);
    }

    #[test]
    fn a_member() {
        check(&[
            (
                "shop.py",
                r"
class Cart:
    __slots__ = 'size', 'total'  # |Listed
    __match_args__ = ('total',)  # |Listed
    |total = 1

__slots__ = ['total']
",
            ),
            (
                "app.py",
                r"
cart.total  # |Name
total
make(total=1)  # |Name
class Film(Movie, total=False): ...
getattr(cart, 'total')  # |Member
get(cart, 'total')
patch.object(cart, 'total')  # |Member
other.object(cart, 'total')
attrgetter('total')  # |Member
attrgetter('cart.total')  # |Text
attrgetter('the total')
object.__setattr__(cart, 'total', 1)  # |Member
mocker.spy(cart, 'total')  # |Member
cart.__dict__['total'], cart.__dict__.pop('total')  # |Member Member
cart.pop('total')
class Small(Cart):
    @check('total')  # |Decorator
    @check('the total')
    @patch.object(Cart, 'total')  # |Member
    def f(self): ...
patch('shop.Cart.total')  # |Text
patch('shop.total')
mocker.patch('shop.cart.total')  # |Text
mocker.patch.dict('shop.cart.total')  # |Text
client.patch('shop.cart.total')
Cart['total']  # |Key
carts['total']
Mapped['total'], Mapped['list[total]']
Mapped['list[Cart.total]'], Mapped['cart.total']  # |Type Type
Mapped['Big.total']
Mapped['Cart.total']  # |Text
",
            ),
        ]);
    }

    #[test]
    fn a_key() {
        check(&[
            (
                "shop.py",
                r"
class Page[T](TypedDict):
    items: list[T]

class Row(Page[int]):
    |total: int
",
            ),
            (
                "app.py",
                r"
row['total']  # |Key
rows()['total'], rows[0]['total']  # |Key Key
['total'], row.total
x in ['total']
row.get('total')  # |Member
row.find('total')
{'total': 1}  # |Text
{'total', 1}
'total' in row, 'total' not in row  # |Text Text
Row(total=1)  # |Name
",
            ),
        ]);
    }

    /// In its own body a class needs no dot, and only a class can be a type.
    #[test]
    fn a_class_in_a_class() {
        let other = "Mapped['Status']\nMapped['Status']\nMapped['Cart.Status']  # |Text\n";
        check(&[
            (
                "shop.py",
                "class Cart:\n    class |Status: ...\n    one: Mapped['Status']  # |Type\nMapped['Status']\n",
            ),
            ("app.py", other),
        ]);
        check(&[(
            "shop.py",
            "class Cart:\n    |total = 1\n    one: Mapped['total']\n",
        )]);
    }

    /// `ty` finds a name in a type by itself, if it gets the file.
    #[test]
    fn files_for_ty() {
        for (code, has_class, has_member) in [
            ("from shop import Cart\none: 'Cart'", true, false),
            ("from shop import *\none: 'Cart'", true, false),
            ("import shop as s\none: 's.Cart'", true, false),
            ("import shop as s\none: 'list[s.Cart.Status]'", true, true),
            ("from away import C\none: 'C.Status'", false, true),
            // Nothing here has these names. But the way to a member can stand in any text.
            ("one: 'Cart'", false, false),
            ("one: 's.C.Status'", false, false),
            ("one: 's.Cart.Status'", false, true),
            (
                "import shop as s\nprint('a s.Cart.Status here')",
                false,
                false,
            ),
            ("import shop as s\n# s.Cart.Status", false, false),
        ] {
            let project = Project::new(&[
                ("shop.py", "class Cart:\n    class Status: ...\n"),
                ("app.py", code),
            ]);
            let context = project.context();
            let files = Files::new(&context);
            for (offset, is_there) in [(6, has_class), (22, has_member)] {
                let symbol = symbol_at(&files, path("shop.py"), offset);
                let mut asked = Asked::new(&files, &symbol).unwrap();
                let environments = Environments::new(&files);
                let found = Mentions::find(&files, &mut asked, &environments).unwrap();
                assert_eq!(found.files.contains(&path("app.py")), is_there, "{code}");
            }
        }
    }

    #[test]
    fn a_parameter() {
        check(&[
            (
                "shop.py",
                r"
@get('/total/{total:int}')  # |Text
@parametrize('size, total', [1])  # |Text
@option('--total', help='the total')  # |Text
def make(size, |total): return total

@get('/{total}')
def other(total): ...
",
            ),
            (
                "app.py",
                r"
make(total=1)  # |Name
total, cart.total
def f(total): ...
partial(make, 'total')
match cart:
    case Cart(total=1): ...
",
            ),
        ]);
        check(&[
            ("shop.py", "def make():\n    |total = 1\n    total\n"),
            ("app.py", "make(total=1)\n"),
        ]);
    }

    /// Every file is read that knows it by another name, however many times it gets one.
    #[test]
    fn names_that_imports_give() {
        check(&[
            ("shop.py", "def |total(): ...\n"),
            ("a.py", "from shop import total as sum  # |Name\n"),
            ("b.py", "import a\na.sum  # |Name\n"),
            ("c.py", "from a import sum as all  # |Name\n"),
            ("d.py", "from c import all  # |Name\nall()  # |Name\n"),
            ("e.py", "from away import total as other  # |Name\n"),
            ("f.py", "import e\ne.other\n"),
        ]);
    }

    /// The setter of a property and the stub declare the same.
    #[test]
    fn several_declarations() {
        let code = r"
class Cart:
    @property
    def size(self): ...
    @size.setter
    def size(self, size): ...
";
        let stub = "class Cart:\n    size: int\n";
        let project = Project::new(&[("a.py", code), ("a.pyi", stub)]);
        let context = project.context();
        let files = Files::new(&context);
        let (first, last) = (code.find("size(").unwrap(), code.rfind("size(").unwrap());
        let mut symbol = symbol_at(&files, path("a.py"), first);
        let asked = Asked::new(&files, &symbol).unwrap();
        assert!(asked.is_member());
        let declared = asked.declared.iter();
        let declared: Vec<_> = declared
            .map(|spot| (spot.path.as_str(), spot.offset))
            .collect();
        let in_stub = stub.find("size").unwrap();
        assert_eq!(
            declared,
            [("a.py", first), ("a.py", last), ("a.pyi", in_stub)]
        );
        symbol.place.at = Position::new(9, 1).unwrap();
        let refusal = Asked::new(&files, &symbol).unwrap_err();
        assert_eq!(refusal.reason, Reason::NoSymbol);
    }

    #[test]
    fn what_stands_in_a_text() {
        for (text, is) in [
            ("Cart", true),
            ("dict[str, Cart]", true),
            ("list [ Cart ] | None", true),
            ("Cart if x else None", true),
            ("Annotated[Cart, '/shop']", true),
            (" /schema/cart.json", false),
            ("a Cart here", false),
            ("The Cart, it", false),
        ] {
            assert_eq!(is_type(text), is, "{text}");
        }
        for (text, way, first) in [
            (
                "shop.engine.ignite",
                Some(vec!["shop", "engine"]),
                Some("shop"),
            ),
            ("shop.engine:ignite", Some(vec!["shop", "engine"]), None),
            ("shop.ignite.size", Some(vec!["shop"]), Some("shop")),
            ("ignite", None, None),
            (".ignite", None, Some("")),
            ("Then shop.ignite", None, Some("shop")),
            ("dict[str, shop.engine.ignite]", None, Some("shop")),
            ("dict[shop.a, ignite]", None, None),
        ] {
            let at = text.find("ignite").unwrap();
            assert_eq!(way_before(text, at), way, "{text}");
            assert_eq!(first_before(text, at), first, "{text}");
        }
    }
}
