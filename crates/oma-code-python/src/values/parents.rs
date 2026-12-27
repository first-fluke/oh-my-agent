//! What a class is made from, as far as the text says it.
//!
//! One name can stand for several classes, as when `try` and `except` both import it, and so can `Fast if new else Slow`.
//! Then each of them counts.

use std::ops::Range;
use std::rc::Rc;

use oma_code_core::ProjectPath;
use rustc_hash::FxHashSet as HashSet;

use super::{Value, Values, parts};
use crate::origins::{Origin, Read};
use crate::scopes::Scope;
use crate::tokens::{Import, Role};
use crate::ty::Spot;

impl Values<'_, '_> {
    /// The classes of the project that this one is made from, at any depth and in no order. When the text does not say what one
    /// of them is, it says what the others are.
    pub fn ancestors(&self, class: &Spot) -> HashSet<Spot> {
        let (mut all, mut next) = (HashSet::default(), vec![class.clone()]);
        while let Some(class) = next.pop() {
            let known = self.parents.borrow().get(&class).cloned();
            let parents = known.unwrap_or_else(|| {
                let parents = Rc::new(self.above_it(&class).unwrap_or_default());
                self.parents.borrow_mut().insert(class, Rc::clone(&parents));
                parents
            });
            let fresh = parents.iter().filter(|one| all.insert((*one).clone()));
            next.extend(fresh.cloned());
        }
        all
    }

    /// The classes of the project in the brackets behind a class.
    fn above_it(&self, class: &Spot) -> Option<Vec<Spot>> {
        let read = self.origins.read(&class.path)?;
        let name = read.tokens.at(class.offset)?;
        let mut parents = Parents {
            values: self,
            names: HashSet::default(),
            places: HashSet::default(),
            found: Vec::new(),
        };
        for base in read.tokens.made_from(name) {
            parents.add(&read, base);
        }
        Some(parents.found)
    }
}

/// The classes that something can stand for.
struct Parents<'v, 'o, 'f> {
    values: &'v Values<'o, 'f>,
    /// The names of modules and the places that were looked at, so that a circle ends.
    names: HashSet<(ProjectPath, String)>,
    places: HashSet<Spot>,
    found: Vec<Spot>,
}

impl Parents<'_, '_, '_> {
    /// Adds those that an expression can give.
    fn add(&mut self, read: &Read, all: Range<usize>) {
        let tokens = &read.tokens;
        for part in parts(tokens, all) {
            let last = part.end - 1;
            if tokens.is(last, ")") && tokens.bracket(last) == Some(part.start) {
                self.add(read, part.start + 1..last);
                continue;
            }
            let before = self.found.len();
            if let Some(name) = tokens.name_of(&part) {
                self.add_name(read, name);
            }
            // `Outer.Base`, `make()`
            if self.found.len() == before
                && let Some(Value::Class(class)) = self.values.expression(read, part)
            {
                self.found.push(class);
            }
        }
    }

    fn add_name(&mut self, read: &Read, name: usize) {
        let tokens = &read.tokens;
        match self.values.origins.at(read, name) {
            Origin::Made(path, name) => self.add_own(&path, &name),
            Origin::Foreign(_) | Origin::Module(_) => {}
            Origin::Inner | Origin::Value | Origin::Unclear => {
                let text = tokens.text(name);
                let owners = read
                    .owners(text)
                    .filter(|_| tokens.role_of(name) == Role::Name);
                let Some(owners) = owners else { return };
                let Some(by) = owners.at(name).map(|known| known.by) else {
                    return;
                };
                let (inner, is_own) = match by {
                    Scope::Class(_) | Scope::Function(_) => (Some(by), false),
                    Scope::Either(class) => (Some(Scope::Class(class)), true),
                    Scope::Module | Scope::Nobody => (None, true),
                };
                let made = inner.into_iter().flat_map(|by| owners.made_by(by));
                self.add_made(read, made.collect());
                if is_own {
                    self.add_own(&read.path, text);
                }
            }
        }
    }

    /// Adds what a module has under a name.
    fn add_own(&mut self, path: &ProjectPath, name: &str) {
        if !self.names.insert((path.clone(), name.to_owned())) {
            return;
        }
        let origins = self.values.origins;
        let is_unclear = match origins.own(path, name) {
            Some(Origin::Made(there, own)) if there != *path || own != name => {
                return self.add_own(&there, &own);
            }
            Some(Origin::Made(..)) => false,
            Some(Origin::Unclear) => true,
            _ => return,
        };
        let Some(read) = origins.read(path) else {
            return;
        };
        self.add_made(&read, read.made(name));
        let stars = read.tokens.imports().iter().filter(|import| import.star);
        for star in stars.filter(|_| is_unclear) {
            self.add_imported(&read, star, name);
        }
    }

    /// Adds what a name gets at these places.
    fn add_made(&mut self, read: &Read, places: Vec<usize>) {
        let tokens = &read.tokens;
        for at in places {
            let spot = self.values.spot(read, at);
            if !self.places.insert(spot.clone()) {
                continue;
            }
            if tokens.before(at) == "class" {
                self.found.push(spot);
            } else if let Some(import) = tokens.import_at(at) {
                let mut names = import.names.iter().filter(|_| import.is_from());
                let taken = names.find(|(parts, alias)| alias.unwrap_or(parts[0]) == at);
                if let Some((parts, _)) = taken {
                    self.add_imported(read, import, tokens.text(parts[0]));
                }
            } else if tokens.role_of(at) == Role::Name && tokens.is(at + 1, "=") {
                // `Base = Cart`
                self.add(read, at + 2..tokens.around(at).end);
            }
        }
    }

    /// Adds what an import takes from its module by this name.
    fn add_imported(&mut self, read: &Read, import: &Import, name: &str) {
        for path in self.values.origins.sources(read, import) {
            self.add_own(&path, name);
        }
    }
}
