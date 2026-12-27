//! What the modules of Python have, by the types that `ty` brings along. Of these files only the text is read, like that of
//! the project.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use oma_code_core::{ProjectPath, SourceText};
use rustc_hash::FxHashMap as HashMap;

use crate::influence::is_builtin;
use crate::origins::Read;
use crate::scopes::Scope;
use crate::tokens::{Import, Tokens};

/// So many names lead from one to the next at most.
const DEPTH: usize = 20;
/// Decorators that make a value of a method.
const PROPERTIES: [&str; 4] = [
    "_builtins_property",
    "_magic_enum_attr",
    "cached_property",
    "property",
];
/// Decorators of functions that stand behind `with`.
const MANAGERS: [&str; 2] = ["asynccontextmanager", "contextmanager"];
/// Decorators of methods that somebody else calls with the name of a property.
const SETTERS: [&str; 2] = ["deleter", "setter"];

/// Where Python makes something: at several places when that depends on its version, or when a function has several forms.
#[derive(Clone)]
pub struct There {
    pub read: Rc<Read>,
    pub places: Vec<usize>,
}

impl There {
    pub fn is_class(&self) -> bool {
        let mut places = self.places.iter();
        places.all(|at| self.read.tokens.before(*at) == "class")
    }

    /// Is it a method that nobody calls, because a decorator makes a value of it?
    pub fn is_value(&self) -> bool {
        let mut places = self.places.iter();
        places.any(|at| self.has(*at, &PROPERTIES))
    }

    /// Does the function at this place give something that stands behind `with`?
    pub fn is_manager(&self, at: usize) -> bool {
        self.has(at, &MANAGERS)
    }

    /// Has the function at this place one of these decorators?
    fn has(&self, at: usize, decorators: &[&str]) -> bool {
        let tokens = &self.read.tokens;
        let mut all = tokens.decorators(at);
        all.any(|at| decorators.contains(&tokens.text(at)))
    }
}

#[derive(Default)]
pub struct Stubs {
    reads: RefCell<HashMap<String, Option<Rc<Read>>>>,
    /// What has these whole names.
    known: RefCell<HashMap<String, Option<There>>>,
}

impl Stubs {
    /// What has this whole name, like `datetime.datetime.now`. Nothing for a module.
    pub fn find(&self, whole: &str) -> Option<There> {
        if let Some(known) = self.known.borrow().get(whole) {
            return known.clone();
        }
        let there = self.found(whole, DEPTH);
        let mut known = self.known.borrow_mut();
        known.insert(whole.to_owned(), there.clone());
        there
    }

    fn found(&self, whole: &str, depth: usize) -> Option<There> {
        let depth = depth.checked_sub(1)?;
        let (module, read) = self.module(whole)?;
        let mut names = whole.get(module.len() + 1..)?.split('.');
        let mut there = self.made(&read, names.next()?, depth)?;
        for name in names {
            there = self.member(&there, name, depth)?;
        }
        Some(there)
    }

    /// The longest module at the begin of a whole name.
    fn module<'w>(&self, whole: &'w str) -> Option<(&'w str, Rc<Read>)> {
        let mut module = whole;
        loop {
            if let Some(read) = self.read(module) {
                return Some((module, read));
            }
            module = &module[..module.rfind('.')?];
        }
    }

    fn read(&self, module: &str) -> Option<Rc<Read>> {
        if let Some(known) = self.reads.borrow().get(module) {
            return known.clone();
        }
        let file = module.replace('.', "/");
        let read = ["/__init__.pyi", ".pyi"].iter().find_map(|end| {
            let text = oma_code_ty::types(&format!("stdlib/{file}{end}"))?;
            let tokens = Rc::new(Tokens::new(Arc::new(SourceText::new(text))));
            // No file of a project is called like this.
            let path = ProjectPath::new(&format!("<python>/{file}{end}")).ok()?;
            Some(Rc::new(Read::of_python(&path, tokens, module)))
        });
        let mut reads = self.reads.borrow_mut();
        reads.insert(module.to_owned(), read.clone());
        read
    }

    /// What a module has under a name.
    fn made(&self, read: &Rc<Read>, name: &str, depth: usize) -> Option<There> {
        let is_own = |at: &usize| read.tokens.import_at(*at).is_none();
        let places: Vec<_> = read.made(name).into_iter().filter(is_own).collect();
        if places.is_empty() {
            return self.found(&self.given(read, name, depth)?, depth);
        }
        let read = Rc::clone(read);
        Some(There { read, places })
    }

    /// The whole name of what an import gives to a name.
    fn given(&self, read: &Read, name: &str, depth: usize) -> Option<String> {
        let tokens = &read.tokens;
        let depth = depth.checked_sub(1)?;
        for at in read.made(name) {
            let Some(import) = tokens.import_at(at) else {
                continue;
            };
            let mut names = import.names.iter();
            let (parts, alias) = names.find(|(parts, alias)| alias.unwrap_or(parts[0]) == at)?;
            let parts: Vec<_> = parts.iter().map(|part| tokens.text(*part)).collect();
            return Some(match (import.is_from(), alias) {
                (true, _) => format!("{}.{}", source(read, import)?, parts[0]),
                (false, Some(_)) => parts.join("."),
                (false, None) => parts[0].to_owned(),
            });
        }
        let stars = tokens.imports().iter().filter(|import| import.star);
        let mut given = stars.filter_map(|star| Some(format!("{}.{name}", source(read, star)?)));
        given.find(|whole| self.found(whole, depth).is_some())
    }

    /// The whole name of what these names mean in a module of Python.
    pub fn whole(&self, read: &Read, names: &[&str]) -> Option<String> {
        let (first, others) = names.split_first()?;
        let is_own = |at: &usize| read.tokens.import_at(*at).is_none();
        let begin = if read.made(first).iter().any(is_own) {
            format!("{}.{first}", read.module.as_deref()?)
        } else {
            let builtin = || is_builtin(first).then(|| format!("builtins.{first}"));
            self.given(read, first, DEPTH).or_else(builtin)?
        };
        Some([&[&*begin], others].concat().join("."))
    }

    /// A class and those above it, each in front of the ones that it is made from.
    fn line(&self, class: &There, depth: usize) -> Vec<There> {
        let mut line = vec![class.clone()];
        let Some(depth) = depth.checked_sub(1).filter(|_| class.is_class()) else {
            return line;
        };
        let tokens = &class.read.tokens;
        let bases = class.places.iter().flat_map(|at| tokens.bases(*at));
        for base in bases.flatten() {
            let names = tokens.chain(base + 1).into_iter().rev();
            let names: Vec<_> = names.map(|name| tokens.text(name)).collect();
            let base = self.whole(&class.read, &names);
            if let Some(base) = base.and_then(|base| self.found(&base, depth)) {
                line.extend(self.line(&base, depth));
            }
        }
        line
    }

    /// What a class has under a name, itself or from those above it.
    fn member(&self, class: &There, name: &str, depth: usize) -> Option<There> {
        self.line(class, depth).into_iter().find_map(|one| {
            let tokens = &one.read.tokens;
            let owners = one.read.owners(name).filter(|_| one.is_class())?;
            let bodies = one.places.iter();
            let bodies = bodies.map(|at| Scope::Class(tokens.statement(*at)));
            let places = bodies.flat_map(|body| owners.made_by(body));
            let places = places.filter(|at| !one.has(*at, &SETTERS)).collect();
            let read = Rc::clone(&one.read);
            Some(There { read, places }).filter(|there| !there.places.is_empty())
        })
    }

    /// Has an object of this class a member with this name?
    pub fn has(&self, class: &str, name: &str) -> bool {
        self.find(&format!("{class}.{name}")).is_some()
    }

    /// Does a call of this class give one of its objects? `type(cart)` gives a class, and so does `Enum("Colour", "RED")`.
    pub fn makes_itself(&self, class: &There) -> bool {
        let is_plain = |one: &There| {
            let tokens = &one.read.tokens;
            let mut heads = one.places.iter().filter_map(|at| tokens.head(*at));
            heads.all(|head| {
                let head = &tokens.source().as_str()[head];
                !head.contains("metaclass") || head.contains("ABCMeta")
            })
        };
        let gives_itself = |maker: &There| {
            let tokens = &maker.read.tokens;
            maker.places.iter().all(|at| {
                let arrow = tokens.end_of_part(tokens.statement(*at), &["->"]);
                arrow.is_some_and(|arrow| tokens.is(arrow + 1, "Self"))
            })
        };
        let maker = self.member(class, "__new__", DEPTH);
        self.line(class, DEPTH).iter().all(is_plain) && maker.is_none_or(|one| gives_itself(&one))
    }
}

/// The module that an import takes its names from.
fn source(read: &Read, import: &Import) -> Option<String> {
    let names = import.module.iter().map(|part| read.tokens.text(*part));
    let names = names.collect::<Vec<_>>().join(".");
    if import.dots == 0 {
        return Some(names);
    }
    let mut package = read.module.as_deref()?;
    let is_package = read.path.name().starts_with("__init__.");
    for _ in usize::from(is_package)..import.dots {
        package = package.rsplit_once('.')?.0;
    }
    Some(if names.is_empty() {
        package.to_owned()
    } else {
        format!("{package}.{names}")
    })
}
