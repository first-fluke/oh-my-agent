//! Types that depend on others: `T extends Cart ? A : B`, `Exclude<Shape, Circle>`.
//!
//! The compiler compares what stands for `T` with a cart, and nobody writes down what that is. It can be each type
//! on the way that has everything a cart has.

use std::collections::{BTreeSet, HashMap, HashSet};

use oma_code_core::Refusal;

use super::look::{TYPES, VALUES};
use super::{Seen, Step, Walk};
use crate::pinned::{Kind, Part, symbols, types};
use crate::program::{Checker, File, Reply, Type};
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
struct All {
    all: Vec<Asks>,
    by_name: HashMap<String, Vec<usize>>,
}

impl All {
    fn new(all: Vec<Asks>) -> Self {
        let mut by_name: HashMap<_, Vec<_>> = HashMap::new();
        for (number, one) in all.iter().enumerate() {
            for name in &one.names {
                by_name.entry(name.clone()).or_default().push(number);
            }
        }
        Self { all, by_name }
    }

    /// Those that can go with a type: they have everything that it needs.
    fn that_go_with(&self, other: &Asks) -> Vec<Type> {
        let with = |name: &String| self.by_name.get(name).map_or(&[][..], Vec::as_slice);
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

impl Walk<'_> {
    /// Looks at each conditional type on the way: what decides which of the two ways the compiler takes?
    pub(super) fn branch(&mut self, checker: Checker) -> Result<Vec<Step>, Refusal> {
        let branches: Vec<_> = self.branches.iter().cloned().collect();
        let sides = checker.decide(&branches, |at| {
            let file = checker.file_by(at.file())?;
            checker.sides(&file, file.tree.node(at.index()))
        })?;
        let sides = sides.into_iter().map(|sides| {
            let is_clear = |[one, other]: &[Side; 2]| !one.is_empty() && !other.is_empty();
            sides.ok().flatten().filter(is_clear).unwrap_or_default()
        });
        let sides: Vec<_> = sides.collect();
        let written = sides.iter().flatten().flat_map(|side| side.types.clone());
        let written: HashSet<_> = written.collect();
        let written = Vec::from_iter(written);
        let asks = checker.decide(&written, |one| checker.asks(one, true))?;
        let asks = written.into_iter().zip(asks);
        let asks = asks.filter_map(|(one, asks)| Some((one, asks.ok()?)));
        let asks: HashMap<_, _> = asks.collect();
        let mut on_the_way = Vec::new();
        if sides.iter().flatten().any(|side| side.is_any) {
            let with_more = asks.values().any(|one| one.is_function || one.is_open);
            let types = self.on_the_way(checker)?;
            on_the_way = checker.decide(&types, |one| checker.asks(one, with_more))?;
        }
        let on_the_way = All::new(on_the_way.into_iter().flatten().collect());

        let all = sides.iter().map(|[one, other]| {
            let ones = one.types.iter().filter_map(|one| asks.get(one));
            let others = other.types.iter().filter_map(|one| asks.get(one));
            let more = on_the_way.all.iter().filter(|_| other.is_any);
            let pairs = others.chain(more).filter_map(|other| {
                let mut found = match one.is_any {
                    true => on_the_way.that_go_with(other),
                    false => Vec::new(),
                };
                found.extend(
                    ones.clone()
                        .filter(|one| one.of != other.of)
                        .map(|one| one.of.clone()),
                );
                (!found.is_empty()).then(|| [found, vec![other.of.clone()]])
            });
            let mut seen = Seen::default();
            seen.compared.pairs = pairs.collect();
            seen
        });
        let mut all: Vec<_> = all.collect();
        self.compare(checker, &mut all)?;
        let next = all.iter().flat_map(|seen| seen.next.iter().cloned());
        let next = next.collect();
        for (at, seen) in branches.into_iter().zip(all) {
            self.keep(checker, Step::Branch(at), seen);
        }
        Ok(next)
    }

    /// The types on the way with members of their own, and those that somebody gives for a type parameter without a
    /// name.
    fn on_the_way(&self, checker: Checker) -> Result<Vec<Type>, Refusal> {
        let mut places = BTreeSet::new();
        for step in self.seen.keys() {
            let at = step.at();
            let is_declared = matches!(step, Step::Declared(_))
                && (TYPES.contains(&at.kind()) || VALUES.contains(&at.kind()));
            let is_given = matches!(step, Step::Name(_) | Step::Call(_));
            if (is_declared || is_given) && !checker.is_library(at.file()) {
                places.insert((at.file(), at.index(), is_declared));
            }
        }
        let places: Vec<_> = places.into_iter().collect();
        let found = checker.decide(&places, |(file, at, is_declared)| {
            let file = checker.file_by(file)?;
            let node = file.tree.node(*at);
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
        own(found.into_iter().flatten().flatten().collect(), |layer| {
            let apart = checker.decide(layer, |one| checker.apart(one))?;
            let apart = apart.into_iter();
            Ok(apart.map(|one| one.unwrap_or(Some(Vec::new()))).collect())
        })
    }
}

/// The types with members of their own that these are made of: for `Cart[]` it is the cart. `apart` says what each
/// type of a layer is made of, and nothing for one that stands for itself.
fn own<E>(
    mut layer: Vec<Type>,
    apart: impl Fn(&[Type]) -> Result<Vec<Option<Vec<Type>>>, E>,
) -> Result<Vec<Type>, E> {
    let (mut found, mut seen) = (Vec::new(), HashSet::new());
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
        for symbol in symbols {
            let Some(symbol) = symbol? else { continue };
            let Some(at) = symbol.declarations.first() else {
                continue;
            };
            // `infer T` stands for whatever is there.
            let is_own = at.file() == file.key && node.covers(file.tree.node(at.index()));
            if at.kind() == Kind::TYPE_PARAMETER && !is_own && !side.is_any {
                side.is_any = match self.declared(&symbol)? {
                    Some(type_) => match self.constraint(&type_)? {
                        // `K extends keyof T`
                        Some(bound) => !self.with_members(&[bound])?.is_empty(),
                        None => true,
                    },
                    None => true,
                };
            }
        }
        side.types = own(vec![type_], |layer| {
            let apart: Vec<_> = layer.iter().map(|one| self.apart(one)).collect();
            apart.into_iter().collect()
        })?;
        Ok(side)
    }
}
