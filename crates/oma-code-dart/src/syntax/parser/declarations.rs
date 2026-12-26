//! Directives, classes and their members, functions, parameters.

use std::cell::OnceCell;

use super::{Context, Need, Parse, Parser};
use crate::syntax::arena::Arena;
use crate::syntax::ast::{
    Alias, Body, Class, ClassKind, Constructor, Directive, DirectiveKind, EnumConstant, Flags,
    Function, Kind, Member, Members, N, Ns, Parameter, Sort, Variables,
};
use crate::syntax::token::T;

impl<'a> Parser<'a, '_> {
    /// A directive, a class, a function or variables.
    pub(super) fn declaration(&mut self) -> Parse<N<'a>> {
        let start = self.start();
        if self.eat(T::Semicolon) {
            return Ok(self.node(start, Kind::Empty));
        }
        let meta = self.metadata()?;
        if let Some(kind) = self.directive_ahead() {
            return self.directive(kind, start, meta);
        }
        let mut at = self.at;
        const MODIFIERS: [&str; 7] = [
            "abstract",
            "sealed",
            "base",
            "interface",
            "mixin",
            "augment",
            "macro",
        ];
        while self.kind(at) == T::Final || self.is_one_of(at, &MODIFIERS) {
            at += 1;
        }
        if self.kind(at) == T::Class {
            self.keywords_until(at + 1);
            return self.class_like(ClassKind::Class, start, meta);
        }
        at = self.at;
        while self.is_one_of(at, &["base", "augment"]) {
            at += 1;
        }
        if let Some((kind, words)) = self.class_like_ahead(at) {
            self.keywords_until(at + words);
            return self.class_like(kind, start, meta);
        }
        if self.is_word(self.at, "typedef") && matches!(self.next(), T::Name | T::Void | T::LParen)
        {
            return self.alias(start, meta);
        }
        self.member(start, meta, None)
    }

    /// Which kind of class begins here, and how many words say so. All but `enum` may also be names of something else.
    fn class_like_ahead(&mut self, at: usize) -> Option<(ClassKind, usize)> {
        if self.kind(at) == T::Enum {
            return Some((ClassKind::Enum, 1));
        }
        let (next, behind) = (self.kind(at + 1), self.kind(at + 2));
        if self.is_word(at, "mixin") && next == T::Name {
            let goes_on = matches!(behind, T::LBrace | T::Lt | T::Semicolon)
                || self.is_one_of(at + 2, &["on", "implements"]);
            return goes_on.then_some((ClassKind::Mixin, 1));
        }
        if !self.is_word(at, "extension") {
            return None;
        }
        if self.is_word(at + 1, "type")
            && (behind == T::Const || behind == T::Name && !self.is_word(at + 2, "on"))
        {
            return Some((ClassKind::ExtensionType, 2));
        }
        matches!(next, T::Name | T::Lt).then_some((ClassKind::Extension, 1))
    }

    pub(super) fn metadata(&mut self) -> Parse<Ns<'a>> {
        let mut list = Vec::new();
        while self.is(T::At) {
            let start = self.start();
            self.at += 1;
            let mut target = self.name()?;
            while self.eat(T::Dot) {
                let name = self.name_or_new()?;
                target = self.node(
                    target.start,
                    Kind::Member {
                        target,
                        name,
                        null_aware: false,
                    },
                );
            }
            let mut type_args = if self.type_args_end(self.at, false).is_some() {
                self.type_args()?
            } else {
                &[]
            };
            if !type_args.is_empty() && self.eat(T::Dot) {
                // @Box<int>.of(1)
                let from = target.start;
                target = self.node(from, Kind::Instantiation { target, type_args });
                let name = self.name_or_new()?;
                let null_aware = false;
                target = self.node(
                    from,
                    Kind::Member {
                        target,
                        name,
                        null_aware,
                    },
                );
                type_args = &[];
            }
            // With a space in front of it a parenthesis begins the type of the declaration.
            let args = if self.is(T::LParen) && self.touches(self.at - 1) {
                self.arguments()?
            } else {
                &[]
            };
            list.push(self.node(
                start,
                Kind::Annotation {
                    target,
                    type_args,
                    args,
                },
            ));
        }
        Ok(self.arena.list(&list))
    }

    // ---- directives

    pub(super) fn directive_or_nothing(&mut self) -> Parse<Option<N<'a>>> {
        let start = self.start();
        let first = self.at;
        let meta = self.metadata()?;
        match self.directive_ahead() {
            Some(kind) => self.directive(kind, start, meta).map(Some),
            None => {
                self.at = first;
                Ok(None)
            }
        }
    }

    /// Can the token here be the first of a declaration, or is the file over?
    pub(super) fn begins_declaration(&mut self) -> bool {
        let here = self.here();
        matches!(
            here,
            T::End | T::Name | T::At | T::LParen | T::Semicolon | T::Class | T::Enum
        ) || matches!(here, T::Final | T::Const | T::Var | T::Void)
    }

    fn directive_ahead(&mut self) -> Option<DirectiveKind> {
        if !self.is(T::Name) {
            return None;
        }
        let next = self.next();
        // Then the word is the name of a function, or a prefix.
        let is_name = matches!(next, T::LParen | T::Lt | T::Dot);
        match self.text_of(self.at) {
            "import" if !is_name => Some(DirectiveKind::Import),
            "export" if !is_name => Some(DirectiveKind::Export),
            "part" if self.is_word(self.at + 1, "of") => Some(DirectiveKind::PartOf),
            "part" if !is_name => Some(DirectiveKind::Part),
            "library" if matches!(next, T::Semicolon | T::Name) => Some(DirectiveKind::Library),
            _ => None,
        }
    }

    fn directive(&mut self, kind: DirectiveKind, start: u32, meta: Ns<'a>) -> Parse<N<'a>> {
        self.keywords_until(self.at + if kind == DirectiveKind::PartOf { 2 } else { 1 });
        let mut words = Vec::new();
        let mut others = Vec::new();
        let mut uri = "";
        match kind {
            DirectiveKind::Library if self.is(T::Semicolon) => {}
            DirectiveKind::Library | DirectiveKind::PartOf if self.is(T::Name) => {
                words.push(self.name()?);
                while self.eat(T::Dot) {
                    words.push(self.name()?);
                }
            }
            _ => uri = self.uri()?,
        }
        while self.eat(T::If) {
            self.need(T::LParen)?;
            let first = words.len();
            words.push(self.name()?);
            while self.eat(T::Dot) {
                words.push(self.name()?);
            }
            let parts: Vec<&str> = words[first..].iter().map(|word| word.word()).collect();
            let mut condition = parts.join(".");
            if self.eat(T::EqEq) {
                let value = self.uri()?;
                // That is what it asks for without a value.
                if value != "true" {
                    condition = format!("{condition} == {value}");
                }
            }
            self.need(T::RParen)?;
            others.push((self.arena.text(&condition), self.uri()?));
        }
        self.eat_word("deferred");
        let prefix = if self.eat_word("as") {
            Some(self.name()?)
        } else {
            None
        };
        let mut combinators = Vec::new();
        while self.is_one_of(self.at, &["show", "hide"]) {
            let start = self.start();
            let hides = self.text_of(self.at) == "hide";
            self.keyword();
            let names = self.separated(Self::name)?;
            combinators.push(self.node(start, Kind::Combinator { hides, names }));
        }
        self.need(T::Semicolon)?;
        let directive = self.arena.alloc(Directive {
            kind,
            meta,
            uri,
            others: self.arena.list(&others),
            words: self.arena.list(&words),
            prefix,
            combinators: self.arena.list(&combinators),
        });
        Ok(self.node(start, Kind::Directive(directive)))
    }

    /// What stands between the quotation marks; a string may consist of several.
    fn uri(&mut self) -> Parse<&'a str> {
        let mut pieces = Vec::new();
        while self.is(T::Str) {
            let piece = self.text_of(self.at).trim_start_matches('r');
            let marks = if piece.starts_with("'''") || piece.starts_with("\"\"\"") {
                3
            } else {
                1
            };
            pieces.push(
                piece
                    .get(marks..piece.len().saturating_sub(marks))
                    .unwrap_or(""),
            );
            self.at += 1;
        }
        match pieces[..] {
            [] => self.fail("a string without variables"),
            [one] => Ok(one),
            _ => Ok(self.arena.text(&pieces.concat())),
        }
    }

    // ---- classes

    fn alias(&mut self, start: u32, meta: Ns<'a>) -> Parse<N<'a>> {
        self.keyword();
        let behind_name = self.type_args_end(self.at + 1, true).unwrap_or(self.at + 1);
        let (name, type_params, ty);
        if self.is(T::Name) && self.kind(behind_name) == T::Eq {
            name = self.name()?;
            type_params = self.maybe_type_params()?;
            self.need(T::Eq)?;
            ty = self.ty()?;
        } else {
            // typedef int Name<T>(T a);
            let from = self.start();
            let has_type = !self.is(T::Name)
                || self.kind(behind_name) != T::LParen
                || self.function_type_ahead();
            let returns = if has_type { Some(self.ty()?) } else { None };
            name = self.name()?;
            type_params = self.maybe_type_params()?;
            let params = self.parameters(false)?;
            ty = self.node(
                from,
                Kind::FunctionType {
                    returns,
                    type_params: &[],
                    params,
                },
            );
        }
        self.need(T::Semicolon)?;
        let alias = self.arena.alloc(Alias {
            name,
            type_params,
            ty,
            meta,
        });
        Ok(self.node(start, Kind::Alias(alias)))
    }

    fn class_like(&mut self, kind: ClassKind, start: u32, meta: Ns<'a>) -> Parse<N<'a>> {
        let is_const = self.eat(T::Const);
        // `extension on A` has no name, `extension on on A` is called "on".
        let nameless =
            self.is_word(self.at, "on") && !self.is_word(self.at + 1, "on") && self.next() != T::Lt;
        let has_name = kind != ClassKind::Extension || self.is(T::Name) && !nameless;
        let name = if has_name { Some(self.name()?) } else { None };
        let mut class = Class {
            kind,
            name,
            type_params: self.maybe_type_params()?,
            extends: None,
            on: &[],
            with: &[],
            implements: &[],
            primary: None,
            meta,
            body: 0,
            asked: &[],
            members: OnceCell::new(),
        };
        if matches!(self.here(), T::LParen | T::Dot)
            && !matches!(kind, ClassKind::Extension | ClassKind::Mixin)
        {
            class.primary = Some(self.primary_constructor(is_const)?);
        }
        let is_application = kind == ClassKind::Class && self.eat(T::Eq); // class A = B with C;
        if is_application || self.eat(T::Extends) {
            class.extends = Some(self.ty()?);
        }
        if matches!(kind, ClassKind::Mixin | ClassKind::Extension) && self.eat_word("on") {
            class.on = self.types()?;
        }
        if self.eat(T::With) {
            class.with = self.types()?;
        }
        if self.eat_word("implements") {
            class.implements = self.types()?;
        }
        if self.is(T::LBrace) && !is_application {
            class.body = self.start();
            if !self.step_over() {
                let list = self.members(kind, class.word())?;
                class.asked = self.arena.list(&list);
                if matches!(self.need, Need::All) {
                    class.members = OnceCell::from(Members::new(self.arena, &[], class.asked));
                }
            }
        } else {
            self.need(T::Semicolon)?;
            class.members = OnceCell::from(Members::new(self.arena, &[], &[]));
        }
        let class = self.arena.alloc(class);
        Ok(self.node(start, Kind::Class(class)))
    }

    /// `(var int a)` or `.name(int a)` behind the name of a class.
    fn primary_constructor(&mut self, is_const: bool) -> Parse<N<'a>> {
        let start = self.start();
        let name = if self.eat(T::Dot) {
            Some(self.name_or_new()?)
        } else {
            None
        };
        let params = self.parameters(true)?;
        let flags = if is_const { Flags::CONST } else { Flags::NONE };
        Ok(self.constructor_node(
            start,
            Constructor {
                flags,
                params,
                ..Constructor::called(name)
            },
            Kind::Primary,
        ))
    }

    fn constructor_node(
        &mut self,
        start: u32,
        constructor: Constructor<'a>,
        kind: impl FnOnce(&'a Constructor<'a>) -> Kind<'a>,
    ) -> N<'a> {
        let constructor = self.arena.alloc(constructor);
        self.node(start, kind(constructor))
    }

    /// Everything between the braces of a class, or only the members in which an asked name stands. One that is not
    /// understood does not harm the others.
    pub(super) fn members(&mut self, kind: ClassKind, class: &'a str) -> Parse<Vec<N<'a>>> {
        let others = self.without_names(kind, class);
        self.need(T::LBrace)?;
        let mut list = Vec::new();
        if kind == ClassKind::Enum {
            while !matches!(self.here(), T::Semicolon | T::RBrace) {
                if !self.passes(&others) {
                    list.push(self.enum_constant()?);
                }
                if !self.eat(T::Comma) {
                    break;
                }
            }
            if !self.is(T::RBrace) {
                self.need(T::Semicolon)?;
            }
        }
        loop {
            match self.here() {
                T::RBrace => break,
                T::End => return self.fail("}"),
                T::Semicolon => {
                    self.at += 1;
                    continue;
                }
                _ => {}
            }
            if !self.passes(&others) {
                list.push(self.one_member(class));
            }
        }
        self.at += 1;
        Ok(list)
    }

    fn one_member(&mut self, class: &'a str) -> N<'a> {
        let first = self.at;
        let start = self.start();
        let member = self
            .metadata()
            .and_then(|meta| self.member(start, meta, Some(class)));
        member.unwrap_or_else(|fail| self.recover(first, fail, true))
    }

    /// The member that begins where this parser does.
    pub(super) fn known_member(&mut self, class: &'a str, member: &Member) -> N<'a> {
        match member.sort {
            Sort::Constant => match self.enum_constant() {
                Ok(constant) => constant,
                Err(fail) => self.recover(0, fail, true),
            },
            Sort::Constructor | Sort::Other => self.one_member(class),
        }
    }

    /// Where the members begin and end in which no asked name stands. The trees that say it are thrown away.
    fn without_names(&mut self, kind: ClassKind, class: &str) -> Vec<(u32, u32)> {
        if !matches!(self.need, Need::Names { .. }) {
            return Vec::new();
        }
        let arena = Arena::default();
        let from = self.start() as usize;
        let mut other = Parser::new(&arena, self.file, self.text, from, Need::Shape);
        // Of a class that is not understood every member is read.
        let list = other.members(kind, class).unwrap_or_default();
        let understood = list.iter().filter(|one| !matches!(one.kind, Kind::Error));
        let places = understood.map(|one| (one.start, one.end));
        places
            .filter(|&(start, end)| !self.need.asks_between(start, end))
            .collect()
    }

    /// Steps over the member that begins here if it is one of these.
    fn passes(&mut self, others: &[(u32, u32)]) -> bool {
        let start = self.start();
        let Ok(number) = others.binary_search_by_key(&start, |&(start, _)| start) else {
            return false;
        };
        self.lexer.step_over(self.at, others[number].1 as usize);
        self.at += 1;
        true
    }

    fn enum_constant(&mut self) -> Parse<N<'a>> {
        let start = self.start();
        let meta = self.metadata()?;
        if self.next() == T::Name {
            self.eat_word("augment");
        }
        let name = self.name()?;
        let type_args = if self.is(T::Lt) {
            self.type_args()?
        } else {
            &[]
        };
        let constructor = if self.eat(T::Dot) {
            Some(self.name_or_new()?)
        } else {
            None
        };
        let args = if self.is(T::LParen) {
            self.arguments()?
        } else {
            &[]
        };
        let constant = self.arena.alloc(EnumConstant {
            name,
            type_args,
            constructor,
            args,
            meta,
        });
        Ok(self.node(start, Kind::EnumConstant(constant)))
    }

    // ---- members, functions, variables

    /// Is the word here a modifier and not the name of what is declared?
    fn is_modifier(&mut self) -> bool {
        if !self.is_one_of(
            self.at,
            &[
                "external",
                "augment",
                "abstract",
                "static",
                "covariant",
                "late",
            ],
        ) {
            return false;
        }
        match self.next() {
            T::LParen => self.is_type_before_name(self.at + 1),
            T::Eq
            | T::Semicolon
            | T::Comma
            | T::Arrow
            | T::Lt
            | T::Dot
            | T::RParen
            | T::Question => false,
            _ => true,
        }
    }

    /// `class`: the name of the class around it, so that its constructors are known. `None`: at the top level.
    fn member(&mut self, start: u32, meta: Ns<'a>, class: Option<&'a str>) -> Parse<N<'a>> {
        let mut flags = Flags::NONE;
        let mut needs_no_type = false;
        loop {
            match self.here() {
                T::Final => flags |= Flags::FINAL,
                T::Var => flags |= Flags::VAR,
                T::Const => flags |= Flags::CONST,
                T::Name if self.is_modifier() => match self.text_of(self.at) {
                    "static" => flags |= Flags::STATIC,
                    "late" => flags |= Flags::LATE,
                    "covariant" => {}
                    _ => {
                        self.keyword();
                        continue;
                    }
                },
                _ => break,
            }
            needs_no_type = true;
            self.keyword();
        }
        if let Some(class) = class {
            if self.factory_ahead(flags) {
                self.keyword();
                return self.constructor(start, meta, flags | Flags::FACTORY, class);
            }
            if self.constructor_ahead(class) {
                return self.constructor(start, meta, flags, class);
            }
            if self.is(T::This) {
                return self.primary_body(start, meta);
            }
        }
        let returns = if self.name_ahead() {
            None
        } else {
            Some(self.ty()?)
        };
        let mut name = None;
        let word = if self.operator_ahead() {
            flags |= Flags::OPERATOR;
            self.keyword();
            self.operator()
        } else {
            if self.accessor_ahead() {
                let gets = self.is_word(self.at, "get");
                flags |= if gets { Flags::GETTER } else { Flags::SETTER };
                self.keyword();
            } else if returns.is_none() && !needs_no_type && !self.is_call_ahead() {
                return self.fail("a declaration");
            }
            let own = self.name()?;
            name = Some(own);
            own.word()
        };
        if let Some(name) = name
            && !flags.has(Flags::GETTER)
            && !matches!(self.here(), T::LParen | T::Lt)
        {
            return self.fields(start, meta, flags, returns, name);
        }
        let type_params = self.maybe_type_params()?;
        let params = if self.is(T::LParen) || !flags.has(Flags::GETTER) {
            self.parameters(false)?
        } else {
            &[]
        };
        let body = self.body(&mut flags, true)?;
        let function = Function {
            name,
            word,
            flags,
            returns,
            type_params,
            params,
            body,
            meta,
        };
        Ok(self.function(start, function))
    }

    /// `a, b = 1;` behind the type and the modifiers.
    fn fields(
        &mut self,
        start: u32,
        meta: Ns<'a>,
        flags: Flags,
        ty: Option<N<'a>>,
        mut name: N<'a>,
    ) -> Parse<N<'a>> {
        let mut list = Vec::new();
        if ty.is_some() && self.is(T::Eq) && self.step_over_value() {
            // The type is known, and nothing in the value was asked about.
            let value = None;
            list.push(self.node(name.start, Kind::Variable { name, flags, value }));
        } else {
            list.push(self.variable(name, flags)?);
            while self.eat(T::Comma) {
                name = self.name()?;
                list.push(self.variable(name, flags)?);
            }
        }
        if !self.alone {
            self.need(T::Semicolon)?;
        }
        let list = self.arena.list(&list);
        let fields = self.arena.alloc(Variables {
            flags,
            ty,
            list,
            meta,
        });
        Ok(self.node(start, Kind::Fields(fields)))
    }

    pub(super) fn function(&mut self, start: u32, function: Function<'a>) -> N<'a> {
        let function = self.arena.alloc(function);
        self.node(start, Kind::Function(function))
    }

    /// `name` or `name = value`
    pub(super) fn variable(&mut self, name: N<'a>, flags: Flags) -> Parse<N<'a>> {
        let value = if self.eat(T::Eq) {
            Some(self.expression()?)
        } else {
            None
        };
        Ok(self.node(name.start, Kind::Variable { name, flags, value }))
    }

    /// `get name` or `set name`; both words may also be names themselves.
    fn accessor_ahead(&mut self) -> bool {
        self.next() == T::Name && self.is_one_of(self.at, &["get", "set"])
    }

    fn operator_ahead(&mut self) -> bool {
        if !self.is_word(self.at, "operator") {
            return false;
        }
        match self.next() {
            // `operator<T>(…)` is a method with that name.
            T::Lt => match self.type_args_end(self.at + 1, true) {
                Some(end) => self.kind(end) != T::LParen,
                None => true,
            },
            T::Gt
            | T::EqEq
            | T::Plus
            | T::Minus
            | T::Star
            | T::Slash
            | T::TildeSlash
            | T::Percent => true,
            T::Or | T::Caret | T::And | T::LtLt | T::Tilde | T::LtEq | T::LBracket => true,
            _ => false,
        }
    }

    /// The sign of an operator: `+`, `[]=`, `>>>`.
    pub(super) fn operator(&mut self) -> &'a str {
        let start = self.start();
        if self.eat(T::LBracket) {
            self.eat(T::RBracket);
            self.eat(T::Eq);
        } else {
            self.at += self.sign().1;
        }
        &self.text[start as usize..self.end() as usize]
    }

    /// Does the name of the member stand here already, without a type in front of it?
    fn name_ahead(&mut self) -> bool {
        if self.accessor_ahead() || self.operator_ahead() {
            return true;
        }
        if !self.is(T::Name) || self.function_type_ahead() {
            return false;
        }
        let ends = matches!(
            self.next(),
            T::Eq | T::Semicolon | T::Comma | T::Arrow | T::LBrace
        );
        ends || self.is_call_ahead()
    }

    /// `name(` or `name<T>(`
    fn is_call_ahead(&mut self) -> bool {
        let open = self.type_args_end(self.at + 1, true).unwrap_or(self.at + 1);
        self.is(T::Name) && self.kind(open) == T::LParen
    }

    // ---- constructors

    /// Is `factory` the modifier here? It can also be the name of a method.
    fn factory_ahead(&mut self, flags: Flags) -> bool {
        if !self.is_word(self.at, "factory") {
            return false;
        }
        match self.next() {
            T::Name | T::New => true,
            T::LParen if flags == Flags::NONE || flags == Flags::CONST => {
                let Some(close) = self.mate(self.at + 1) else {
                    return false;
                };
                matches!(self.kind(close + 1), T::LBrace | T::Arrow | T::Eq)
            }
            _ => false,
        }
    }

    /// `Class(…)`, `Class.name(…)`, `new(…)` or `new name(…)`.
    fn constructor_ahead(&mut self, class: &str) -> bool {
        if self.is(T::New) {
            return true;
        }
        if class.is_empty() || !self.is_word(self.at, class) {
            return false;
        }
        let has_name = self.next() == T::Dot && matches!(self.kind(self.at + 2), T::Name | T::New);
        self.next() == T::LParen || has_name && self.kind(self.at + 3) == T::LParen
    }

    /// Behind `factory` the name can be missing, or stand without the class.
    fn constructor(
        &mut self,
        start: u32,
        meta: Ns<'a>,
        mut flags: Flags,
        class: &str,
    ) -> Parse<N<'a>> {
        let mut head = None;
        let mut name = None;
        if self.is(T::New) {
            head = Some(self.word());
            if self.is(T::Name) {
                name = Some(self.name()?);
            }
        } else if self.is(T::Name) {
            let first = self.name()?;
            if self.eat(T::Dot) {
                head = Some(first);
                name = Some(self.name_or_new()?);
            } else if first.word() == class {
                head = Some(first);
            } else {
                name = Some(first);
            }
        }
        let params = self.parameters(false)?;
        let mut redirect = None;
        let mut initializers: Ns = &[];
        let mut body = Body::None;
        if flags.has(Flags::FACTORY) && self.eat(T::Eq) {
            redirect = Some(self.named_type(true)?);
            self.need(T::Semicolon)?;
        } else {
            initializers = self.initializers()?;
            body = self.body(&mut flags, true)?;
        }
        let constructor = Constructor {
            head,
            flags,
            params,
            redirect,
            initializers,
            body,
            meta,
            ..Constructor::called(name)
        };
        Ok(self.constructor_node(start, constructor, Kind::Constructor))
    }

    /// `this : a = 1;`, what a primary constructor does besides declaring fields.
    fn primary_body(&mut self, start: u32, meta: Ns<'a>) -> Parse<N<'a>> {
        self.at += 1;
        let mut flags = Flags::PRIMARY_BODY;
        let initializers = self.initializers()?;
        let body = self.body(&mut flags, true)?;
        let constructor = Constructor {
            flags,
            initializers,
            body,
            meta,
            ..Constructor::called(None)
        };
        Ok(self.constructor_node(start, constructor, Kind::Constructor))
    }

    fn initializers(&mut self) -> Parse<Ns<'a>> {
        if !self.eat(T::Colon) {
            return Ok(&[]);
        }
        let context = Context {
            no_closure: true,
            ..self.context
        };
        self.within(context, |p| p.separated(Self::initializer))
    }

    fn initializer(&mut self) -> Parse<N<'a>> {
        let start = self.start();
        if self.is(T::Assert) {
            return self.assertion();
        }
        let sets_field = self.next() == T::Dot && self.kind(self.at + 3) == T::Eq;
        if self.is(T::Super) || self.is(T::This) && !sets_field {
            let of_super = self.is(T::Super);
            self.at += 1;
            let name = if self.eat(T::Dot) {
                Some(self.name_or_new()?)
            } else {
                None
            };
            let args = self.arguments()?;
            return Ok(self.node(
                start,
                Kind::ConstructorCall {
                    of_super,
                    name,
                    args,
                },
            ));
        }
        if self.eat(T::This) {
            self.need(T::Dot)?;
        }
        let name = self.name()?;
        self.need(T::Eq)?;
        let value = self.expression()?;
        Ok(self.node(start, Kind::FieldInitializer { name, value }))
    }

    // ---- bodies and parameters

    /// `async`, `async*`, `sync*` or nothing: what it makes of the body.
    pub(super) fn body_context(&mut self, flags: &mut Flags) -> Context {
        if self.is_one_of(self.at, &["async", "sync"]) {
            if self.text_of(self.at) == "async" {
                *flags |= Flags::ASYNC;
            }
            self.keyword();
            if self.eat(T::Star) {
                *flags |= Flags::GENERATOR;
            }
        }
        Context {
            generator: flags.has(Flags::GENERATOR),
            asynchronous: flags.has(Flags::ASYNC),
            no_closure: false,
        }
    }

    /// `may_skip`: not for functions inside of a body; their types may be asked for.
    pub(super) fn body(&mut self, flags: &mut Flags, may_skip: bool) -> Parse<Body<'a>> {
        if self.eat_word("native") {
            self.eat(T::Str); // in the libraries of the SDK
            self.need(T::Semicolon)?;
            return Ok(Body::None);
        }
        let context = self.body_context(flags);
        match self.here() {
            T::LBrace if may_skip && self.step_over() => Ok(Body::Skipped),
            T::Arrow if may_skip && self.step_over_value() => {
                self.at += 1;
                Ok(Body::Skipped)
            }
            T::LBrace => Ok(Body::Block(self.within(context, Self::block)?)),
            T::Arrow => {
                self.at += 1;
                let value = self.within(context, Self::expression)?;
                self.need(T::Semicolon)?;
                Ok(Body::Value(value))
            }
            T::Semicolon => {
                self.at += 1;
                Ok(Body::None)
            }
            _ => self.fail("a body or ;"),
        }
    }

    /// `primary`: of a primary constructor, where `var` and `final` declare a field.
    pub(super) fn parameters(&mut self, primary: bool) -> Parse<Ns<'a>> {
        if !self.is(T::LParen) {
            return self.fail("(");
        }
        let close = self.close()?;
        self.at += 1;
        let mut list = Vec::new();
        let mut group = Flags::NONE;
        while self.at < close {
            match self.here() {
                T::LBracket if group == Flags::NONE => {
                    group = Flags::OPTIONAL;
                    self.at += 1;
                }
                T::LBrace if group == Flags::NONE => {
                    group = Flags::OPTIONAL | Flags::NAMED;
                    self.at += 1;
                }
                T::RBracket | T::RBrace if group != Flags::NONE => self.at += 1,
                _ => {
                    list.push(self.deeper(|p| p.parameter(group, primary))?);
                    let more = matches!(
                        self.here(),
                        T::LBracket | T::LBrace | T::RBracket | T::RBrace
                    );
                    if !self.eat(T::Comma) && self.at < close && !more {
                        return self.fail(",");
                    }
                }
            }
        }
        self.at = close + 1;
        Ok(self.arena.list(&list))
    }

    fn parameter(&mut self, mut flags: Flags, primary: bool) -> Parse<N<'a>> {
        let start = self.start();
        let meta = self.metadata()?;
        let declares = if primary {
            Flags::DECLARING
        } else {
            Flags::NONE
        };
        loop {
            match self.here() {
                T::Final => flags |= Flags::FINAL | declares,
                T::Var => flags |= Flags::VAR | declares,
                T::Const => {}
                T::Name if self.is_parameter_modifier() => {}
                _ => break,
            }
            self.keyword();
        }
        let mut ty = if self.parameter_name_ahead() {
            None
        } else {
            Some(self.ty()?)
        };
        if self.is(T::This) || self.is(T::Super) {
            flags |= if self.is(T::This) {
                Flags::THIS
            } else {
                Flags::SUPER
            };
            self.at += 1;
            self.need(T::Dot)?;
        }
        let mut name = None;
        if self.is(T::Name) {
            let word = self.name()?;
            name = Some(word);
            if matches!(self.here(), T::LParen | T::Lt) {
                // int compare(T a, T b)
                let type_params = self.maybe_type_params()?;
                let params = self.parameters(false)?;
                self.eat(T::Question);
                let from = ty.map_or(word.start, |t: N| t.start);
                ty = Some(self.node(
                    from,
                    Kind::FunctionType {
                        returns: ty,
                        type_params,
                        params,
                    },
                ));
            }
        }
        // `:` in front of a default value is an old form.
        let default = if self.eat(T::Eq) || self.eat(T::Colon) {
            Some(self.inside(Self::expression)?)
        } else {
            None
        };
        let parameter = self.arena.alloc(Parameter {
            name,
            flags,
            ty,
            default,
            meta,
        });
        Ok(self.node(start, Kind::Parameter(parameter)))
    }

    fn is_parameter_modifier(&mut self) -> bool {
        if !self.is_one_of(self.at, &["required", "covariant", "late"]) {
            return false;
        }
        match self.next() {
            T::Comma
            | T::RParen
            | T::Eq
            | T::RBrace
            | T::RBracket
            | T::Colon
            | T::Dot
            | T::Question => false,
            T::LParen => match self.type_end(self.at + 1) {
                Some(end) => matches!(self.kind(end), T::Name | T::This | T::Super),
                None => false,
            },
            _ => true,
        }
    }

    /// Does the name of the parameter stand here already, without a type in front of it?
    fn parameter_name_ahead(&mut self) -> bool {
        let next = self.next();
        if matches!(self.here(), T::This | T::Super) {
            return next == T::Dot;
        }
        if !self.is(T::Name) || self.function_type_ahead() {
            return false;
        }
        match next {
            T::Comma | T::RParen | T::Eq | T::RBrace | T::RBracket | T::Colon => true,
            T::LParen => self.is_function_typed(self.at + 1),
            T::Lt => match self.type_args_end(self.at + 1, true) {
                Some(end) => self.kind(end) == T::LParen && self.is_function_typed(end),
                None => false,
            },
            _ => false,
        }
    }

    /// `(…)` behind the name of a parameter, and not a type with a record: the parameter ends there.
    fn is_function_typed(&mut self, open: usize) -> bool {
        let Some(close) = self.mate(open) else {
            return false;
        };
        matches!(
            self.kind(close + 1),
            T::Comma | T::RParen | T::Eq | T::RBrace | T::RBracket | T::Colon | T::Question
        )
    }
}

impl<'a> Constructor<'a> {
    /// One without anything but its name. `new` is another way to write that there is none.
    fn called(name: Option<N<'a>>) -> Self {
        let word = name.map_or("", |n| n.word());
        Constructor {
            head: None,
            name,
            word: if word == "new" { "" } else { word },
            flags: Flags::NONE,
            params: &[],
            redirect: None,
            initializers: &[],
            body: Body::None,
            meta: &[],
        }
    }
}
