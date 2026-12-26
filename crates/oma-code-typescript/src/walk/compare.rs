//! Types that the compiler compares.
//!
//! Often it chooses by asking whether one type goes with another. It compares them member by member, and one whose
//! type is missing goes with everything. So it has to be known what the members are that both types have.

mod alike;

use std::cell::OnceCell;
use std::collections::BTreeMap;
use std::ptr;
use std::rc::Rc;

use oma_code_core::Refusal;
use rustc_hash::FxHashSet as HashSet;

use super::{Choice, Lack, Seen, Step, Walk};
use crate::doubt::is_missing;
use crate::pinned::{Part, types};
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

impl Shape {
    /// What both have, by the names.
    fn shared<'s>(&'s self, other: &'s Self) -> impl Iterator<Item = (&'s str, [&'s Member; 2])> {
        self.members.iter().flat_map(move |(name, ones)| {
            let others = other.members.get(name).into_iter().flatten();
            let both = ones.iter().zip(others).map(<[_; 2]>::from);
            both.map(move |both| (name.as_str(), both))
        })
    }
}

struct Member {
    of: Source,
    declared: Vec<Handle>,
    /// It is a member of a type of the library. There everything is loaded, and what somebody puts into it, as into
    /// `Promise<Cart>`, is a member of its own.
    is_built_in: bool,
    /// As soon as somebody has asked for it.
    type_: OnceCell<Has>,
}

/// Which type has a member?
#[derive(Default)]
enum Has {
    // The same member can occur in thousands of pairs in a layer.
    This(Rc<Type>),
    /// Everything goes with it, and nothing is missing: somebody has written `any` or `unknown`.
    Any,
    /// The compiler does not know it.
    #[default]
    Nothing,
}

impl Has {
    fn known(self) -> Option<Type> {
        match self {
            Self::This(type_) => Some(Rc::unwrap_or_clone(type_)),
            _ => None,
        }
    }
}

/// Where the type of a member comes from.
enum Source {
    Property(Symbol),
    Parameter(Symbol),
    Result(Signature),
    Type(Type),
}

impl Member {
    fn ask(&self, checker: Checker) -> Reply<Has> {
        let type_ = match &self.of {
            Source::Property(symbol) | Source::Parameter(symbol) => checker.type_of(symbol)?,
            Source::Result(function) => checker.result(function)?,
            Source::Type(type_) => Some(type_.clone()),
        };
        Ok(match type_ {
            Some(type_) if is_known(Some(&type_)) => Has::This(Rc::new(type_)),
            _ if self.is_built_in => Has::Any,
            Some(type_) if !is_missing(&type_) && self.is_written(checker)? => Has::Any,
            _ => Has::Nothing,
        })
    }

    /// Has somebody written its type? Then that says what is missing there. Nobody declares `total` in
    /// `Record<"total", unknown>`, nor the `any` in `Promise<any>`, but the types are written.
    fn is_written(&self, checker: Checker) -> Reply<bool> {
        for one in &self.declared {
            let file = checker.file_by(one.file())?;
            if file.node(one).child(Part::Type).is_missing() {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Does nobody declare it, because a mapped type makes it?
    fn is_unsaid(&self) -> bool {
        matches!(self.of, Source::Property(_)) && self.declared.is_empty()
    }

    fn takes_all(&self) -> bool {
        matches!(self.type_.get(), Some(Has::Any))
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
        let mut seen = HashSet::default();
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
                if has_members && seen.insert(one.clone()) {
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
            members
                .entry(name)
                .or_insert_with(|| Vec::with_capacity(1))
                .push(Member {
                    is_built_in: !is_type
                        && !declared.is_empty()
                        && declared.iter().all(is_built_in),
                    of,
                    declared,
                    type_: OnceCell::new(),
                });
        };
        for mut one in properties? {
            let declared = std::mem::take(&mut one.declarations);
            add(one.name.clone(), Source::Property(one), declared);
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
                for (number, mut one) in taken?.into_iter().enumerate() {
                    let declared = std::mem::take(&mut one.declarations);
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

    /// Finds out of which types with members these are made.
    fn take_apart<'t>(
        &mut self,
        checker: Checker,
        types: impl Iterator<Item = &'t Type>,
    ) -> Result<(), Refusal> {
        let new: HashSet<_> = types.filter(|one| !self.parts.contains_key(one)).collect();
        let new: Vec<_> = new.into_iter().collect();
        let found = checker.decide(&new, |one| checker.with_members(std::slice::from_ref(one)))?;
        for (one, found) in new.into_iter().zip(found) {
            self.parts
                .insert(one.clone(), found.unwrap_or_default().into());
        }
        Ok(())
    }

    /// All types with members that these are made of, each once.
    fn parts_of(&self, types: &[Rc<Type>]) -> Vec<Type> {
        let mut seen = HashSet::default();
        let parts = types.iter().flat_map(|one| self.parts[&**one].iter());
        parts.filter(|one| seen.insert(*one)).cloned().collect()
    }

    /// Goes on at what decides whether the types that these steps compare go with each other.
    pub(super) fn compare(&mut self, checker: Checker, all: &mut [Seen]) -> Result<(), Refusal> {
        let mut layer = Vec::new();
        for (step, seen) in all.iter_mut().enumerate() {
            for sides in seen.compared.pairs.drain(..) {
                let sides = sides.map(|side| side.into_iter().map(Rc::new).collect::<Vec<_>>());
                layer.push((step, sides));
            }
        }
        let mut seen: Vec<_> = all.iter().map(|_| HashSet::default()).collect();
        let mut types: Vec<_> = all.iter().map(|_| HashSet::default()).collect();
        // The same member comes in many pairs. No shape goes away meanwhile, so its address says which one it is.
        let (mut met, mut declared) = (
            HashSet::<(usize, *const Member)>::default(),
            HashSet::default(),
        );
        let mut unsure = BTreeMap::new();
        while !layer.is_empty() {
            let new = layer.iter().flat_map(|(_, sides)| sides.iter().flatten());
            self.take_apart(checker, new.map(AsRef::as_ref))?;
            let mut pairs = Vec::new();
            for (step, sides) in layer {
                if types[step].len() > MOST_TYPES {
                    continue;
                }
                let sides = sides.each_ref().map(|side| self.parts_of(side));
                let is_same =
                    matches!(sides.each_ref().map(Vec::as_slice), [[one], [other]] if one == other);
                if is_same || sides.iter().any(Vec::is_empty) || !seen[step].insert(sides.clone()) {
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
                let members = members.filter(|one| met.insert((*step, ptr::from_ref(**one))));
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
            let mut known = HashSet::default();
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
                let mut others = sides.iter();
                let is_settled = others.any(|side| side.iter().all(|one| one.takes_all()));
                let inner = sides.map(|members| {
                    let mut inner = Vec::new();
                    for member in members {
                        match member.type_.get() {
                            Some(Has::This(type_)) => inner.push(type_.clone()),
                            Some(Has::Any) => drop(unsure.entry(step).or_insert(false)),
                            _ => *unsure.entry(step).or_insert(false) |= !is_settled,
                        }
                    }
                    inner
                });
                layer.push((step, inner));
            }
        }
        for (step, is_open) in unsure {
            let seen = &mut all[step];
            if is_open {
                seen.guess();
            }
            // Nobody declares the `any` in `Promise<any>`: it comes from what stands there.
            let values = seen.compared.values.drain(..);
            seen.next.extend(values.map(Step::Inside));
        }
        Ok(())
    }
}

/// The members of both sides that the compiler compares with each other. The second one is that which the first
/// has to go with.
fn same<'m>([ones, others]: &[Vec<&'m Shape>; 2]) -> Vec<[Vec<&'m Member>; 2]> {
    // Many types are compared, and some have hundreds of members. Both sides are in order, so nobody looks up a name.
    let in_order = |side: &[&'m Shape]| {
        let named = side.iter().flat_map(|shape| &shape.members);
        let mut named: Vec<_> = named.map(|(name, all)| (name.as_str(), &all[..])).collect();
        if side.len() > 1 {
            named.sort_by_key(|(name, _)| *name);
        }
        named
    };
    let members = |named: &[(&str, &'m [Member])]| -> Vec<&'m Member> {
        named.iter().flat_map(|(_, members)| *members).collect()
    };
    let (ones, all) = (in_order(ones), in_order(others));
    let (mut same, mut others) = (Vec::new(), &all[..]);
    for ones in ones.chunk_by(|(one, _), (other, _)| one == other) {
        let name = ones[0].0;
        let before = others.iter().take_while(|(other, _)| *other < name);
        others = &others[before.count()..];
        let there = others.iter().take_while(|(other, _)| *other == name);
        let (there, behind) = others.split_at(there.count());
        if !there.is_empty() {
            same.push([members(ones), members(there)]);
        }
        others = behind;
    }
    let every = all.partition_point(|(name, _)| *name < EVERY_NAME);
    let every = all[every..]
        .iter()
        .take_while(|(name, _)| *name == EVERY_NAME);
    let every: Vec<_> = every.flat_map(|(_, members)| *members).collect();
    if !every.is_empty() {
        // What stands for every name is compared with all names.
        let named = ones.iter().flat_map(|(name, members)| {
            members.iter().filter(move |one| match one.of {
                Source::Property(_) => !one.is_built_in,
                _ => *name == "[]",
            })
        });
        same.push([named.collect(), every]);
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
