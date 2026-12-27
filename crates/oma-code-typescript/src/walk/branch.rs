//! Types that depend on others: `T extends Cart ? A : B`, `Exclude<Shape, Circle>`.
//!
//! The compiler compares what stands for `T` with a cart, and nobody writes down what that is. It can be each type
//! on the way that has everything a cart has.

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use oma_code_core::Refusal;
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};

use super::look::{TYPES, VALUES};
use super::{Seen, Step, Walk};
use crate::pinned::{Kind, Part, symbols, types};
use crate::program::{Checker, File, Handle, Reply, Type};
use crate::role::spelled;
use crate::tree::Node;

/// Types of the library that depend on what somebody gives them for both sides.
pub const BRANCHES: [&str; 2] = ["Exclude", "Extract"];

/// What stands on one side of `extends`.
#[derive(Default)]
struct Side {
    types: Vec<Type>,
    /// Does a type parameter say it?
    is_any: bool,
}

impl Side {
    fn is_empty(&self) -> bool {
        self.types.is_empty() && !self.is_any
    }
}

/// What a type has, as far as that says whether it can go with another one.
struct Asks {
    of: Type,
    names: HashSet<String>,
    /// Another type goes with this one only when it has these names.
    needed: Vec<String>,
    /// `(cart: Cart) => void`
    is_function: bool,
    /// `{ [name: string]: Cart }`
    is_open: bool,
}

/// Several types, and their numbers by the names that they have.
struct All<'a> {
    all: &'a [Rc<Asks>],
    by_name: HashMap<&'a str, Vec<usize>>,
}

impl<'a> All<'a> {
    fn new(all: &'a [Rc<Asks>]) -> Self {
        let mut by_name: HashMap<_, Vec<_>> = HashMap::default();
        for (number, one) in all.iter().enumerate() {
            for name in &one.names {
                by_name.entry(name.as_str()).or_default().push(number);
            }
        }
        Self { all, by_name }
    }

    /// Those that can go with a type: they have everything that it needs.
    fn that_go_with(&self, other: &Asks) -> Vec<Type> {
        let with = |name: &String| self.by_name.get(name.as_str());
        let with = |name| with(name).map_or(&[][..], Vec::as_slice);
        let with_fewest = other.needed.iter().map(with).min_by_key(|all| all.len());
        let mut numbers: BTreeSet<usize> = match with_fewest {
            Some(fewest) => fewest.iter().copied().collect(),
            None => other.names.iter().flat_map(with).copied().collect(),
        };
        if with_fewest.is_none() && (other.is_function || other.is_open) {
            // `(cart: Cart) => void`, `{ [name: string]: Cart }`
            let all = self.all.iter().enumerate();
            let same = all.filter(|(_, one)| one.is_function == other.is_function);
            numbers.extend(same.map(|(number, _)| number));
        }
        let found = numbers.into_iter().map(|number| &self.all[number]);
        let found = found.filter(|one| one.of != other.of);
        let found = found.filter(|one| other.needed.iter().all(|name| one.names.contains(name)));
        found.map(|one| one.of.clone()).collect()
    }
}

/// What is known about the conditional types on the way, and about the types that can stand in them. It holds for one
/// program.
#[derive(Default)]
pub struct Branches {
    /// Both are empty for one that compares nothing.
    sides: BTreeMap<Handle, Rc<[Side; 2]>>,
    /// The types at the steps that name or give one.
    given: HashMap<usize, Vec<Type>>,
    /// What a type is made of. Nothing for one that stands for itself.
    made_of: HashMap<Type, Option<Vec<Type>>>,
    asks: HashMap<(Type, bool), Option<Rc<Asks>>>,
    /// So many branches and types there were when they were compared.
    compared: (usize, usize),
}

impl Walk<'_> {
    /// Looks at each conditional type on the way: what decides which of the two ways the compiler takes?
    pub(super) fn branch(&mut self, checker: Checker) -> Result<Vec<usize>, Refusal> {
        let branches: Vec<_> = self.branches.iter().cloned().collect();
        let sides = self.sides(checker, &branches)?;
        let written = sides.iter().flat_map(|sides| sides.iter());
        let written = written.flat_map(|side| side.types.iter().cloned());
        let written: HashSet<_> = written.collect();
        let written = self.asks(checker, Vec::from_iter(written), true)?;
        let mut on_the_way = Vec::new();
        if sides
            .iter()
            .flat_map(|sides| sides.iter())
            .any(|side| side.is_any)
        {
            let with_more = written.iter().any(|one| one.is_function || one.is_open);
            let types = self.on_the_way(checker)?;
            on_the_way = self.asks(checker, types, with_more)?;
        }
        // There are never fewer than before.
        let count = (branches.len(), on_the_way.len());
        if self.types.compared == count {
            return Ok(Vec::new());
        }
        self.types.compared = count;

        let written: HashMap<_, _> = written.iter().map(|one| (&one.of, one)).collect();
        let on_the_way = All::new(&on_the_way);
        let all = sides.iter().map(|sides| {
            let [one, other] = &**sides;
            let ones = one.types.iter().filter_map(|one| written.get(one));
            let others = other
                .types
                .iter()
                .filter_map(|one| written.get(one).copied());
            let more = on_the_way.all.iter().filter(|_| other.is_any);
            let pairs = others.chain(more).filter_map(|other| {
                let mut found = match one.is_any {
                    true => on_the_way.that_go_with(other),
                    false => Vec::new(),
                };
                let ones = ones.clone().filter(|one| one.of != other.of);
                found.extend(ones.map(|one| one.of.clone()));
                (!found.is_empty()).then(|| [found, vec![other.of.clone()]])
            });
            let mut seen = Seen::default();
            seen.compared.pairs = pairs.collect();
            seen
        });
        let mut all: Vec<_> = all.collect();
        self.compare(checker, &mut all)?;
        let mut next = Vec::new();
        for (at, seen) in branches.into_iter().zip(all) {
            let step = self.steps.number(&Step::Branch(at));
            next.extend(self.keep(checker, step, seen));
        }
        Ok(next)
    }

    /// Both sides of these conditional types. They are empty where nothing is compared.
    fn sides(
        &mut self,
        checker: Checker,
        branches: &[Handle],
    ) -> Result<Vec<Rc<[Side; 2]>>, Refusal> {
        let known = &mut self.types.sides;
        let new = branches.iter().filter(|at| !known.contains_key(at));
        let new: Vec<_> = new.collect();
        let found = checker.decide(&new, |at| {
            let file = checker.file_by(at.file())?;
            checker.sides(&file, file.node(at))
        })?;
        for (at, sides) in new.into_iter().zip(found) {
            let is_clear = |[one, other]: &[Side; 2]| !one.is_empty() && !other.is_empty();
            let sides = sides.ok().flatten().filter(is_clear).unwrap_or_default();
            known.insert(at.clone(), Rc::new(sides));
        }
        Ok(branches.iter().map(|at| known[at].clone()).collect())
    }

    /// What these types have. Without those at which the compiler fails.
    fn asks(
        &mut self,
        checker: Checker,
        types: Vec<Type>,
        with_more: bool,
    ) -> Result<Vec<Rc<Asks>>, Refusal> {
        let known = &mut self.types.asks;
        let all = types.into_iter().map(|one| (one, with_more));
        let all: Vec<_> = all.collect();
        let new = all.iter().filter(|one| !known.contains_key(one));
        let new: Vec<_> = new.collect();
        let found = checker.decide(&new, |(one, with_more)| checker.asks(one, *with_more))?;
        for (one, asks) in new.into_iter().zip(found) {
            known.insert(one.clone(), asks.ok().map(Rc::new));
        }
        Ok(all.iter().filter_map(|one| known[one].clone()).collect())
    }

    /// The types on the way with members of their own, and those that somebody gives for a type parameter without a
    /// name.
    fn on_the_way(&mut self, checker: Checker) -> Result<Vec<Type>, Refusal> {
        let all = self.steps.all().iter().zip(&self.kept).enumerate();
        let all = all.filter(|(_, (_, kept))| kept.is_some());
        let all = all.filter_map(|(number, (step, _))| {
            let at = step.at();
            let is_declared = matches!(&**step, Step::Declared(_))
                && (TYPES.contains(&at.kind()) || VALUES.contains(&at.kind()));
            let is_given = matches!(&**step, Step::Name(_) | Step::Call(_));
            let is_here = (is_declared || is_given) && !checker.is_library(at.file());
            is_here.then_some((number, at, is_declared))
        });
        let all: Vec<_> = all.collect();
        let known = &mut self.types.given;
        let new = all
            .iter()
            .filter(|(number, ..)| !known.contains_key(number));
        let new: Vec<_> = new.collect();
        let found = checker.decide(&new, |(_, at, is_declared)| {
            let file = checker.file_by(at.file())?;
            let node = file.node(at);
            if *is_declared {
                let type_ = checker.type_at(&file, node.child(Part::Name))?;
                return Ok(Vec::from_iter(type_));
            }
            let of = match node.child(Part::Arguments).is_missing() {
                true => node.parent(),
                false => node,
            };
            let given = [Part::TypeArguments, Part::Arguments].map(|part| of.child(part));
            let given = given.into_iter().flat_map(|part| part.children());
            let given: Vec<_> = given.map(|one| checker.type_at(&file, one)).collect();
            let given: Reply<Vec<_>> = given.into_iter().collect();
            Ok(given?.into_iter().flatten().collect())
        })?;
        for ((number, ..), found) in new.into_iter().zip(found) {
            known.insert(*number, found.unwrap_or_default());
        }
        let given = all.iter().flat_map(|(number, ..)| &known[number]);
        let given = given.cloned().collect();
        let known = &mut self.types.made_of;
        own(given, |layer| {
            let new = layer.iter().filter(|one| !known.contains_key(one));
            let new: Vec<_> = new.collect();
            let found = checker.decide(&new, |one| checker.apart(one))?;
            for (one, found) in new.into_iter().zip(found) {
                known.insert(one.clone(), found.unwrap_or(Some(Vec::new())));
            }
            Ok(layer.iter().map(|one| known[one].clone()).collect())
        })
    }
}

/// The types with members of their own that these are made of: for `Cart[]` it is the cart. `apart` says what each
/// type of a layer is made of, and nothing for one that stands for itself.
fn own<E>(
    mut layer: Vec<Type>,
    mut apart: impl FnMut(&[Type]) -> Result<Vec<Option<Vec<Type>>>, E>,
) -> Result<Vec<Type>, E> {
    let (mut found, mut seen) = (Vec::new(), HashSet::default());
    while !layer.is_empty() {
        layer.retain(|one| seen.insert(one.clone()));
        let mut next = Vec::new();
        for (one, parts) in layer.iter().zip(apart(&layer)?) {
            match parts {
                Some(parts) => next.extend(parts),
                None => found.push(one.clone()),
            }
        }
        layer = next;
    }
    Ok(found)
}

impl Checker<'_> {
    /// What is this type made of? Nothing when it stands for itself.
    fn apart(&self, of: &Type) -> Reply<Option<Vec<Type>>> {
        let is = |flags| of.flags.has(flags);
        if is(types::UNION) {
            return self.parts(of).map(Some);
        }
        if is(types::TYPE_PARAMETER) {
            return Ok(Some(Vec::from_iter(self.constraint(of)?)));
        }
        if is(types::INTERSECTION) {
            return Ok(None);
        }
        if !is(types::OBJECT) {
            return Ok(Some(Vec::new()));
        }
        let (arguments, symbol) = (self.arguments(of), self.symbol_of(of));
        let (arguments, symbol) = (arguments?, symbol?);
        let declarations = symbol.map_or(Vec::new(), |symbol| symbol.declarations);
        let mut declared = declarations.iter();
        let is_general = match declarations.is_empty() {
            // `[Cart, Order]`
            true => !arguments.is_empty(),
            // `Promise<Cart>`, but not `Record<string, Cart>`: that one says itself what it has.
            false => {
                declared.clone().any(|one| TYPES.contains(&one.kind()))
                    && declared.all(|one| self.is_built_in(one.file()))
            }
        };
        Ok(is_general.then_some(arguments))
    }

    /// Whether somebody can call it, or ask it for every name, is only found out `with_more`: it rarely matters.
    fn asks(&self, of: &Type, with_more: bool) -> Reply<Asks> {
        let properties = self.properties(of);
        let (mut is_function, mut is_open) = (false, false);
        if with_more {
            let functions = [false, true].map(|with_new| self.signatures(of, with_new));
            is_open = !self.indexes(of)?.is_empty();
            for functions in functions {
                is_function |= !functions?.is_empty();
            }
        }
        let properties = properties?;
        let needed = properties.iter();
        let needed = needed.filter(|one| !one.flags.has(symbols::OPTIONAL));
        Ok(Asks {
            of: of.clone(),
            needed: needed.map(|one| one.name.clone()).collect(),
            names: properties.iter().map(|one| one.name.clone()).collect(),
            is_function,
            is_open,
        })
    }

    /// Both sides of a conditional type, or what somebody gives to one of the library.
    fn sides(&self, file: &File, node: Node) -> Reply<Option<[Side; 2]>> {
        let written = node.child(Part::TypeArguments);
        let mut sides = match written.is_missing() {
            true => node.children(),
            false => written.children(),
        };
        let (Some(one), Some(other)) = (sides.next(), sides.next()) else {
            return Ok(None);
        };
        let (one, other) = (self.side(file, one), self.side(file, other));
        Ok(Some([one?, other?]))
    }

    /// What `T` can be behind `Register extends { cart: infer T }`: only what the register has there. Nothing for
    /// a type parameter that can be more.
    fn inferred(&self, file: &File, parameter: Node) -> Reply<Option<Vec<Type>>> {
        let mut inner = parameter.parent();
        if inner.kind() != Kind::INFER_TYPE {
            return Ok(None);
        }
        let mut names = Vec::new();
        let of = loop {
            let outer = inner.parent();
            match outer.kind() {
                Kind::PROPERTY_SIGNATURE => names.push(spelled(outer)),
                Kind::TYPE_LITERAL => {}
                Kind::CONDITIONAL_TYPE => break outer.children().next(),
                _ => return Ok(None),
            }
            inner = outer;
        };
        let Some(of) = of else { return Ok(None) };
        let (type_, side) = (self.type_at(file, of), self.side(file, of));
        let (Some(type_), false) = (type_?, side?.is_any) else {
            return Ok(None);
        };
        if names.iter().any(String::is_empty) {
            // Only the compiler knows the name of `[KEY]`.
            return Ok(None);
        }
        let mut types = vec![type_];
        for name in names.iter().rev() {
            let mut inner = Vec::new();
            for one in &types {
                for symbol in self.each(one, |one| self.property(one, name))? {
                    inner.extend(self.type_of(&symbol)?);
                }
            }
            types = inner;
        }
        Ok(Some(types))
    }

    fn side(&self, file: &File, node: Node) -> Reply<Side> {
        let type_ = self.type_at(file, node);
        let all = std::iter::once(node).chain(node.below());
        let names = all.filter(|one| one.kind() == Kind::IDENTIFIER);
        let symbols = names.map(|name| self.symbol_at(file, name.end() - 1));
        // All of them are asked at once.
        let symbols: Vec<_> = symbols.collect();
        let Some(type_) = type_?.filter(|type_| !type_.flags.has(types::INDEX)) else {
            // `keyof T`: names have no members.
            return Ok(Side::default());
        };
        let mut side = Side::default();
        let mut found = vec![type_];
        for symbol in symbols {
            let Some(symbol) = symbol? else { continue };
            let Some(at) = symbol.declarations.first() else {
                continue;
            };
            if at.kind() != Kind::TYPE_PARAMETER || side.is_any {
                continue;
            }
            if at.file() == file.key {
                let parameter = file.node(at);
                if node.covers(parameter) {
                    // `infer T` stands for whatever is there.
                    continue;
                }
                if let Some(inferred) = self.inferred(file, parameter)? {
                    found.extend(inferred);
                    continue;
                }
            }
            side.is_any = match self.declared(&symbol)? {
                Some(type_) => match self.constraint(&type_)? {
                    // `K extends keyof T`
                    Some(bound) => !self.with_members(&[bound])?.is_empty(),
                    None => true,
                },
                None => true,
            };
        }
        side.types = own(found, |layer| {
            let apart: Vec<_> = layer.iter().map(|one| self.apart(one)).collect();
            apart.into_iter().collect()
        })?;
        Ok(side)
    }
}
