//! Which members belong to the one that is asked about.
//!
//! A member belongs to those that it overrides and to those that override it, at any depth: a call of one can end in the
//! other. Two that only override the same third one have nothing to do with each other. The text says what a class is made
//! from. What it does not say, and classes that are not in the project, count for nothing.

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use oma_code_core::{ProjectPath, Refusal};
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};

use crate::environment::{Alike, Environments, ROUNDS};
use crate::files::Files;
use crate::mentions::{Asked, Look, Mention, Scope as Reach, declared};
use crate::origins::{Origin, Origins, Read};
use crate::scopes::Scope;
use crate::tokens::{Kind, Role, Tokens};
use crate::ty::Spot;
use crate::values::Values;

/// Functions that set fields of any class by the names of their arguments.
pub const SETS_FIELDS: [&str; 4] = ["replace", "evolve", "partial", "partialmethod"];

/// The other members that belong to the asked one.
#[derive(Debug, Default)]
pub struct Kin {
    /// Those that override it.
    pub below: Side,
    /// Those that it overrides.
    pub above: Side,
}

#[derive(Debug, Default)]
pub struct Side {
    /// Their classes, and what these are called.
    pub classes: BTreeSet<Spot>,
    pub names: HashSet<String>,
    /// Where they are declared.
    pub places: BTreeSet<Spot>,
}

impl Side {
    /// Is one of them declared in this file?
    pub fn is_in(&self, path: &ProjectPath) -> bool {
        in_file(&self.places, path).next().is_some()
    }

    pub fn classes_in(&self, path: &ProjectPath) -> impl Iterator<Item = &Spot> {
        in_file(&self.classes, path)
    }

    fn add(&mut self, files: &Files, class: Spot, places: impl IntoIterator<Item = Spot>) {
        if let Ok(tokens) = files.tokens(&class.path)
            && let Some(name) = tokens.at(class.offset)
        {
            self.names.insert(tokens.text(name).to_owned());
            self.classes.insert(class);
            self.places.extend(places);
        }
    }
}

fn in_file<'s>(all: &'s BTreeSet<Spot>, path: &ProjectPath) -> impl Iterator<Item = &'s Spot> {
    let behind = all.range(Spot::new(path, 0)..);
    behind.take_while(move |spot| spot.path == *path)
}

impl Kin {
    /// Looks for them in the files that have the name.
    pub fn find(
        files: &Files,
        asked: &Asked,
        seen: &BTreeMap<ProjectPath, Rc<Tokens>>,
        environments: &Environments,
    ) -> Result<Self, Refusal> {
        let mut kin = Self::default();
        let name = &*asked.name;
        let Reach::Member(owner) = &asked.scope else {
            return Ok(kin);
        };
        if !can_be_overridden(name) {
            return Ok(kin);
        }
        let own: Vec<_> = owner.declared().iter().collect();
        let paths = seen.iter().filter(|(path, tokens)| {
            let mut own = own.iter().filter(|class| class.path == **path);
            own.any(|class| has_bases(tokens, tokens.at(class.offset)))
                || can_override(tokens, name)
        });
        let paths: Vec<_> = paths.map(|(path, _)| path.clone()).collect();
        let (step, _) = ROUNDS[0];
        for alike in environments.alike(files, &paths, &ProjectPath::root(), step)? {
            let origins = Origins::new(files, Rc::clone(&alike.around));
            let values = Values::new(&origins);
            for number in alike.numbers {
                let Some(read) = origins.read(&paths[number]) else {
                    continue;
                };
                let spot = |token| Spot::new(&read.path, read.tokens.range(token).start);
                for (class, places) in making(&read, name) {
                    let class = spot(class);
                    let is_below = || values.ancestors(&class).iter().any(|one| asked.owns(one));
                    if !asked.owns(&class) && is_below() {
                        kin.below.add(files, class, places.into_iter().map(spot));
                    }
                }
                for class in own.iter().filter(|class| class.path == read.path) {
                    for above in values.ancestors(class) {
                        kin.add_above(files, &above, name)?;
                    }
                }
            }
        }
        Ok(kin)
    }

    /// Adds the member of a class above the asked one, if it has one. The other half of its file has the same class.
    fn add_above(&mut self, files: &Files, class: &Spot, name: &str) -> Result<(), Refusal> {
        let at = files.tokens(&class.path)?.source().position(class.offset);
        let outline = files.outline(&class.path)?;
        let Some(class) = outline.all().iter().find(|one| one.place.at == at) else {
            return Ok(());
        };
        let path = &class.place.path;
        let places = declared(files, path, &format!("{}/{name}", class.name));
        if !places.is_empty() {
            for class in declared(files, path, &class.name) {
                self.above.add(files, class, places.iter().cloned());
            }
        }
        Ok(())
    }
}

/// Whoever calls a constructor says which class it makes. And `__total` in a class `Cart` is called `_Cart__total`.
fn can_be_overridden(name: &str) -> bool {
    let is_private = name.starts_with("__") && !name.ends_with("__");
    !is_private && !matches!(name, "__init__" | "__new__")
}

fn has_bases(tokens: &Tokens, class: Option<usize>) -> bool {
    class.is_some_and(|class| !tokens.bases(class).is_empty())
}

/// Can a class in this file have the name itself and be made from another one?
fn can_override(tokens: &Tokens, name: &str) -> bool {
    let is_there = |at: &usize| {
        let is_name = tokens.is(*at, name) && tokens.kind(*at) == Some(Kind::Name);
        is_name
            && matches!(
                tokens.role_of(*at),
                Role::Declared | Role::Name | Role::Import
            )
    };
    let mut all = (0..tokens.len()).filter(is_there);
    all.any(|at| {
        let class = tokens.body(at).map(|class| class + 1);
        has_bases(tokens, class)
    })
}

/// The classes of a file that give the name a value in their bodies, and where. The numbers are those of tokens.
fn making(read: &Read, name: &str) -> BTreeMap<usize, Vec<usize>> {
    let tokens = &read.tokens;
    let made: Vec<_> = match read.owners(name) {
        Some(owners) => {
            let made = owners.places.iter().filter(|known| known.is_made);
            made.map(|known| (known.by, known.token)).collect()
        }
        // `match` can be a name and a part of the language.
        None => {
            let is_made = |at: &usize| match tokens.role_of(*at) {
                Role::Declared => true,
                Role::Name => {
                    tokens.statement(*at) == *at && matches!(tokens.text(*at + 1), "=" | ":")
                }
                _ => false,
            };
            let all = (0..tokens.len()).filter(|at| tokens.is(*at, name));
            let made = all.filter(is_made).map(|at| (read.around(at)[0], at));
            made.collect()
        }
    };
    let mut classes = BTreeMap::<_, Vec<_>>::new();
    for (by, token) in made {
        if let Scope::Class(class) = by {
            classes.entry(class + 1).or_default().push(token);
        }
    }
    classes
}

/// Does this place mean exactly the member that it leads to, and never one that overrides it? So does `super().total`, and
/// all that takes it from a class by the name of this class: `Cart.total`, `Cart(total=1)`.
pub fn is_exact(origins: &Origins, read: &Read, mention: &Mention) -> bool {
    let (tokens, token) = (&read.tokens, mention.token);
    let of = match (mention.look, tokens.role_of(token)) {
        (Look::Member, _) => tokens.subject(token),
        (_, Role::Attribute) => token.checked_sub(2),
        // `case Cart(total=1)` is about any cart.
        (_, Role::Argument) if !tokens.in_pattern(token) => {
            let called = tokens.called(token);
            // `partial(Cart, total=1)`
            let is_kept = called.is_some_and(|called| SETS_FIELDS.contains(&tokens.text(called)));
            if is_kept {
                tokens.subject(token)
            } else {
                called
            }
        }
        _ => None,
    };
    let Some(of) = of else {
        return false;
    };
    if tokens.kind(of) == Some(Kind::Name) {
        let origin = origins.at(read, of);
        return matches!(origin, Origin::Made(path, name) if origins.is_declared(&path, &name));
    }
    let open = tokens.bracket(of);
    open.is_some_and(|open| tokens.is(of, ")") && tokens.before(open) == "super")
}

/// All of these places that do.
pub fn exact(
    files: &Files,
    paths: &[ProjectPath],
    alike: &[Alike],
    mentions: &[Mention],
) -> HashSet<Spot> {
    let mut by_file = HashMap::<_, Vec<_>>::default();
    for mention in mentions {
        by_file.entry(&mention.spot.path).or_default().push(mention);
    }
    let mut exact = HashSet::default();
    for alike in alike {
        let origins = Origins::new(files, Rc::clone(&alike.around));
        for path in alike.numbers.iter().map(|number| &paths[*number]) {
            let here = by_file
                .get(path)
                .and_then(|here| Some((origins.read(path)?, here)));
            let Some((read, here)) = here else { continue };
            let here = here.iter().filter(|one| is_exact(&origins, &read, one));
            exact.extend(here.map(|one| one.spot.clone()));
        }
    }
    exact
}
