//! Calls: what is called, and which parameter takes which argument.

use super::classes::{Ask, Look, found, is_kind, no_class, not_understood};
use super::numbers::call_on_number;
use super::written::{constructor_name, type_params};
use super::{Param, ParamType, Signature, Sub, Ty, Types, Tys, by_label, by_place};
use crate::doubt::Doubt;
use crate::scope::class_around;
use crate::syntax::ast::{ClassKind, Flags, Kind, N, Ns};
use oma_code_core::Why;

/// What a call calls.
#[derive(Clone, Copy)]
pub(super) enum Callee<'a> {
    Known(&'a Signature<'a>),
    /// A value that does not say what it takes.
    Dynamic,
    Unknown(Doubt<'a>),
}

impl<'a> Types<'_, 'a> {
    /// What a call, `new`, an annotation, a constant of an enum or the call of another constructor calls. The type
    /// arguments of the value in front of it are filled in.
    pub(super) fn callee(&mut self, call: N<'a>) -> Callee<'a> {
        let around = || class_around(call).ok_or(Doubt::undecided("no class is around this", ""));
        let found = match call.kind {
            Kind::Call {
                callee, type_args, ..
            }
            | Kind::Annotation {
                target: callee,
                type_args,
                ..
            } => return self.called(callee, type_args),
            Kind::New { ty, .. } => self.target(ty).and_then(|target| {
                self.constructor(target.class, target.args, target.constructor, call)
            }),
            Kind::EnumConstant(constant) => around().and_then(|class| {
                let args = self.arguments(constant.type_args);
                let name = constructor_name(constant.constructor);
                self.constructor(class, args, name, call)
            }),
            Kind::ConstructorCall { of_super, name, .. } => around().and_then(|class| {
                let name = constructor_name(name);
                if of_super {
                    self.constructor_above(class, name, call)
                } else {
                    self.constructor(class, Some(self.own_args(class)), name, call)
                }
            }),
            _ => Err(Doubt::undecided("this is no call", "")),
        };
        found.map_or_else(Callee::Unknown, Callee::Known)
    }

    fn called(&mut self, callee: N<'a>, type_args: Ns<'a>) -> Callee<'a> {
        let ty = self.value(callee);
        match self.resolved(ty) {
            Ty::Class(class, args) => {
                let args = args.or_else(|| self.arguments(type_args));
                let call = callee.parent().unwrap_or(callee);
                let found = self.constructor(class, args, "", call);
                found.map_or_else(Callee::Unknown, Callee::Known)
            }
            Ty::Function(signature) => Callee::Known(signature),
            Ty::Dynamic | Ty::AnyFunction | Ty::Never => Callee::Dynamic,
            Ty::Unknown(doubt) => Callee::Unknown(doubt),
            _ => {
                let look = self.look(ty, "call", false, callee);
                match self.value_of(look, "call") {
                    Ty::Function(signature) => Callee::Known(signature),
                    Ty::Unknown(doubt) => Callee::Unknown(doubt),
                    _ => Callee::Dynamic,
                }
            }
        }
    }

    // ---- constructors

    /// A constructor as a function that gives back a value of its class. `call` calls it.
    fn constructor(
        &mut self,
        class: N<'a>,
        args: Option<Tys<'a>>,
        name: &str,
        call: N<'a>,
    ) -> Result<&'a Signature<'a>, Doubt<'a>> {
        let world = self.world;
        let mut all = world.constructors(class).peekable();
        let has_none = all.peek().is_none();
        if let Some(constructor) = all.find(|one| one.name() == name) {
            return match self.declared(constructor) {
                Ty::Function(signature) => Ok(self.with_args(class, args, signature)),
                Ty::Unknown(doubt) => Err(doubt),
                _ => Err(Doubt::undecided("{} is no constructor", class.name())),
            };
        }
        let (_, given) = parts(call);
        if has_none && (!name.is_empty() || !given.is_empty()) && !is_extension(class) {
            // `class A = B with M;` has the constructors of `B`.
            let args = args.unwrap_or_else(|| self.own_args(class));
            let with = self.sub(class, args);
            let above = self.constructor_above(class, name, call)?;
            return Ok(world.arena.alloc(Signature {
                returns: Ty::Instance(class, args),
                params: self.fill_params(above.params, with),
                type_params: &[],
                bounds: &[],
            }));
        }
        if world.may_have(class, class.name()) {
            return Err(Doubt::undecided(
                "a constructor of {} was not understood",
                class.name(),
            ));
        }
        let implicit = name.is_empty().then(|| self.implicit(class, args));
        implicit.flatten().ok_or(Doubt::missing(
            "the constructor {} is not found",
            class.name(),
        ))
    }

    /// The same in the superclass of a class.
    pub(super) fn constructor_above(
        &mut self,
        class: N<'a>,
        name: &str,
        call: N<'a>,
    ) -> Result<&'a Signature<'a>, Doubt<'a>> {
        let (above, args) = self.superclass(class)?;
        self.constructor(above, Some(args), name, call)
    }

    fn superclass(&mut self, class: N<'a>) -> Result<(N<'a>, Tys<'a>), Doubt<'a>> {
        let above = match class.kind {
            Kind::Class(class) => class.extends,
            _ => None,
        };
        match above.map(|ty| self.written(ty)) {
            Some(Ty::Instance(class, args)) => Ok((class, args)),
            Some(ty) => Err(no_class(ty)),
            None => Err(Doubt::undecided("{} has no superclass", class.name())),
        }
    }

    /// The declaration of a constructor with a name. `class A = B with M;` has those of `B`.
    pub(super) fn constructor_named(&mut self, class: N<'a>, name: &str) -> Look<'a> {
        let world = self.world;
        let mut class = class;
        let mut seen = Vec::new();
        loop {
            let mut all = world.constructors(class).peekable();
            let has_none = all.peek().is_none();
            if let Some(one) = all.find(|one| one.name() == name) {
                return found(world.arena.list(&[one]), &[]);
            }
            let word = if name.is_empty() { class.name() } else { name };
            if world.may_have(class, word) {
                return Look::Unknown(not_understood(world.arena.text(word)));
            }
            if name.is_empty() && has_none {
                return Look::Given(world.arena.list(&[class]), Ty::Class(class, None));
            }
            seen.push(class);
            match self.superclass(class) {
                Ok((above, _)) if has_none && !seen.contains(&above) => class = above,
                Err(doubt) if has_none && doubt.why == Why::Missing => return Look::Unknown(doubt),
                _ => return Look::Nobody,
            }
        }
    }

    /// What the name of a constructor means in a type, in a constant of an enum, or behind `super` and `this`.
    pub fn constructor_in(&mut self, node: N<'a>) -> Look<'a> {
        let around = || class_around(node).ok_or(Doubt::undecided("no class is around this", ""));
        let named = match node.kind {
            Kind::NamedType { .. } => self
                .target(node)
                .map(|target| (target.class, target.constructor)),
            Kind::EnumConstant(constant) => {
                around().map(|class| (class, constructor_name(constant.constructor)))
            }
            Kind::ConstructorCall { of_super, name, .. } => around().and_then(|class| {
                let class = if of_super {
                    self.superclass(class)?.0
                } else {
                    class
                };
                Ok((class, constructor_name(name)))
            }),
            _ => Err(Doubt::undecided("this names no constructor", "")),
        };
        match named {
            Ok((class, name)) => self.constructor_named(class, name),
            Err(doubt) => Look::Unknown(doubt),
        }
    }

    /// What a class has that declares no constructor. An extension can be called with the value that it stands on.
    pub(super) fn implicit(
        &mut self,
        class: N<'a>,
        args: Option<Tys<'a>>,
    ) -> Option<&'a Signature<'a>> {
        let world = self.world;
        let is_extension = is_extension(class);
        if !is_extension && world.constructors(class).next().is_some() {
            return None;
        }
        let params = is_extension.then(|| Param {
            name: "",
            flags: Flags::NONE,
            declaration: None,
            ty: ParamType::Known(self.this(class)),
        });
        let signature = world.arena.alloc(Signature {
            returns: Ty::Instance(class, self.own_args(class)),
            params: world.arena.row(params.into_iter()),
            type_params: type_params(class),
            bounds: &[],
        });
        Some(self.with_args(class, args, signature))
    }

    /// With known type arguments nothing is left to find out.
    fn with_args(
        &self,
        class: N<'a>,
        args: Option<Tys<'a>>,
        signature: &'a Signature<'a>,
    ) -> &'a Signature<'a> {
        match args {
            Some(args) if !signature.type_params.is_empty() => {
                self.filled(signature, self.sub(class, args))
            }
            _ => signature,
        }
    }

    /// A signature whose own type parameters are known.
    pub(super) fn filled(&self, signature: &'a Signature<'a>, with: Sub<'a>) -> &'a Signature<'a> {
        self.world.arena.alloc(Signature {
            returns: self.fill(signature.returns, with),
            params: self.fill_params(signature.params, with),
            type_params: &[],
            bounds: &[],
        })
    }

    // ---- arguments

    /// The type that a call asks for in the place of an argument.
    pub(super) fn argument(&mut self, call: N<'a>, arg: N<'a>) -> Ty<'a> {
        let signature = match self.callee(call) {
            Callee::Known(signature) => signature,
            Callee::Dynamic => return Ty::Blank,
            Callee::Unknown(doubt) => return Ty::Unknown(doubt),
        };
        let Some(param) = parameter_of(signature, parts(call).1, arg) else {
            return Ty::Blank;
        };
        if let Some((left, name, _)) = call_on_number(call) {
            let left = self.value(left);
            if let Some(ty) = self.wanted_by_number(left, name, call) {
                return ty;
            }
        }
        let ty = self.type_of(param);
        let known = self.infer(call, signature, Some(arg));
        self.fill(ty, known)
    }

    /// The parameter that a label in a call means.
    pub fn labelled(&mut self, call: N<'a>, arg: N<'a>) -> Look<'a> {
        let signature = match self.callee(call) {
            Callee::Known(signature) => signature,
            Callee::Dynamic => return Look::Dynamic,
            Callee::Unknown(doubt) => return Look::Unknown(doubt),
        };
        match parameter_of(signature, parts(call).1, arg) {
            Some(param) => match param.declaration {
                Some(declaration) => found(self.world.arena.list(&[declaration]), &[]),
                None => {
                    let text = "{} belongs to one of several functions";
                    Look::Unknown(Doubt::undecided(text, param.name))
                }
            },
            None => Look::Nobody,
        }
    }

    /// The type of what a call gives back.
    pub(super) fn call(&mut self, call: N<'a>) -> Ty<'a> {
        match self.callee(call) {
            Callee::Known(signature) => {
                if let Some((left, name, others)) = call_on_number(call) {
                    let left = self.value(left);
                    if let Some(ty) = self.of_numbers(left, name, others, call) {
                        return ty;
                    }
                }
                let known = self.infer(call, signature, None);
                self.fill(signature.returns, known)
            }
            Callee::Dynamic => Ty::Dynamic,
            Callee::Unknown(doubt) => Ty::Unknown(doubt),
        }
    }

    /// Is it a value of exactly this class of `dart:core`?
    pub(super) fn is_a(&mut self, ty: Ty<'a>, class: &'static str) -> bool {
        matches!(ty, Ty::Instance(own, _) if self.is_core(own, class))
    }

    /// The library that a node stands in asks for a name.
    pub(super) fn ask(&mut self, name: &'a str, writes: bool, from: N<'a>) -> Ask<'a> {
        let file = self.world.file_of(from);
        Ask {
            name,
            writes,
            from: self.project.library(file),
        }
    }

    /// What a type, or an extension of it, has under a name.
    pub(super) fn look(
        &mut self,
        ty: Ty<'a>,
        name: &'a str,
        writes: bool,
        from: N<'a>,
    ) -> Look<'a> {
        let ask = self.ask(name, writes, from);
        match self.member(ty, ask) {
            Look::Nobody => self.extension(ty, name, writes, from),
            look => look,
        }
    }
}

fn is_extension(class: N) -> bool {
    is_kind(class, ClassKind::Extension)
}

/// The type arguments and the arguments of a call.
pub(super) fn parts<'a>(call: N<'a>) -> (Ns<'a>, Ns<'a>) {
    match call.kind {
        Kind::Call {
            type_args, args, ..
        }
        | Kind::Annotation {
            type_args, args, ..
        } => (type_args, args),
        Kind::New { args, .. } | Kind::ConstructorCall { args, .. } => (&[], args),
        Kind::EnumConstant(constant) => (constant.type_args, constant.args),
        _ => (&[], &[]),
    }
}

/// The parameter that takes an argument.
pub(super) fn parameter_of<'a>(
    signature: &'a Signature<'a>,
    args: Ns<'a>,
    arg: N<'a>,
) -> Option<&'a Param<'a>> {
    if let Kind::Argument { name, .. } = arg.kind {
        return by_label(signature.params, name.word());
    }
    let mut plain = args
        .iter()
        .filter(|arg| !matches!(arg.kind, Kind::Argument { .. }));
    let place = plain.position(|one| *one == arg)?;
    by_place(signature.params).nth(place)
}

/// The value behind a label, or the argument itself.
pub(super) fn value_of<'a>(arg: N<'a>) -> N<'a> {
    match arg.kind {
        Kind::Argument { value, .. } => value,
        _ => arg,
    }
}

/// The closure that an argument is.
pub(super) fn closure_in<'a>(arg: N<'a>) -> Option<N<'a>> {
    Some(value_of(arg)).filter(|value| matches!(value.kind, Kind::Closure(_)))
}
