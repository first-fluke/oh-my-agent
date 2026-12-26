//! Questions that the text alone answers, without `ty`.
//!
//! What a module makes is used where its name stands for itself, where an import takes it, and behind the name of the
//! module. All of this is settled before the program runs. Only where a value stands in front of the name a type has to
//! tell whether it is meant.

use std::collections::BTreeSet;
use std::rc::Rc;

use super::Left;
use crate::environment::Alike;
use crate::files::Files;
use crate::mentions::{Asked, Look, Mention, Mentions, Scope as Reach};
use crate::origins::{Origin, Origins, Read};
use crate::scopes::Scope;
use crate::ty::Spot;

/// What a place with the name is.
enum Verdict {
    Use,
    /// The name is given as text, and something looks for it when the program runs.
    Text,
    Other,
    Unclear,
}

/// All uses, and the places where the name is given as text.
#[derive(Default)]
pub struct Told {
    pub uses: BTreeSet<Spot>,
    pub texts: Vec<Left>,
}

/// Does the question ask for something that a module makes itself? A fixture is more than its name.
pub fn is_made_by_module(files: &Files, asked: &Asked) -> bool {
    let is_made = |spot: &Spot| {
        let tokens = files.tokens(&spot.path).ok()?;
        let token = tokens.at(spot.offset)?;
        let is_import = tokens.import_at(token).is_some();
        let owners = Read::new(&spot.path, tokens).owners(&asked.name)?;
        let known = owners.at(token)?;
        Some(known.is_made && known.by == Scope::Module && !is_import)
    };
    let mut declared = asked.declared.iter();
    asked.scope == Reach::Module
        && asked.fixture.is_none()
        && declared.all(|spot| is_made(spot) == Some(true))
}

/// Looks at every place with the name. Nothing when the text does not tell what one of them is.
pub fn told<'f>(
    files: &'f Files<'f>,
    asked: &Asked,
    mentions: &Mentions,
    alike: &[Alike<'f>],
) -> Option<Told> {
    let mut told = Told::default();
    for alike in alike {
        let origins = Origins::new(files, Rc::clone(&alike.around));
        let judge = Judge { asked, origins };
        let paths = alike.numbers.iter().map(|number| &mentions.files[*number]);
        for path in paths {
            let read = judge.origins.read(path)?;
            // A class import binds an attribute, visible through instances and
            // subclasses in other files as well. Check the bound name for aliases.
            for import in read.tokens.imports() {
                for (parts, alias) in &import.names {
                    let bound = alias.unwrap_or(parts[0]);
                    let name = read.tokens.text(bound);
                    if mentions.names.contains(name)
                        && matches!(read.owners(name)?.at(bound)?.by, Scope::Class(_))
                    {
                        return None;
                    }
                }
            }
            let before = mentions.all.partition_point(|one| one.spot.path < *path);
            let here = mentions.all[before..].iter();
            for mention in here.take_while(|one| one.spot.path == *path) {
                match judge.verdict(&read, mention) {
                    Verdict::Use => {
                        told.uses.insert(mention.spot.clone());
                    }
                    Verdict::Text => told.texts.push(Left::text(mention.clone())),
                    Verdict::Other => {}
                    Verdict::Unclear => return None,
                }
            }
            // `amount` in `from shop import total as amount` is a use as well.
            for spot in mentions.renamed.iter().filter(|spot| spot.path == *path) {
                let origin = judge.origins.at(&read, read.tokens.at(spot.offset)?);
                match judge.of(&origin) {
                    Verdict::Use => {
                        told.uses.insert(spot.clone());
                    }
                    Verdict::Text | Verdict::Other => {}
                    Verdict::Unclear => return None,
                }
            }
        }
    }
    Some(told)
}

struct Judge<'q, 'f> {
    asked: &'q Asked,
    origins: Origins<'f>,
}

impl Judge<'_, '_> {
    fn of(&self, origin: &Origin) -> Verdict {
        let mut declared = self.asked.declared.iter();
        match origin {
            Origin::Unclear => Verdict::Unclear,
            Origin::Made(path, name)
                if *name == self.asked.name && declared.any(|spot| spot.path == *path) =>
            {
                Verdict::Use
            }
            _ => Verdict::Other,
        }
    }

    fn verdict(&self, read: &Read, mention: &Mention) -> Verdict {
        let (tokens, token) = (&read.tokens, mention.token);
        let content = &tokens.source().as_str()[tokens.content(token)];
        match mention.look {
            Look::Name => {
                // An augmented assignment in a class can read the module name
                // before it binds the class attribute.
                if tokens.is_update(token + 1) {
                    let owners = read.owners(tokens.text(token));
                    let by = owners.as_ref().and_then(|owners| owners.at(token));
                    if by.is_some_and(|place| matches!(place.by, Scope::Class(_))) {
                        return Verdict::Unclear;
                    }
                }
                self.of(&self.origins.at(read, token))
            }
            Look::Listed => {
                let own = self.origins.own(&read.path, content);
                own.map_or(Verdict::Other, |own| self.of(&own))
            }
            Look::Type | Look::Quoted | Look::Text => match self.origins.is_type(read, token) {
                Some(true) => self.of(&self.origins.in_type(read, token, mention.spot.offset)),
                Some(false) if mention.look == Look::Text => Verdict::Text,
                Some(false) => Verdict::Other,
                None => Verdict::Unclear,
            },
            // `getattr(cart, "total")`
            Look::Member => {
                let taken = tokens.subject(token);
                let taken = taken.map(|value| self.origins.taken(read, value, content));
                match taken.map_or(Verdict::Unclear, |taken| self.of(&taken)) {
                    Verdict::Use => Verdict::Text,
                    other => other,
                }
            }
            Look::Key | Look::Module | Look::Decorator | Look::Request | Look::Value => {
                Verdict::Unclear
            }
        }
    }
}
