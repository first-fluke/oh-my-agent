//! Types of the values that patterns look at.

use super::classes::Look;
use super::guess::Guess;
use super::written::{record_field, type_params};
use super::{Param, ParamType, Ty, Types, unknown};
use crate::syntax::ast::{ForHeader, Kind, N, Ns};
use crate::syntax::token::T;

impl<'a> Types<'_, 'a> {
    /// The type of the value that a pattern looks at.
    pub(super) fn matched(&mut self, pattern: N<'a>) -> Ty<'a> {
        let Some(parent) = pattern.parent() else {
            return unknown("nothing gives this pattern a value", "");
        };
        match parent.kind {
            Kind::PatternDeclaration {
                value: Some(value), ..
            }
            | Kind::PatternAssignment { value, .. } => self.value(value),
            Kind::PatternDeclaration { .. } => match parent.parent().map(|parent| parent.kind) {
                Some(Kind::For(each) | Kind::ForElement(each)) => match each.header {
                    ForHeader::Each { of, .. } => self.item_of(of, each.stream),
                    ForHeader::Steps { .. } => Ty::Dynamic,
                },
                _ => Ty::Dynamic,
            },
            Kind::If(test) | Kind::IfElement(test) => self.value(test.subject),
            Kind::Case(_) => match parent.parent().map(|parent| parent.kind) {
                Some(Kind::Switch { subject, .. } | Kind::SwitchExpression { subject, .. }) => {
                    self.value(subject)
                }
                _ => unknown("nothing gives this pattern a value", ""),
            },
            Kind::LogicalPattern { sign, left, right } => {
                let whole = self.matched(parent);
                // `Data() && final d`
                if sign == T::AndAnd
                    && right == pattern
                    && let Some(narrow) = self.asked_by(left)
                    && self.subtype(narrow, whole) != Some(false)
                {
                    return narrow;
                }
                whole
            }
            Kind::NullPattern(_) => self.matched(parent),
            Kind::CastPattern { ty, .. } => self.written(ty),
            Kind::FieldPattern { .. } => {
                let look = self.pattern_field(parent);
                self.value_of(look, field_name(parent))
            }
            Kind::ListPattern { type_args, .. } => {
                if let Some(&[item]) = self.arguments(type_args) {
                    return item;
                }
                let list = self.matched(parent);
                self.inner(list, "Iterable")
            }
            Kind::Entry { key, .. } => {
                let Some(map) = parent.parent() else {
                    return Ty::Dynamic;
                };
                if let Kind::MapPattern { type_args, .. } = map.kind
                    && let Some(&[_, value]) = self.arguments(type_args)
                {
                    return value;
                }
                let ty = self.matched(map);
                match (self.seen_as_core(ty, "Map").args(), ty) {
                    (Some(&[own, value]), _) => {
                        if key == pattern {
                            own
                        } else {
                            value
                        }
                    }
                    (_, Ty::Unknown(doubt)) => Ty::Unknown(doubt),
                    _ => Ty::Dynamic,
                }
            }
            Kind::RestPattern(_) => match parent.parent() {
                Some(list) => {
                    let ty = self.matched(parent);
                    if matches!(list.kind, Kind::ListPattern { .. }) {
                        self.of_core("List", &[ty])
                    } else {
                        ty
                    }
                }
                None => Ty::Dynamic,
            },
            _ => unknown("nothing gives this pattern a value", ""),
        }
    }

    /// What the name of a field in a pattern means: `Foo(name: …)` reads a member of the object, `(name: …)` a field of
    /// the record.
    pub fn pattern_field(&mut self, field: N<'a>) -> Look<'a> {
        let name = field_name(field);
        let Some(whole) = field.parent() else {
            return Look::Nobody;
        };
        match whole.kind {
            Kind::ObjectPattern { ty, .. } => {
                let ty = self.object(whole, ty);
                self.look(ty, name, false, field)
            }
            Kind::RecordPattern(fields) => {
                let ty = self.matched(whole);
                let name = if name.is_empty() {
                    let mut plain = fields.iter().filter(|field| field_name(field).is_empty());
                    let place = plain.position(|one| *one == field).unwrap_or_default();
                    self.place_name(place + 1)
                } else {
                    name
                };
                match self.resolved(ty) {
                    Ty::Record(types) => match types.iter().find(|field| field.name == name) {
                        Some(field) => Look::Implied(self.type_of(field)),
                        None => Look::Nobody,
                    },
                    Ty::Unknown(doubt) => Look::Unknown(doubt),
                    _ => Look::Implied(Ty::Dynamic),
                }
            }
            _ => Look::Nobody,
        }
    }

    /// The type of `Foo(…)` in a pattern. Type arguments that nobody wrote follow from the value: `Data(:final value)`
    /// for an `Async<int>` is a `Data<int>`.
    fn object(&mut self, pattern: N<'a>, ty: N<'a>) -> Ty<'a> {
        let usual = self.written(ty);
        let (Ty::Instance(class, args), Kind::NamedType { args: [], .. }) = (usual, ty.kind) else {
            return usual;
        };
        if args.is_empty() {
            return usual;
        }
        let whole = self.this(class);
        let value = self.matched(pattern);
        let value = self.resolved(value);
        if let Ty::Unknown(doubt) = value {
            let args = vec![Ty::Unknown(doubt); args.len()];
            return Ty::Instance(class, self.world.arena.list(&args));
        }
        let mut guess = Guess::new(type_params(class));
        self.match_place(whole, value, &mut guess);
        self.match_argument(whole, value, &mut guess);
        let args = self.or_usual(&guess, args);
        Ty::Instance(class, args)
    }

    /// The type that a value has when a pattern fits, as far as the pattern asks for one.
    pub(super) fn asked_by(&mut self, pattern: N<'a>) -> Option<Ty<'a>> {
        match pattern.kind {
            Kind::ObjectPattern { ty, .. } => Some(self.object(pattern, ty)),
            Kind::VariablePattern { ty: Some(ty), .. } | Kind::CastPattern { ty, .. } => {
                Some(self.written(ty))
            }
            Kind::LogicalPattern { sign, left, right } => {
                match (self.asked_by(left), self.asked_by(right)) {
                    (left, right) if sign == T::AndAnd => right.or(left),
                    (Some(left), Some(right)) => Some(self.lub(left, right)),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// The type that a pattern asks for that has to fit, as in `final (int a, b) = value;`
    pub(super) fn schema(&mut self, pattern: N<'a>) -> Ty<'a> {
        match pattern.kind {
            Kind::VariablePattern { ty: Some(ty), .. } => self.written(ty),
            Kind::VariablePattern {
                name,
                assigns: true,
                ..
            } => self.taken_by(name),
            Kind::ObjectPattern { ty, .. } => self.written(ty),
            Kind::NullPattern(inner) => self.schema(inner),
            Kind::RecordPattern(fields) => {
                let mut place = 0;
                let mut types: Vec<Param> = Vec::new();
                for field in fields {
                    let Kind::FieldPattern { pattern, .. } = field.kind else {
                        continue;
                    };
                    let ty = ParamType::Known(self.schema(pattern));
                    let name = field_name(field);
                    types.push(if name.is_empty() {
                        place += 1;
                        record_field(self.place_name(place), false, ty)
                    } else {
                        record_field(name, true, ty)
                    });
                }
                Ty::Record(self.world.arena.row(types.into_iter()))
            }
            Kind::ListPattern { type_args, items } => {
                let item = match self.arguments(type_args) {
                    Some(&[item]) => item,
                    _ => self.first_schema(items),
                };
                self.of_core("List", &[item])
            }
            _ => Ty::Blank,
        }
    }

    fn first_schema(&mut self, patterns: Ns<'a>) -> Ty<'a> {
        for pattern in patterns {
            match self.schema(pattern) {
                Ty::Blank => {}
                ty => return ty,
            }
        }
        Ty::Blank
    }
}

/// The name of a field in a pattern. Of `:final x` it is the name of the variable.
pub(super) fn field_name<'a>(field: N<'a>) -> &'a str {
    let Kind::FieldPattern {
        name,
        from_pattern,
        pattern,
    } = field.kind
    else {
        return "";
    };
    if let Some(name) = name {
        return name.word();
    }
    let mut inner = from_pattern.then_some(pattern);
    while let Some(node) = inner {
        inner = match node.kind {
            Kind::NullPattern(next) | Kind::CastPattern { pattern: next, .. } => Some(next),
            Kind::VariablePattern { name, .. } => return name.word(),
            _ => None,
        };
    }
    ""
}
