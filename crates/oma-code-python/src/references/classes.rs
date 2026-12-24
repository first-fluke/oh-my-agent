//! Whose member a class of the project has by the asked name. `ty` says it wherever it knows a declaration, and
//! this is for the places where it does not: the names of arguments, and attributes that a subclass sets.

use std::collections::BTreeMap;

use oma_code_core::{Flag, Refusal};

use super::Search;
use crate::mentions::Scope;
use crate::ty::{Spot, Target, Ty};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Whose {
    /// The asked one.
    Ours,
    /// The class declares another one, or a class above it does.
    Other,
    /// No class of the project tells it.
    Unknown,
    /// None of them tells it, and one answers to every name, by `__getattr__`.
    Any,
}

/// What `total` is asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Way {
    /// `cart.total`, and `case Cart(total=1)` as well.
    Attribute,
    /// `Cart(total=1)`
    Call,
}

/// What a class says itself about the asked name.
#[derive(Debug, Clone, Copy, Default)]
struct Own {
    /// It is the class of the asked member.
    is_owner: bool,
    /// The name is declared in its body. This hides what the classes above it have.
    declares: bool,
    /// Only a method sets it. An object has one attribute with this name, so it is the inherited one if there is any.
    sets: bool,
    /// Somebody has written what it does with its arguments.
    has_constructor: bool,
    /// Somebody has written what it does with names that it does not have.
    answers_to_all: bool,
}

/// The classes that were looked at.
#[derive(Default)]
pub(super) struct Classes {
    own: BTreeMap<Spot, Own>,
    /// Each class and all that it is made from, in the order in which Python looks for a member. Classes of
    /// packages are left out: none of them is made from one of the project.
    lines: BTreeMap<Spot, Vec<Spot>>,
}

impl Search<'_> {
    pub(super) fn whose(&mut self, ty: &mut Ty, class: &Spot, way: Way) -> Result<Whose, Refusal> {
        let (mut is_set, mut answers_to_all) = (false, false);
        for class in self.line(ty, class)? {
            let own = self.own(&class)?;
            if way == Way::Call && own.has_constructor {
                return Ok(Whose::Unknown);
            }
            if own.is_owner {
                return Ok(Whose::Ours);
            }
            if own.declares {
                return Ok(Whose::Other);
            }
            is_set |= own.sets;
            answers_to_all |= own.answers_to_all;
        }
        Ok(if is_set {
            Whose::Other
        } else if answers_to_all {
            Whose::Any
        } else {
            Whose::Unknown
        })
    }

    fn line(&mut self, ty: &mut Ty, class: &Spot) -> Result<Vec<Spot>, Refusal> {
        if let Some(known) = self.classes.lines.get(class) {
            return Ok(known.clone());
        }
        // Until more is known, so that a circle ends.
        self.classes.lines.insert(class.clone(), vec![]);
        let mut line: Vec<Spot> = Vec::new();
        for base in ty.bases(class)?.unwrap_or_default() {
            if let Target::Inside(base) = base {
                // What two bases have in common comes behind both.
                let more = self.line(ty, &base)?;
                line.retain(|one| !more.contains(one));
                line.extend(more);
            }
        }
        line.insert(0, class.clone());
        self.classes.lines.insert(class.clone(), line.clone());
        Ok(line)
    }

    fn own(&mut self, class: &Spot) -> Result<Own, Refusal> {
        if let Some(known) = self.classes.own.get(class) {
            return Ok(*known);
        }
        let outline = self.files.outline(&class.path)?;
        let tokens = self.files.tokens(&class.path)?;
        let at = tokens.source().position(class.offset);
        let mut own = Own::default();
        if let Scope::Member(owner) = &self.asked.scope {
            own.is_owner = owner.is(&Target::Inside(class.clone()));
        }
        if let Some(class) = outline.all().iter().find(|one| one.place.at == at) {
            let lines = class.start_line..=class.end_line;
            for member in outline.all() {
                let name = member.name.strip_prefix(&*class.name);
                let Some(name) = name.and_then(|name| name.strip_prefix('/')) else {
                    continue;
                };
                // A file can declare a class with the same name twice.
                if !lines.contains(&member.place.at.line()) {
                    continue;
                }
                if name == self.asked.name {
                    let is_set = member.flags.contains(&Flag::SelfAttribute);
                    own.sets |= is_set;
                    own.declares |= !is_set;
                }
                own.has_constructor |= matches!(name, "__init__" | "__new__");
                own.answers_to_all |= matches!(name, "__getattr__" | "__getattribute__");
            }
        }
        self.classes.own.insert(class.clone(), own);
        Ok(own)
    }
}
