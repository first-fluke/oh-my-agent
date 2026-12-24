//! Types of declarations: what is written there, what they inherit, or what their value is.

use super::calls::Callee;
use super::classes::{Look, Member, found, not_understood, serves};
use super::written::{constructor_name, type_params};
use super::{Param, ParamType, Signature, Ty, Types, What, by_label, by_place, unknown};
use crate::doubt::Doubt;
use crate::scope::{class_around, class_of};
use crate::syntax::ast::{
    Body, Constructor, Flags, ForHeader, Function, Kind, N, Ns, Parameter, Variables,
};

impl<'a> Types<'_, 'a> {
    /// The type of what a declaration declares. That of a getter is what it gives back, that of a setter what it takes.
    pub fn declared(&mut self, node: N<'a>) -> Ty<'a> {
        self.once(node, What::Declared, |types| types.find_declared(node))
    }

    fn find_declared(&mut self, node: N<'a>) -> Ty<'a> {
        match node.kind {
            Kind::Class(_) => Ty::Class(node, None),
            Kind::Alias(alias) => match self.class_named(node, None) {
                Some((class, args)) => Ty::Class(class, args),
                None => unknown("the typedef {} is no class", alias.name.word()),
            },
            Kind::TypeParameter { .. } => self.of_core("Type", &[]),
            Kind::Directive(_) => Ty::Prefix(node),
            Kind::EnumConstant(_) => match self.callee(node) {
                Callee::Known(signature) => {
                    let known = self.infer(node, signature, None);
                    self.fill(signature.returns, known)
                }
                _ => class_around(node).map_or(Ty::Dynamic, |class| self.this(class)),
            },
            Kind::Constructor(constructor) | Kind::Primary(constructor) => {
                self.constructed(node, constructor)
            }
            Kind::Function(function) if function.flags.has(Flags::GETTER) => {
                self.returned(node, function)
            }
            Kind::Function(function) if function.flags.has(Flags::SETTER) => {
                let param = function.params.first();
                param.map_or(Ty::Dynamic, |param| self.declared(param))
            }
            Kind::Function(function) => {
                let returns = self.returned(node, function);
                Ty::Function(self.world.arena.alloc(Signature {
                    returns,
                    params: self.params(function.params),
                    type_params: function.type_params,
                    bounds: &[],
                }))
            }
            Kind::Variable { value, .. } => self.variable(node, value),
            Kind::Parameter(param) => self.parameter(node, param),
            Kind::VariablePattern { ty: Some(ty), .. } => self.written(ty),
            Kind::VariablePattern { .. } => self.matched(node),
            _ => unknown("this declares nothing", ""),
        }
    }

    /// A constructor as a function that gives back a value of its class.
    fn constructed(&mut self, node: N<'a>, constructor: &'a Constructor<'a>) -> Ty<'a> {
        let Some(class) = class_around(node) else {
            return unknown("no class is around this", "");
        };
        Ty::Function(self.world.arena.alloc(Signature {
            returns: Ty::Instance(class, self.own_args(class)),
            params: self.params(constructor.params),
            type_params: type_params(class),
            bounds: &[],
        }))
    }

    pub(super) fn params(&self, nodes: Ns<'a>) -> &'a [Param<'a>] {
        self.world.arena.row(nodes.iter().map(|&node| Param {
            name: node.name(),
            flags: node.flags(),
            declaration: Some(node),
            ty: ParamType::Declared(node),
        }))
    }

    // ---- variables

    fn variable(&mut self, node: N<'a>, value: Option<N<'a>>) -> Ty<'a> {
        let Some(list) = node.parent() else {
            return unknown("this declares nothing", "");
        };
        let (Kind::Fields(Variables { ty, .. }) | Kind::Locals(Variables { ty, .. })) = list.kind
        else {
            return unknown("this declares nothing", "");
        };
        if let Some(ty) = ty {
            return self.written(ty);
        }
        match self.inherited(node) {
            Ok(Some(member)) => return self.read_of(member),
            Err(doubt) => return Ty::Unknown(doubt),
            Ok(None) => {}
        }
        if let Some(value) = value {
            return match self.value(value) {
                Ty::Null => Ty::Dynamic,
                ty => ty,
            };
        }
        match list.parent().map(|parent| parent.kind) {
            Some(Kind::For(each) | Kind::ForElement(each)) => match each.header {
                ForHeader::Each { target, of } if target == list => self.item_of(of, each.stream),
                _ => Ty::Dynamic,
            },
            _ => Ty::Dynamic,
        }
    }

    /// What a loop over this value gets.
    pub(super) fn item_of(&mut self, value: N<'a>, is_stream: bool) -> Ty<'a> {
        let ty = self.value(value);
        self.inner(ty, if is_stream { "Stream" } else { "Iterable" })
    }

    // ---- parameters

    fn parameter(&mut self, node: N<'a>, param: &'a Parameter<'a>) -> Ty<'a> {
        if let Some(ty) = param.ty {
            return self.written(ty);
        }
        if param.flags.has(Flags::THIS) {
            return match self.field_named(node, node.name()) {
                Some(field) => self.declared(field),
                None => Ty::Unknown(Doubt::missing("the field {} is not found", node.name())),
            };
        }
        if param.flags.has(Flags::SUPER) {
            return match self.super_parameter(node) {
                Ok(param) => self.type_of(param),
                Err(doubt) => Ty::Unknown(doubt),
            };
        }
        let around = node.parent();
        match around.map(|around| around.kind) {
            Some(Kind::Closure(function)) => match around {
                Some(closure) => self.closure_parameter(node, closure, function),
                None => Ty::Dynamic,
            },
            Some(Kind::Catch { ty, params, .. }) => match (params.first() == Some(&node), ty) {
                (true, Some(ty)) => self.written(ty),
                (true, None) => self.of_core("Object", &[]),
                (false, _) => self.of_core("StackTrace", &[]),
            },
            Some(Kind::Function(function)) => match around {
                Some(method) => self.method_parameter(node, method, function),
                None => Ty::Dynamic,
            },
            Some(Kind::Primary(_)) => self.declaring_parameter(node, param),
            _ => Ty::Dynamic,
        }
    }

    /// What `this.x` and `x = 1` in a constructor give a value to.
    pub fn field(&mut self, node: N<'a>, name: N<'a>) -> Look<'a> {
        let word = name.word();
        match (self.field_named(node, word), class_around(node)) {
            (Some(field), _) => found(self.world.arena.list(&[field]), &[]),
            (None, Some(class)) if self.world.may_have(class, word) => {
                Look::Unknown(not_understood(word))
            }
            _ => Look::Nobody,
        }
    }

    /// The field of the class around a node.
    pub fn field_named(&mut self, node: N<'a>, name: &str) -> Option<N<'a>> {
        let class = class_around(node)?;
        let mut all = self.world.member(class, name).iter().copied();
        all.find(|member| matches!(member.kind, Kind::Variable { .. } | Kind::Parameter(_)))
    }

    /// A parameter that is a field as well takes its type from what it overrides, or from its usual value.
    fn declaring_parameter(&mut self, node: N<'a>, param: &'a Parameter<'a>) -> Ty<'a> {
        match self.inherited(node) {
            Ok(Some(member)) => return self.read_of(member),
            Err(doubt) => return Ty::Unknown(doubt),
            Ok(None) => {}
        }
        match param.default {
            Some(value) if class_of(node).is_some() => match self.value(value) {
                Ty::Null => self.of_core("Object", &[]),
                ty => ty,
            },
            _ => Ty::Dynamic,
        }
    }

    fn method_parameter(
        &mut self,
        node: N<'a>,
        method: N<'a>,
        function: &'a Function<'a>,
    ) -> Ty<'a> {
        if function.flags.has(Flags::SETTER) {
            return match self.inherited(method) {
                Ok(Some(member)) => self.written_to(member),
                Ok(None) => Ty::Dynamic,
                Err(doubt) => Ty::Unknown(doubt),
            };
        }
        match self.overridden(method, function) {
            Ok(Some(signature)) => {
                let same = same_place(signature.params, function.params, node);
                same.map_or(Ty::Dynamic, |param| self.type_of(param))
            }
            Ok(None) => Ty::Dynamic,
            Err(doubt) => Ty::Unknown(doubt),
        }
    }

    fn closure_parameter(
        &mut self,
        node: N<'a>,
        closure: N<'a>,
        function: &'a Function<'a>,
    ) -> Ty<'a> {
        let wanted = self.expected(closure);
        match self.resolved(wanted) {
            Ty::Function(signature) => match same_place(signature.params, function.params, node) {
                Some(param) => {
                    let ty = self.type_of(param);
                    match self.grounded(ty) {
                        Ty::Null | Ty::Never => self.of_core("Object", &[]),
                        ty => ty,
                    }
                }
                None => Ty::Dynamic,
            },
            Ty::Unknown(doubt) => Ty::Unknown(doubt),
            _ => Ty::Dynamic,
        }
    }

    /// The parameter of the constructor above that `super.x` stands for.
    pub fn super_parameter(&mut self, node: N<'a>) -> Result<&'a Param<'a>, Doubt<'a>> {
        let nobody = Doubt::missing("no parameter for super.{} is found", node.name());
        let (Some(around), Some(class)) = (node.parent(), class_around(node)) else {
            return Err(nobody);
        };
        let (params, initializers) = match around.kind {
            Kind::Constructor(constructor) => (constructor.params, constructor.initializers),
            Kind::Primary(constructor) => {
                let members = self.world.members(class).list.iter();
                let body = members
                    .filter(|member| member.has(Flags::PRIMARY_BODY))
                    .find_map(|member| match member.kind {
                        Kind::Constructor(body) => Some(body.initializers),
                        _ => None,
                    });
                (constructor.params, body.unwrap_or_default())
            }
            _ => return Err(nobody),
        };
        let call = initializers
            .iter()
            .copied()
            .find(|one| matches!(one.kind, Kind::ConstructorCall { of_super: true, .. }));
        let (name, args) = match call.map(|call| call.kind) {
            Some(Kind::ConstructorCall { name, args, .. }) => (constructor_name(name), args),
            _ => ("", &[][..]),
        };
        let signature = self.constructor_above(class, name, call.unwrap_or(around))?;
        let found = if node.has(Flags::NAMED) {
            by_label(signature.params, node.name())
        } else {
            let given = args.iter();
            let given = given.filter(|arg| !matches!(arg.kind, Kind::Argument { .. }));
            let mut own = params
                .iter()
                .filter(|param| param.has(Flags::SUPER) && !param.has(Flags::NAMED));
            let place = own.position(|param| *param == node).unwrap_or_default();
            by_place(signature.params).nth(given.count() + place)
        };
        found.ok_or(nobody)
    }

    // ---- what is inherited

    /// What a member of a class overrides, as this class sees it.
    pub(super) fn inherited(&mut self, node: N<'a>) -> Result<Option<Member<'a>>, Doubt<'a>> {
        let Some(class) = class_of(node).filter(|_| !node.has(Flags::STATIC)) else {
            return Ok(None);
        };
        let mut ask = self.ask(node.name(), node.has(Flags::SETTER), node);
        let mut look = self.find_above(class, ask, &[], &mut Vec::new());
        if let Look::Found(member) = look
            && !serves(member.found, ask.writes)
        {
            // Only the other half is there.
            ask.writes = !ask.writes;
            look = self.find_above(class, ask, &[], &mut Vec::new());
        }
        match look {
            Look::Found(member) => Ok(Some(member)),
            // A class of others that nobody can read could have it. Who overrides something says so, as a rule.
            Look::Unknown(doubt) if says_override(node) => Err(doubt),
            _ => Ok(None),
        }
    }

    /// The method that this one overrides, with the type parameters of this one in it.
    fn overridden(
        &mut self,
        node: N<'a>,
        function: &'a Function<'a>,
    ) -> Result<Option<&'a Signature<'a>>, Doubt<'a>> {
        let Some(member) = self.inherited(node)? else {
            return Ok(None);
        };
        match self.read_of(member) {
            Ty::Function(above) if above.type_params.len() == function.type_params.len() => {
                let own = function.type_params.iter();
                let own: Vec<Ty> = own.map(|&param| Ty::Variable(param)).collect();
                Ok(Some(
                    self.filled(above, self.pairs(above.type_params, &own)),
                ))
            }
            Ty::Unknown(doubt) => Err(doubt),
            _ => Ok(None),
        }
    }

    // ---- what functions give back

    /// What a function or a getter gives back.
    pub(super) fn returned(&mut self, node: N<'a>, function: &'a Function<'a>) -> Ty<'a> {
        if let Some(ty) = function.returns {
            return self.written(ty);
        }
        if is_local(node) {
            return self.result(node, function);
        }
        if function.flags.has(Flags::SETTER) || function.word == "[]=" {
            return Ty::Void;
        }
        let found = if function.flags.has(Flags::GETTER) {
            let member = self.inherited(node);
            member.map(|member| member.map(|member| self.read_of(member)))
        } else {
            let above = self.overridden(node, function);
            above.map(|above| above.map(|above| above.returns))
        };
        match found {
            Ok(ty) => ty.unwrap_or(Ty::Dynamic),
            Err(doubt) => Ty::Unknown(doubt),
        }
    }

    /// What the body of a function should give back, as far as somebody else says it.
    fn imposed(&mut self, node: N<'a>) -> Ty<'a> {
        let ty = match node.kind {
            Kind::Function(function) if function.returns.is_none() && is_local(node) => Ty::Blank,
            Kind::Function(function) => self.returned(node, function),
            Kind::Constructor(_) => class_around(node).map_or(Ty::Blank, |class| self.this(class)),
            Kind::Closure(function) => {
                let wanted = self.expected(node);
                match self.resolved(wanted) {
                    Ty::Function(wanted)
                        if wanted.type_params.len() == function.type_params.len() =>
                    {
                        let own = function.type_params.iter();
                        let own: Vec<Ty> = own.map(|&param| Ty::Variable(param)).collect();
                        self.fill(wanted.returns, self.pairs(wanted.type_params, &own))
                    }
                    Ty::Unknown(doubt) => Ty::Unknown(doubt),
                    _ => Ty::Blank,
                }
            }
            _ => Ty::Blank,
        };
        if let Ty::Dynamic = ty { Ty::Blank } else { ty }
    }

    /// The type that every value should have which the body of a function gives back or yields.
    pub(super) fn wanted_in(&mut self, node: N<'a>) -> Ty<'a> {
        let imposed = self.imposed(node);
        let flags = node.flags();
        let (is_async, is_generator) = (flags.has(Flags::ASYNC), flags.has(Flags::GENERATOR));
        if matches!(imposed, Ty::Blank | Ty::Unknown(_)) || !is_async && !is_generator {
            return imposed;
        }
        if is_generator {
            let mut whole = imposed;
            while let Ty::Instance(class, &[value]) = whole
                && self.is_future_or(class)
            {
                whole = value;
            }
            return match self.inner(whole, if is_async { "Stream" } else { "Iterable" }) {
                Ty::Unknown(_) | Ty::Dynamic => Ty::Blank,
                item => item,
            };
        }
        let value = match self.resolved(imposed) {
            Ty::Instance(class, &[value]) if self.is_future_or(class) => value,
            Ty::Instance(class, &[value]) if self.is_core(class, "Future") => value,
            Ty::Void => Ty::Void,
            _ => self.of_core("Object", &[]),
        };
        self.future_or(value)
    }

    /// What a closure or a function inside of another one gives back, when nobody wrote it down.
    pub(super) fn result(&mut self, node: N<'a>, function: &'a Function<'a>) -> Ty<'a> {
        let is_async = function.flags.has(Flags::ASYNC);
        let is_generator = function.flags.has(Flags::GENERATOR);
        let mut given = Vec::new();
        match function.body {
            Body::None | Body::Skipped => return Ty::Dynamic,
            Body::Value(value) => given.push(self.value(value)),
            Body::Block(block) => {
                for statement in returns(block) {
                    given.push(match statement.kind {
                        Kind::Return(Some(value)) if !is_generator => self.value(value),
                        Kind::Yield { value, all: false } => self.value(value),
                        Kind::Yield { value, .. } => self.item_of(value, is_async),
                        _ => continue,
                    });
                }
                if given.is_empty() && !is_generator {
                    given.push(if self.exits(block) {
                        Ty::Never
                    } else {
                        Ty::Null
                    });
                }
            }
        }
        if is_async && !is_generator {
            given = given.iter().map(|&ty| self.awaited(ty)).collect();
        }
        let all = given.into_iter().reduce(|one, other| self.lub(one, other));
        let actual = all.unwrap_or(Ty::Dynamic);

        let wanted = self.wanted_in(node);
        let is_void = match wanted {
            Ty::Void => true,
            Ty::Instance(class, [Ty::Void]) => is_async && self.is_future_or(class),
            _ => false,
        };
        let result = if is_void {
            Ty::Void
        } else if matches!(wanted, Ty::Blank | Ty::Unknown(_))
            || self.subtype(actual, wanted) != Some(false)
        {
            actual
        } else {
            self.grounded(wanted)
        };
        match (is_async, is_generator) {
            (true, true) => self.of_core("Stream", &[result]),
            (false, true) => self.of_core("Iterable", &[result]),
            (true, false) => {
                let value = self.awaited(result);
                self.of_core("Future", &[value])
            }
            (false, false) => result,
        }
    }

    // ---- values of members

    /// The type of a value that is read from a member.
    pub(super) fn read_of(&mut self, member: Member<'a>) -> Ty<'a> {
        let mut all = member.found.iter();
        let reads = all.find(|one| !one.has(Flags::SETTER));
        self.of_half(member, reads)
    }

    /// The type of a value that a member can be given.
    pub(super) fn written_to(&mut self, member: Member<'a>) -> Ty<'a> {
        let writes = member
            .found
            .iter()
            .find(|one| serves(std::slice::from_ref(*one), true));
        self.of_half(member, writes)
    }

    fn of_half(&mut self, member: Member<'a>, half: Option<&N<'a>>) -> Ty<'a> {
        let Some(one) = half.or(member.found.first()) else {
            return unknown("this declares nothing", "");
        };
        match self.declared(one) {
            Ty::Function(signature)
                if !member.with.is_empty()
                    && matches!(one.kind, Kind::Constructor(_) | Kind::Primary(_)) =>
            {
                Ty::Function(self.filled(signature, member.with))
            }
            ty => self.fill(ty, member.with),
        }
    }
}

/// The parameter in another signature that stands for this one.
fn same_place<'a>(others: &'a [Param<'a>], own: Ns<'a>, node: N<'a>) -> Option<&'a Param<'a>> {
    if node.has(Flags::NAMED) {
        return by_label(others, node.name());
    }
    let mut own = own.iter().filter(|param| !param.has(Flags::NAMED));
    let place = own.position(|param| *param == node)?;
    by_place(others).nth(place)
}

/// Is it a function in a function?
fn is_local(node: N) -> bool {
    let around = node.parent().map(|parent| parent.kind);
    !matches!(around, None | Some(Kind::Class(_) | Kind::Unit))
}

/// The statements of a body that give something back. Those of functions in it are their own business.
fn returns<'a>(body: N<'a>) -> Vec<N<'a>> {
    let mut found = Vec::new();
    body.walk(|node| {
        if matches!(node.kind, Kind::Return(_) | Kind::Yield { .. }) {
            found.push(node);
        }
        !matches!(node.kind, Kind::Closure(_) | Kind::Function(_))
    });
    found
}

/// Does `@override` stand in front of this member?
fn says_override(node: N) -> bool {
    let meta = match (node.kind, node.parent().map(|parent| parent.kind)) {
        (Kind::Function(function), _) => function.meta,
        (Kind::Parameter(param), _) => param.meta,
        (_, Some(Kind::Fields(fields))) => fields.meta,
        _ => &[],
    };
    meta.iter().any(|one| match one.kind {
        Kind::Annotation { target, .. } => target.word() == "override",
        _ => false,
    })
}
