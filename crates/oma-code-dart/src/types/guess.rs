//! Type arguments that nobody wrote.
//!
//! As the language does it: first the place of the call speaks, then the arguments, and last the closures, one after the
//! other, because the parameters of one can depend on what another gives back. What is known after a step stays.

use super::calls::{closure_in, parameter_of, parts, value_of};
use super::classes::Below;
use super::{Signature, Sub, Ty, Types, Tys, by_label, by_place};
use crate::doubt::Doubt;
use crate::syntax::ast::{Flags, Kind, N, Ns};

/// What is known about the type parameters of one call.
pub(super) struct Guess<'a> {
    params: Ns<'a>,
    rows: Vec<Row<'a>>,
    /// What the type parameters around the call stand for in the bounds.
    bounds: Sub<'a>,
    /// Why nobody knows what the place asks for.
    doubt: Option<Doubt<'a>>,
}

#[derive(Clone, Copy, Default)]
struct Row<'a> {
    fixed: Option<Ty<'a>>,
    /// The parameter stands for this or for something above it.
    lower: Option<Ty<'a>>,
    /// The parameter stands for this or for something below it.
    upper: Option<Ty<'a>>,
}

impl<'a> Guess<'a> {
    pub fn new(params: Ns<'a>) -> Self {
        Guess {
            params,
            rows: vec![Row::default(); params.len()],
            bounds: &[],
            doubt: None,
        }
    }

    /// What a place asks for, blank where it does not say it.
    pub fn wanted(&self) -> Vec<Ty<'a>> {
        let blank = self.doubt.map_or(Ty::Blank, Ty::Unknown);
        let wanted = self.rows.iter().map(|row| row.upper.unwrap_or(blank));
        wanted.collect()
    }

    fn row(&mut self, ty: Ty<'a>) -> Option<&mut Row<'a>> {
        let Ty::Variable(variable) = ty else {
            return None;
        };
        let at = self.params.iter().position(|param| *param == variable)?;
        Some(&mut self.rows[at])
    }
}

/// A closure in the arguments of a call.
struct Later<'a> {
    closure: N<'a>,
    wanted: Ty<'a>,
    /// Type parameters that have to be known before the types of its parameters are.
    needs: Vec<N<'a>>,
    /// Type parameters that it says something about.
    tells: Vec<N<'a>>,
}

impl<'a> Types<'_, 'a> {
    /// The type arguments of a call. `asking` is an argument that wants to know what is expected of it: it learns what is
    /// known when its turn comes, and the rest is left blank.
    pub(super) fn infer(
        &mut self,
        call: N<'a>,
        signature: &'a Signature<'a>,
        asking: Option<N<'a>>,
    ) -> Sub<'a> {
        let params = signature.type_params;
        if params.is_empty() {
            return &[];
        }
        let (written, args) = parts(call);
        if written.len() == params.len() {
            let written = self.arguments(written).unwrap_or_default();
            return self.pairs(params, written);
        }
        let mut guess = Guess::new(params);
        guess.bounds = signature.bounds;
        let place = self.expected(call);
        self.match_place(signature.returns, place, &mut guess);
        self.fix(&mut guess);

        let (mut plain, mut later, mut told) = (Vec::new(), Vec::new(), Vec::new());
        for &arg in args {
            let Some(param) = parameter_of(signature, args, arg) else {
                continue;
            };
            let wanted = self.type_of(param);
            match closure_in(arg) {
                Some(closure) => later.push(self.later(closure, wanted, params)),
                None => {
                    told.extend(self.tells(wanted, params));
                    plain.push((arg, wanted));
                }
            }
        }
        let stages = plan(&later, &told);
        // An argument that is no closure sees only what the place says, and so does a closure that waits for nobody.
        let last = asking.map(|arg| {
            let own = later
                .iter()
                .position(|one| closure_in(arg) == Some(one.closure));
            own.map_or(0, |own| stages[own])
        });
        if last == Some(0) {
            return self.so_far(&guess);
        }
        for (arg, wanted) in plain {
            if mentions(wanted, params) {
                let actual = self.value(value_of(arg));
                self.match_argument(wanted, actual, &mut guess);
            }
        }
        for stage in 0..=stages.iter().copied().max().unwrap_or_default() {
            if stage > 0 {
                self.fix(&mut guess);
            }
            if last == Some(stage) {
                return self.so_far(&guess);
            }
            for (one, _) in later.iter().zip(&stages).filter(|(_, at)| **at == stage) {
                self.match_closure(one.wanted, one.closure, &mut guess);
            }
        }
        self.finish(guess)
    }

    fn later(&mut self, closure: N<'a>, wanted: Ty<'a>, params: Ns<'a>) -> Later<'a> {
        let mut needs = Vec::new();
        if let (Ty::Function(signature), Kind::Closure(function)) = (wanted, closure.kind) {
            let mut place = 0;
            for param in function.params {
                let other = if param.has(Flags::NAMED) {
                    by_label(signature.params, param.name())
                } else {
                    place += 1;
                    by_place(signature.params).nth(place - 1)
                };
                let is_typed = matches!(param.kind, Kind::Parameter(param) if param.ty.is_some());
                if let Some(other) = other.filter(|_| !is_typed) {
                    let ty = self.type_of(other);
                    self.collect(ty, params, &mut needs);
                }
            }
        }
        Later {
            closure,
            wanted,
            needs,
            tells: self.tells(wanted, params),
        }
    }

    /// The type parameters about which an argument for this parameter says something.
    fn tells(&mut self, wanted: Ty<'a>, params: Ns<'a>) -> Vec<N<'a>> {
        let mut found = Vec::new();
        let ty = match wanted {
            Ty::Function(signature) => signature.returns,
            _ => wanted,
        };
        self.collect(ty, params, &mut found);
        found
    }

    /// The type parameters of this list that a type mentions.
    fn collect(&mut self, ty: Ty<'a>, params: Ns<'a>, found: &mut Vec<N<'a>>) {
        if self.step() {
            return;
        }
        match ty {
            Ty::Variable(variable) if variable.is_in(params) => found.push(variable),
            Ty::Instance(_, args) => args
                .iter()
                .for_each(|&arg| self.collect(arg, params, found)),
            Ty::Function(signature) => {
                self.collect(signature.returns, params, found);
                self.collect_params(signature.params, params, found);
            }
            Ty::Record(fields) => self.collect_params(fields, params, found),
            _ => {}
        }
    }

    fn collect_params(
        &mut self,
        list: &'a [super::Param<'a>],
        params: Ns<'a>,
        found: &mut Vec<N<'a>>,
    ) {
        for param in list {
            let ty = self.type_of(param);
            self.collect(ty, params, found);
        }
    }

    // ---- what is found

    /// What is known now stays.
    fn fix(&mut self, guess: &mut Guess<'a>) {
        self.match_bounds(guess);
        for at in 0..guess.params.len() {
            let row = guess.rows[at];
            if row.fixed.is_some() {
                continue;
            }
            guess.rows[at].fixed = match (row.lower, row.upper) {
                (Some(ty), _) if self.is_known(ty) => Some(ty),
                (_, Some(ty)) if self.is_known(ty) => Some(self.within_bound(guess, at, ty)),
                _ => None,
            };
        }
    }

    /// Is nothing in the type left blank?
    pub(super) fn is_known(&mut self, ty: Ty<'a>) -> bool {
        let is_known = |types: &mut Self, params: &'a [super::Param<'a>]| {
            params.iter().all(|param| {
                let ty = types.type_of(param);
                types.is_known(ty)
            })
        };
        match ty {
            Ty::Blank => false,
            Ty::Instance(_, args) => args.iter().all(|&arg| self.is_known(arg)),
            Ty::Function(signature) => {
                self.is_known(signature.returns) && is_known(self, signature.params)
            }
            Ty::Record(fields) => is_known(self, fields),
            _ => true,
        }
    }

    /// `T extends num` where an `Object` is wanted is a `num`.
    fn within_bound(&mut self, guess: &Guess<'a>, at: usize, ty: Ty<'a>) -> Ty<'a> {
        let Kind::TypeParameter { bound: Some(_), .. } = guess.params[at].kind else {
            return ty;
        };
        let bound = self.bound(guess.params[at]);
        let bound = self.fill(bound, guess.bounds);
        let bound = self.fill(bound, self.so_far(guess));
        let is_narrower = self.is_known(bound)
            && self.subtype(bound, ty) == Some(true)
            && self.subtype(ty, bound) != Some(true);
        if is_narrower { bound } else { ty }
    }

    /// `N extends Notifier<V>`: whoever knows `N` knows `V`.
    fn match_bounds(&mut self, guess: &mut Guess<'a>) {
        for at in 0..guess.params.len() {
            let row = guess.rows[at];
            let Kind::TypeParameter { bound: Some(_), .. } = guess.params[at].kind else {
                continue;
            };
            if let Some(ty) = row.fixed.or(row.lower) {
                let bound = self.bound(guess.params[at]);
                let bound = self.fill(bound, guess.bounds);
                self.match_argument(bound, ty, guess);
            }
        }
    }

    /// What is known so far. A type that a place asks for can be known in part: `(_, _)` for `final (a, b) = …`.
    fn so_far(&self, guess: &Guess<'a>) -> Sub<'a> {
        let types = guess.rows.iter().map(|row| {
            let blank = guess.doubt.map_or(Ty::Blank, Ty::Unknown);
            row.fixed.or(row.upper).unwrap_or(blank)
        });
        self.pairs(guess.params, &types.collect::<Vec<_>>())
    }

    /// The end: nothing is left blank.
    pub(super) fn finish(&mut self, mut guess: Guess<'a>) -> Sub<'a> {
        self.fix(&mut guess);
        let usual = self.bounds(guess.params);
        let usual = self.fill_all(usual, guess.bounds);
        let mut types: Vec<Ty> = Vec::new();
        for (row, &usual) in guess.rows.iter().zip(usual) {
            types.push(match (row.fixed.or(row.lower).or(row.upper), guess.doubt) {
                (Some(ty), _) => self.grounded(ty),
                (None, Some(doubt)) => Ty::Unknown(doubt),
                (None, None) => usual,
            });
        }
        let known = self.pairs(guess.params, &types);
        let types: Vec<Ty> = types.iter().map(|&ty| self.fill(ty, known)).collect();
        self.pairs(guess.params, &types)
    }

    /// The type arguments with which `base` is one of the types `on`. What does not follow stays as it is usual.
    pub(super) fn args_that_fit(
        &mut self,
        params: Ns<'a>,
        usual: Tys<'a>,
        base: Ty<'a>,
        on: &[Ty<'a>],
    ) -> Tys<'a> {
        let mut guess = Guess::new(params);
        for &on in on {
            self.match_argument(on, base, &mut guess);
        }
        self.or_usual(&guess, usual)
    }

    /// What was found, and what is usual for the rest.
    pub(super) fn or_usual(&self, guess: &Guess<'a>, usual: Tys<'a>) -> Tys<'a> {
        let types = guess.rows.iter().zip(usual);
        let types = types.map(|(row, &usual)| row.upper.or(row.lower).unwrap_or(usual));
        self.world.arena.list(&types.collect::<Vec<_>>())
    }

    // ---- where the types meet

    /// Learns from a value of type `actual` that goes where a `wanted` is asked for.
    pub(super) fn match_argument(&mut self, wanted: Ty<'a>, actual: Ty<'a>, guess: &mut Guess<'a>) {
        if self.step() || !mentions(wanted, guess.params) {
            return;
        }
        if let Some(row) = guess.row(wanted) {
            let lower = row.lower;
            // `null` fits everywhere, and nothing is said about what is blank.
            if !matches!(actual, Ty::Null | Ty::Blank) {
                let lower = lower.map_or(actual, |lower| self.lub(lower, actual));
                if let Some(row) = guess.row(wanted) {
                    row.lower = Some(lower);
                }
            }
            return;
        }
        if let Ty::Unknown(_) = actual {
            return self.spread(wanted, actual, guess);
        }
        match wanted {
            Ty::Instance(class, &[inner]) if self.is_future_or(class) => {
                let actual = self.awaited(actual);
                self.match_argument(inner, actual, guess);
            }
            Ty::Instance(class, args) => match self.resolved(actual) {
                Ty::Instance(own, have) => match self.below(own, class) {
                    Below::Yes(up) => {
                        let up = self.fill_all(up, self.sub(own, have));
                        for (&wanted, &actual) in args.iter().zip(up) {
                            self.match_argument(wanted, actual, guess);
                        }
                    }
                    Below::Unsure(doubt) => {
                        self.spread(wanted, Ty::Unknown(doubt), guess);
                    }
                    Below::No => {}
                },
                Ty::Unknown(doubt) => self.spread(wanted, Ty::Unknown(doubt), guess),
                _ => {}
            },
            Ty::Function(wanted) => {
                if let Some(actual) = self.as_function(actual) {
                    self.match_function(wanted, actual, guess);
                }
            }
            Ty::Record(wanted) => {
                if let Ty::Record(actual) = self.resolved(actual) {
                    for (wanted, actual) in same_names(wanted, actual) {
                        let (wanted, actual) = (self.type_of(wanted), self.type_of(actual));
                        self.match_argument(wanted, actual, guess);
                    }
                }
            }
            _ => {}
        }
    }

    fn match_function(
        &mut self,
        wanted: &'a Signature<'a>,
        actual: &'a Signature<'a>,
        guess: &mut Guess<'a>,
    ) {
        let actual = self.instantiated(actual, wanted, guess);
        self.match_argument(wanted.returns, actual.returns, guess);
        for (wanted, actual) in same_places(wanted, actual) {
            let (wanted, actual) = (self.type_of(wanted), self.type_of(actual));
            self.match_place(wanted, actual, guess);
        }
    }

    /// Learns from a place that asks for an `expected` where a value of type `given` goes.
    pub(super) fn match_place(&mut self, given: Ty<'a>, expected: Ty<'a>, guess: &mut Guess<'a>) {
        if self.step() || !mentions(given, guess.params) {
            return;
        }
        match expected {
            Ty::Blank => return,
            Ty::Unknown(doubt) => {
                guess.doubt = Some(doubt);
                return;
            }
            _ => {}
        }
        if let Some(row) = guess.row(given) {
            let upper = row.upper;
            let keep = upper.is_some_and(|upper| self.subtype(upper, expected) == Some(true));
            if let (false, Some(row)) = (keep, guess.row(given)) {
                row.upper = Some(expected);
            }
            return;
        }
        match (given, expected) {
            (Ty::Instance(own, &[value]), _) if self.is_future_or(own) => {
                let expected = self.awaited(expected);
                self.match_place(value, expected, guess);
            }
            // A future of it or the value itself.
            (_, Ty::Instance(class, &[value])) if self.is_future_or(class) => {
                let given = match self.seen_as_core(given, "Future") {
                    Below::Yes(&[of]) => of,
                    _ => given,
                };
                self.match_place(given, value, guess);
            }
            (Ty::Instance(..), Ty::Instance(class, args)) => {
                let up = self.seen_as(given, class).args().unwrap_or_default();
                for (&given, &expected) in up.iter().zip(args) {
                    self.match_place(given, expected, guess);
                }
            }
            (Ty::Function(given), Ty::Function(expected)) => {
                self.match_place(given.returns, expected.returns, guess);
                for (given, expected) in same_places(given, expected) {
                    let (given, expected) = (self.type_of(given), self.type_of(expected));
                    self.match_argument(given, expected, guess);
                }
            }
            (Ty::Record(given), Ty::Record(expected)) => {
                for (given, expected) in same_names(given, expected) {
                    let (given, expected) = (self.type_of(given), self.type_of(expected));
                    self.match_place(given, expected, guess);
                }
            }
            _ => {}
        }
    }

    /// Learns from a closure without looking at more of it than has to be.
    fn match_closure(&mut self, wanted: Ty<'a>, closure: N<'a>, guess: &mut Guess<'a>) {
        let (Ty::Function(wanted), Kind::Closure(function)) = (wanted, closure.kind) else {
            if mentions(wanted, guess.params) {
                let actual = self.value(closure);
                self.match_argument(wanted, actual, guess);
            }
            return;
        };
        if mentions(wanted.returns, guess.params) {
            let actual = self.result(closure, function);
            self.match_argument(wanted.returns, actual, guess);
        }
        let mut place = 0;
        for param in function.params {
            let other = if param.has(Flags::NAMED) {
                by_label(wanted.params, param.name())
            } else {
                place += 1;
                by_place(wanted.params).nth(place - 1)
            };
            if let (Some(other), Kind::Parameter(param)) = (other, param.kind)
                && let Some(ty) = param.ty
            {
                let (wanted, actual) = (self.type_of(other), self.written(ty));
                self.match_place(wanted, actual, guess);
            }
        }
    }

    /// Nobody knows what the type parameters in this type stand for.
    fn spread(&mut self, wanted: Ty<'a>, doubt: Ty<'a>, guess: &mut Guess<'a>) {
        let mut found = Vec::new();
        self.collect(wanted, guess.params, &mut found);
        for param in found {
            if let Some(row) = guess.row(Ty::Variable(param)) {
                row.lower = Some(doubt);
            }
        }
    }

    /// A generic function that is given where one without type parameters is wanted, like `map(identity)`.
    fn instantiated(
        &mut self,
        actual: &'a Signature<'a>,
        wanted: &'a Signature<'a>,
        guess: &Guess<'a>,
    ) -> &'a Signature<'a> {
        if actual.type_params.is_empty() || !wanted.type_params.is_empty() {
            return actual;
        }
        let so_far = self.so_far(guess);
        let mut own = Guess::new(actual.type_params);
        own.bounds = actual.bounds;
        for (wanted, actual) in same_places(wanted, actual) {
            let (wanted, actual) = (self.type_of(wanted), self.type_of(actual));
            let wanted = self.fill(wanted, so_far);
            self.match_argument(actual, wanted, &mut own);
        }
        let expected = self.fill(wanted.returns, so_far);
        self.match_place(actual.returns, expected, &mut own);
        let with = self.finish(own);
        self.world.arena.alloc(Signature {
            returns: self.fill(actual.returns, with),
            params: self.fill_params(actual.params, with),
            type_params: &[],
            bounds: &[],
        })
    }
}

/// In which stage each closure is looked at: behind all that it needs something from. `told` is what the arguments that
/// are no closures speak about; they come before stage 1.
fn plan<'a>(later: &[Later<'a>], told: &[N<'a>]) -> Vec<usize> {
    let meet = |some: &[N<'a>], others: &[N<'a>]| some.iter().any(|one| others.contains(one));
    let mut stages: Vec<Option<usize>> = vec![None; later.len()];
    while stages.contains(&None) {
        let before = stages.clone();
        for (at, one) in later.iter().enumerate() {
            if before[at].is_some() {
                continue;
            }
            let others = later.iter().zip(&before).enumerate();
            let mut waits_for = others
                .filter(|&(other, (tells, _))| other != at && meet(&one.needs, &tells.tells))
                .map(|(_, (_, stage))| stage.map(|stage| stage + 1));
            let first = usize::from(meet(&one.needs, told));
            stages[at] = waits_for.try_fold(first, |all, one| Some(all.max(one?)));
        }
        if stages == before {
            // The rest need each other, so they are looked at together.
            let last = before.iter().flatten().max();
            let stage = last.map_or(usize::from(!told.is_empty()), |last| last + 1);
            stages = before
                .into_iter()
                .map(|known| known.or(Some(stage)))
                .collect();
        }
    }
    stages.into_iter().flatten().collect()
}

/// Is one of these type parameters in the type? Parameters of functions count as if it were in there.
fn mentions<'a>(ty: Ty<'a>, params: Ns<'a>) -> bool {
    match ty {
        Ty::Variable(variable) => variable.is_in(params),
        Ty::Instance(_, args) => args.iter().any(|&arg| mentions(arg, params)),
        Ty::Function(_) | Ty::Record(_) => !params.is_empty(),
        _ => false,
    }
}

/// The parameters of two functions that take the same argument.
pub(super) fn same_places<'a>(
    one: &'a Signature<'a>,
    other: &'a Signature<'a>,
) -> impl Iterator<Item = (&'a super::Param<'a>, &'a super::Param<'a>)> {
    let named = one
        .params
        .iter()
        .filter(|param| param.flags.has(Flags::NAMED));
    let named = named.filter_map(|param| Some((param, by_label(other.params, param.name)?)));
    by_place(one.params)
        .zip(by_place(other.params))
        .chain(named)
}

/// The fields of two records with the same name.
pub(super) fn same_names<'a>(
    one: &'a [super::Param<'a>],
    other: &'a [super::Param<'a>],
) -> impl Iterator<Item = (&'a super::Param<'a>, &'a super::Param<'a>)> {
    one.iter().filter_map(|field| {
        let same = other.iter().find(|other| other.name == field.name)?;
        Some((field, same))
    })
}
