//! Types that are alike, as `{ total: number }` in one file and in another one.
//!
//! Of these the compiler keeps the one from the file that it has read first, see [`crate::graph::Graph::arrange`]. With
//! it come its members and those of their types, wherever they are declared. It is the same with two types that one type
//! extends, when both have a member with the same name.

use std::rc::Rc;

use rustc_hash::FxHashSet as HashSet;

use super::{Has, MOST_TYPES, Member, Sides};
use crate::pinned::types;
use crate::program::{Checker, Handle, Reply, Type};
use crate::walk::{Ordered, Shared};

/// Two types that are alike.
#[derive(Clone, PartialEq, Eq, Hash)]
struct Pair {
    both: [Type; 2],
    /// It is known which files count, and that these are not in one: they are such types, or a part of some.
    is_settled: bool,
}

/// Goes through two types side by side, and from there through those of their members.
#[derive(Default)]
struct Search {
    seen: HashSet<Pair>,
    /// Where two types are declared that can change places.
    files: Vec<[Handle; 2]>,
    members: Vec<Shared>,
    has_unsaid: bool,
}

impl Search {
    /// Goes on as long as there are types, and says whether it came to the end: there can be too many. In the layer
    /// stands behind both sides whether they are settled, see [`Pair`].
    fn go(&mut self, checker: Checker, mut layer: Vec<(Sides, bool)>) -> Reply<bool> {
        while !layer.is_empty() {
            let mut new = Vec::new();
            for ([ones, others], is_settled) in layer {
                let pairs = pairs(&ones, &others).map(|both| Pair { both, is_settled });
                new.extend(pairs.filter(|pair| self.seen.insert(pair.clone())));
            }
            if self.seen.len() > MOST_TYPES {
                return Ok(false);
            }
            let alike = checker.settled(checker.going_both_ways(new)?, &mut self.files)?;
            // All of them are asked at once, here and below.
            let shapes = alike
                .iter()
                .map(|pair| pair.both.each_ref().map(|one| checker.shape(one)));
            let shapes: Vec<_> = shapes.collect();
            let mut inner = Vec::new();
            for (Pair { is_settled, .. }, [one, other]) in alike.into_iter().zip(shapes) {
                let (one, other) = (one?, other?);
                for (name, both) in one.shared(&other) {
                    if both.iter().all(|one| one.is_built_in) {
                        continue;
                    }
                    if is_settled {
                        self.add(name, both);
                    }
                    inner.push((both.map(|one| one.ask(checker)), is_settled));
                }
            }
            let mut types = Vec::new();
            for ([one, other], is_settled) in inner {
                let both = [one?, other?].map(|one| Vec::from_iter(one.known()));
                types.push((both.map(|one| checker.with_members(&one)), is_settled));
            }
            layer = Vec::new();
            for ([one, other], is_settled) in types {
                layer.push(([one?, other?], is_settled));
            }
        }
        Ok(true)
    }

    fn add(&mut self, name: &str, both: [&Member; 2]) {
        self.has_unsaid |= both.iter().any(|one| one.is_unsaid());
        let pairs = pairs(&both[0].declared, &both[1].declared);
        self.members.extend(pairs.map(|both| Shared {
            name: name.to_owned(),
            both,
        }));
    }

    /// What a name means that nobody declares is not among the members. Then there is nothing here, because the types
    /// count for everything.
    fn members(self) -> Option<Rc<[Shared]>> {
        (!self.has_unsaid).then(|| self.members.into())
    }
}

impl Checker<'_> {
    /// Where the compiler has taken these types for each other only because of the order of their files. Nothing when
    /// there are too many types.
    pub fn alike(&self, gone: &[Type], kept: &[Type]) -> Reply<Option<Vec<Ordered>>> {
        let mut search = Search::default();
        if !search.go(*self, vec![([gone.to_vec(), kept.to_vec()], false)])? {
            return Ok(None);
        }
        let files = std::mem::take(&mut search.files);
        let members = search.members();
        let found = files.into_iter().map(|both| Ordered {
            both,
            members: members.clone(),
        });
        Ok(Some(found.collect()))
    }

    /// Several files say what a type extends, and of these types the first one hides what the next ones have. So for
    /// a member that two of them have, each its own, it counts which declaration comes first. The types that each
    /// declaration extends come with it.
    pub fn hiding(&self, declared: &[Handle], bases: &[Vec<Type>]) -> Reply<Vec<Ordered>> {
        let shapes = bases.iter().map(|types| {
            let shapes: Vec<_> = types.iter().map(|one| self.shape(one)).collect();
            shapes.into_iter().collect::<Reply<Vec<_>>>()
        });
        // All of them are asked at once, here and below.
        let shapes: Vec<_> = shapes.collect();
        let shapes = shapes.into_iter().collect::<Reply<Vec<_>>>()?;
        let all: Vec<_> = declared.iter().zip(&shapes).collect();
        let mut found = Vec::new();
        for (number, (one, ones)) in all.iter().enumerate() {
            let before = all[..number].iter();
            for (other, others) in before.filter(|(other, _)| other.file() != one.file()) {
                let pairs = ones
                    .iter()
                    .flat_map(|one| others.iter().map(move |other| [one, other]));
                let shared = pairs.flat_map(|[one, other]| one.shared(other));
                // `<0>` is what somebody has put into a type, and no member of it.
                let shared = shared
                    .filter(|(name, [one, other])| !name.starts_with('<') && !one.is_same(other));
                let shared: Vec<_> = shared.collect();
                if !shared.is_empty() {
                    found.push(([*other, *one], self.hidden(&shared)));
                }
            }
        }
        let found = found.into_iter().map(|(both, members)| {
            Ok(Ordered {
                both: both.map(Handle::clone),
                members: members?,
            })
        });
        found.collect()
    }

    /// These members, and what stands behind both of each. Nothing when the first one hides more than that.
    fn hidden(&self, shared: &[(&str, [&Member; 2])]) -> Reply<Option<Rc<[Shared]>>> {
        let mut search = Search::default();
        let types = shared.iter().map(|(name, both)| {
            search.add(name, *both);
            both.map(|one| one.ask(*self))
        });
        let is_settled = true;
        let mut pairs = Vec::new();
        for [one, other] in types.collect::<Vec<_>>() {
            match [one?, other?] {
                [Has::Any, Has::Any] => {}
                [Has::This(one), Has::This(other)] => {
                    let both = [one, other].map(Rc::unwrap_or_clone);
                    pairs.push(Pair { both, is_settled });
                }
                _ => return Ok(None),
            }
        }
        pairs.retain(|Pair { both, .. }| both[0] != both[1]);
        // The compiler wants the types of such members to be the same, but it says so only where nobody may look.
        let count = pairs.len();
        let pairs = self.going_both_ways(pairs)?;
        if pairs.len() < count {
            return Ok(None);
        }
        let types = pairs.into_iter();
        let types = types.map(|pair| pair.both.map(|one| self.with_members(&[one])));
        let mut layer = Vec::new();
        for [one, other] in types.collect::<Vec<_>>() {
            layer.push(([one?, other?], is_settled));
        }
        let is_all = search.go(*self, layer)?;
        Ok(search.members().filter(|_| is_all))
    }

    fn going_both_ways(&self, pairs: Vec<Pair>) -> Reply<Vec<Pair>> {
        let goes = pairs.iter().map(|Pair { both, .. }| {
            let [one, other] = both;
            let there = self.is_assignable(one, other);
            (there, self.is_assignable(other, one))
        });
        let goes: Vec<_> = goes.collect();
        let mut left = Vec::new();
        for (pair, (there, back)) in pairs.into_iter().zip(goes) {
            if there? && back? {
                left.push(pair);
            }
        }
        Ok(left)
    }

    /// Leaves only those that can change places, and adds the files that count for them. The compiler sorts types by
    /// their names. When both have the same one, or none, it takes the order of their declarations.
    fn settled(&self, pairs: Vec<Pair>, files: &mut Vec<[Handle; 2]>) -> Reply<Vec<Pair>> {
        let asked = pairs.iter().map(|pair| {
            let ask = |one| (self.name_of(one), self.places_of(one));
            (!pair.is_settled).then(|| pair.both.each_ref().map(ask))
        });
        let asked: Vec<_> = asked.collect();
        let mut left = Vec::new();
        for (mut pair, asked) in pairs.into_iter().zip(asked) {
            let Some([(name, places), (other_name, others)]) = asked else {
                left.push(pair);
                continue;
            };
            if name? != other_name? {
                continue;
            }
            let (places, others) = (places?, others?);
            // `Array<Cart>` and `Array<Order>` have the same declaration. There it is what they are made of that counts.
            let is_open = places == others;
            let both = places.into_iter().zip(others).map(<[_; 2]>::from);
            let known = files.len();
            files.extend(both.filter(|[one, other]| one.file() != other.file()));
            pair.is_settled = files.len() > known;
            if pair.is_settled || is_open {
                left.push(pair);
            }
        }
        Ok(left)
    }

    /// Where a type is declared, and for `Cart & Order` where its parts are.
    fn places_of(&self, of: &Type) -> Reply<Vec<Handle>> {
        let parts = match of.flags.has(types::INTERSECTION) {
            true => self.parts(of)?,
            false => vec![of.clone()],
        };
        let symbols: Vec<_> = parts.iter().map(|part| self.symbol_of(part)).collect();
        let mut found = Vec::new();
        for symbol in symbols {
            let declared = symbol?.map_or(Vec::new(), |symbol| symbol.declarations);
            found.extend(declared.into_iter().next());
        }
        Ok(found)
    }
}

/// Everything of one side with everything of the other one, but for what is on both.
fn pairs<T: Clone + PartialEq>(ones: &[T], others: &[T]) -> impl Iterator<Item = [T; 2]> {
    ones.iter().flat_map(move |one| {
        let others = others.iter().filter(move |other| one != *other);
        others.map(move |other| [one.clone(), other.clone()])
    })
}
