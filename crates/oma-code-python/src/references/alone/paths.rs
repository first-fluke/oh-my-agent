//! Names in texts that are the whole path of something, when what stands in front of them is not called like the module or
//! the class that has them: `total` in `patch("shop.basket.total")`, where `shop` has `from . import cart as basket`.

use std::collections::BTreeSet;
use std::rc::Rc;

use oma_code_core::{ProjectPath, Refusal};

use super::super::Left;
use super::{Judge, Reach, Verdict, names_around};
use crate::environment::{Environments, ROUNDS};
use crate::files::Files;
use crate::mentions::{Asked, Mention, Mentions, module_path};
use crate::origins::{Origin, Origins, Read};
use crate::scopes::Scope;
use crate::tokens::{Kind, LOADERS, Role};
use crate::ty::Spot;
use crate::values::Value;

/// The uses in these texts, and what is open in them.
pub fn in_paths(
    files: &Files,
    asked: &Asked,
    mentions: &Mentions,
    environments: &Environments,
) -> Result<(BTreeSet<Spot>, Vec<Left>), Refusal> {
    let (mut uses, mut open) = (BTreeSet::new(), Vec::new());
    let all = &mentions.paths;
    let mut paths: Vec<_> = all
        .iter()
        .map(|one| one.mention.spot.path.clone())
        .collect();
    paths.dedup();
    if paths.is_empty() {
        return Ok((uses, open));
    }
    let (step, _) = ROUNDS[0];
    for alike in environments.alike(files, &paths, &ProjectPath::root(), step)? {
        let origins = Origins::new(files, Rc::clone(&alike.around));
        let judge = Judge::new(asked, &mentions.modules, &origins);
        for number in alike.numbers {
            let Some(read) = origins.read(&paths[number]) else {
                continue;
            };
            for one in all.iter().filter(|one| one.mention.spot.path == read.path) {
                let mention = &one.mention;
                let verdict = match &one.joined {
                    Some((text, count)) => judge.joined(&read, mention.token, text, *count),
                    None => judge.elsewhere(&read, mention),
                };
                match verdict {
                    Verdict::Use => {
                        uses.insert(mention.spot.clone());
                    }
                    Verdict::Text => open.push(Left::text(mention.clone())),
                    Verdict::Unknown | Verdict::Other | Verdict::Unclear => {}
                }
            }
        }
    }
    Ok((uses, open))
}

impl Judge<'_, '_, '_> {
    /// A path put together in the call itself. In `f"{__name__}.cart.size"` the first name
    /// gives the module directly, unless a parameter or another binding hides it.
    fn joined(&self, read: &Read, first: usize, text: &str, count: usize) -> Verdict {
        if !self.follows(read, first - 2) {
            return Verdict::Other;
        }
        let parts: Vec<_> = text.split('.').collect();
        let known = if read.tokens.is(first, "{") {
            let here = self.origins.at(read, first + 1);
            if !matches!(here, Origin::Foreign(name) if name == "builtins.__name__") {
                return Verdict::Text;
            }
            let module = Origin::Module(module_path(&read.path).to_owned());
            self.lead((module, 1), &parts, count)
        } else {
            self.on_path(&parts, count, |names| {
                self.origins.in_path(&read.path, names)
            })
        };
        match known {
            Some(known @ (Verdict::Use | Verdict::Other)) => known,
            _ => Verdict::Text,
        }
    }

    /// What a name in such a text means. Most of them have nothing to do with the project.
    pub(super) fn elsewhere(&self, read: &Read, mention: &Mention) -> Verdict {
        let Some((parts, count)) = names_around(read, mention) else {
            return Verdict::Other;
        };
        if self.origins.is_type(read, mention.token) == Some(true) {
            return Verdict::Other;
        }
        let ways = |parts: &[&str]| self.origins.in_path(&read.path, parts);
        let is_file = matches!(self.asked.scope, Reach::File(_));
        // `import_module("shop.cart")`
        let is_loaded = is_file && read.tokens.names_module(mention.token);
        let is_followed = is_loaded || self.is_followed(read, mention.token);
        let known = self.on_path(&parts, count, ways);
        match known {
            Some(Verdict::Use) if is_loaded || self.uses_path(read, mention.token) => {
                return Verdict::Use;
            }
            _ if is_file && !is_followed && !self.goes_on(known, &parts, count) => {
                return Verdict::Other;
            }
            // Nobody knows who reads the text.
            Some(Verdict::Use) => return Verdict::Text,
            Some(_) if is_followed => return Verdict::Other,
            _ => {}
        }
        // Then nobody knows either what stands in front of it.
        let front = match self.asked.scope {
            Reach::Module | Reach::File(_) => &parts[..=count],
            _ => &parts[..count],
        };
        let mut ways = ways(front).into_iter().flatten();
        let from = is_followed.then_some(&read.path);
        let mut begins = self.origins.begins(from, &parts[..=count]).into_iter();
        let can_be = ways.any(|way| self.lead(way, &parts, count) == Some(Verdict::Use))
            || begins.any(|(there, led)| {
                match self.lead((Origin::Module(there), led), &parts, count) {
                    Some(Verdict::Use) => true,
                    Some(Verdict::Unclear) => is_followed,
                    _ => false,
                }
            });
        if can_be {
            Verdict::Text
        } else {
            Verdict::Other
        }
    }

    /// What the name at a place of a path is, when the first names lead to this origin, and how many they are. Nothing when
    /// a module does not have the next one.
    pub(super) fn lead(
        &self,
        (origin, led): (Origin, usize),
        parts: &[&str],
        count: usize,
    ) -> Option<Verdict> {
        let known = match &self.asked.scope {
            Reach::Module | Reach::File(_) => {
                let names = &parts[led..=count];
                let (origin, led) = self.through(origin, names)?;
                match &origin {
                    // Only a module has what a module makes.
                    Origin::Made(path, first) if led < names.len() => {
                        let holding = [&[first.as_str()], &names[led..names.len() - 1]].concat();
                        if self.can_hold_module(path, &holding) {
                            Verdict::Unclear
                        } else if self.origins.is_declared(path, first) {
                            Verdict::Other
                        } else {
                            return None;
                        }
                    }
                    _ => self.of(&origin),
                }
            }
            Reach::Member(_) => {
                // The name can be that of a module.
                let names = parts.get(led..count)?;
                let (origin, led) = self.through(origin, names)?;
                match self.is_of_path(&origin, &names[led..], parts[count]) {
                    Some(true) => Verdict::Use,
                    Some(false) => Verdict::Other,
                    None => Verdict::Unclear,
                }
            }
            Reach::Parameter | Reach::Local => Verdict::Unclear,
        };
        Some(known)
    }

    /// Where these names lead, one taken from the other, and how many of them do. Something of a module can hold another
    /// module, like `backend = tools`. Nothing when a module does not have the next one.
    fn through(&self, mut origin: Origin, names: &[&str]) -> Option<(Origin, usize)> {
        let mut count = 0;
        while let Some(name) = names.get(count) {
            if let Some(object) = self.origins.object(&origin, name) {
                origin = object;
            } else if self.origins.is_given(&origin, name) {
                return Some((Origin::Unclear, count));
            }
            match &origin {
                Origin::Module(_) | Origin::Foreign(_) => {
                    origin = self.origins.member(&origin, name)?;
                    count += 1;
                }
                Origin::Made(path, first) => {
                    let Some((module, led)) = self.held(path, first, &names[count..]) else {
                        break;
                    };
                    origin = Origin::Module(module);
                    count += led;
                }
                Origin::Inner | Origin::Value | Origin::Unclear => break,
            }
        }
        Some((origin, count))
    }

    /// The module that something in a module holds, and how many of these names lead to it: one for `backend` in
    /// `cart.backend.total` when its class has `backend = tools`.
    fn held(&self, path: &ProjectPath, first: &str, names: &[&str]) -> Option<(String, usize)> {
        let read = self.origins.read(path)?;
        let [at] = read.made(first)[..] else {
            return None;
        };
        let mut value = self.values.named(&read, at)?;
        let mut count = 0;
        loop {
            if let Value::Module(there) = value {
                return Some((there, count));
            }
            value = self.values.member(&value, names.get(count)?)?;
            count += 1;
        }
    }

    /// Can one of these names of a file hold a module that nobody can tell, as in `backend = fast if new else slow`? The first
    /// is one of the file itself, and the others are members of what it stands for.
    fn can_hold_module(&self, path: &ProjectPath, names: &[&str]) -> bool {
        self.origins.read(path).is_some_and(|read| {
            let tokens = &read.tokens;
            let is_own = |at: usize| {
                read.owners(tokens.text(at)).is_none_or(|owners| {
                    let one = owners.at(at).filter(|one| one.is_made);
                    one.is_some_and(|one| matches!(one.by, Scope::Module | Scope::Class(_)))
                })
            };
            let gets_module = |at: usize| {
                if !names.contains(&tokens.text(at)) {
                    return false;
                }
                let mut value = match tokens.role_of(at) {
                    // A property gives what its body says.
                    Role::Declared if !tokens.decorators(at).is_empty() => tokens.inside(at),
                    Role::Name | Role::Import if is_own(at) => tokens.around(at),
                    Role::Attribute | Role::Argument | Role::Parameter
                        if matches!(tokens.text(at + 1), "=" | ":") =>
                    {
                        tokens.around(at)
                    }
                    _ => return false,
                };
                value.any(|at| self.is_module(&read, at))
            };
            (0..tokens.len()).any(gets_module)
        })
    }

    /// Does this token stand for a module as a whole, or for something that gets one by its name, like `LazyLoader("shop.tools")`?
    fn is_module(&self, read: &Read, token: usize) -> bool {
        let tokens = &read.tokens;
        match tokens.kind(token) {
            Some(Kind::Name) => {
                !tokens.is(token + 1, ".")
                    && (LOADERS.contains(&tokens.text(token))
                        || matches!(self.origins.at(read, token), Origin::Module(_)))
            }
            Some(Kind::Text) => {
                let text = &tokens.source().as_str()[tokens.content(token)];
                let last = text.rsplit('.').next();
                let mut modules = self.modules.iter();
                modules.any(|path| module_path(path).rsplit('/').next() == last)
            }
            _ => false,
        }
    }
}
