//! How types stand to each other.

use rustc_hash::FxHashMap;

use super::classes::{Below, Look, no_class};
use super::guess::{same_names, same_places};
use super::written::record_field;
use super::{Param, ParamType, Signature, Ty, Types, Tys, by_label, by_place, unknown};
use crate::syntax::ast::{Flags, N};

/// Deeper than this nobody compares: `class A<T> extends B<A<A<T>>>` has no end.
const DEEPEST: u32 = 16;

impl<'a> Types<'_, 'a> {
    /// Is every value of the first type one of the second? Nothing: that is not known.
    pub(super) fn subtype(&mut self, a: Ty<'a>, b: Ty<'a>) -> Option<bool> {
        self.is_below(a, b, 0)
    }

    fn is_below(&mut self, a: Ty<'a>, b: Ty<'a>, depth: u32) -> Option<bool> {
        if depth == DEEPEST || self.step() {
            return None;
        }
        let depth = depth + 1;
        match (a, b) {
            (Ty::Blank, _) | (_, Ty::Blank | Ty::Dynamic | Ty::Void) => Some(true),
            (Ty::Never | Ty::Null, _) => Some(true),
            (_, Ty::Instance(class, _)) if self.is_core(class, "Object") => Some(true),
            (Ty::Unknown(_), _) | (_, Ty::Unknown(_)) => None,
            (Ty::Variable(one), Ty::Variable(other)) if one == other => Some(true),
            (Ty::Instance(class, &[value]), Ty::Instance(other, &[wanted]))
                if self.is_future_or(class) && self.is_future_or(other) =>
            {
                self.is_below(value, wanted, depth)
            }
            (_, Ty::Instance(class, &[wanted])) if self.is_future_or(class) => {
                let itself = self.is_below(a, wanted, depth);
                if itself == Some(true) {
                    return itself;
                }
                let future = self.of_core("Future", &[wanted]);
                either(itself, self.is_below(a, future, depth))
            }
            (Ty::Instance(class, &[value]), _) if self.is_future_or(class) => {
                let future = self.of_core("Future", &[value]);
                both(
                    self.is_below(value, b, depth),
                    self.is_below(future, b, depth),
                )
            }
            (Ty::Variable(variable), _) => {
                let bound = self.bound(variable);
                self.is_below(bound, b, depth)
            }
            (Ty::Instance(class, args), Ty::Instance(upper, wanted)) => {
                match self.below(class, upper) {
                    Below::Yes(up) => {
                        let up = self.fill_all(up, self.sub(class, args));
                        self.all_below(up, wanted, depth)
                    }
                    Below::No => Some(false),
                    Below::Unsure(_) => None,
                }
            }
            (Ty::Function(_) | Ty::AnyFunction, Ty::AnyFunction) => Some(true),
            (Ty::Function(_) | Ty::AnyFunction, Ty::Instance(class, _)) => {
                Some(self.is_core(class, "Function"))
            }
            (Ty::Record(_), Ty::Instance(class, _)) => Some(self.is_core(class, "Record")),
            (Ty::Function(one), Ty::Function(other)) => self.is_function_below(one, other, depth),
            (Ty::Record(one), Ty::Record(other)) => {
                if one.len() != other.len() || same_names(one, other).count() != one.len() {
                    return Some(false);
                }
                let mut all = Some(true);
                for (one, other) in same_names(one, other) {
                    let (one, other) = (self.type_of(one), self.type_of(other));
                    all = both(all, self.is_below(one, other, depth));
                }
                all
            }
            _ => Some(false),
        }
    }

    fn all_below(&mut self, some: Tys<'a>, others: Tys<'a>, depth: u32) -> Option<bool> {
        let mut all = Some(true);
        for (&one, &other) in some.iter().zip(others) {
            all = both(all, self.is_below(one, other, depth));
            if all == Some(false) {
                break;
            }
        }
        all
    }

    fn is_function_below(
        &mut self,
        one: &'a Signature<'a>,
        other: &'a Signature<'a>,
        depth: u32,
    ) -> Option<bool> {
        let given = by_place(other.params).count();
        let fits = by_place(one.params).count() >= given && must(one.params) <= given;
        let mut labels = other
            .params
            .iter()
            .filter(|param| param.flags.has(Flags::NAMED));
        if !fits || !labels.all(|label| by_label(one.params, label.name).is_some()) {
            return Some(false);
        }
        let mut all = self.is_below(one.returns, other.returns, depth);
        for (one, other) in same_places(one, other) {
            // Parameters the other way round.
            let (one, other) = (self.type_of(one), self.type_of(other));
            all = both(all, self.is_below(other, one, depth));
        }
        all
    }

    // ---- what two types have in common

    /// The nearest type above both.
    pub(super) fn lub(&mut self, a: Ty<'a>, b: Ty<'a>) -> Ty<'a> {
        if self.step() {
            return unknown("the question is over", "");
        }
        match (a, b) {
            (Ty::Unknown(_), _) | (_, Ty::Never | Ty::Null | Ty::Blank) => a,
            (_, Ty::Unknown(_)) | (Ty::Never | Ty::Null | Ty::Blank, _) => b,
            (Ty::Void, _) | (_, Ty::Void) => Ty::Void,
            (Ty::Dynamic, _) | (_, Ty::Dynamic) => Ty::Dynamic,
            (Ty::Instance(class, some), Ty::Instance(other, others)) if class == other => {
                let args = some.iter().zip(others).map(|(&a, &b)| self.lub(a, b));
                let args: Vec<Ty> = args.collect();
                Ty::Instance(class, self.world.arena.list(&args))
            }
            (Ty::Function(one), Ty::Function(other)) => self.lub_of_functions(one, other),
            (Ty::Record(one), Ty::Record(other))
                if one.len() == other.len() && same_names(one, other).count() == one.len() =>
            {
                let fields = same_names(one, other).map(|(one, other)| {
                    let ty = (self.type_of(one), self.type_of(other));
                    let ty = self.lub(ty.0, ty.1);
                    record_field(one.name, one.flags.has(Flags::NAMED), ParamType::Known(ty))
                });
                let fields: Vec<Param> = fields.collect();
                Ty::Record(self.world.arena.row(fields.into_iter()))
            }
            _ if self.subtype(a, b) == Some(true) => b,
            _ if self.subtype(b, a) == Some(true) => a,
            (Ty::Variable(_), _) | (_, Ty::Variable(_)) => {
                let (a, b) = (self.resolved(a), self.resolved(b));
                self.lub(a, b)
            }
            (Ty::Instance(..), Ty::Instance(..)) => self.nearest_above(a, b),
            (Ty::Record(_), Ty::Record(_)) => self.of_core("Record", &[]),
            _ => self.of_core("Object", &[]),
        }
    }

    /// Both can be called with what both take.
    fn lub_of_functions(&mut self, one: &'a Signature<'a>, other: &'a Signature<'a>) -> Ty<'a> {
        let most = by_place(one.params)
            .count()
            .min(by_place(other.params).count());
        if must(one.params) > most || must(other.params) > most {
            return Ty::AnyFunction;
        }
        let returns = self.lub(one.returns, other.returns);
        let params = same_places(one, other).map(|(one, other)| Param {
            name: one.name,
            flags: one.flags,
            // Of one or of the other, so no single declaration is meant, unless it is the same.
            declaration: one
                .declaration
                .filter(|_| one.declaration == other.declaration),
            ty: ParamType::Known(self.type_of(one)),
        });
        let params: Vec<Param> = params.collect();
        let arena = self.world.arena;
        Ty::Function(arena.alloc(Signature {
            returns,
            params: arena.row(params.into_iter()),
            type_params: one.type_params,
            bounds: one.bounds,
        }))
    }

    /// The deepest type above both classes that has no other one at its depth.
    fn nearest_above(&mut self, a: Ty<'a>, b: Ty<'a>) -> Ty<'a> {
        let (mut above_a, mut above_b) = (FxHashMap::default(), FxHashMap::default());
        for (ty, found) in [(a, &mut above_a), (b, &mut above_b)] {
            if let Err(ty) = self.all_above(ty, found) {
                return Ty::Unknown(no_class(ty));
            }
        }
        let mut common: Vec<(u32, N, Tys)> = Vec::new();
        for (number, (class, args)) in above_a {
            let Some((_, other)) = above_b.get(&number) else {
                continue;
            };
            if args.iter().zip(*other).all(|(&a, &b)| alike(a, b)) {
                common.push((self.depth(class), class, args));
            }
        }
        common.sort_by_key(|&(depth, class, _)| (std::cmp::Reverse(depth), class.id));
        let same_depth = |depth| common.iter().filter(|one| one.0 == depth).count();
        let found = common.iter().find(|&&(depth, ..)| same_depth(depth) == 1);
        match found {
            Some(&(_, class, args)) => Ty::Instance(class, args),
            None => self.of_core("Object", &[]),
        }
    }

    /// Every class that a value belongs to. An error is a type above it that is no class.
    fn all_above(
        &mut self,
        ty: Ty<'a>,
        found: &mut FxHashMap<u32, (N<'a>, Tys<'a>)>,
    ) -> Result<(), Ty<'a>> {
        let Ty::Instance(class, args) = ty else {
            return Err(ty);
        };
        if found.insert(class.id, (class, args)).is_none() {
            let with = self.sub(class, args);
            for &up in self.above(class) {
                let up = self.fill(up, with);
                self.all_above(up, found)?;
            }
        }
        Ok(())
    }

    /// How long the longest way from a class up to `Object` is.
    fn depth(&mut self, class: N<'a>) -> u32 {
        if let Some(&known) = self.depths.get(&class.id) {
            return known;
        }
        self.depths.insert(class.id, 0);
        let mut depth = 0;
        if !self.is_core(class, "Object") {
            depth = 1;
            for &up in self.above(class) {
                if let Ty::Instance(up, _) = up {
                    depth = depth.max(1 + self.depth(up));
                }
            }
        }
        self.depths.insert(class.id, depth);
        depth
    }

    // ---- other views of a type

    /// What `await` makes of a value.
    pub(super) fn awaited(&mut self, ty: Ty<'a>) -> Ty<'a> {
        match self.resolved(ty) {
            Ty::Instance(class, &[value]) if self.is_future_or(class) => value,
            // Also a class of its own that is a future.
            Ty::Instance(..) => match self.seen_as_core(ty, "Future") {
                Below::Yes(&[value]) => value,
                _ => ty,
            },
            _ => ty,
        }
    }

    /// The function that somebody calls who calls a value of this type.
    pub(super) fn as_function(&mut self, ty: Ty<'a>) -> Option<&'a Signature<'a>> {
        match self.resolved(ty) {
            Ty::Function(signature) => Some(signature),
            ty @ Ty::Instance(class, _) => {
                let file = self.world.file_of(class);
                let ask = super::classes::Ask {
                    name: "call",
                    writes: false,
                    from: self.project.library(file),
                };
                let Look::Found(member) = self.member(ty, ask) else {
                    return None;
                };
                match self.read_of(member) {
                    Ty::Function(signature) => Some(signature),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// With `Object` for everything that is still blank.
    pub(super) fn grounded(&mut self, ty: Ty<'a>) -> Ty<'a> {
        match ty {
            Ty::Blank => self.of_core("Object", &[]),
            Ty::Instance(class, args) if !args.is_empty() => {
                let args: Vec<Ty> = args.iter().map(|&arg| self.grounded(arg)).collect();
                Ty::Instance(class, self.world.arena.list(&args))
            }
            _ => ty,
        }
    }
}

/// How many arguments without a label a function needs.
fn must<'a>(params: &'a [Param<'a>]) -> usize {
    by_place(params)
        .filter(|param| !param.flags.has(Flags::OPTIONAL))
        .count()
}

fn both(one: Option<bool>, other: Option<bool>) -> Option<bool> {
    match (one, other) {
        (Some(false), _) | (_, Some(false)) => Some(false),
        (Some(true), Some(true)) => Some(true),
        _ => None,
    }
}

fn either(one: Option<bool>, other: Option<bool>) -> Option<bool> {
    match (one, other) {
        (Some(true), _) | (_, Some(true)) => Some(true),
        (Some(false), Some(false)) => Some(false),
        _ => None,
    }
}

fn alike<'a>(a: Ty<'a>, b: Ty<'a>) -> bool {
    match (a, b) {
        (Ty::Instance(class, some), Ty::Instance(other, others)) => {
            class == other && some.iter().zip(others).all(|(&a, &b)| alike(a, b))
        }
        (Ty::Variable(one), Ty::Variable(other)) => one == other,
        (Ty::Dynamic, Ty::Dynamic)
        | (Ty::Void, Ty::Void)
        | (Ty::Null, Ty::Null)
        | (Ty::Never, Ty::Never)
        | (Ty::AnyFunction, Ty::AnyFunction) => true,
        _ => false,
    }
}
