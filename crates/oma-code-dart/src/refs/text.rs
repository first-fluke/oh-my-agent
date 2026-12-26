//! Names that a program has as a text or as a symbol, and members that the language calls without their names.

use oma_code_core::{Open, Why};

use super::{Aim, Search, around, outermost};
use crate::doubt::Doubt;
use crate::kin::Belongs;
use crate::scope::class_of;
use crate::syntax::ast::{Kind, N};
use crate::syntax::token::T;
use crate::types::{Ty, Types};
use crate::world::F;

impl<'a> Search<'_, 'a> {
    /// `#name` can stand for everything with this name.
    pub(super) fn by_symbol(&mut self, number: usize, node: N<'a>) -> Result<bool, Doubt<'a>> {
        let is_member = !matches!(self.aim, Aim::Parameter);
        if is_member && names_a_parameter(node) || !self.can_be_named(number, node) {
            return Ok(false);
        }
        let text = "#{} can stand for everything with this name";
        Err(Doubt::new(Why::Text, text, self.name))
    }

    /// Does the code say that this text names the target? `written` is the whole text with its quotation marks.
    pub(super) fn by_text(
        &mut self,
        number: usize,
        text: N<'a>,
        written: &str,
    ) -> Result<bool, Doubt<'a>> {
        let plain = written.trim_start_matches('r').trim_matches(['\'', '"']);
        let is_whole = plain == self.name;
        if self.is_noted(text, is_whole) {
            let text = "{} stands in an annotation, where a generator can read it";
            return Err(Doubt::new(Why::Text, text, self.name));
        }
        let Some(parent) = text.parent().filter(|_| is_whole) else {
            return Ok(false);
        };
        let doubt = Doubt::new(Why::Text, "{} is given as text", self.name);
        if is_symbol(parent) {
            let can_be = self.can_be_named(number, text);
            return if can_be { Err(doubt) } else { Ok(false) };
        }
        if is_own_name(parent) {
            return Ok(text.ancestors().any(|node| self.kin.wanted.contains(&node)));
        }
        let Some(constant) = self.kin.wanted.first().copied() else {
            return Ok(false);
        };
        if !matches!(constant.kind, Kind::EnumConstant(_)) {
            return Ok(false);
        }
        match constants_by_name(&mut self.projects[number], text, parent) {
            None => Ok(false),
            Some(Ty::Instance(class, _)) if class.name() != "Enum" => {
                Ok(class_of(constant) == Some(class))
            }
            Some(_) if self.can_name(number, self.world.file_of(text)) => Err(doubt),
            Some(_) => Ok(false),
        }
    }

    /// Does the text stand in an annotation that can speak of the target? That is one on something around it, or with
    /// nothing but its name on a neighbour in the same class. One on the target itself says how others call it.
    fn is_noted(&self, text: N<'a>, is_whole: bool) -> bool {
        let mut nodes = text.ancestors();
        let note = nodes.find_map(|node| match node.kind {
            // A remark for readers names whatever it likes.
            Kind::Annotation { target, .. } => Some((node, target.word() != "Deprecated")),
            _ => None,
        });
        let Some(on) = note.and_then(|(note, counts)| note.parent().filter(|_| counts)) else {
            return false;
        };
        let is_list = matches!(on.kind, Kind::Fields(_));
        let is_itself = |one: N<'a>| on == one || is_list && one.parent() == Some(on);
        let is_near = |one: N<'a>| {
            let class = around(one).filter(|_| is_whole);
            class.is_some() && class == around(on) || one.ancestors().any(|node| node == on)
        };
        let wanted = self.kin.wanted;
        !wanted.iter().any(|one| is_itself(one)) && wanted.iter().any(|one| is_near(one))
    }

    /// Can a program that has only the name mean the target at this place?
    fn can_be_named(&mut self, number: usize, node: N<'a>) -> bool {
        match self.aim {
            Aim::Local | Aim::OfValues { by_type: true } => return false,
            Aim::OfValues { .. } => {
                // A class that answers for another one says in each member which one that is.
                let own = |around: &N<'a>| around.name() == self.name && class_of(around).is_some();
                if let Some(own) = node.ancestors().find(own) {
                    let types = &mut self.projects[number];
                    return !matches!(self.kin.has(number, types, own), Belongs::No);
                }
            }
            _ => {}
        }
        self.can_name(number, self.world.file_of(node))
    }

    /// Does this file see the target, or the class or the function that it stands in?
    pub(super) fn can_name(&mut self, number: usize, file: F<'a>) -> bool {
        let Some(outermost) = self.kin.wanted.first().map(|one| outermost(one)) else {
            return true;
        };
        let project = &mut self.projects[number].project;
        let home = project.library(self.home);
        let name = outermost.name();
        project.library(file) == home || !name.is_empty() && project.sees(file, name, home)
    }

    /// The language calls some members without naming them. One place, the declaration, stands for all of these calls:
    /// to find them, the type of everything in the project would be needed.
    pub(super) fn without_name(&mut self) -> Option<Open> {
        let how = match (self.aim, self.name) {
            (Aim::OfValues { .. }, "call") => "{} is also used without its name, as in `object()`",
            (Aim::OfValues { by_type: false }, name) => match name {
                "toString" => "{} is also used without its name, as in `'$object'`",
                "iterator" | "moveNext" | "current" => {
                    "{} is also used without its name, as in `for (… in object)`"
                }
                "then" => "{} is also used without its name, as in `await object`",
                "listen" => "{} is also used without its name, as in `await for (… in object)`",
                "noSuchMethod" => {
                    "{} is also used without its name, for every member that is not there"
                }
                _ => return None,
            },
            _ => return None,
        };
        let own = self.choices.of(self.world, self.home).unwrap_or_default();
        let project = &self.projects[own].project;
        let is_of_sdk = |node: &N<'a>| {
            let file = self.world.file_of(node);
            project.packages.in_sdk(self.world, file).is_some()
        };
        let is_known = self.name == "call" || self.kin.overrides().iter().any(is_of_sdk);
        let doubt = Doubt::undecided(how, self.name);
        let place = &self.symbol.place;
        is_known.then(|| Open::at(place.path.clone(), place.at, doubt.why, doubt.to_string()))
    }
}

/// Is it a key in the last argument of `Invocation.method(#call, [], {#name: value})`?
fn names_a_parameter(name: N) -> bool {
    let mut around = name.ancestors();
    let mut next = || around.next();
    let (Some(symbol), Some(entry), Some(_), Some(call)) = (next(), next(), next(), next()) else {
        return false;
    };
    let is_key = matches!(entry.kind, Kind::Entry { key, .. } if key == symbol);
    let Kind::Call { callee, .. } = call.kind else {
        return false;
    };
    let is_method = |name: N| matches!(name.word(), "method" | "genericMethod");
    is_key
        && matches!(callee.kind, Kind::Member { target, name, .. }
            if target.word() == "Invocation" && is_method(name))
}

/// Is it `Symbol('name')`?
fn is_symbol(call: N) -> bool {
    match call.kind {
        Kind::Call { callee, .. } => callee.word() == "Symbol",
        Kind::New { ty, .. } => {
            matches!(ty.kind, Kind::NamedType { name, .. } if name.word() == "Symbol")
        }
        _ => false,
    }
}

/// `Intl.message('…', name: 'title')` has to say the name of what it stands in.
fn is_own_name(argument: N) -> bool {
    let is_label = matches!(argument.kind, Kind::Argument { name, .. } if name.word() == "name");
    let call = argument.parent().filter(|_| is_label);
    match call.map(|call| call.kind) {
        Some(Kind::Call { callee, .. }) => {
            matches!(callee.kind, Kind::Member { target, .. } if target.word() == "Intl")
        }
        _ => false,
    }
}

/// The type whose constants are called by their names where this text stands. Nothing: it is any other text.
fn constants_by_name<'a>(types: &mut Types<'_, 'a>, text: N<'a>, parent: N<'a>) -> Option<Ty<'a>> {
    let behind = |node: N<'a>, word: &str| match node.kind {
        Kind::Member { target, name, .. } if name.word() == word => Some(target),
        _ => None,
    };
    let list = match parent.kind {
        Kind::Call { callee, .. } => behind(callee, "byName")?,
        Kind::Index { target, index, .. } if index == text => match target.kind {
            Kind::Call { callee, .. } => behind(callee, "asNameMap")?,
            _ => return None,
        },
        _ => {
            let ty = types.value(behind(compared(text, parent)?, "name")?);
            // An enum can have a field `name`, which says something else.
            let has_own = match ty {
                Ty::Instance(class, _) => !types.project.world.member(class, "name").is_empty(),
                _ => false,
            };
            return (!has_own).then_some(ty);
        }
    };
    Some(match types.value(list) {
        Ty::Instance(_, [one]) => *one,
        other => other,
    })
}

/// What a text is compared with, by `a == 'text'` or in a `switch (a)`.
fn compared<'a>(text: N<'a>, parent: N<'a>) -> Option<N<'a>> {
    match parent.kind {
        Kind::Binary {
            sign: T::EqEq | T::BangEq,
            left,
            right,
        } => Some(if left == text { right } else { left }),
        Kind::ConstantPattern(_) => text.ancestors().find_map(|node| match node.kind {
            Kind::Switch { subject, .. } | Kind::SwitchExpression { subject, .. } => Some(subject),
            _ => None,
        }),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
