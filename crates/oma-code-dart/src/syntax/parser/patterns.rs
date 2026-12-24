//! Patterns, as in `case Point(:final x) when x > 0` and `var (a, b) = c`.

use super::{Parse, Parser};
use crate::syntax::ast::{Kind, N, Ns};
use crate::syntax::token::T;

/// What a name alone does in a pattern.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Names {
    /// `case a`: it is a constant.
    Compare,
    /// `var (a, b) = …`
    Declare,
    /// `(a, b) = …`
    Assign,
}

impl<'a> Parser<'a, '_> {
    /// The token behind `(…)`, `[…]`, `{…}` or `Type(…)`. With `=` behind it, that is a pattern.
    pub(super) fn outer_pattern_end(&mut self) -> Option<usize> {
        let open = match self.here() {
            T::LParen | T::LBracket | T::LBrace => self.at,
            T::Name => {
                let end = self.type_end(self.at)?;
                (self.kind(end) == T::LParen).then_some(end)?
            }
            T::Lt => {
                let end = self.type_args_end(self.at, false)?;
                matches!(self.kind(end), T::LBracket | T::LBrace).then_some(end)?
            }
            _ => return None,
        };
        Some(self.mate(open)? + 1)
    }

    pub(super) fn pattern(&mut self, names: Names) -> Parse<N<'a>> {
        self.deeper(|p| p.logical_pattern(names, T::OrOr))
    }

    fn logical_pattern(&mut self, names: Names, sign: T) -> Parse<N<'a>> {
        let start = self.start();
        let next = |p: &mut Self| match sign {
            T::OrOr => p.logical_pattern(names, T::AndAnd),
            _ => p.pattern_with_suffixes(names),
        };
        let mut left = next(self)?;
        while self.eat(sign) {
            let right = next(self)?;
            left = self.node(start, Kind::LogicalPattern { sign, left, right });
        }
        Ok(left)
    }

    fn pattern_with_suffixes(&mut self, names: Names) -> Parse<N<'a>> {
        let start = self.start();
        if self.is_relational() {
            self.at += self.sign().1;
            let value = self.operand(6)?;
            return Ok(self.node(start, Kind::RelationalPattern(value)));
        }
        let mut pattern = self.plain_pattern(names)?;
        loop {
            if self.eat_word("as") {
                let ty = self.ty()?;
                pattern = self.node(start, Kind::CastPattern { pattern, ty });
            } else if self.eat(T::Question) || self.eat(T::Bang) {
                pattern = self.node(start, Kind::NullPattern(pattern));
            } else {
                return Ok(pattern);
            }
        }
    }

    /// `< 1`, and not the type arguments of `<int>[]`.
    fn is_relational(&mut self) -> bool {
        match self.here() {
            T::EqEq | T::BangEq | T::LtEq | T::Gt => true,
            T::Lt => match self.type_args_end(self.at, false) {
                Some(end) => !matches!(self.kind(end), T::LBracket | T::LBrace),
                None => true,
            },
            _ => false,
        }
    }

    fn plain_pattern(&mut self, names: Names) -> Parse<N<'a>> {
        let start = self.start();
        if self.eat(T::Var) || self.eat(T::Final) {
            let ty = if self.is_type_before_name(self.at) {
                Some(self.ty()?)
            } else {
                None
            };
            return self.variable_pattern(start, ty, false);
        }
        if matches!(self.here(), T::Name | T::LParen | T::Void) && self.is_type_before_name(self.at)
        {
            let ty = self.ty()?;
            return self.variable_pattern(start, Some(ty), false);
        }
        match self.here() {
            T::LParen => return self.record_pattern(start, names),
            T::LBracket | T::LBrace | T::Lt => return self.collection_pattern(start, names),
            T::Name => {
                if let Some(end) = self.type_end(self.at)
                    && self.kind(end) == T::LParen
                {
                    let ty = self.ty()?;
                    self.at += 1;
                    let fields = self.listed(T::RParen, |p| p.pattern_field(names))?;
                    return Ok(self.node(start, Kind::ObjectPattern { ty, fields }));
                }
                let alone = self.next() != T::Dot;
                if alone && (names != Names::Compare || self.is_word(self.at, "_")) {
                    return self.variable_pattern(start, None, names == Names::Assign);
                }
            }
            _ => {}
        }
        let value = if self.is(T::Const) && self.next() == T::LParen {
            self.at += 1;
            let start = self.start();
            self.parenthesized(start)?
        } else {
            self.unary(true)?
        };
        Ok(self.node(start, Kind::ConstantPattern(value)))
    }

    fn variable_pattern(&mut self, start: u32, ty: Option<N<'a>>, assigns: bool) -> Parse<N<'a>> {
        let name = self.name()?;
        Ok(self.node(start, Kind::VariablePattern { ty, name, assigns }))
    }

    /// Everything up to the closing bracket, with commas between.
    pub(super) fn listed(
        &mut self,
        close: T,
        mut one: impl FnMut(&mut Self) -> Parse<N<'a>>,
    ) -> Parse<Ns<'a>> {
        let mut list = Vec::new();
        while !self.is(close) {
            list.push(one(self)?);
            if !self.eat(T::Comma) {
                break;
            }
        }
        self.need(close)?;
        Ok(self.arena.list(&list))
    }

    /// `(a, b: c)`, or only a pattern in parentheses.
    fn record_pattern(&mut self, start: u32, names: Names) -> Parse<N<'a>> {
        self.at += 1;
        let mut commas = false;
        let mut fields = Vec::new();
        while !self.is(T::RParen) {
            fields.push(self.pattern_field(names)?);
            if !self.eat(T::Comma) {
                break;
            }
            commas = true;
        }
        self.need(T::RParen)?;
        if let [one] = fields[..]
            && let Kind::FieldPattern {
                name: None,
                from_pattern: false,
                pattern,
            } = one.kind
            && !commas
        {
            return Ok(pattern);
        }
        let fields = self.arena.list(&fields);
        Ok(self.node(start, Kind::RecordPattern(fields)))
    }

    /// `name: pattern`, `:pattern` or only a pattern.
    fn pattern_field(&mut self, names: Names) -> Parse<N<'a>> {
        let start = self.start();
        let from_pattern = self.eat(T::Colon);
        let mut name = None;
        if !from_pattern && self.is(T::Name) && self.next() == T::Colon {
            name = Some(self.name()?);
            self.at += 1;
        }
        let pattern = self.pattern(names)?;
        Ok(self.node(
            start,
            Kind::FieldPattern {
                name,
                from_pattern,
                pattern,
            },
        ))
    }

    fn collection_pattern(&mut self, start: u32, names: Names) -> Parse<N<'a>> {
        let type_args = if self.is(T::Lt) {
            self.type_args()?
        } else {
            &[]
        };
        if self.eat(T::LBracket) {
            let items = self.listed(T::RBracket, |p| p.pattern_or_rest(names))?;
            return Ok(self.node(start, Kind::ListPattern { type_args, items }));
        }
        self.need(T::LBrace)?;
        let entries = self.listed(T::RBrace, |p| {
            if p.is(T::Dots) {
                return p.pattern_or_rest(names);
            }
            let start = p.start();
            let key = p.inside(Self::expression)?;
            p.need(T::Colon)?;
            let value = p.pattern(names)?;
            Ok(p.node(start, Kind::Entry { key, value }))
        })?;
        Ok(self.node(start, Kind::MapPattern { type_args, entries }))
    }

    /// A pattern, or `...` with or without one.
    fn pattern_or_rest(&mut self, names: Names) -> Parse<N<'a>> {
        let start = self.start();
        if !self.eat(T::Dots) {
            return self.pattern(names);
        }
        let rest = if matches!(self.here(), T::RBracket | T::Comma | T::RBrace) {
            None
        } else {
            Some(self.pattern(names)?)
        };
        Ok(self.node(start, Kind::RestPattern(rest)))
    }
}
