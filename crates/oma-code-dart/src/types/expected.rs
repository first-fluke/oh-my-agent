//! The type that a place asks for. Closures, literals, names behind a bare dot and calls without type arguments take what
//! they do not say themselves from there.

use super::calls::Callee;
use super::expressions::without_eq;
use super::guess::Guess;
use super::written::type_params;
use super::{Ty, Types, Tys, What};
use crate::syntax::ast::{Body, Flags, ForHeader, Kind, N, Ns, Variables};
use crate::syntax::token::T;

impl<'a> Types<'_, 'a> {
    /// The type that the place of an expression asks for. [`Ty::Blank`]: it asks for none.
    pub fn expected(&mut self, node: N<'a>) -> Ty<'a> {
        self.once(node, What::Expected, |types| types.find_expected(node))
    }

    fn find_expected(&mut self, node: N<'a>) -> Ty<'a> {
        let Some(parent) = node.parent() else {
            return Ty::Blank;
        };
        let is = |slot: N<'a>| slot == node;
        match parent.kind {
            Kind::Argument { value, .. } if is(value) => match parent.parent() {
                Some(whole) => self.expected_in(whole, parent),
                None => Ty::Blank,
            },
            Kind::Record(_)
            | Kind::Call { .. }
            | Kind::New { .. }
            | Kind::Annotation { .. }
            | Kind::ConstructorCall { .. }
            | Kind::EnumConstant(_) => self.expected_in(parent, node),

            // values of something that is declared
            Kind::Variable { .. } => self.expected_of_variable(parent),
            Kind::Parameter(param) => {
                if param.ty.is_some() || param.flags.has(Flags::THIS | Flags::SUPER) {
                    self.declared(parent)
                } else {
                    Ty::Blank
                }
            }
            Kind::FieldInitializer { name, .. } => match self.field_named(parent, name.word()) {
                Some(field) => self.declared(field),
                None => Ty::Blank,
            },
            Kind::PatternDeclaration { pattern, .. } | Kind::PatternAssignment { pattern, .. } => {
                self.schema(pattern)
            }
            Kind::Assignment {
                sign,
                target,
                value,
            } if is(value) => match sign {
                T::Eq | T::QuestionQuestionEq => self.taken_by(target),
                _ => {
                    let ty = self.value(target);
                    self.taken_by_operator(ty, without_eq(sign), parent)
                }
            },

            // what a function gives back
            Kind::Function(function) | Kind::Closure(function) => match function.body {
                Body::Value(value) if is(value) => self.wanted_in(parent),
                _ => Ty::Blank,
            },
            Kind::Constructor(constructor) => match constructor.body {
                Body::Value(value) if is(value) => self.wanted_in(parent),
                _ => Ty::Blank,
            },
            Kind::Return(_) => match function_around(parent) {
                Some(function) => self.wanted_in(function),
                None => Ty::Blank,
            },
            Kind::Yield { all, .. } => match function_around(parent) {
                Some(function) => {
                    let wanted = self.wanted_in(function);
                    match (all, function.has(Flags::ASYNC)) {
                        (false, _) => wanted,
                        (true, true) => self.of_core("Stream", &[wanted]),
                        (true, false) => self.of_core("Iterable", &[wanted]),
                    }
                }
                None => Ty::Blank,
            },

            // conditions, and what stands for the whole
            Kind::While { .. } | Kind::Do { .. } => self.of_core("bool", &[]),
            Kind::Assert(all) if all.first().is_some_and(|first| is(first)) => {
                self.of_core("bool", &[])
            }
            Kind::Unary { sign, .. } => match sign {
                T::Bang => self.of_core("bool", &[]),
                T::Minus if matches!(node.kind, Kind::Literal(_)) => self.expected(parent),
                _ => Ty::Blank,
            },
            Kind::Conditional { test, .. } if is(test) => self.of_core("bool", &[]),
            Kind::If(test) | Kind::IfElement(test) => {
                if is(test.subject) && test.pattern.is_none() || test.guard.is_some_and(is) {
                    self.of_core("bool", &[])
                } else if is(test.subject) {
                    Ty::Blank
                } else {
                    self.expected(parent)
                }
            }
            Kind::Conditional { .. }
            | Kind::NullElement(_)
            | Kind::Postfix { sign: T::Bang, .. } => self.expected(parent),
            Kind::Cascade { target, .. } if is(target) => self.expected(parent),
            Kind::For(each) | Kind::ForElement(each) => match each.header {
                _ if is(each.body) => self.expected(parent),
                ForHeader::Each { target, of } if is(of) => {
                    let item = self.expected_of_items(target);
                    self.of_core(if each.stream { "Stream" } else { "Iterable" }, &[item])
                }
                ForHeader::Steps {
                    test: Some(test), ..
                } if is(test) => self.of_core("bool", &[]),
                _ => Ty::Blank,
            },
            Kind::Case(case) => {
                if case.guard.is_some_and(is) {
                    return self.of_core("bool", &[]);
                }
                match parent.parent() {
                    Some(whole) if matches!(whole.kind, Kind::SwitchExpression { .. }) => {
                        self.expected(whole)
                    }
                    _ => Ty::Blank,
                }
            }
            Kind::ConstantPattern(_) | Kind::RelationalPattern(_) => self.matched(parent),
            Kind::Await(_) => match self.expected(parent) {
                ty @ (Ty::Blank | Ty::Unknown(_)) => ty,
                ty => self.future_or(ty),
            },

            // operators
            Kind::Binary { sign, left, right } => match sign {
                T::AndAnd | T::OrOr => self.of_core("bool", &[]),
                T::QuestionQuestion if is(left) => self.expected(parent),
                T::QuestionQuestion => match self.expected(parent) {
                    Ty::Blank | Ty::Dynamic => self.value(left),
                    ty => ty,
                },
                T::EqEq | T::BangEq => Ty::Blank,
                _ if is(right) => {
                    let left = self.value(left);
                    self.taken_by_operator(left, sign.text(), parent)
                }
                _ => Ty::Blank,
            },
            Kind::Index { target, index, .. } if is(index) => {
                let ty = self.value(target);
                self.taken_by_operator(ty, "[]", parent)
            }

            // lists, sets and maps
            Kind::ListLiteral { .. } => self.first_of_wanted(parent, "List"),
            Kind::SetOrMap { .. } => match self.is_map(parent) {
                Some(true) => {
                    let args = self.wanted_items(parent, "Map");
                    self.of_core("Map", args)
                }
                Some(false) => self.first_of_wanted(parent, "Set"),
                None => Ty::Blank,
            },
            Kind::Entry { key, .. } => match self.expected(parent) {
                Ty::Instance(_, &[wanted, _]) if is(key) => wanted,
                Ty::Instance(_, &[_, wanted]) => wanted,
                ty @ Ty::Unknown(_) => ty,
                _ => Ty::Blank,
            },
            Kind::Spread(_) => {
                let wanted = self.expected(parent);
                let literal = parent
                    .ancestors()
                    .find(|node| !matches!(node.kind, Kind::IfElement(_) | Kind::ForElement(_)));
                match (literal.and_then(|literal| self.is_map(literal)), wanted) {
                    (Some(false), Ty::Blank | Ty::Unknown(_)) => wanted,
                    (Some(false), _) => self.of_core("Iterable", &[wanted]),
                    _ => wanted,
                }
            }
            _ => Ty::Blank,
        }
    }

    /// For a field of a record or an argument of a call.
    fn expected_in(&mut self, whole: N<'a>, part: N<'a>) -> Ty<'a> {
        match whole.kind {
            Kind::Record(fields) => {
                let wanted = self.expected(whole);
                let name = match part.kind {
                    Kind::Argument { name, .. } => name.word(),
                    _ => {
                        let mut plain = fields
                            .iter()
                            .filter(|field| !matches!(field.kind, Kind::Argument { .. }));
                        let place = plain.position(|field| *field == part).unwrap_or_default();
                        self.place_name(place + 1)
                    }
                };
                match self.without_future(wanted) {
                    Ty::Record(wanted) => {
                        let same = wanted.iter().find(|field| field.name == name);
                        same.map_or(Ty::Blank, |field| self.type_of(field))
                    }
                    ty @ Ty::Unknown(_) => ty,
                    _ => Ty::Blank,
                }
            }
            Kind::Call { callee: target, .. } | Kind::Annotation { target, .. }
                if target == part =>
            {
                Ty::Blank
            }
            _ => self.argument(whole, part),
        }
    }

    fn expected_of_variable(&mut self, variable: N<'a>) -> Ty<'a> {
        match variable.parent().map(|list| list.kind) {
            Some(
                Kind::Fields(Variables { ty: Some(ty), .. })
                | Kind::Locals(Variables { ty: Some(ty), .. }),
            ) => self.written(ty),
            Some(Kind::Fields(_)) => match self.inherited(variable) {
                Ok(Some(member)) => self.read_of(member),
                Ok(None) => Ty::Blank,
                Err(doubt) => Ty::Unknown(doubt),
            },
            _ => Ty::Blank,
        }
    }

    /// The type that the variable of a loop asks for.
    fn expected_of_items(&mut self, target: N<'a>) -> Ty<'a> {
        match target.kind {
            Kind::Locals(Variables { ty, .. }) => ty.map_or(Ty::Blank, |ty| self.written(ty)),
            Kind::PatternDeclaration { pattern, .. } => self.schema(pattern),
            _ => self.taken_by(target),
        }
    }

    /// The type of a value that can be given to what stands in front of `=`.
    pub(super) fn taken_by(&mut self, target: N<'a>) -> Ty<'a> {
        let look = match target.kind {
            Kind::Name(_) => self.name(target),
            Kind::Member { .. } => self.access(target),
            Kind::Index { target: list, .. } => {
                let ty = self.value(list);
                return match self.operator_of(ty, "[]=", target) {
                    Callee::Known(signature) => match signature.params {
                        [_, value] => self.type_of(value),
                        _ => Ty::Blank,
                    },
                    Callee::Dynamic => Ty::Blank,
                    Callee::Unknown(doubt) => Ty::Unknown(doubt),
                };
            }
            _ => return self.value(target),
        };
        match look {
            super::Look::Found(member) => self.written_to(member),
            look => self.value_of(look, ""),
        }
    }

    fn taken_by_operator(&mut self, ty: Ty<'a>, sign: &'a str, node: N<'a>) -> Ty<'a> {
        if let Some(ty) = self.wanted_by_number(ty, sign, node) {
            return ty;
        }
        match self.operator_of(ty, sign, node) {
            Callee::Known(signature) => match signature.params.first() {
                Some(param) => self.type_of(param),
                None => Ty::Blank,
            },
            Callee::Dynamic => Ty::Blank,
            Callee::Unknown(doubt) => Ty::Unknown(doubt),
        }
    }

    // ---- items of literals

    /// What a literal of this class of `dart:core` should have as type arguments: those that are written, else those that
    /// its place asks for, blank where it does not say it.
    pub(super) fn wanted_items(&mut self, literal: N<'a>, class: &'static str) -> Tys<'a> {
        let type_args: Ns = match literal.kind {
            Kind::ListLiteral { type_args, .. } | Kind::SetOrMap { type_args, .. } => type_args,
            _ => &[],
        };
        if let Some(args) = self.arguments(type_args) {
            return args;
        }
        let Some(class) = self.core(class) else {
            return &[];
        };
        let mut guess = Guess::new(type_params(class));
        let whole = self.this(class);
        let wanted = self.expected(literal);
        self.match_place(whole, wanted, &mut guess);
        self.world.arena.list(&guess.wanted())
    }

    fn first_of_wanted(&mut self, literal: N<'a>, class: &'static str) -> Ty<'a> {
        let wanted = self.wanted_items(literal, class);
        wanted.first().copied().unwrap_or(Ty::Blank)
    }
}

/// The function whose body a statement stands in.
fn function_around<'a>(node: N<'a>) -> Option<N<'a>> {
    node.ancestors().find(|node| {
        matches!(
            node.kind,
            Kind::Function(_) | Kind::Closure(_) | Kind::Constructor(_)
        )
    })
}
