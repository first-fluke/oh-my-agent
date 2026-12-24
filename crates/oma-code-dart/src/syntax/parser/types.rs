//! Types, and looking ahead for them: whether `a < b` begins a type or a comparison shows only behind it.

use super::{Parse, Parser};
use crate::syntax::ast::{Flags, Kind, N, Ns, Parameter};
use crate::syntax::token::T;

/// No type is nested so deeply. Without a limit, looking ahead could take very long in a broken text.
const DEEPEST_TYPE: u32 = 100;

impl<'a> Parser<'a, '_> {
    /// `Function(` or `Function<`: a type and not a name.
    fn is_function_type(&mut self, number: usize) -> bool {
        matches!(self.kind(number + 1), T::LParen | T::Lt) && self.is_word(number, "Function")
    }

    /// `Function(…)` in front of a name is a type, not a function that is called "Function".
    pub(super) fn function_type_ahead(&mut self) -> bool {
        if !self.is_function_type(self.at) {
            return false;
        }
        let Some(end) = self.type_end(self.at) else {
            return false;
        };
        matches!(self.kind(end), T::Name | T::This | T::Super)
    }

    /// The token behind the annotations that begin at `at`.
    fn annotations_end(&mut self, mut at: usize) -> usize {
        while self.kind(at) == T::At {
            at += 2;
            while self.kind(at) == T::Dot {
                at += 2;
            }
            if self.kind(at) == T::LParen {
                at = self.mate(at).unwrap_or(at) + 1;
            }
        }
        at
    }

    /// The token behind `<…>` at `at`. `params`: type parameters with bounds may stand there, not only arguments.
    pub(super) fn type_args_end(&mut self, mut at: usize, params: bool) -> Option<usize> {
        if self.kind(at) != T::Lt || self.kind(at + 1) == T::Gt {
            return None;
        }
        at += 1;
        loop {
            if params {
                at = self.annotations_end(at);
                if self.is_variance(at) {
                    at += 1;
                }
                if self.kind(at) == T::Name && self.kind(at + 1) == T::Extends {
                    at += 2;
                }
            }
            at = self.type_end(at)?;
            match self.kind(at) {
                T::Comma => at += 1,
                T::Gt => return Some(at + 1),
                _ => return None,
            }
        }
    }

    /// `in`, `out` or `inout` in front of a type parameter.
    fn is_variance(&mut self, number: usize) -> bool {
        self.kind(number + 1) == T::Name
            && (self.kind(number) == T::In || self.is_one_of(number, &["out", "inout"]))
    }

    /// The token behind the type that begins at `at`. Nothing is built.
    pub(super) fn type_end(&mut self, at: usize) -> Option<usize> {
        if self.types_ahead >= DEEPEST_TYPE {
            return None;
        }
        self.types_ahead += 1;
        let end = self.type_end_here(at);
        self.types_ahead -= 1;
        end
    }

    fn type_end_here(&mut self, mut at: usize) -> Option<usize> {
        match self.kind(at) {
            T::Void => at += 1,
            T::LParen => at = self.record_type_end(at)?,
            T::Name if self.is_function_type(at) => {}
            T::Name if !self.is_one_of(at, &["await", "yield"]) => {
                at += 1;
                if self.kind(at) == T::Dot && self.kind(at + 1) == T::Name {
                    at += 2;
                }
                if self.kind(at) == T::Lt {
                    at = self.type_args_end(at, false)?;
                }
            }
            _ => return None,
        }
        loop {
            if self.kind(at) == T::Question {
                at += 1;
            } else if self.is_function_type(at) {
                at += 1;
                if self.kind(at) == T::Lt {
                    at = self.type_args_end(at, true)?;
                }
                if self.kind(at) != T::LParen {
                    return None;
                }
                at = self.mate(at)? + 1;
            } else {
                return Some(at);
            }
        }
    }

    fn record_type_end(&mut self, open: usize) -> Option<usize> {
        let close = self.mate(open)?;
        let mut at = open + 1;
        let mut named = false;
        while at < close {
            match self.kind(at) {
                T::LBrace => {
                    named = true;
                    at += 1;
                    continue;
                }
                T::RBrace => {
                    at += 1;
                    continue;
                }
                _ => at = self.annotations_end(at),
            }
            at = self.type_end(at)?;
            if self.kind(at) == T::Name {
                at += 1;
            } else if named {
                return None;
            }
            match self.kind(at) {
                T::Comma => at += 1,
                T::LBrace | T::RBrace => {}
                _ if at < close => return None,
                _ => {}
            }
        }
        Some(close + 1)
    }

    /// Does a type begin here that has a name behind it?
    pub(super) fn is_type_before_name(&mut self, number: usize) -> bool {
        let Some(end) = self.type_end(number) else {
            return false;
        };
        self.kind(end) == T::Name && !self.is_one_of(end, &["when", "as"])
    }

    pub(super) fn type_params(&mut self) -> Parse<Ns<'a>> {
        self.need(T::Lt)?;
        let mut list = Vec::new();
        while !self.is(T::Gt) {
            let start = self.start();
            let meta = self.metadata()?;
            if self.is_variance(self.at) {
                self.keyword();
            }
            let name = self.name()?;
            let bound = if self.eat(T::Extends) {
                Some(self.ty()?)
            } else {
                None
            };
            list.push(self.node(start, Kind::TypeParameter { name, bound, meta }));
            if !self.eat(T::Comma) {
                break;
            }
        }
        self.need(T::Gt)?;
        Ok(self.arena.list(&list))
    }

    /// Type parameters, when there are some.
    pub(super) fn maybe_type_params(&mut self) -> Parse<Ns<'a>> {
        if self.is(T::Lt) {
            self.type_params()
        } else {
            Ok(&[])
        }
    }

    pub(super) fn type_args(&mut self) -> Parse<Ns<'a>> {
        self.need(T::Lt)?;
        let list = self.separated(Self::ty)?;
        self.need(T::Gt)?;
        Ok(list)
    }

    pub(super) fn types(&mut self) -> Parse<Ns<'a>> {
        self.separated(Self::ty)
    }

    /// `prefix.Name<Args>`; with `constructor` also `.name` or `.new` behind it.
    pub(super) fn named_type(&mut self, constructor: bool) -> Parse<N<'a>> {
        let start = self.start();
        let mut prefix = None;
        let mut name = if self.is(T::Void) {
            self.word()
        } else {
            self.name()?
        };
        if self.is(T::Dot) && (self.next() == T::Name || constructor && self.next() == T::New) {
            self.at += 1;
            prefix = Some(name);
            name = self.name_or_new()?;
        }
        let args = if self.type_args_end(self.at, false).is_some() {
            self.type_args()?
        } else {
            &[]
        };
        let constructor = if constructor && self.eat(T::Dot) {
            Some(self.name_or_new()?)
        } else {
            None
        };
        Ok(self.node(
            start,
            Kind::NamedType {
                prefix,
                name,
                args,
                constructor,
            },
        ))
    }

    pub(super) fn ty(&mut self) -> Parse<N<'a>> {
        self.type_until(usize::MAX)
    }

    /// The type here, but not what follows from the token `stop` on.
    pub(super) fn type_until(&mut self, stop: usize) -> Parse<N<'a>> {
        self.deeper(|p| {
            let start = p.start();
            let mut node = if p.is(T::LParen) {
                p.record_type(start)?
            } else if p.is_function_type(p.at) {
                p.function_type(None, start)?
            } else {
                p.named_type(false)?
            };
            loop {
                if p.at < stop && p.eat(T::Question) {
                    continue; // null is nothing that a name could lead to
                }
                if !p.is_function_type(p.at) {
                    return Ok(node);
                }
                node = p.function_type(Some(node), start)?;
            }
        })
    }

    fn record_type(&mut self, start: u32) -> Parse<N<'a>> {
        let close = self.close()?;
        if self.record_type_end(self.at).is_none() {
            return self.fail("a record type");
        }
        self.at += 1;
        let mut fields = Vec::new();
        let mut named = false;
        while self.at < close {
            if self.eat(T::LBrace) {
                named = true;
                continue;
            }
            if self.eat(T::RBrace) {
                continue;
            }
            let start = self.start();
            let meta = self.metadata()?;
            let ty = self.ty()?;
            let name = if self.is(T::Name) {
                Some(self.word())
            } else {
                None
            };
            fields.push(self.node(
                start,
                Kind::RecordTypeField {
                    named,
                    ty,
                    name,
                    meta,
                },
            ));
            if !self.eat(T::Comma)
                && !matches!(self.here(), T::LBrace | T::RBrace)
                && self.at < close
            {
                return self.fail(",");
            }
        }
        self.at = close + 1;
        let fields = self.arena.list(&fields);
        Ok(self.node(start, Kind::RecordType { fields }))
    }

    /// `returns Function<T>(…)`. Names of the parameters are optional there: a lone name is a type.
    fn function_type(&mut self, returns: Option<N<'a>>, start: u32) -> Parse<N<'a>> {
        self.keyword();
        let type_params = self.maybe_type_params()?;
        if !self.is(T::LParen) {
            return self.fail("(");
        }
        let close = self.close()?;
        self.at += 1;
        let mut params = Vec::new();
        let mut group = Flags::NONE;
        while self.at < close {
            match self.here() {
                T::LBracket => {
                    group = Flags::OPTIONAL;
                    self.at += 1;
                    continue;
                }
                T::LBrace => {
                    group = Flags::OPTIONAL | Flags::NAMED;
                    self.at += 1;
                    continue;
                }
                T::RBracket | T::RBrace => {
                    self.at += 1;
                    continue;
                }
                _ => {}
            }
            let start = self.start();
            let meta = self.metadata()?;
            if self.is_word(self.at, "required") && !matches!(self.next(), T::Comma | T::RBrace) {
                self.keyword();
            }
            if self.is_word(self.at, "covariant") && self.next() == T::Name {
                self.keyword();
            }
            self.eat(T::Final);
            let ty = Some(self.ty()?);
            let name = if self.is(T::Name) {
                Some(self.word())
            } else {
                None
            };
            let param = self.arena.alloc(Parameter {
                name,
                flags: group,
                ty,
                default: None,
                meta,
            });
            params.push(self.node(start, Kind::Parameter(param)));
            let more = matches!(
                self.here(),
                T::RBracket | T::RBrace | T::LBracket | T::LBrace
            );
            if !self.eat(T::Comma) && self.at < close && !more {
                return self.fail(",");
            }
        }
        self.at = close + 1;
        let params = self.arena.list(&params);
        Ok(self.node(
            start,
            Kind::FunctionType {
                returns,
                type_params,
                params,
            },
        ))
    }
}
