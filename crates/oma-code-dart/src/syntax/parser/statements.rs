//! Statements and what they declare.

use super::patterns::Names;
use super::{Parse, Parser};
use crate::syntax::ast::{
    Body, Case, Flags, For, ForHeader, Function, If, Kind, N, Ns, Parameter, Variables,
};
use crate::syntax::token::T;

/// What a block can declare.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Local {
    Variable,
    Function,
}

impl<'a> Parser<'a, '_> {
    pub(super) fn block(&mut self) -> Parse<N<'a>> {
        let start = self.start();
        self.need(T::LBrace)?;
        let mut list = Vec::new();
        while !self.is(T::RBrace) {
            list.push(self.statement()?);
        }
        self.at += 1;
        let list = self.arena.list(&list);
        Ok(self.node(start, Kind::Block(list)))
    }

    /// Does a local variable or function begin here?
    fn local_ahead(&mut self) -> Option<Local> {
        if let Some(end) = self.type_end(self.at)
            && self.kind(end) == T::Name
        {
            let next = self.kind(end + 1);
            // `a ? b = c : d = e;` begins like the declaration of a nullable variable.
            let is_test =
                next == T::Eq && self.kind(end - 1) == T::Question && self.is_conditional(end - 1);
            if is_test {
                return None;
            }
            if matches!(next, T::Eq | T::Semicolon | T::Comma | T::In) {
                return Some(Local::Variable);
            }
            if self.is_function_head(end) {
                return Some(Local::Function);
            }
        }
        self.is_function_head(self.at).then_some(Local::Function)
    }

    /// `name(…) {`, also with type parameters and with `async` in front of the body.
    fn is_function_head(&mut self, number: usize) -> bool {
        if self.kind(number) != T::Name {
            return false;
        }
        let open = self.type_args_end(number + 1, true).unwrap_or(number + 1);
        if self.kind(open) != T::LParen {
            return false;
        }
        match self.mate(open) {
            Some(close) => self.begins_body(close + 1),
            None => false,
        }
    }

    pub(super) fn begins_body(&mut self, number: usize) -> bool {
        matches!(self.kind(number), T::LBrace | T::Arrow)
            || self.is_one_of(number, &["async", "sync"])
    }

    pub(super) fn statement(&mut self) -> Parse<N<'a>> {
        self.deeper(Self::statement_here)
    }

    fn statement_here(&mut self) -> Parse<N<'a>> {
        let start = self.start();
        let meta = self.metadata()?;
        if !meta.is_empty() {
            return match self.local_ahead() {
                Some(Local::Function) => self.local_function(start, meta),
                _ => self.local_variables(start, meta, false),
            };
        }
        match self.here() {
            T::LBrace => return self.block(),
            T::Semicolon => {
                self.at += 1;
                return Ok(self.node(start, Kind::Empty));
            }
            T::If => return self.if_statement(start),
            T::For => return self.for_loop(start, false),
            T::While => {
                self.at += 1;
                let test = self.in_parentheses()?;
                let body = self.statement()?;
                return Ok(self.node(start, Kind::While { test, body }));
            }
            T::Do => {
                self.at += 1;
                let body = self.statement()?;
                self.need(T::While)?;
                let test = self.in_parentheses()?;
                self.need(T::Semicolon)?;
                return Ok(self.node(start, Kind::Do { body, test }));
            }
            T::Switch if !self.is_switch_expression() => return self.switch_statement(start),
            T::Try => return self.try_statement(start),
            T::Return => {
                self.at += 1;
                let value = if self.is(T::Semicolon) {
                    None
                } else {
                    Some(self.expression()?)
                };
                self.need(T::Semicolon)?;
                return Ok(self.node(start, Kind::Return(value)));
            }
            T::Break | T::Continue | T::Rethrow => {
                self.at += 1;
                let label = if self.is(T::Name) {
                    Some(self.name()?)
                } else {
                    None
                };
                self.need(T::Semicolon)?;
                return Ok(self.node(start, Kind::Jump { label }));
            }
            T::Assert => {
                let node = self.assertion()?;
                self.need(T::Semicolon)?;
                return Ok(node);
            }
            T::Var | T::Final => return self.local_variables(start, &[], false),
            T::Const => {
                let named = self.next() == T::Name && self.kind(self.at + 2) == T::Eq;
                let typed = match self.type_end(self.at + 1) {
                    Some(end) => self.kind(end) == T::Name,
                    None => false,
                };
                if named || typed {
                    return self.local_variables(start, &[], false);
                }
            }
            T::Name => {
                if let Some(node) = self.statement_with_word(start)? {
                    return Ok(node);
                }
            }
            _ => {}
        }
        if matches!(self.here(), T::Name | T::LParen | T::Void) {
            match self.local_ahead() {
                Some(Local::Variable) => return self.local_variables(start, &[], false),
                Some(Local::Function) => return self.local_function(start, &[]),
                None => {}
            }
        }
        let value = self.expression()?;
        self.need(T::Semicolon)?;
        Ok(self.node(start, Kind::Expression(value)))
    }

    /// `await for`, `late`, `yield` and labels: words that are not reserved.
    fn statement_with_word(&mut self, start: u32) -> Parse<Option<N<'a>>> {
        let next = self.next();
        let word = self.text_of(self.at);
        if word == "await" && next == T::For {
            return Ok(Some(self.for_loop(start, false)?));
        }
        if word == "late" && self.is_late() {
            return Ok(Some(self.local_variables(start, &[], false)?));
        }
        // In a generator it is always the statement; elsewhere it can be a name.
        let yields = !matches!(next, T::Eq | T::Dot | T::Semicolon)
            && (self.context.generator || !matches!(next, T::LParen | T::LBracket));
        if word == "yield" && yields {
            self.keyword();
            let all = self.eat(T::Star);
            let value = self.expression()?;
            self.need(T::Semicolon)?;
            return Ok(Some(self.node(start, Kind::Yield { value, all })));
        }
        if next == T::Colon {
            let label = self.name()?;
            self.at += 1;
            let statement = self.statement()?;
            return Ok(Some(self.node(start, Kind::Labeled { label, statement })));
        }
        Ok(None)
    }

    /// Is `late` a modifier here and not a name?
    fn is_late(&mut self) -> bool {
        if !self.is_word(self.at, "late") {
            return false;
        }
        match self.next() {
            T::Name | T::Final | T::Var | T::Void => true,
            T::LParen => self.is_type_before_name(self.at + 1),
            _ => false,
        }
    }

    fn in_parentheses(&mut self) -> Parse<N<'a>> {
        self.need(T::LParen)?;
        let value = self.expression()?;
        self.need(T::RParen)?;
        Ok(value)
    }

    /// `assert(…)`, without the semicolon.
    pub(super) fn assertion(&mut self) -> Parse<N<'a>> {
        let start = self.start();
        self.at += 1;
        let args = self.arguments()?;
        Ok(self.node(start, Kind::Assert(args)))
    }

    /// `late final int a = 1, b;` or `var (a, b) = c;`. In the head of a loop it ends in front of `in` or `;`.
    fn local_variables(&mut self, start: u32, meta: Ns<'a>, in_head: bool) -> Parse<N<'a>> {
        let mut flags = Flags::NONE;
        loop {
            match self.here() {
                T::Final => flags |= Flags::FINAL,
                T::Var => flags |= Flags::VAR,
                T::Const => flags |= Flags::CONST,
                _ if self.is_late() => flags |= Flags::LATE,
                _ => break,
            }
            self.keyword();
        }
        if (flags.has(Flags::FINAL) || flags.has(Flags::VAR))
            && let Some(end) = self.outer_pattern_end()
            && matches!(self.kind(end), T::Eq | T::In)
        {
            let pattern = self.pattern(Names::Declare)?;
            if in_head && self.is(T::In) {
                let value = None;
                return Ok(self.node(start, Kind::PatternDeclaration { pattern, value }));
            }
            self.need(T::Eq)?;
            let value = Some(self.expression()?);
            if !in_head {
                self.need(T::Semicolon)?;
            }
            return Ok(self.node(start, Kind::PatternDeclaration { pattern, value }));
        }
        let has_name =
            self.is(T::Name) && matches!(self.next(), T::Eq | T::Semicolon | T::Comma | T::In);
        let ty = if has_name { None } else { Some(self.ty()?) };
        if has_name && flags == Flags::NONE {
            return self.fail("a declaration");
        }
        let mut list = Vec::new();
        loop {
            let name = self.name()?;
            list.push(self.variable(name, flags)?);
            if in_head && self.is(T::In) || !self.eat(T::Comma) {
                break;
            }
        }
        if !in_head {
            self.need(T::Semicolon)?;
        }
        let list = self.arena.list(&list);
        let variables = self.arena.alloc(Variables {
            flags,
            ty,
            list,
            meta,
        });
        Ok(self.node(start, Kind::Locals(variables)))
    }

    fn local_function(&mut self, start: u32, meta: Ns<'a>) -> Parse<N<'a>> {
        let returns = if self.is_function_head(self.at) && !self.function_type_ahead() {
            None
        } else {
            Some(self.ty()?)
        };
        let name = self.name()?;
        let type_params = self.maybe_type_params()?;
        let params = self.parameters(false)?;
        let mut flags = Flags::NONE;
        let body = self.body(&mut flags, false)?;
        let function = Function {
            name: Some(name),
            word: name.word(),
            flags,
            returns,
            type_params,
            params,
            body,
            meta,
        };
        Ok(self.function(start, function))
    }

    // ---- if, for, switch, try

    /// `(subject)` or `(subject case pattern when guard)`.
    pub(super) fn condition(&mut self) -> Parse<(N<'a>, Option<N<'a>>, Option<N<'a>>)> {
        self.need(T::LParen)?;
        let subject = self.expression()?;
        let mut pattern = None;
        let mut guard = None;
        if self.eat(T::Case) {
            pattern = Some(self.pattern(Names::Compare)?);
            guard = self.guard()?;
        }
        self.need(T::RParen)?;
        Ok((subject, pattern, guard))
    }

    fn guard(&mut self) -> Parse<Option<N<'a>>> {
        if self.eat_word("when") {
            Ok(Some(self.expression()?))
        } else {
            Ok(None)
        }
    }

    fn if_statement(&mut self, start: u32) -> Parse<N<'a>> {
        self.at += 1;
        let (subject, pattern, guard) = self.condition()?;
        let then = self.statement()?;
        let other = if self.eat(T::Else) {
            Some(self.statement()?)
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
        Ok(self.node(start, Kind::If(node)))
    }

    /// `element`: in a collection, where the body is an element and not a statement.
    pub(super) fn for_loop(&mut self, start: u32, element: bool) -> Parse<N<'a>> {
        let stream = self.eat_word("await");
        self.need(T::For)?;
        self.need(T::LParen)?;
        let header = self.for_header()?;
        self.need(T::RParen)?;
        let body = if element {
            self.element()?
        } else {
            self.statement()?
        };
        let node = self.arena.alloc(For {
            stream,
            header,
            body,
        });
        let kind = if element { Kind::ForElement } else { Kind::For };
        Ok(self.node(start, kind(node)))
    }

    fn for_header(&mut self) -> Parse<ForHeader<'a>> {
        let start = self.start();
        let meta = self.metadata()?;
        let declares = !meta.is_empty()
            || matches!(self.here(), T::Var | T::Final | T::Const)
            || self.is_late()
            || self.local_ahead() == Some(Local::Variable);
        let first = if declares {
            Some(self.local_variables(start, meta, true)?)
        } else if self.is(T::Name) && self.next() == T::In {
            Some(self.name()?)
        } else if self.is(T::Semicolon) {
            None
        } else {
            let value = self.expression()?;
            Some(self.node(start, Kind::Expression(value)))
        };
        if let Some(target) = first
            && self.eat(T::In)
        {
            let of = self.expression()?;
            return Ok(ForHeader::Each { target, of });
        }
        self.need(T::Semicolon)?;
        let test = if self.is(T::Semicolon) {
            None
        } else {
            Some(self.expression()?)
        };
        self.need(T::Semicolon)?;
        let step = if self.is(T::RParen) {
            &[]
        } else {
            self.separated(Self::expression)?
        };
        Ok(ForHeader::Steps { first, test, step })
    }

    /// A statement has `case` or `default` first, an expression has a pattern.
    fn is_switch_expression(&mut self) -> bool {
        let Some(close) = self.mate(self.at + 1) else {
            return false;
        };
        if self.kind(close + 1) != T::LBrace {
            return false;
        }
        let mut at = close + 2;
        while self.is_label(at) {
            at += 2;
        }
        !matches!(self.kind(at), T::Case | T::Default | T::RBrace)
    }

    fn is_label(&mut self, number: usize) -> bool {
        self.kind(number) == T::Name && self.kind(number + 1) == T::Colon
    }

    fn switch_statement(&mut self, start: u32) -> Parse<N<'a>> {
        self.at += 1;
        let subject = self.in_parentheses()?;
        self.need(T::LBrace)?;
        let mut cases = Vec::new();
        while !self.is(T::RBrace) {
            cases.push(self.switch_case()?);
        }
        self.at += 1;
        let cases = self.arena.list(&cases);
        Ok(self.node(start, Kind::Switch { subject, cases }))
    }

    fn switch_case(&mut self) -> Parse<N<'a>> {
        let start = self.start();
        let mut labels = Vec::new();
        while self.is_label(self.at) {
            labels.push(self.name()?);
            self.at += 1;
        }
        let mut pattern = None;
        let mut guard = None;
        if !self.eat(T::Default) {
            self.need(T::Case)?;
            pattern = Some(self.pattern(Names::Compare)?);
            guard = self.guard()?;
        }
        self.need(T::Colon)?;
        let mut body = Vec::new();
        while !self.is_case_ahead() {
            body.push(self.statement()?);
        }
        let case = self.arena.alloc(Case {
            labels: self.arena.list(&labels),
            pattern,
            guard,
            body: self.arena.list(&body),
        });
        Ok(self.node(start, Kind::Case(case)))
    }

    /// The next case, also with labels in front of it, or the end of the switch.
    fn is_case_ahead(&mut self) -> bool {
        let mut at = self.at;
        while self.is_label(at) {
            at += 2;
        }
        matches!(self.kind(at), T::Case | T::Default) || self.is(T::RBrace)
    }

    fn try_statement(&mut self, start: u32) -> Parse<N<'a>> {
        self.at += 1;
        let body = self.block()?;
        let mut catches = Vec::new();
        while self.is(T::Catch) || self.is_word(self.at, "on") {
            catches.push(self.catch()?);
        }
        let finally = if self.eat(T::Finally) {
            Some(self.block()?)
        } else {
            None
        };
        let catches = self.arena.list(&catches);
        Ok(self.node(
            start,
            Kind::Try {
                body,
                catches,
                finally,
            },
        ))
    }

    fn catch(&mut self) -> Parse<N<'a>> {
        let start = self.start();
        let ty = if self.eat_word("on") {
            Some(self.ty()?)
        } else {
            None
        };
        let mut params = Vec::new();
        if self.eat(T::Catch) {
            self.need(T::LParen)?;
            while !self.is(T::RParen) {
                let start = self.start();
                let name = Some(self.name()?);
                let parameter = self.arena.alloc(Parameter {
                    name,
                    flags: Flags::NONE,
                    ty: None,
                    default: None,
                    meta: &[],
                });
                params.push(self.node(start, Kind::Parameter(parameter)));
                if !self.eat(T::Comma) {
                    break;
                }
            }
            self.need(T::RParen)?;
        }
        let body = self.block()?;
        let params = self.arena.list(&params);
        Ok(self.node(start, Kind::Catch { ty, params, body }))
    }

    /// `(a) => b` or `(a) { … }`, with all that can stand around them.
    pub(super) fn closure(&mut self, start: u32) -> Parse<N<'a>> {
        let type_params = self.maybe_type_params()?;
        let params = self.parameters(false)?;
        let mut flags = Flags::NONE;
        let context = self.body_context(&mut flags);
        let body = if self.eat(T::Arrow) {
            Body::Value(self.within(context, Self::expression)?)
        } else {
            Body::Block(self.within(context, Self::block)?)
        };
        let function = self.arena.alloc(Function {
            name: None,
            word: "",
            flags,
            returns: None,
            type_params,
            params,
            body,
            meta: &[],
        });
        Ok(self.node(start, Kind::Closure(function)))
    }
}
