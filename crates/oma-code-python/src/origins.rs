//! What a name stands for, as far as the text alone tells it: what some module makes, a module itself, or something that is
//! not in the project.
//!
//! Before Python runs a program it is settled who knows a name, and an import says from which module it comes. So nobody
//! needs a type to follow the names of modules. Where a value decides, or what the program has done before, it stays
//! unclear.

use std::cell::{LazyCell, RefCell};
use std::iter;
use std::rc::Rc;

use oma_code_core::ProjectPath;
use rustc_hash::FxHashMap as HashMap;

use crate::around::{Around, Lead, can_hide_standard, is_standard};
use crate::files::{Files, Module, inside};
use crate::scopes::{Blocks, Owners, Scope, keeping};
use crate::stubs::Stubs;
use crate::tokens::{Import, Kind, Load, Role, Tokens};

/// What a name stands for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Origin {
    /// What this file makes under this name.
    Made(ProjectPath, String),
    /// A module or package of the project, by its path without an ending.
    Module(String),
    /// Something that is not in the project, by its whole name: `typing.cast`, or `builtins.list`.
    Foreign(String),
    /// What a function or a class makes with `def` or `class`. No module has it.
    Inner,
    /// Another value of a function or a class, like a parameter. No module has it either, but it can be one.
    Value,
    /// Only a type tells it, or what the program has done before.
    Unclear,
}

/// A file, and who knows the names in it.
pub struct Read {
    pub path: ProjectPath,
    pub tokens: Rc<Tokens>,
    /// The name of a module that Python brings along. One of the project can have several.
    pub module: Option<String>,
    blocks: Blocks,
    owners: RefCell<HashMap<String, Option<Rc<Owners>>>>,
}

impl Read {
    pub fn new(path: &ProjectPath, tokens: Rc<Tokens>) -> Self {
        Self {
            path: path.clone(),
            blocks: Blocks::new(&tokens),
            tokens,
            module: None,
            owners: RefCell::default(),
        }
    }

    /// The same for a module of Python.
    pub fn of_python(path: &ProjectPath, tokens: Rc<Tokens>, module: &str) -> Self {
        let module = Some(module.to_owned());
        Self {
            module,
            ..Self::new(path, tokens)
        }
    }

    /// Who knows this name. Nothing when the text does not tell it.
    pub fn owners(&self, name: &str) -> Option<Rc<Owners>> {
        if let Some(known) = self.owners.borrow().get(name) {
            return known.clone();
        }
        let owners = Owners::new(&self.tokens, &self.blocks, name).map(Rc::new);
        let mut known = self.owners.borrow_mut();
        known.insert(name.to_owned(), owners.clone());
        owners
    }

    /// The classes and functions around a token and the module, from the inside to the outside.
    pub fn around(&self, token: usize) -> Vec<Scope> {
        self.blocks.around(token)
    }

    /// The functions around a token, by their first tokens and from the inside to the outside.
    pub fn functions(&self, token: usize) -> Vec<usize> {
        let around = self.around(token).into_iter();
        let functions = around.filter_map(|scope| match scope {
            Scope::Function(function) => Some(function),
            _ => None,
        });
        functions.collect()
    }

    /// The places where the module gives a name its value.
    pub fn made(&self, name: &str) -> Vec<usize> {
        let owners = self.owners(name);
        let made = owners
            .iter()
            .flat_map(|owners| owners.made_by(Scope::Module));
        made.collect()
    }
}

pub struct Origins<'f> {
    files: &'f Files<'f>,
    /// Where the imports lead.
    around: Rc<Around<'f>>,
    reads: RefCell<HashMap<ProjectPath, Option<Rc<Read>>>>,
    /// What the files have under these names. Nothing when they do not have them.
    known: RefCell<HashMap<(ProjectPath, String), Option<Origin>>>,
    /// The objects that stand in the place of these modules.
    objects: RefCell<HashMap<String, Option<Placed>>>,
}

/// An object in the place of a module, as `sys.modules[__name__] = Settings()` puts it there.
struct Placed {
    path: ProjectPath,
    /// The name of its class, where that is declared.
    class: usize,
    /// Is it always there?
    is_certain: bool,
}

impl<'f> Origins<'f> {
    pub fn new(files: &'f Files<'f>, around: Rc<Around<'f>>) -> Self {
        Self {
            files,
            around,
            reads: RefCell::default(),
            known: RefCell::default(),
            objects: RefCell::default(),
        }
    }

    /// Can something that this file makes depend on where the program starts?
    pub fn depends_on_order(&self, read: &Read) -> bool {
        read.tokens.imports().iter().any(|import| {
            let leads = self.around.leads(&read.path, &read.tokens, import);
            let mut leads = leads.iter();
            leads.any(|lead| self.around.depends_on_order(lead))
                && keeping(&read.tokens, import.all.start).is_none()
        })
    }

    /// The modules of Python.
    pub fn stubs(&self) -> &Stubs {
        &self.files.stubs
    }

    pub fn read(&self, path: &ProjectPath) -> Option<Rc<Read>> {
        if let Some(known) = self.reads.borrow().get(path) {
            return known.clone();
        }
        let tokens = self.files.tokens(path).ok();
        let read = tokens.map(|tokens| Rc::new(Read::new(path, tokens)));
        self.reads.borrow_mut().insert(path.clone(), read.clone());
        read
    }

    /// What the name at this place stands for.
    pub fn at(&self, read: &Read, token: usize) -> Origin {
        match read.tokens.role_of(token) {
            Role::Import => match read.tokens.import_at(token) {
                Some(import) => self.imported(read, import, token),
                None => Origin::Unclear,
            },
            Role::Attribute => self.attribute(read, token),
            Role::Name | Role::Declared | Role::Parameter => self.name(read, token),
            Role::Argument | Role::Text | Role::Comment => Origin::Unclear,
        }
    }

    /// The same for a name that stands for itself.
    fn name(&self, read: &Read, token: usize) -> Origin {
        let name = read.tokens.text(token);
        let by = read
            .owners(name)
            .and_then(|owners| Some(owners.at(token)?.by));
        by.map_or(Origin::Unclear, |by| self.of(read, name, by))
    }

    /// The same for one in a text with a type, like `Cart` in `def make() -> "shop.Cart"`, with those in front of it. The
    /// token is that of the text.
    pub fn in_text(&self, read: &Read, token: usize, names: &[&str]) -> Origin {
        let owners = read.owners(names[0]);
        let by = owners.and_then(|owners| owners.in_text(&read.tokens, &read.blocks, token));
        let Some(by) = by else {
            return Origin::Unclear;
        };
        self.chain(read, names[0], by, &names[1..])
    }

    /// What `getattr(shop.cart, "total")` takes. The token is that of `cart`.
    pub fn taken(&self, read: &Read, token: usize, name: &str) -> Origin {
        self.behind(self.at(read, token), &[name])
    }

    /// The folder without an `__init__.py` that a name stands for. No file is meant by it, and nobody can lead to one.
    pub fn folder(&self, read: &Read, token: usize) -> Option<String> {
        let folders = &self.files.folders;
        match self.at(read, token) {
            Origin::Module(there) => return folders.is_plain(&there).then_some(there),
            Origin::Unclear => {}
            _ => return None,
        }
        let tokens = &read.tokens;
        let within = |above: String, name: usize| {
            let there = inside(&above, tokens.text(name));
            folders.is_plain(&there).then_some(there)
        };
        match tokens.role_of(token) {
            Role::Import => {
                let import = tokens.import_at(token)?;
                let plain = |names: &[usize]| {
                    let names: Vec<_> = names.iter().map(|name| tokens.text(*name)).collect();
                    self.around.plain_folder(&read.path, import.dots, &names)
                };
                let place = |names: &[usize]| names.iter().position(|name| *name == token);
                if let Some(at) = place(&import.module) {
                    return plain(&import.module[..=at]);
                }
                let mut names = import.names.iter();
                let (parts, _) =
                    names.find(|(parts, alias)| parts.contains(&token) || *alias == Some(token))?;
                if import.is_from() {
                    return within(plain(&import.module)?, parts[0]);
                }
                plain(&parts[..=place(parts).unwrap_or(parts.len() - 1)])
            }
            Role::Attribute => within(self.folder(read, token.checked_sub(2)?)?, token),
            Role::Name => {
                let owners = read.owners(tokens.text(token))?;
                let made = owners.made_by(owners.at(token)?.by);
                let mut made = made.map(|at| {
                    let import = tokens.import_at(at);
                    import.and_then(|_| self.folder(read, at))
                });
                let first = made.next()??;
                made.all(|other| other.as_ref() == Some(&first))
                    .then_some(first)
            }
            _ => None,
        }
    }

    /// What this one means with a name in a file.
    fn of(&self, read: &Read, name: &str, by: Scope) -> Origin {
        match by {
            Scope::Module | Scope::Nobody => {
                let own = self.own(&read.path, name);
                own.unwrap_or_else(|| Origin::Foreign(format!("builtins.{name}")))
            }
            Scope::Class(_) | Scope::Function(_) => {
                same(self.made(read, name, by)).unwrap_or(Origin::Unclear)
            }
            Scope::Either(_) => Origin::Unclear,
        }
    }

    /// What a name stands for at the places where it gets a value.
    fn made(&self, read: &Read, name: &str, by: Scope) -> Vec<Origin> {
        let Some(owners) = read.owners(name) else {
            return vec![Origin::Unclear];
        };
        let made = owners.made_by(by);
        let made = made.map(|token| match read.tokens.import_at(token) {
            Some(import) => self.imported(read, import, token),
            None if by == Scope::Module => Origin::Made(read.path.clone(), name.to_owned()),
            None if read.tokens.role_of(token) == Role::Declared => Origin::Inner,
            None => Origin::Value,
        });
        made.collect()
    }

    /// What a file has under a name, as others see it. Nothing when it does not have it.
    pub fn own(&self, path: &ProjectPath, name: &str) -> Option<Origin> {
        let key = (path.clone(), name.to_owned());
        if let Some(known) = self.known.borrow().get(&key) {
            return known.clone();
        }
        // Two modules can take it from each other.
        let mut known = self.known.borrow_mut();
        known.insert(key.clone(), Some(Origin::Unclear));
        drop(known);
        let own = self.find(path, name);
        self.known.borrow_mut().insert(key, own.clone());
        own
    }

    fn find(&self, path: &ProjectPath, name: &str) -> Option<Origin> {
        let Some(read) = self.read(path) else {
            return Some(Origin::Unclear);
        };
        let origins = self.written(&read, name);
        if origins.is_empty() && !read.made("__getattr__").is_empty() {
            return Some(Origin::Unclear);
        }
        same(origins)
    }

    /// What the text of a module says that a name stands for there, at each place that gives it.
    fn written(&self, read: &Read, name: &str) -> Vec<Origin> {
        let mut origins = self.made(read, name, Scope::Module);
        let stars = read.tokens.imports().iter().filter(|import| import.star);
        origins.extend(stars.filter_map(|star| self.given(read, star, name)));
        origins
    }

    /// Is this a module that can have the name, although its text does not say so? A `__getattr__` can give it, an object
    /// can stand in the place of the module, or `globals()` can have it from somewhere else.
    pub fn is_given(&self, origin: &Origin, name: &str) -> bool {
        let Origin::Module(there) = origin else {
            return false;
        };
        let files = self.files.folders.files_of(there);
        let is_given = |file: &ProjectPath| {
            let is_known = !matches!(self.own(file, name), None | Some(Origin::Unclear));
            let read = self.read(file).filter(|_| !is_known);
            // A star that gives nobody knows what does not say so either.
            read.is_some_and(|read| read.made(name).is_empty() && gives_more(&read))
        };
        files.iter().any(is_given) && self.part(there, name).is_none()
    }

    /// The class of the object that stands in the place of a module, when it has this name itself. What the module makes
    /// under the name does not count then.
    pub fn object(&self, origin: &Origin, name: &str) -> Option<Origin> {
        let Origin::Module(there) = origin else {
            return None;
        };
        let mut known = self.objects.borrow_mut();
        let object = known
            .entry(there.clone())
            .or_insert_with(|| self.placed(there));
        let object = object.as_ref()?;
        let read = self.read(&object.path)?;
        let body = Scope::Class(read.tokens.statement(object.class));
        read.owners(name)?.made_by(body).next()?;
        let class = read.tokens.text(object.class).to_owned();
        let known = object.is_certain;
        let known = known.then(|| Origin::Made(object.path.clone(), class));
        Some(known.unwrap_or(Origin::Unclear))
    }

    fn placed(&self, there: &str) -> Option<Placed> {
        let [path] = &self.files.folders.files_of(there)[..] else {
            return None;
        };
        let read = self.read(path)?;
        let tokens = &read.tokens;
        let signs = ["modules", "[", "__name__", "]", "="];
        if !tokens.source().as_str().contains(signs[0]) {
            return None;
        }
        let is_set = |at: &usize| (*at..).zip(signs).all(|(at, sign)| tokens.is(at, sign));
        let mut all = (0..tokens.len()).filter(is_set);
        let object = all.next()? + signs.len();
        let [class] = read.made(tokens.text(object))[..] else {
            return None;
        };
        (tokens.before(class) == "class").then(|| Placed {
            path: path.clone(),
            class,
            is_certain: all.next().is_none() && tokens.above(object).next().is_none(),
        })
    }

    /// What `from shop import *` gives to a name. Nothing when it does not give it.
    fn given(&self, read: &Read, star: &Import, name: &str) -> Option<Origin> {
        let leads = self.around.leads(&read.path, &read.tokens, star);
        // Nobody knows which names something foreign gives.
        let [Ok(Some(there))] = leads.iter().map(Lead::end).collect::<Vec<_>>()[..] else {
            return Some(Origin::Unclear);
        };
        let files = self.files.folders.files_of(there);
        let [file] = &files[..] else {
            return Some(Origin::Unclear);
        };
        let is_listed = listed(&*self.read(file)?, name);
        let own = self.own(file, name);
        match is_listed {
            Some(false) => None,
            None if own.is_some() => Some(Origin::Unclear),
            // The module of a package can be meant.
            _ if own.is_none() && self.part(there, name).is_some() => Some(Origin::Unclear),
            _ => own,
        }
    }

    /// What a name in an import stands for: a module on the way, what is taken from it, or one that the import gives.
    fn imported(&self, read: &Read, import: &Import, token: usize) -> Origin {
        let tokens = &read.tokens;
        let texts = |parts: &[usize]| Vec::from_iter(parts.iter().map(|part| tokens.text(*part)));
        let leads = self.around.leads(&read.path, tokens, import);
        // The module `shop` for the first name in `import shop.cart`.
        let on_the_way = |names: &[usize], at: usize| {
            let names = texts(names);
            let lead = leads.iter().find(|lead| lead.is(&names));
            match lead.map(|lead| self.led(read, token, lead)) {
                Some(Origin::Module(there)) => {
                    let above = there.rsplitn(names.len() - at, '/').last();
                    Origin::Module(above.unwrap_or(&there).to_owned())
                }
                Some(Origin::Foreign(_)) => Origin::Foreign(names[..=at].join(".")),
                _ => Origin::Unclear,
            }
        };
        let place = |names: &[usize]| names.iter().position(|name| *name == token);
        if let Some(at) = place(&import.module) {
            return on_the_way(&import.module, at);
        }
        let mut names = import.names.iter();
        let is_one = |(parts, alias): &&(Vec<usize>, Option<usize>)| {
            parts.contains(&token) || *alias == Some(token)
        };
        let Some((parts, alias)) = names.find(is_one) else {
            return Origin::Unclear;
        };
        if !import.is_from() {
            return on_the_way(parts, place(parts).unwrap_or(parts.len() - 1));
        }
        let (module, name) = (texts(&import.module), tokens.text(parts[0]));
        let whole = [&module[..], &[name]].concat();
        let mut modules = leads.iter().filter(|lead| lead.names.is_empty());
        let part = modules.find(|lead| lead.is(&whole));
        let part = part.map(|lead| self.led(read, token, lead));
        let mut taking = leads.iter().filter(|lead| lead.is(&module));
        let taken = taking.find(|lead| lead.names.iter().any(|one| one == name));
        let taken = taken.and_then(|lead| match self.led(read, token, lead) {
            // `from . import cart` in a package takes its module, because nothing else has given it the name yet.
            Origin::Module(there)
                if self.files.folders.files_of(&there).contains(&read.path)
                    && alias.is_none_or(|alias| tokens.is(alias, name)) =>
            {
                self.part(&there, name)
            }
            // The installed package may have a longer name than its directory.
            // Check the child too, even when we cannot find the parent.
            Origin::Foreign(_)
                if !is_standard(&module) && self.files.can_have(&whole) != Ok(false) =>
            {
                Some(Origin::Unclear)
            }
            origin => self.member(&origin, name),
        });
        match (taken, part) {
            (Some(origin), None) | (None, Some(origin)) => origin,
            (Some(one), Some(other)) if one == other => one,
            _ => Origin::Unclear,
        }
    }

    /// The package that the dots alone stand for in `from . import cart`.
    pub fn package(&self, read: &Read, import: &Import) -> Origin {
        let leads = self.around.leads(&read.path, &read.tokens, import);
        let lead = leads.iter().find(|lead| lead.is(&[]));
        lead.map_or(Origin::Unclear, |lead| {
            self.led(read, import.all.start, lead)
        })
    }

    /// The modules that a call like `import_module("shop.cart")` names, for each one that it can load: that one, and those
    /// above it. Nothing when nobody can tell which one it is.
    pub fn loaded(&self, read: &Read, load: &Load) -> Vec<Option<Vec<String>>> {
        let leads = self.around.loaded(&read.path, &read.tokens, load);
        let modules = leads
            .iter()
            .map(|lead| match self.led(read, load.argument, lead) {
                Origin::Module(_) => Some(lead.named()),
                Origin::Foreign(_) => Some(vec![]),
                _ => self.around.is_installed_one(lead).then(Vec::new),
            });
        modules.collect()
    }

    /// The files of the module that an import takes its names from. None when they are not in the project, or when nobody
    /// can tell which ones are meant.
    pub fn sources(&self, read: &Read, import: &Import) -> Vec<ProjectPath> {
        let module = import.module.iter().map(|part| read.tokens.text(*part));
        let module: Vec<_> = module.collect();
        let leads = self.around.leads(&read.path, &read.tokens, import);
        let lead = leads.iter().find(|lead| lead.is(&module));
        let there = lead.and_then(|lead| lead.end().ok().flatten());
        there.map_or(vec![], |there| self.files.folders.files_of(there))
    }

    /// The module that is meant by an import.
    fn led(&self, read: &Read, token: usize, lead: &Lead) -> Origin {
        let Ok(end) = lead.end() else {
            return Origin::Unclear;
        };
        if let Some(there) = end {
            return Origin::Module(there.to_owned());
        }
        // A part of the project can be missing, or lie where nobody looks for it.
        let foreign = lead.name().filter(|module| {
            is_standard(module)
                || self.files.is_foreign(&read.tokens, token) == Ok(true)
                || !self.around.has_module(&read.path, module[0])
                    && self.files.can_have(module) == Ok(false)
        });
        foreign.map_or(Origin::Unclear, |module| Origin::Foreign(module.join(".")))
    }

    /// The module with this name that lies in a package.
    fn part(&self, there: &str, name: &str) -> Option<Origin> {
        let folders = &self.files.folders;
        let is_package = |file: &ProjectPath| file.name().starts_with("__init__.");
        let is_there =
            folders.files_of(there).iter().all(is_package) && folders.at(there, name).is_some();
        is_there.then(|| Origin::Module(inside(there, name)))
    }

    /// What is taken from something by a name. Nothing when it certainly does not have it.
    pub fn member(&self, origin: &Origin, name: &str) -> Option<Origin> {
        let there = match origin {
            Origin::Module(there) => there,
            Origin::Foreign(from) => return Some(Origin::Foreign(format!("{from}.{name}"))),
            // A class or function can hold a module. In `Cart.backend.total`
            // only the first dot is known to be a member lookup.
            Origin::Inner => return Some(Origin::Value),
            Origin::Made(path, own) if self.is_declared(path, own) => return Some(Origin::Value),
            Origin::Made(..) | Origin::Value | Origin::Unclear => return Some(Origin::Unclear),
        };
        let files = self.files.folders.files_of(there);
        let own: Vec<_> = files.iter().map(|file| self.own(file, name)).collect();
        match (&own[..], self.part(there, name)) {
            // Another part of a plain folder can lie elsewhere.
            ([], _) => Some(Origin::Unclear),
            ([None], part) => part,
            ([own], None) => own.clone(),
            ([Some(own)], Some(part)) if *own == part => Some(part),
            // Others see a module as its stub tells it.
            ([_, Some(stub)], None) => Some(stub.clone()),
            _ => Some(Origin::Unclear),
        }
    }

    /// A settings module can assign a name and then import a module that
    /// re-exports it. During that import the assignment is already visible.
    /// Keep that assumption local to this lookup, including any cached imports.
    pub fn after_assignment(&self, module: &str, name: &str) -> Option<Origin> {
        let files = self.files.folders.files_of(module);
        let [path] = files.as_slice() else {
            return None;
        };
        let read = self.read(path)?;
        let tokens = &read.tokens;
        let at = *read.made(name).last()?;
        if tokens.statement(at) != at
            || tokens.above(at).next().is_some()
            || !(tokens.is(at + 1, "=")
                || tokens.has_type(at) && tokens.end_of_part(at + 2, &["="]).is_some())
        {
            return None;
        }
        let own = Origin::Made(path.clone(), name.to_owned());
        let mut during = Self::new(self.files, Rc::clone(&self.around));
        during
            .known
            .get_mut()
            .insert((path.clone(), name.to_owned()), Some(own.clone()));
        let stars = tokens
            .imports()
            .iter()
            .filter(|one| one.star && one.all.start > at);
        let mut later = stars.filter_map(|star| during.given(&read, star, name));
        later.all(|origin| origin == own).then_some(own)
    }

    /// What names stand for that are taken one from the other. The first of them is one that the file knows.
    fn chain(&self, read: &Read, first: &str, by: Scope, names: &[&str]) -> Origin {
        let (origin, count) = self
            .whole(read, first, by, names)
            .unwrap_or_else(|| (self.of(read, first, by), 0));
        self.behind(origin, &names[count..])
    }

    /// The module that an import names with all of its names, and how many of these stand behind the first one: `import
    /// shop.cart` says itself what `shop.cart` is.
    fn whole(
        &self,
        read: &Read,
        first: &str,
        by: Scope,
        names: &[&str],
    ) -> Option<(Origin, usize)> {
        let tokens = &read.tokens;
        let mut longest = None;
        for token in read.owners(first)?.made_by(by) {
            let import = tokens.import_at(token).filter(|import| !import.is_from())?;
            let mut all = import.names.iter();
            let (parts, _) = all.find(|(parts, alias)| parts[0] == token && alias.is_none())?;
            let parts: Vec<_> = parts.iter().map(|part| tokens.text(*part)).collect();
            let is_longer = longest
                .as_ref()
                .is_none_or(|(_, _, known): &(_, _, Vec<&str>)| known.len() < parts.len());
            if is_longer && names.starts_with(&parts[1..]) {
                longest = Some((import, token, parts));
            }
        }
        let (import, token, parts) = longest?;
        let leads = self.around.leads(&read.path, tokens, import);
        let lead = leads.iter().find(|lead| lead.is(&parts))?;
        let origin = self.led(read, token, lead);
        // A package can give the name to something else.
        if let Origin::Module(there) = &origin {
            let mut there = there.as_str();
            for name in parts[1..].iter().rev() {
                let module = Origin::Module(there.to_owned());
                there = there.rsplit_once('/')?.0;
                let mut own = self
                    .files
                    .folders
                    .files_of(there)
                    .into_iter()
                    .filter_map(|file| self.own(&file, name));
                if !own.all(|own| own == module) {
                    return Some((Origin::Unclear, parts.len() - 1));
                }
            }
        }
        Some((origin, parts.len() - 1))
    }

    /// What is taken by several names, one from the other.
    pub fn behind(&self, mut origin: Origin, names: &[&str]) -> Origin {
        for name in names {
            origin = self.member(&origin, name).unwrap_or(Origin::Unclear);
        }
        origin
    }

    /// What a whole path between quotes leads to, such as `shop.cart.Cart`, and how many of its names lead there. Behind
    /// these stand members of a value. It begins with a module, whatever the names of the file mean. A package can give the
    /// name of its module to something else: then the first one is what the files say.
    pub fn in_path(&self, from: &ProjectPath, parts: &[&str]) -> Option<Vec<(Origin, usize)>> {
        let Some((there, count)) = self.module_in(from, parts)? else {
            // As in an import, one more name can tell that it is none of ours.
            let begin = &parts[..parts.len().min(2)];
            let is_foreign = is_standard(begin)
                || !self.around.has_module(from, parts[0])
                    && self.files.can_have(begin) == Ok(false);
            if !is_foreign {
                return None;
            }
            let foreign = (Origin::Foreign(parts.join(".")), parts.len());
            let own = self.in_front(from, parts).into_iter();
            let own = own.map(|(there, count)| self.further(Origin::Module(there), parts, count));
            return Some(iter::once(foreign).chain(own).collect());
        };
        let mut there = there.as_str();
        let mut all = vec![self.further(Origin::Module(there.to_owned()), parts, count)];
        for at in (1..count).rev() {
            let module = Origin::Module(there.to_owned());
            let Some((package, _)) = there.rsplit_once('/') else {
                break;
            };
            let files = self.files.folders.files_of(package).into_iter();
            let own = files.filter_map(|file| self.own(&file, parts[at]));
            let others = own.filter(|own| *own != module);
            all.extend(others.map(|own| self.further(own, parts, at + 1)));
            there = package;
        }
        Some(all)
    }

    /// The module of the project at the begin of a path, the longest one, and how many names it has there.
    fn module_in(&self, from: &ProjectPath, parts: &[&str]) -> Option<Option<(String, usize)>> {
        for count in (1..=parts.len()).rev() {
            let there = self.around.unique_module(from, &parts[..count]);
            // The last name can also be something in a module.
            let is_whole = count == parts.len();
            let there = if is_whole { there.flatten() } else { there? };
            if let Some(there) = there {
                return Some(Some((there, count)));
            }
        }
        Some(None)
    }

    /// The modules of the project at the begin of a path, and how many names they have there: the one that this file finds, or
    /// else each one with this name.
    pub fn begins(&self, from: Option<&ProjectPath>, parts: &[&str]) -> Vec<(String, usize)> {
        if let Some(Some(found)) = from.and_then(|from| self.module_in(from, parts)) {
            return vec![found];
        }
        let all = self.anywhere(parts).into_iter();
        all.map(|(_, there, count)| (there, count)).collect()
    }

    /// Each module of the project that is called like the begin of a path: the folder in which its first name lies, the module
    /// itself, and how many names it has there.
    fn anywhere(&self, parts: &[&str]) -> Vec<(&str, String, usize)> {
        let kind = |path: &str| {
            let (folder, name) = path.rsplit_once('/').unwrap_or(("", path));
            self.files.folders.at(folder, name)
        };
        let find = |folder| {
            let (mut there, mut count) = (inside(folder, parts[0]), 1);
            while kind(&there)? == Module::Folder {
                there = inside(&there, parts.get(count)?);
                count += 1;
            }
            Some((folder, there, count))
        };
        let tree = self.files.tree().ok().into_iter();
        let folders = tree.flat_map(|tree| tree.around(&[], parts[0]));
        folders.filter_map(find).collect()
    }

    /// The modules at the begin of a path that nobody finds from this file until something puts their folders in front, and
    /// how many names they have there. A test does that with `sys.path`, and whoever starts a program with the folder that
    /// it lies in. What lies in a package has another name, unless the test says otherwise.
    fn in_front(&self, from: &ProjectPath, parts: &[&str]) -> Vec<(String, usize)> {
        let first = parts[0];
        // Python has read some of its modules before it comes to the first file.
        if is_standard(&[first]) && !can_hide_standard(first) {
            return vec![];
        }
        let is_package = |path: &str| {
            let (folder, name) = path.rsplit_once('/').unwrap_or(("", path));
            self.files.folders.at(folder, name) == Some(Module::Package)
        };
        let is_changed = LazyCell::new(|| self.around.is_moved(from));
        let find = |(folder, there, count): (&str, String, usize)| {
            let module = Origin::Module(there.clone());
            let has =
                |name: &&str| self.member(&module, name).is_some() || self.is_given(&module, name);
            let can_be = parts.get(count).is_none_or(has)
                && (!is_package(folder) || *is_changed || self.around.is_set(from, folder));
            can_be.then_some((there, count))
        };
        self.anywhere(parts).into_iter().filter_map(find).collect()
    }

    /// Goes on with the next names of a path as long as they stand in a module.
    pub fn further(&self, mut origin: Origin, parts: &[&str], mut count: usize) -> (Origin, usize) {
        while count < parts.len() && matches!(origin, Origin::Module(_) | Origin::Foreign(_)) {
            if let Some(object) = self.object(&origin, parts[count]) {
                return (object, count);
            }
            if self.is_given(&origin, parts[count]) {
                return (Origin::Unclear, count);
            }
            origin = self.behind(origin, &parts[count..=count]);
            count += 1;
        }
        (origin, count)
    }

    /// What a name behind a dot stands for: `total` in `shop.cart.total`.
    fn attribute(&self, read: &Read, token: usize) -> Origin {
        let tokens = &read.tokens;
        let mut chain = tokens.chain(token - 1);
        let Some(root) = chain.pop() else {
            let is_module = !is_no_module(tokens, token - 1);
            return if is_module {
                Origin::Unclear
            } else {
                Origin::Inner
            };
        };
        // `self` is no module, but what it holds can be one.
        let is_self = matches!(tokens.text(root), "self" | "cls");
        if is_self && chain.is_empty() && tokens.method_around(root).is_some() {
            return Origin::Value;
        }
        let first = tokens.text(root);
        let by = read
            .owners(first)
            .and_then(|owners| Some(owners.at(root)?.by));
        let Some(by) = by else {
            return Origin::Unclear;
        };
        let names = chain.iter().rev().chain([&token]);
        let names: Vec<_> = names.map(|name| tokens.text(*name)).collect();
        self.chain(read, first, by, &names)
    }

    /// Does a file make this name with nothing but `def` and `class`?
    pub fn is_declared(&self, path: &ProjectPath, name: &str) -> bool {
        self.read(path).is_some_and(|read| {
            let made = read.made(name);
            let is_declared = |token: &usize| read.tokens.role_of(*token) == Role::Declared;
            !made.is_empty() && made.iter().all(is_declared)
        })
    }
}

/// Can a module have more names than those that its text gives to something?
fn gives_more(read: &Read) -> bool {
    let tokens = &read.tokens;
    let is_giving = |at: usize| match tokens.text(at) {
        // Outside of a function all of them are the names of the module.
        "globals" | "locals" | "vars" => tokens.is(at + 1, "(") && tokens.is(at + 2, ")"),
        "exec" => tokens.is(at + 1, "("),
        // `sys.modules[__name__] = Settings()`
        name => name == "modules",
    };
    !read.made("__getattr__").is_empty() || (0..tokens.len()).any(is_giving)
}

/// The one thing that all of these are. Nothing when there is none.
fn same(origins: Vec<Origin>) -> Option<Origin> {
    use Origin::{Inner, Unclear, Value};
    origins.into_iter().reduce(|one, other| match (one, other) {
        (one, other) if one == other => one,
        // No module has it in any case.
        (Inner | Value, Inner | Value) => Value,
        _ => Unclear,
    })
}

/// Is the value in front of this dot something else than a module, whatever it is: `"".join`, `[].append`, `super().total`?
fn is_no_module(tokens: &Tokens, dot: usize) -> bool {
    let Some(last) = dot.checked_sub(1) else {
        return false;
    };
    let is_open = |is: &dyn Fn(usize) -> bool| tokens.bracket(last).is_some_and(is);
    match tokens.text(last) {
        ")" => is_open(&|open| tokens.before(open) == "super"),
        "]" | "}" => is_open(&|open| !tokens.is_behind_value(open)),
        _ => tokens.kind(last) == Some(Kind::Text),
    }
}

/// Does `from shop import *` give this name, as far as the module lists them itself? Nothing when nobody can tell.
fn listed(read: &Read, name: &str) -> Option<bool> {
    let tokens = &read.tokens;
    let owners = read.owners("__all__")?;
    let list = match owners.places[..] {
        [] => return Some(!name.starts_with('_')),
        [list] if list.by == Scope::Module => list.token,
        _ => return None,
    };
    // `__all__ = ["total", "Cart"]`
    let end = tokens.around(list).end;
    let is_list = tokens.is(list + 1, "=") && matches!(tokens.text(list + 2), "[" | "(");
    let is_text = |at: &usize| tokens.kind(*at) == Some(Kind::Text);
    let is_plain = |at: usize| {
        let is_first = matches!(tokens.before(at), "[" | "(" | ",");
        tokens.is(at, ",") || is_text(&at) && is_first
    };
    if !is_list || !(list + 3..end - 1).all(is_plain) {
        return None;
    }
    let mut texts = (list + 3..end).filter(is_text);
    Some(texts.any(|text| tokens.source().as_str()[tokens.content(text)] == *name))
}

#[cfg(test)]
mod tests {
    use std::fmt::Write;

    use oma_code_core::testing::Project;

    use super::*;
    use crate::environment::Environments;
    use crate::setup::Step;
    use crate::testing::path;

    fn shown(origin: Origin) -> String {
        match origin {
            Origin::Made(path, name) => format!("{path}:{name}"),
            Origin::Module(path) => format!("{path}/"),
            Origin::Foreign(name) => name,
            Origin::Inner => "inner".to_owned(),
            Origin::Value => "value".to_owned(),
            Origin::Unclear => "?".to_owned(),
        }
    }

    /// What `  # = ` says about a line has to be what its last name stands for.
    fn check(files: &[(&str, &str)]) {
        let project = Project::new(files);
        let context = project.context();
        let read = Files::new(&context);
        let environments = Environments::with(&read, |_| None);
        let code = files.iter().filter(|(file, _)| file.contains(".py"));
        let paths: Vec<_> = code.map(|(file, _)| path(file)).collect();
        let alike = environments.alike(&read, &paths, &ProjectPath::root(), Step::Hidden);
        let origins = Origins::new(&read, Rc::clone(&alike.unwrap()[0].around));
        let mut wrong = String::new();
        for path in &paths {
            let read = origins.read(path).unwrap();
            let source = read.tokens.source().as_str();
            for (at, _) in source.match_indices("  # = ") {
                let expected = source[at + 6..].lines().next().unwrap();
                let is_before = |token: &usize| {
                    read.tokens.kind(*token) == Some(Kind::Name)
                        && read.tokens.range(*token).end <= at
                };
                let last = (0..read.tokens.len()).rfind(is_before);
                let found = shown(origins.at(&read, last.unwrap()));
                if found != expected {
                    let line = source[..at].lines().last().unwrap();
                    writeln!(wrong, "{path} {line}: {found}, not {expected}").unwrap();
                }
            }
        }
        assert!(wrong.is_empty(), "\n{wrong}");
    }

    #[test]
    fn names_of_modules() {
        check(&[
            (
                "shop/__init__.py",
                "from .cart import total as sum\nfrom . import order  # = shop/order/\nlevel = 1\n",
            ),
            (
                "shop/cart.py",
                r"
import shop.order as order
def total(): return total  # = shop/cart.py:total
class Cart:
    level = total  # = shop/cart.py:total
    def price(self, total):
        total  # = value
        self.total  # = value
        self.cart.total  # = ?
        def level(): ...
        level  # = inner
        level.total  # = value
",
            ),
            (
                "shop/order.py",
                "from shop import cart\nfrom .cart import *\n",
            ),
            (
                "main.py",
                r"
import json, numpy as np, shop, shop.cart as c, xml.dom
from shop import sum, order as other
from numpy import linalg as solver
from shop.order import cart
sum  # = shop/cart.py:total
shop.sum  # = shop/cart.py:total
shop.cart.total  # = shop/cart.py:total
shop.order.total  # = shop/cart.py:total
shop.order.cart.order  # = shop/order/
c  # = shop/cart/
c.Cart.total  # = value
c.total.total  # = value
cart.total  # = shop/cart.py:total
other.total  # = shop/cart.py:total
shop.level  # = shop/__init__.py:level
shop.level.total  # = ?
shop.gone  # = ?
np.total  # = numpy.total
solver.total  # = numpy.linalg.total
xml.dom.total  # = xml.dom.total
json.loads  # = json.loads
print  # = builtins.print
''.join  # = inner
[].join  # = inner
{}.join  # = inner
super().total  # = inner
make().total  # = ?
shop[0].total  # = ?
(shop).total  # = ?
",
            ),
        ]);
    }

    /// Each place has to give the same thing. Otherwise the way of the program decides.
    #[test]
    fn names_with_several_values() {
        check(&[
            ("fast.py", "def total(): ...\n"),
            ("slow.py", "from fast import total\n"),
            (
                "main.py",
                r"
try:
    from fast import total as same
except ImportError:
    from slow import total as same
same  # = fast.py:total
try:
    from fast import total
except ImportError:
    total = None
total  # = ?
try:
    import far
except ImportError:
    far = None
far.total  # = ?
if same:
    one = 1
else:
    one = 2
one  # = main.py:one
class Cart:
    one = one  # = ?
def given():
    if same: from fast import total as own
    else: from far import total as own
    own  # = ?
def changed():
    global fast
    import fast
fast.total  # = fast.py:total
",
            ),
        ]);
    }

    /// A star import gives what the other module lists, and without a list what does not begin with a line.
    #[test]
    fn names_from_star_imports() {
        check(&[
            (
                "shop/__init__.py",
                "from .cart import *\nfrom .order import *\n",
            ),
            (
                "shop/cart.py",
                "def total(): ...\ndef _own(): ...\ndef shut(): ...\n",
            ),
            (
                "shop/order.py",
                "from .deep import *\n__all__ = ['close', '_far']\ndef shut(): ...\n",
            ),
            (
                "shop/deep.py",
                "def close(): ...\ndef _far(): ...\ndef open(): ...\n__all__ = ('close', '_far')",
            ),
            (
                "shop/late.py",
                "__all__ = ['total']\n__all__ += names()\ndef total(): ...\n",
            ),
            (
                "one.py",
                "from shop.late import *\ntotal  # = ?\nother  # = builtins.other\n",
            ),
            (
                "two.py",
                "from far import *\ntotal  # = ?\nfrom shop.cart import total\ntotal  # = ?\n",
            ),
            ("circle.py", "from circle import *\ntotal  # = ?\n"),
            (
                "main.py",
                "from shop import *\nimport shop\n\
                 total  # = shop/cart.py:total\nclose  # = shop/deep.py:close\nshop._far  # = shop/deep.py:_far\n\
                 _own  # = builtins._own\nshut  # = shop/cart.py:shut\nopen  # = builtins.open\nshop.open  # = ?\n",
            ),
        ]);
    }

    /// `from . import cart` in a package takes the module, and `cart` can be something else for others.
    #[test]
    fn a_module_with_the_name_of_something_else() {
        for (package, cart) in [
            ("from . import cart", "shop/cart.py:total"),
            ("from .order import other", "shop/cart.py:total"),
            ("from .cart import cart", "?"),
            ("cart = load()", "?"),
            ("from .order import *", "?"),
            ("def __getattr__(name): ...", "?"),
        ] {
            check(&[
                ("shop/__init__.py", package),
                ("shop/cart.py", "def cart(): ...\ndef total(): ...\n"),
                ("shop/order.py", "cart = other = 1\n"),
                (
                    "main.py",
                    &format!(
                        "import shop\nshop.cart.total  # = {cart}\nfrom shop import cart\ncart.total  # = {cart}\n\
                         def late():\n    import shop.cart\n    shop.cart.total  # = {cart}\n"
                    ),
                ),
            ]);
        }
    }

    /// Parts of a plain folder can lie in several places. An import says which one it means.
    #[test]
    fn plain_folders() {
        check(&[
            ("a/pyproject.toml", "[project]\nname = 'a'\n"),
            ("a/src/plain/near.py", "def total(): ...\n"),
            ("b/pyproject.toml", "[project]\nname = 'b'\n"),
            ("b/src/plain/far.py", "def total(): ...\n"),
            (
                "main.py",
                "import plain.near, plain.far\nplain.near.total  # = a/src/plain/near.py:total\n\
                 plain.far.total  # = b/src/plain/far.py:total\nplain.other.total  # = ?\n",
            ),
            (
                "one.py",
                "import plain.near\nplain.far.total  # = ?\nfrom plain import far\nfar.total  # = b/src/plain/far.py:total\n",
            ),
        ]);
    }

    /// The project does not have everything that has the name of one of its packages. But a part of a package can be missing.
    #[test]
    fn modules_that_are_not_there() {
        check(&[
            ("src/shop/__init__.py", ""),
            ("src/shop/plugins/far/__init__.py", ""),
            ("src/shop/plugins/other/deep/cart.py", ""),
            (
                "src/shop/main.py",
                r"
from far.cart import total  # = far.cart.total
from gone import total  # = gone.total
from shop.gone import total  # = ?
from .gone import total  # = ?
from . import gone  # = ?
from other.deep.cart import total  # = ?
from json import total  # = json.total
",
            ),
        ]);
    }

    /// Others see a module as its stub tells it.
    #[test]
    fn stubs() {
        check(&[
            ("cart.py", "def total(): ...\ndef hidden(): ...\nmade = 1\n"),
            (
                "cart.pyi",
                "from order import made as made\ndef total(): ...\ndef late(): ...\n",
            ),
            ("order.py", "made = 1\n"),
            (
                "main.py",
                "import cart\ncart.total  # = cart.pyi:total\ncart.late  # = cart.pyi:late\ncart.made  # = order.py:made\n\
                 cart.hidden  # = ?\n",
            ),
        ]);
    }
}
