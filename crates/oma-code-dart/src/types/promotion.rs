//! Tests that make the type of a variable narrower: `if (x is T)`, `x as T`, `if (x case T())`. In code for Dart 3.15 and
//! newer they do the same for `this`, also where nobody has written it in front of a name.
//!
//! This is no flow analysis. It looks outwards from a name for what must have been tested on the way to it, and it knows
//! when something may change the type that it does not follow: then nobody relies on it.

use rustc_hash::FxHashMap;

use super::expressions::without_eq;
use super::{Ty, Types};
use crate::syntax::ast::{Case, ForHeader, If, Kind, N, Ns};
use crate::syntax::token::T;

/// The path of `this` alone.
const THIS: &str = "this";

/// Since this version of Dart a test can make the type of `this` narrower.
const NARROWS_THIS: (u32, u32) = (3, 15);

/// For the body of a function: where a path like `a.b` is tested.
pub(super) type Tests<'a> = FxHashMap<u32, FxHashMap<&'a str, Vec<N<'a>>>>;

impl<'a> Types<'_, 'a> {
    /// The type that a variable has where it stands. `ty` is the one that it was declared with.
    pub(super) fn narrowed(&mut self, node: N<'a>, ty: Ty<'a>) -> Ty<'a> {
        let path = self.path(node);
        path.and_then(|path| self.narrower(path, node, ty))
            .unwrap_or(ty)
    }

    /// The type of `this` in front of a name that stands alone, when a test has made it narrower than its class.
    pub(super) fn narrower_this(&mut self, name: N<'a>, class: N<'a>) -> Option<Ty<'a>> {
        if !self.is_tested(THIS, name) {
            return None;
        }
        let usual = self.this(class);
        self.narrower(THIS, name, usual)
    }

    fn narrower(&mut self, path: &str, node: N<'a>, ty: Ty<'a>) -> Option<Ty<'a>> {
        if !self.is_tested(path, node) {
            return None;
        }
        let narrow = self.promoted(path, node)?;
        // An `Iterable<T>` that is tested for `List` stays what it was: a `List<dynamic>` is none.
        let usual = self.resolved(ty);
        (self.subtype(narrow, usual) != Some(false)).then_some(narrow)
    }

    /// Is a test near by that may change the type of this, without anybody here knowing to what?
    pub(super) fn may_be_narrower(&mut self, node: N<'a>) -> bool {
        let path = self.path(node);
        path.is_some_and(|path| self.is_tested(path, node) && self.promoted(path, node).is_none())
    }

    /// The same for the `this` that nobody has written in front of a name.
    pub(super) fn may_this_be_narrower(&mut self, name: N<'a>) -> bool {
        self.is_tested(THIS, name) && self.promoted(THIS, name).is_none()
    }

    /// `x`, `this.x` and `x.y` as text: what tests can be about.
    fn path(&self, node: N<'a>) -> Option<&'a str> {
        match node.kind {
            Kind::Name(word) => Some(word),
            Kind::This => Some(THIS),
            Kind::Member { target, name, .. } => match target.kind {
                Kind::This => Some(name.word()),
                _ => {
                    let before = self.path(target)?;
                    let path = format!("{before}.{}", name.word());
                    Some(self.world.arena.text(&path))
                }
            },
            Kind::Postfix {
                sign: T::Bang,
                operand,
            } => self.path(operand),
            _ => None,
        }
    }

    // ---- where something is tested

    /// Is it tested somewhere in front of this place, in the same function and not in another branch?
    fn is_tested(&mut self, path: &str, node: N<'a>) -> bool {
        let body = whole_around(node);
        if !self.tests.contains_key(&body.id) {
            let mut tests = self.tests_in(body);
            // In older code `this` has the type of its class behind every test.
            if tests.contains_key(THIS) {
                let file = self.world.file_of(body);
                if self.project.packages.version_of(self.world, file) < NARROWS_THIS {
                    tests.remove(THIS);
                }
            }
            self.tests.insert(body.id, tests);
        }
        // A test further down says nothing about what stands in front of it, also not in a loop: the ways meet again at
        // its head.
        let tests = self.tests.get(&body.id).and_then(|tests| tests.get(path));
        let tests = tests.into_iter().flatten();
        tests.copied().any(|test| {
            test.start < node.start
                && self.is_same_variable(tested_by(test), node)
                && !are_apart(test, node)
        })
    }

    fn tests_in(&self, body: N<'a>) -> FxHashMap<&'a str, Vec<N<'a>>> {
        let mut found: FxHashMap<&str, Vec<N>> = FxHashMap::default();
        body.walk(|node| {
            let is_test = match node.kind {
                Kind::Is { .. } | Kind::As { .. } => true,
                Kind::If(test) | Kind::IfElement(test) => test.pattern.is_some_and(can_say_more),
                Kind::Switch { cases, .. } | Kind::SwitchExpression { cases, .. } => {
                    cases.iter().any(|case| match case.kind {
                        Kind::Case(case) => case.pattern.is_some_and(can_say_more),
                        _ => false,
                    })
                }
                _ => false,
            };
            if is_test && let Some(path) = self.path(tested_by(node)) {
                found.entry(path).or_default().push(node);
            }
            true
        });
        found
    }

    /// Two paths with the same text: do they begin with the same variable? Another block can have one of the same name.
    fn is_same_variable(&self, one: N<'a>, other: N<'a>) -> bool {
        let first = |mut node: N<'a>| {
            while let Kind::Member { target, .. }
            | Kind::Postfix {
                operand: target, ..
            } = node.kind
            {
                node = target;
            }
            node
        };
        let (one, other) = (first(one), first(other));
        if one.word().is_empty() || other.word().is_empty() {
            return true;
        }
        let declared = |node: N<'a>| self.world.lexical(node.word(), node);
        declared(one).and_then(|all| all.first()) == declared(other).and_then(|all| all.first())
    }

    // ---- what the tests say

    /// The type that the tests around a place leave: inside of the branch, behind an early exit, on the right of `&&`.
    /// Nothing: they say nothing that is known here.
    fn promoted(&mut self, path: &str, node: N<'a>) -> Option<Ty<'a>> {
        let mut child = node;
        for around in node.ancestors() {
            match around.kind {
                Kind::Class(_) | Kind::Unit => break,
                // A loop comes back to its head. What is assigned in it spoils what was known before.
                Kind::For(_) | Kind::While { .. } | Kind::Do { .. }
                    if self.is_assigned_in(around, path) =>
                {
                    return None;
                }
                // A function in a function runs at any time.
                Kind::Closure(_) | Kind::Function(_)
                    if self.is_assigned_in(whole_around(around), path) =>
                {
                    return None;
                }
                Kind::Binary {
                    sign: sign @ (T::AndAnd | T::OrOr),
                    left,
                    right,
                } if right == child => {
                    let ty = self.implied(left, path, sign == T::AndAnd);
                    if ty.is_some() {
                        return ty;
                    }
                }
                Kind::If(test) | Kind::IfElement(test) if test.subject != child => {
                    let ty = self.in_branch(test, child, path);
                    if ty.is_some() {
                        return ty;
                    }
                }
                Kind::Conditional { test, then, .. } if test != child => {
                    let ty = self.implied(test, path, then == child);
                    if ty.is_some() {
                        return ty;
                    }
                }
                Kind::While { test, body } if body == child => {
                    let ty = self.implied(test, path, true);
                    if ty.is_some() {
                        return ty;
                    }
                }
                Kind::Block(statements) => {
                    if let Some(known) = self.behind(statements, child, path) {
                        return known;
                    }
                }
                Kind::Case(case) => {
                    if let Some(known) = self.behind(case.body, child, path) {
                        return known;
                    }
                    let ty = self.in_case(around, case, child, path);
                    if ty.is_some() {
                        return ty;
                    }
                }
                _ => {}
            }
            child = around;
        }
        None
    }

    /// What the pattern and the guard of a case say about a name behind them.
    fn in_case(
        &mut self,
        node: N<'a>,
        case: &Case<'a>,
        child: N<'a>,
        path: &str,
    ) -> Option<Ty<'a>> {
        let (Kind::Switch { subject, cases } | Kind::SwitchExpression { subject, cases }) =
            node.parent()?.kind
        else {
            return None;
        };
        // Several cases can lead to the same body. Then none of them says anything.
        let mut above = cases.iter().rev().skip_while(|case| **case != node).skip(1);
        let shares = child.is_in(case.body)
            && above.next().is_some_and(|case| match case.kind {
                Kind::Case(case) => case.body.is_empty(),
                _ => false,
            });
        if shares || case.pattern == Some(child) {
            return None;
        }
        let by_guard = case.guard.filter(|guard| *guard != child);
        let ty = by_guard.and_then(|guard| self.implied(guard, path, true));
        ty.or_else(|| {
            let is_about_it = self.path(subject) == Some(path);
            is_about_it.then(|| self.asked_by(case.pattern?)).flatten()
        })
    }

    fn in_branch(&mut self, test: &If<'a>, child: N<'a>, path: &str) -> Option<Ty<'a>> {
        let is_then = test.then == child || test.guard == Some(child);
        if let Some(guard) = test.guard.filter(|_| test.then == child) {
            // if (x case final y when y is Foo)
            let ty = self.implied(guard, path, true);
            if ty.is_some() {
                return ty;
            }
        }
        if let Some(pattern) = test.pattern {
            // if (x case Foo())
            let is_about_it = is_then && self.path(test.subject) == Some(path);
            return is_about_it.then(|| self.asked_by(pattern)).flatten();
        }
        self.implied(test.subject, path, is_then)
    }

    /// What the statements in front of `child` leave. `Some(None)`: something was assigned, so nothing is known.
    fn behind(&mut self, statements: Ns<'a>, child: N<'a>, path: &str) -> Option<Option<Ty<'a>>> {
        let mut known = None;
        let mut is_lost = false;
        for &statement in statements.iter().take_while(|one| **one != child) {
            if self.is_assigned_in(statement, path) {
                known = None;
                is_lost = true;
            }
            if let Some(ty) = self.cast_in(statement, path) {
                known = Some(self.written(ty));
            }
            let Kind::If(test) = statement.kind else {
                continue;
            };
            if test.pattern.is_some() {
                continue;
            }
            // if (x is! Foo) return;
            let after = if self.exits(test.then) {
                self.implied(test.subject, path, false)
            } else if test.other.is_some_and(|other| self.exits(other)) {
                self.implied(test.subject, path, true)
            } else {
                None
            };
            known = after.or(known);
        }
        (known.is_some() || is_lost).then_some(known)
    }

    /// The type of `path` when a condition is true, or with `!is_true` false.
    fn implied(&mut self, test: N<'a>, path: &str, is_true: bool) -> Option<Ty<'a>> {
        match test.kind {
            Kind::Unary {
                sign: T::Bang,
                operand,
            } => self.implied(operand, path, !is_true),
            Kind::Binary {
                sign: T::AndAnd,
                left,
                right,
            } if is_true => {
                let ty = self.implied(right, path, true);
                ty.or_else(|| self.implied(left, path, true))
            }
            Kind::Binary {
                sign: T::OrOr,
                left,
                right,
            } if !is_true => {
                let ty = self.implied(right, path, false);
                ty.or_else(|| self.implied(left, path, false))
            }
            Kind::Is { value, ty, not } if not != is_true && self.path(value) == Some(path) => {
                Some(self.written(ty))
            }
            // final isText = x is Text; if (isText) …
            Kind::Name(word) => {
                let declared = self.world.lexical(word, test)?.first()?;
                let is_local = matches!(
                    declared.parent().map(|list| list.kind),
                    Some(Kind::Locals(_))
                );
                match declared.kind {
                    Kind::Variable {
                        value: Some(value), ..
                    } if is_local
                        && matches!(
                            value.kind,
                            Kind::Is { .. } | Kind::Binary { .. } | Kind::Unary { .. }
                        ) =>
                    {
                        self.implied(value, path, is_true)
                    }
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// Does nothing behind this statement ever run because of it?
    pub(super) fn exits(&mut self, node: N<'a>) -> bool {
        match node.kind {
            Kind::Block(statements) => statements.last().is_some_and(|last| self.exits(last)),
            Kind::If(test) => match test.other {
                Some(other) => self.exits(test.then) && self.exits(other),
                None => false,
            },
            Kind::Try {
                body,
                catches,
                finally,
            } => {
                finally.is_some_and(|finally| self.exits(finally))
                    || self.exits(body)
                        && catches.iter().all(|one| match one.kind {
                            Kind::Catch { body, .. } => self.exits(body),
                            _ => false,
                        })
            }
            Kind::Return(_) | Kind::Jump { .. } => true,
            Kind::Expression(value) => match value.kind {
                Kind::Throw(_) => true,
                Kind::Call { .. } => matches!(self.value(value), Ty::Never),
                _ => false,
            },
            _ => false,
        }
    }

    // ---- what changes a variable

    /// Is a path given another value in here, or something in front of its dots?
    fn is_assigned_in(&self, node: N<'a>, path: &str) -> bool {
        let is_of_path = |target: N<'a>| {
            let behind = self.path(target).and_then(|front| path.strip_prefix(front));
            behind.is_some_and(|behind| behind.is_empty() || behind.starts_with('.'))
        };
        let mut found = false;
        node.walk(|node| {
            found |= match node.kind {
                Kind::Assignment { target, .. } => is_of_path(target),
                Kind::VariablePattern {
                    name,
                    assigns: true,
                    ..
                } => is_of_path(name),
                Kind::Unary {
                    sign: T::PlusPlus | T::MinusMinus,
                    operand,
                }
                | Kind::Postfix {
                    sign: T::PlusPlus | T::MinusMinus,
                    operand,
                } => is_of_path(operand),
                Kind::For(each) | Kind::ForElement(each) => match each.header {
                    ForHeader::Each { target, .. } => is_of_path(target),
                    ForHeader::Steps { .. } => false,
                },
                _ => false,
            };
            !found
        });
        found
    }

    /// The type in `x as T`, in a part of a statement that runs in any case: from there on `x` is a `T`.
    fn cast_in(&self, node: N<'a>, path: &str) -> Option<N<'a>> {
        match node.kind {
            Kind::As { value, ty } if self.path(value) == Some(path) => return Some(ty),
            Kind::Closure(_)
            | Kind::Function(_)
            | Kind::Class(_)
            | Kind::For(_)
            | Kind::ForElement(_)
            | Kind::While { .. }
            | Kind::Do { .. }
            | Kind::Try { .. }
            | Kind::Block(_) => return None,
            Kind::If(test) | Kind::IfElement(test) => return self.cast_in(test.subject, path),
            Kind::Conditional { test, .. } => return self.cast_in(test, path),
            Kind::Switch { subject, .. } | Kind::SwitchExpression { subject, .. } => {
                return self.cast_in(subject, path);
            }
            Kind::Binary {
                sign: T::AndAnd | T::OrOr | T::QuestionQuestion,
                left,
                ..
            } => return self.cast_in(left, path),
            Kind::Assignment { sign, target, .. } if without_eq(sign) == "??" => {
                return self.cast_in(target, path);
            }
            // The arguments of `a?.b(c)` run only when there is an `a`.
            Kind::Call { callee, .. } if is_null_aware(callee) => {
                return self.cast_in(callee, path);
            }
            _ => {}
        }
        let mut found = None;
        node.each_child(|child| found = self.cast_in(child, path).or(found));
        found
    }
}

/// The declaration of a class or of a file that a node stands in, with everything in it.
fn whole_around<'a>(node: N<'a>) -> N<'a> {
    let around = node.ancestors();
    let inside = around.take_while(|node| !matches!(node.kind, Kind::Class(_) | Kind::Unit));
    inside.last().unwrap_or(node)
}

/// What a test is about.
fn tested_by<'a>(test: N<'a>) -> N<'a> {
    match test.kind {
        Kind::Is { value, .. } | Kind::As { value, .. } => value,
        Kind::If(test) | Kind::IfElement(test) => test.subject,
        Kind::Switch { subject, .. } | Kind::SwitchExpression { subject, .. } => subject,
        _ => test,
    }
}

/// Can this pattern say more about the type of a value? Constants cannot.
fn can_say_more(pattern: N) -> bool {
    match pattern.kind {
        Kind::ConstantPattern(_) | Kind::RelationalPattern(_) => false,
        Kind::VariablePattern { ty, .. } => ty.is_some(),
        Kind::LogicalPattern { left, right, .. } => can_say_more(left) || can_say_more(right),
        _ => true,
    }
}

fn is_null_aware(callee: N) -> bool {
    let mut node = callee;
    loop {
        node = match node.kind {
            Kind::Member {
                null_aware: true, ..
            }
            | Kind::Index {
                null_aware: true, ..
            } => return true,
            Kind::Member { target, .. }
            | Kind::Index { target, .. }
            | Kind::Call { callee: target, .. }
            | Kind::Instantiation { target, .. }
            | Kind::Postfix {
                operand: target, ..
            } => target,
            _ => return false,
        }
    }
}

/// Do a test and a name stand in different branches of one decision? Then the test says nothing about the name.
fn are_apart<'a>(test: N<'a>, name: N<'a>) -> bool {
    // The nodes around the name, and for each the child that leads to it.
    let mut way: Vec<(N, N)> = Vec::new();
    let mut child = name;
    for around in name.ancestors() {
        way.push((around, child));
        child = around;
    }
    let to_name = |node: N<'a>| {
        way.iter()
            .find(|(around, _)| *around == node)
            .map(|&(_, child)| child)
    };
    if let Kind::Switch { subject, .. } | Kind::SwitchExpression { subject, .. } = test.kind
        && let Some(child) = to_name(test)
    {
        // `_ => x.foo`: this case says nothing about x.
        return child == subject
            || match child.kind {
                Kind::Case(case) => !case.pattern.is_some_and(can_say_more),
                _ => false,
            };
    }
    let mut child = test;
    for around in test.ancestors() {
        if let Some(other) = to_name(around) {
            return other != child
                && match around.kind {
                    Kind::If(test) | Kind::IfElement(test) => {
                        child != test.subject && test.guard != Some(child)
                    }
                    Kind::Conditional { test, .. } => child != test,
                    Kind::Switch { subject, .. } | Kind::SwitchExpression { subject, .. } => {
                        child != subject
                    }
                    _ => false,
                };
        }
        child = around;
    }
    false
}
