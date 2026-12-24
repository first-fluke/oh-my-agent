//! Expressions.

use super::patterns::Names;
use super::{Context, Parse, Parser};
use crate::syntax::ast::{Case, If, Kind, Literal, N, Ns};
use crate::syntax::token::T;

/// How strongly an operator between two values binds; 0 for all others.
fn strength(sign: T) -> u8 {
    match sign {
        T::QuestionQuestion => 1,
        T::OrOr => 2,
        T::AndAnd => 3,
        T::EqEq | T::BangEq => 4,
        T::Lt | T::Gt | T::LtEq | T::GtEq => 5, // and `is` and `as`
        T::Or => 6,
        T::Caret => 7,
        T::And => 8,
        T::LtLt | T::GtGt | T::GtGtGt => 9,
        T::Plus | T::Minus => 10,
        T::Star | T::Slash | T::Percent | T::TildeSlash => 11,
        _ => 0,
    }
}

fn assigns(sign: T) -> bool {
    matches!(
        sign,
        T::Eq
            | T::PlusEq
            | T::MinusEq
            | T::StarEq
            | T::SlashEq
            | T::PercentEq
            | T::TildeSlashEq
            | T::LtLtEq
            | T::GtGtEq
            | T::GtGtGtEq
            | T::AndEq
            | T::CaretEq
            | T::OrEq
            | T::QuestionQuestionEq
    )
}

/// Can this be the first token of a value?
fn begins_value(token: T) -> bool {
    let is_literal = matches!(
        token,
        T::Number | T::Str | T::StrBegin | T::Hash | T::Null | T::True | T::False
    );
    let is_word = matches!(
        token,
        T::Name | T::This | T::Super | T::New | T::Const | T::Switch | T::Throw
    );
    let opens = matches!(token, T::LParen | T::LBracket | T::LBrace | T::Lt | T::Dot);
    let is_sign = matches!(
        token,
        T::Minus | T::Bang | T::Tilde | T::PlusPlus | T::MinusMinus
    );
    is_literal || is_word || opens || is_sign
}

impl<'a> Parser<'a, '_> {
    /// `(a, b)`: positional and named arguments.
    pub(super) fn arguments(&mut self) -> Parse<Ns<'a>> {
        self.need(T::LParen)?;
        self.inside(|p| p.listed(T::RParen, Self::argument))
    }

    fn argument(&mut self) -> Parse<N<'a>> {
        if !(self.is(T::Name) && self.next() == T::Colon) {
            return self.expression();
        }
        let start = self.start();
        let name = self.name()?;
        self.at += 1;
        let value = self.expression()?;
        Ok(self.node(start, Kind::Argument { name, value }))
    }

    /// The operator here and how many tokens it has: `>` is put together with what touches it.
    pub(super) fn sign(&mut self) -> (T, usize) {
        let first = self.here();
        if first != T::Gt {
            return (first, 1);
        }
        let mut angles = 1;
        while angles < 3
            && self.touches(self.at + angles - 1)
            && self.kind(self.at + angles) == T::Gt
        {
            angles += 1;
        }
        let equal = self.touches(self.at + angles - 1) && self.kind(self.at + angles) == T::Eq;
        let sign = match (angles, equal) {
            (1, false) => T::Gt,
            (1, true) => T::GtEq,
            (2, false) => T::GtGt,
            (2, true) => T::GtGtEq,
            (_, false) => T::GtGtGt,
            (_, true) => T::GtGtGtEq,
        };
        (sign, angles + usize::from(equal))
    }

    pub(super) fn expression(&mut self) -> Parse<N<'a>> {
        self.deeper(|p| p.expression_here(true))
    }

    fn without_cascade(&mut self) -> Parse<N<'a>> {
        self.deeper(|p| p.expression_here(false))
    }

    fn expression_here(&mut self, cascades: bool) -> Parse<N<'a>> {
        let start = self.start();
        if self.eat(T::Throw) {
            let value = self.deeper(|p| p.expression_here(cascades))?;
            return Ok(self.node(start, Kind::Throw(value)));
        }
        if let Some(end) = self.outer_pattern_end()
            && self.kind(end) == T::Eq
        {
            let pattern = self.pattern(Names::Assign)?;
            self.need(T::Eq)?;
            let value = self.deeper(|p| p.expression_here(cascades))?;
            return Ok(self.node(start, Kind::PatternAssignment { pattern, value }));
        }
        let target = self.conditional()?;
        let (sign, tokens) = self.sign();
        if assigns(sign) {
            self.at += tokens;
            let value = self.deeper(|p| p.expression_here(cascades))?;
            return Ok(self.node(
                start,
                Kind::Assignment {
                    sign,
                    target,
                    value,
                },
            ));
        }
        if cascades && matches!(sign, T::DotDot | T::QuestionDotDot) {
            return self.cascade(start, target);
        }
        Ok(target)
    }

    /// `a..b()..c = 1`
    fn cascade(&mut self, start: u32, target: N<'a>) -> Parse<N<'a>> {
        let mut sections = Vec::new();
        while matches!(self.here(), T::DotDot | T::QuestionDotDot) {
            let start = self.start();
            let above = self.node(start, Kind::CascadeTarget);
            self.at += 1;
            let first = if self.eat(T::LBracket) {
                let index = self.inside(Self::expression)?;
                self.need(T::RBracket)?;
                Kind::Index {
                    target: above,
                    index,
                    null_aware: false,
                }
            } else {
                let name = self.name()?;
                Kind::Member {
                    target: above,
                    name,
                    null_aware: false,
                }
            };
            let first = self.node(start, first);
            let mut section = self.selectors(first, start, false)?;
            let (sign, tokens) = self.sign();
            if assigns(sign) {
                self.at += tokens;
                let value = self.without_cascade()?;
                let kind = Kind::Assignment {
                    sign,
                    target: section,
                    value,
                };
                section = self.node(start, kind);
            }
            sections.push(section);
        }
        let sections = self.arena.list(&sections);
        Ok(self.node(start, Kind::Cascade { target, sections }))
    }

    fn conditional(&mut self) -> Parse<N<'a>> {
        let start = self.start();
        let test = self.operand(1)?;
        if !self.eat(T::Question) {
            return Ok(test);
        }
        let then = self.inside(Self::without_cascade)?;
        self.need(T::Colon)?;
        let other = self.without_cascade()?;
        Ok(self.node(start, Kind::Conditional { test, then, other }))
    }

    /// Reads `? a : b` for a try and goes back. The question mark can also belong to a type or to `?[`.
    pub(super) fn is_conditional(&mut self, question: usize) -> bool {
        // Not by its number, which can change when a body is stepped over.
        let place = self.lexer.token(question).start;
        if let Some(&known) = self.conditionals.get(&place) {
            return known;
        }
        let (at, hits, keywords) = (self.at, self.hits.len(), self.keywords.len());
        self.at = question + 1;
        let yes = self.inside(Self::without_cascade).is_ok()
            && self.eat(T::Colon)
            && self.without_cascade().is_ok();
        self.at = at;
        self.hits.truncate(hits);
        self.keywords.truncate(keywords);
        self.conditionals.insert(place, yes);
        yes
    }

    /// Values with operators between them that bind at least as strongly as `weakest`.
    pub(super) fn operand(&mut self, weakest: u8) -> Parse<N<'a>> {
        let start = self.start();
        let mut left = self.unary(false)?;
        loop {
            if weakest <= 5 && self.eat(T::Is) {
                let not = self.eat(T::Bang);
                let ty = self.type_in_expression()?;
                left = self.node(
                    start,
                    Kind::Is {
                        value: left,
                        ty,
                        not,
                    },
                );
                continue;
            }
            if weakest <= 5 && self.eat_word("as") {
                let ty = self.type_in_expression()?;
                left = self.node(start, Kind::As { value: left, ty });
                continue;
            }
            let (sign, tokens) = self.sign();
            let strength = strength(sign);
            if strength == 0 || strength < weakest {
                return Ok(left);
            }
            self.at += tokens;
            let right = self.operand(strength + 1)?;
            left = self.node(start, Kind::Binary { sign, left, right });
        }
    }

    /// Behind `is` and `as`. In `x is T ? a : b` the question mark does not belong to the type.
    fn type_in_expression(&mut self) -> Parse<N<'a>> {
        let Some(end) = self.type_end(self.at) else {
            return self.ty();
        };
        if self.kind(end - 1) != T::Question {
            return self.ty();
        }
        let next = self.kind(end);
        let is_test = match next {
            // The body of a constructor can begin here, or a guard.
            T::LBrace => self.is_conditional(end - 1),
            T::Name if self.is_word(end, "when") => self.is_conditional(end - 1),
            T::Name => !self.is_word(end, "as"),
            _ => begins_value(next),
        };
        self.type_until(if is_test { end - 1 } else { end })
    }

    /// `constant`: in a pattern, where `!` behind a value belongs to the pattern.
    pub(super) fn unary(&mut self, constant: bool) -> Parse<N<'a>> {
        let start = self.start();
        let sign = self.here();
        if matches!(
            sign,
            T::Minus | T::Bang | T::Tilde | T::PlusPlus | T::MinusMinus
        ) {
            self.at += 1;
            let operand = self.deeper(|p| p.unary(constant))?;
            return Ok(self.node(start, Kind::Unary { sign, operand }));
        }
        if self.is_word(self.at, "await") && self.is_awaited() {
            self.keyword();
            let value = self.deeper(|p| p.unary(false))?;
            return Ok(self.node(start, Kind::Await(value)));
        }
        let value = self.primary()?;
        let mut value = self.selectors(value, start, constant)?;
        while matches!(self.here(), T::PlusPlus | T::MinusMinus) {
            let sign = self.here();
            self.at += 1;
            value = self.node(
                start,
                Kind::Postfix {
                    sign,
                    operand: value,
                },
            );
        }
        Ok(value)
    }

    /// Is `await` the operator here? Outside of asynchronous functions it can be a name.
    fn is_awaited(&mut self) -> bool {
        let next = self.next();
        match next {
            T::Name => !self.is_word(self.at + 1, "as"),
            T::Lt => self.type_args_end(self.at + 1, false).is_some(),
            T::Dot | T::Minus | T::Bang | T::PlusPlus | T::MinusMinus => self.context.asynchronous,
            _ => begins_value(next),
        }
    }

    /// Everything that can follow a value: members, calls, indexes.
    fn selectors(&mut self, mut value: N<'a>, start: u32, constant: bool) -> Parse<N<'a>> {
        loop {
            let kind = match self.here() {
                sign @ (T::Dot | T::QuestionDot) => {
                    self.at += 1;
                    let name = self.name_or_new()?;
                    Kind::Member {
                        target: value,
                        name,
                        null_aware: sign == T::QuestionDot,
                    }
                }
                T::Bang if !constant => {
                    self.at += 1;
                    Kind::Postfix {
                        sign: T::Bang,
                        operand: value,
                    }
                }
                T::LParen => Kind::Call {
                    callee: value,
                    type_args: &[],
                    args: self.arguments()?,
                },
                T::Lt => {
                    let Some(end) = self.type_args_end(self.at, false) else {
                        return Ok(value);
                    };
                    // `a < b > c` is a comparison: only these signs can follow type arguments.
                    if !matches!(
                        self.kind(end),
                        T::LParen
                            | T::Dot
                            | T::EqEq
                            | T::BangEq
                            | T::RParen
                            | T::RBracket
                            | T::RBrace
                            | T::Semicolon
                            | T::Colon
                            | T::Comma
                            | T::End
                    ) {
                        return Ok(value);
                    }
                    let type_args = self.type_args()?;
                    if self.is(T::LParen) {
                        Kind::Call {
                            callee: value,
                            type_args,
                            args: self.arguments()?,
                        }
                    } else {
                        Kind::Instantiation {
                            target: value,
                            type_args,
                        }
                    }
                }
                T::LBracket => self.index(value, false)?,
                T::Question if self.next() == T::LBracket && !self.is_conditional(self.at) => {
                    self.at += 1;
                    self.index(value, true)?
                }
                _ => return Ok(value),
            };
            value = self.node(start, kind);
        }
    }

    fn index(&mut self, target: N<'a>, null_aware: bool) -> Parse<Kind<'a>> {
        self.at += 1;
        let index = self.inside(Self::expression)?;
        self.need(T::RBracket)?;
        Ok(Kind::Index {
            target,
            index,
            null_aware,
        })
    }

    // ---- what stands alone

    fn primary(&mut self) -> Parse<N<'a>> {
        let start = self.start();
        let literal = match self.here() {
            T::Name => return self.name(),
            T::Str | T::StrBegin => return self.string(),
            T::New | T::Const => return self.creation(start),
            T::Switch => return self.switch_expression(start),
            T::Hash => return self.symbol(start),
            T::LBracket | T::LBrace => return self.collection(start),
            T::LParen | T::Lt => {
                if self.is_closure() {
                    return self.closure(start);
                }
                if self.is(T::LParen) {
                    return self.parenthesized(start);
                }
                return self.collection(start);
            }
            T::Dot => {
                self.at += 1;
                let name = self.name_or_new()?;
                return Ok(self.node(start, Kind::Shorthand { name }));
            }
            T::Throw => return self.expression(),
            T::This => Kind::This,
            T::Super => Kind::Super,
            T::Null => Kind::Literal(Literal::Null),
            T::True | T::False => Kind::Literal(Literal::Bool),
            T::Number => {
                let text = self.text_of(self.at).as_bytes();
                let hexadecimal = matches!(text, [b'0', b'x' | b'X', ..]);
                let whole = hexadecimal || !text.iter().any(|c| matches!(c, b'.' | b'e' | b'E'));
                Kind::Literal(if whole { Literal::Int } else { Literal::Double })
            }
            _ => return self.fail("an expression"),
        };
        self.at += 1;
        Ok(self.node(start, literal))
    }

    /// `new A()`, `const A()`, `const []`, `const (1, 2)`, `const .a()`.
    fn creation(&mut self, start: u32) -> Parse<N<'a>> {
        let constant = self.is(T::Const);
        self.at += 1;
        if constant {
            match self.here() {
                T::LBracket | T::LBrace | T::Lt => return self.collection(start),
                T::LParen | T::Dot => return self.primary(),
                _ => {}
            }
        }
        let ty = self.named_type(true)?;
        let args = self.arguments()?;
        Ok(self.node(start, Kind::New { ty, args }))
    }

    /// `#a.b` or `#+`
    fn symbol(&mut self, start: u32) -> Parse<N<'a>> {
        self.at += 1;
        let mut names = Vec::new();
        if self.is(T::Name) || self.here().is_reserved() {
            names.push(self.word());
            while self.eat(T::Dot) {
                names.push(self.name()?);
            }
        } else {
            self.operator();
        }
        let names = self.arena.list(&names);
        Ok(self.node(start, Kind::Symbol(names)))
    }

    /// One or several strings in a row, with the expressions in them.
    fn string(&mut self) -> Parse<N<'a>> {
        let start = self.start();
        let mut parts = Vec::new();
        loop {
            match self.here() {
                T::Str | T::StrBegin | T::StrMiddle | T::StrEnd => self.at += 1,
                T::Interpolation => {
                    self.at += 1;
                    parts.push(self.inside(Self::expression)?);
                    self.need(T::RBrace)?;
                }
                // Names stand between the pieces of a string without a sign in front of them.
                T::Name | T::This if self.kind(self.at - 1).goes_on() => {
                    parts.push(self.primary()?);
                }
                _ => break,
            }
        }
        let parts = self.arena.list(&parts);
        let text = self.node(start, Kind::Text(parts));
        if self.need.asks_between(start, text.end) {
            self.texts.push(text);
        }
        Ok(text)
    }

    fn is_closure(&mut self) -> bool {
        if self.context.no_closure && self.is(T::LParen) {
            return false;
        }
        let open = self.type_args_end(self.at, true).unwrap_or(self.at);
        if self.kind(open) != T::LParen {
            return false;
        }
        let Some(close) = self.mate(open) else {
            return false;
        };
        match self.kind(close + 1) {
            T::Arrow | T::LBrace => true,
            T::Name if self.is_one_of(close + 1, &["async", "sync"]) => {
                matches!(self.kind(close + 2), T::Arrow | T::LBrace | T::Star)
            }
            _ => false,
        }
    }

    /// `(a)`, or a record like `(a, b: 1)`.
    pub(super) fn parenthesized(&mut self, start: u32) -> Parse<N<'a>> {
        self.at += 1;
        let mut commas = false;
        let mut list = Vec::new();
        self.inside(|p| {
            while !p.is(T::RParen) {
                list.push(p.argument()?);
                if !p.eat(T::Comma) {
                    break;
                }
                commas = true;
            }
            p.need(T::RParen)
        })?;
        if let [one] = list[..]
            && !commas
            && !matches!(one.kind, Kind::Argument { .. })
        {
            return Ok(one);
        }
        let list = self.arena.list(&list);
        Ok(self.node(start, Kind::Record(list)))
    }

    /// `<int>[…]` or `{…}`
    fn collection(&mut self, start: u32) -> Parse<N<'a>> {
        let type_args = if self.is(T::Lt) {
            self.type_args()?
        } else {
            &[]
        };
        if self.eat(T::LBracket) {
            let items = self.inside(|p| p.listed(T::RBracket, Self::element))?;
            return Ok(self.node(start, Kind::ListLiteral { type_args, items }));
        }
        self.need(T::LBrace)?;
        let items = self.inside(|p| p.listed(T::RBrace, Self::element))?;
        Ok(self.node(start, Kind::SetOrMap { type_args, items }))
    }

    /// An element of a list, set or map.
    pub(super) fn element(&mut self) -> Parse<N<'a>> {
        self.deeper(Self::element_here)
    }

    fn element_here(&mut self) -> Parse<N<'a>> {
        let start = self.start();
        if self.eat(T::Dots) || self.eat(T::DotsQuestion) {
            let value = self.expression()?;
            return Ok(self.node(start, Kind::Spread(value)));
        }
        if self.is(T::For) || self.is_word(self.at, "await") && self.next() == T::For {
            return self.for_loop(start, true);
        }
        if self.eat(T::If) {
            let (subject, pattern, guard) = self.condition()?;
            let then = self.element()?;
            let other = if self.eat(T::Else) {
                Some(self.element()?)
            } else {
                None
            };
            let node = self.arena.alloc(If {
                subject,
                pattern,
                guard,
                then,
                other,
            });
            return Ok(self.node(start, Kind::IfElement(node)));
        }
        let key = self.element_value()?;
        if !self.eat(T::Colon) {
            return Ok(key);
        }
        let value = self.element_value()?;
        Ok(self.node(start, Kind::Entry { key, value }))
    }

    /// `a` or `?a`
    fn element_value(&mut self) -> Parse<N<'a>> {
        let start = self.start();
        if !self.eat(T::Question) {
            return self.expression();
        }
        let value = self.expression()?;
        Ok(self.node(start, Kind::NullElement(value)))
    }

    fn switch_expression(&mut self, start: u32) -> Parse<N<'a>> {
        self.at += 1;
        self.need(T::LParen)?;
        let subject = self.inside(Self::expression)?;
        self.need(T::RParen)?;
        self.need(T::LBrace)?;
        let cases = self.inside(|p| p.listed(T::RBrace, Self::switch_value))?;
        Ok(self.node(start, Kind::SwitchExpression { subject, cases }))
    }

    /// `pattern when guard => value`
    fn switch_value(&mut self) -> Parse<N<'a>> {
        let start = self.start();
        let pattern = Some(self.pattern(Names::Compare)?);
        let mut guard = None;
        if self.eat_word("when") {
            let context = Context {
                no_closure: true,
                ..self.context
            };
            guard = Some(self.within(context, Self::expression)?);
        }
        self.need(T::Arrow)?;
        let value = self.expression()?;
        let case = self.arena.alloc(Case {
            labels: &[],
            pattern,
            guard,
            body: self.arena.list(&[value]),
        });
        Ok(self.node(start, Kind::Case(case)))
    }
}
