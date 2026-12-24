//! Types that the compiler compares.
//!
//! Often it chooses by asking whether one type goes with another. It compares them member by member, and one whose
//! type is missing goes with everything. So it has to be known what the members are that both types have.

mod alike;

use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::ptr;

use oma_code_core::Refusal;

use super::{Choice, Lack, Seen, Step, Walk};
use crate::pinned::types;
use crate::program::{Checker, Handle, Reply, Signature, Symbol, Type};

/// After so many types nobody knows what comes out.
const MOST_TYPES: usize = 200;

/// `[name: string]: Cart` is what a type has for every name.
const EVERY_NAME: &str = "[name]";

/// Types on both sides of a comparison.
pub type Sides = [Vec<Type>; 2];

/// What the compiler compares at a step.
#[derive(Debug, Default)]
pub struct Compared {
    pub pairs: Vec<Sides>,
    /// The values from which these types come.
    pub values: Vec<Handle>,
}

/// Everything in a type by which the compiler compares it. It finds the same in another type by the name.
#[derive(Default)]
pub struct Shape {
    members: BTreeMap<String, Vec<Member>>,
}

struct Member {
    of: Source,
    declared: Vec<Handle>,
    /// It is a member of a type of the library. There everything is loaded, and what somebody puts into it, as into
    /// `Promise<Cart>`, is a member of its own.
    is_built_in: bool,
    /// As soon as somebody has asked for it.
    type_: OnceCell<Option<Type>>,
}

/// Where the type of a member comes from.
enum Source {
    Property(Symbol),
    Parameter(Symbol),
    Result(Signature),
    Type(Type),
}

impl Member {
    fn ask(&self, checker: Checker) -> Reply<Option<Type>> {
        match &self.of {
            Source::Property(symbol) | Source::Parameter(symbol) => checker.type_of(symbol),
            Source::Result(function) => checker.result(function),
            Source::Type(type_) => Ok(Some(type_.clone())),
        }
    }

    /// Is it one without a type, and nobody has to be asked for that?
    fn is_nothing(&self) -> bool {
        matches!(&self.of, Source::Type(type_) if !is_known(Some(type_)))
    }

    fn is_same(&self, other: &Self) -> bool {
        match (&self.of, &other.of) {
            (
                Source::Property(one) | Source::Parameter(one),
                Source::Property(other) | Source::Parameter(other),
            ) => one.is(other),
            (Source::Type(one), Source::Type(other)) => one == other && is_known(Some(one)),
            _ => false,
        }
    }
}

/// Does the compiler know a type at all?
pub fn is_known(type_: Option<&Type>) -> bool {
    type_.is_some_and(|type_| !type_.flags.has(types::ANY) && !type_.flags.has(types::UNKNOWN))
}

impl Checker<'_> {
    /// The types with members that these are made of.
    pub fn with_members(&self, of: &[Type]) -> Reply<Vec<Type>> {
        let (mut found, mut layer) = (Vec::new(), of.to_vec());
        while !layer.is_empty() {
            let inner = layer.iter().map(|one| {
                if one.flags.has(types::UNION) {
                    self.parts(one)
                } else if one.flags.has(types::TYPE_PARAMETER) {
                    Ok(Vec::from_iter(self.constraint(one)?))
                } else {
                    Ok(Vec::new())
                }
            });
            // All of them are asked at once.
            let inner: Vec<_> = inner.collect();
            for one in layer {
                let has_members =
                    one.flags.has(types::OBJECT) || one.flags.has(types::INTERSECTION);
                if has_members && !found.contains(&one) {
                    found.push(one);
                }
            }
            layer = Vec::new();
            for inner in inner {
                layer.extend(inner?);
            }
        }
        Ok(found)
    }

    fn shape(&self, of: &Type) -> Reply<Shape> {
        // All of them are asked at once.
        let (properties, arguments) = (self.properties(of), self.arguments(of));
        let functions = [false, true].map(|with_new| self.signatures(of, with_new));
        let indexes = self.indexes(of);

        let is_built_in = |one: &Handle| self.is_built_in(one.file());
        let mut members: BTreeMap<_, Vec<_>> = BTreeMap::new();
        let mut add = |name: String, of: Source, declared: Vec<Handle>| {
            let is_type = matches!(of, Source::Type(_));
            members.entry(name).or_default().push(Member {
                is_built_in: !is_type && !declared.is_empty() && declared.iter().all(is_built_in),
                of,
                declared,
                type_: OnceCell::new(),
            });
        };
        for one in properties? {
            add(
                one.name.clone(),
                Source::Property(one.clone()),
                one.declarations,
            );
        }
        for (number, one) in arguments?.into_iter().enumerate() {
            add(format!("<{number}>"), Source::Type(one), Vec::new());
        }
        for one in indexes? {
            let name = if one.fits(EVERY_NAME) {
                EVERY_NAME
            } else {
                "[]"
            };
            let declared = Vec::from_iter(one.declaration);
            add(name.to_owned(), Source::Type(one.value_type), declared);
        }
        for functions in functions {
            let functions = functions?;
            let taken = functions.iter().map(|one| self.parameters(one));
            let taken: Vec<_> = taken.collect();
            for (function, taken) in functions.into_iter().zip(taken) {
                for (number, one) in taken?.into_iter().enumerate() {
                    let declared = one.declarations.clone();
                    add(format!("({number})"), Source::Parameter(one), declared);
                }
                let declared = Vec::from_iter(function.declaration.clone());
                add("()".to_owned(), Source::Result(function), declared);
            }
        }
        Ok(Shape { members })
    }
}

impl Walk<'_> {
    /// Finds out what these types have.
    pub fn learn<'t>(
        &mut self,
        checker: Checker,
        types: impl Iterator<Item = &'t Type>,
    ) -> Result<(), Refusal> {
        let new: HashSet<_> = types.filter(|one| !self.shapes.contains_key(one)).collect();
        let new: Vec<_> = new.into_iter().collect();
        let found = checker.decide(&new, |one| checker.shape(one))?;
        for (one, found) in new.into_iter().zip(found) {
            self.shapes.insert(one.clone(), found.unwrap_or_default());
        }
        Ok(())
    }

    /// Goes on at what decides whether the types that these steps compare go with each other.
    pub(super) fn compare(&mut self, checker: Checker, all: &mut [Seen]) -> Result<(), Refusal> {
        let mut layer = Vec::new();
        for (step, seen) in all.iter_mut().enumerate() {
            layer.extend(seen.compared.pairs.drain(..).map(|sides| (step, sides)));
        }
        let mut seen: Vec<_> = all.iter().map(|_| HashSet::new()).collect();
        let mut types: Vec<_> = all.iter().map(|_| HashSet::new()).collect();
        let mut declared = HashSet::new();
        let mut unsure = BTreeSet::new();
        while !layer.is_empty() {
            let parts = checker.decide(&layer, |(_, [one, other])| {
                let (one, other) = (checker.with_members(one), checker.with_members(other));
                Ok([one?, other?])
            })?;
            let mut pairs = Vec::new();
            for ((step, _), sides) in layer.into_iter().zip(parts) {
                let sides = sides.unwrap_or_default();
                if sides.iter().any(Vec::is_empty) || !seen[step].insert(sides.clone()) {
                    continue;
                }
                types[step].extend(sides.iter().flatten().cloned());
                match types[step].len() > MOST_TYPES {
                    true => all[step].lacks.push(Lack::Unknown),
                    false => pairs.push((step, sides)),
                }
            }
            let new = pairs.iter().flat_map(|(_, sides)| sides.iter().flatten());
            self.learn(checker, new)?;

            let shapes = |side: &Vec<Type>| side.iter().map(|one| &self.shapes[one]).collect();
            let same = pairs.iter().flat_map(|(step, sides)| {
                let sides: [Vec<_>; 2] = sides.each_ref().map(shapes);
                same(&sides).into_iter().map(|sides| (*step, sides))
            });
            let mut same: Vec<_> = same.collect();
            // What decides the type of a member decides here, too. Also a type that is known can be a wrong one.
            for (step, sides) in &same {
                let members = sides.iter().flatten().filter(|one| !one.is_built_in);
                let own = members.flat_map(|one| &one.declared);
                let own = own.filter(|one| !checker.is_library(one.file()));
                let new = own.filter(|one| declared.insert((*step, (*one).clone())));
                let new = new.cloned().map(Step::Declared);
                all[*step].next.extend(new);
            }
            same.retain(|(_, sides)| can_differ(sides));
            // `keyof Cart` is any name when nobody knows the cart, so `keyof Order` is the same then.
            for (step, _) in &same {
                let seen = &mut all[*step];
                seen.choice = seen.choice.max(Choice::Here);
            }
            same.iter_mut().for_each(|(_, sides)| leave_out(sides));
            let mut known = HashSet::new();
            let new = same.iter().flat_map(|(_, sides)| sides.iter().flatten());
            let new = new.filter(|one| one.type_.get().is_none());
            let new = new.filter(|one| known.insert(ptr::from_ref::<Member>(one)));
            let new: Vec<&Member> = new.copied().collect();
            let found = checker.decide(&new, |one| one.ask(checker))?;
            for (one, found) in new.into_iter().zip(found) {
                one.type_.get_or_init(|| found.unwrap_or_default());
            }

            layer = Vec::new();
            for (step, sides) in same {
                let inner = sides.map(|members| {
                    let mut inner = Vec::new();
                    for member in members {
                        match member.type_.get().and_then(Option::as_ref) {
                            Some(type_) if is_known(Some(type_)) => inner.push(type_.clone()),
                            _ => drop(unsure.insert(step)),
                        }
                    }
                    inner
                });
                layer.push((step, inner));
            }
        }
        for step in unsure {
            let seen = &mut all[step];
            // Nobody declares the `any` in `Promise<any>`: it comes from what stands there.
            let values = seen.compared.values.drain(..);
            seen.next.extend(values.map(Step::Inside));
        }
        Ok(())
    }
}

/// The members of both sides that the compiler compares with each other. The second one is that which the first
/// has to go with.
fn same<'m>(sides: &[Vec<&'m Shape>; 2]) -> Vec<[Vec<&'m Member>; 2]> {
    let [ones, others] = sides.each_ref().map(|side| {
        let mut names: BTreeMap<&str, Vec<&Member>> = BTreeMap::new();
        for (name, members) in side.iter().flat_map(|shape| &shape.members) {
            names.entry(name).or_default().extend(members);
        }
        names
    });
    let same = ones.iter();
    let same = same.filter_map(|(name, ones)| Some([ones.clone(), others.get(name)?.clone()]));
    let mut same: Vec<_> = same.collect();
    if let Some(every) = others.get(EVERY_NAME) {
        // What stands for every name is compared with all names.
        let named = ones.iter().flat_map(|(name, members)| {
            let members = members.iter().copied();
            members.filter(move |one| match one.of {
                Source::Property(_) => !one.is_built_in,
                _ => *name == "[]",
            })
        });
        same.push([named.collect(), every.clone()]);
    }
    same
}

/// A type that nobody knows goes with everything. So nobody has to ask for the others.
fn leave_out([one, other]: &mut [Vec<&Member>; 2]) {
    if other.iter().all(|one| one.is_nothing()) {
        one.clear();
    } else if one.iter().all(|one| one.is_nothing()) {
        other.clear();
    }
}

/// Can something that is missing decide how these members compare?
fn can_differ(sides: &[Vec<&Member>; 2]) -> bool {
    let [Some(first), Some(_)] = sides.each_ref().map(|side| side.first()) else {
        return false;
    };
    let mut all = sides.iter().flatten();
    !all.clone().all(|one| one.is_built_in) && !all.all(|one| one.is_same(first))
}
