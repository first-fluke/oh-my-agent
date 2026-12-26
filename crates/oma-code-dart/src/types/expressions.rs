//! Types of expressions, and what the names in them lead to.

use super::calls::Callee;
use super::classes::{Below, Look, Member, is_kind, serves};
use super::written::record_field;
use super::{Param, ParamType, Signature, Ty, Types, What, unknown};
use crate::doubt::Doubt;
use crate::project::Whose;
use crate::scope::{class_around, class_of};
use crate::syntax::ast::{ClassKind, Flags, ForHeader, Kind, Literal, N, Ns};
use crate::syntax::token::T;
use oma_code_core::Why;

/// What happens to a value where its name stands.
#[derive(Clone, Copy, PartialEq, Eq)]
enum How {
    Reads,
    Writes,
    /// `x += 1` and `x++`
    Both,
}

impl How {
    fn of(node: N) -> Self {
        match node.parent().map(|parent| parent.kind) {
            Some(Kind::Assignment { sign, target, .. }) if target == node => match sign {
                T::Eq => How::Writes,
                _ => How::Both,
            },
            Some(Kind::VariablePattern { assigns: true, .. }) => How::Writes,
            Some(Kind::For(each) | Kind::ForElement(each)) => match each.header {
                ForHeader::Each { target, .. } if target == node => How::Writes,
                _ => How::Reads,
            },
            Some(
                Kind::Unary {
                    sign: T::PlusPlus | T::MinusMinus,
                    ..
                }
                | Kind::Postfix {
                    sign: T::PlusPlus | T::MinusMinus,
                    ..
                },
            ) => How::Both,
            _ => How::Reads,
        }
    }
}

/// The name of a class is the class itself in front of a dot or of arguments. Everywhere else, also in parentheses, it is
/// a value of the type `Type`.
fn is_class(name: N) -> bool {
    let Some(parent) = name.parent() else {
        return false;
    };
    match parent.kind {
        Kind::Member { target, .. }
        | Kind::Call { callee: target, .. }
        | Kind::Instantiation { target, .. } => target == name && parent.start == name.start,
        Kind::Annotation { .. } => true,
        _ => false,
    }
}

impl<'a> Types<'_, 'a> {
    /// The type of an expression.
    pub fn value(&mut self, node: N<'a>) -> Ty<'a> {
        self.once(node, What::Value, |types| match types.find_value(node) {
            Ty::Class(..) if !is_class(node) => types.of_core("Type", &[]),
            ty => ty,
        })
    }

    fn find_value(&mut self, node: N<'a>) -> Ty<'a> {
        match node.kind {
            Kind::Name(word) => {
                let look = self.name(node);
                self.read_there(look, word, node)
            }
            Kind::Member { name, .. } => {
                let look = self.access(node);
                self.read_there(look, name.word(), node)
            }
            Kind::Shorthand { name } => {
                let look = self.shorthand(node);
                self.value_of(look, name.word())
            }
            Kind::Call { .. } | Kind::New { .. } => self.call(node),
            Kind::Instantiation { target, type_args } => {
                let args = self.arguments(type_args).unwrap_or_default();
                match self.value(target) {
                    Ty::Class(class, _) => Ty::Class(class, Some(args)),
                    Ty::Function(signature) if signature.type_params.len() == args.len() => {
                        let with = self.pairs(signature.type_params, args);
                        Ty::Function(self.filled(signature, with))
                    }
                    Ty::Unknown(doubt) => Ty::Unknown(doubt),
                    _ => unknown("this takes no type arguments", ""),
                }
            }
            Kind::Index { target, .. } => {
                let target = self.value(target);
                self.operator(target, "[]", node)
            }
            Kind::Cascade { target, .. } => self.value(target),
            Kind::CascadeTarget => {
                let target = node.ancestors().find_map(|around| match around.kind {
                    Kind::Cascade { target, .. } => Some(target),
                    _ => None,
                });
                target.map_or(Ty::Dynamic, |target| self.value(target))
            }
            Kind::Closure(function) => {
                let returns = self.result(node, function);
                Ty::Function(self.world.arena.alloc(Signature {
                    returns,
                    params: self.params(function.params),
                    type_params: function.type_params,
                    bounds: &[],
                }))
            }
            Kind::Unary { sign, operand } => match sign {
                T::Bang => self.of_core("bool", &[]),
                T::PlusPlus | T::MinusMinus => {
                    let ty = self.value(operand);
                    self.calculated(ty, &sign.text()[1..], None, node)
                }
                T::Minus => {
                    let ty = self.value(operand);
                    self.operator(ty, "unary-", node)
                }
                _ => {
                    let ty = self.value(operand);
                    self.operator(ty, sign.text(), node)
                }
            },
            Kind::Binary { sign, left, right } => match sign {
                T::EqEq | T::BangEq | T::AndAnd | T::OrOr => self.of_core("bool", &[]),
                T::QuestionQuestion => self.one_of(node, &[left, right]),
                _ => {
                    let left = self.value(left);
                    self.calculated(left, sign.text(), Some(right), node)
                }
            },
            Kind::Assignment {
                sign: T::Eq, value, ..
            } => self.value(value),
            Kind::Assignment {
                sign: T::QuestionQuestionEq,
                target,
                value,
            } => self.one_of(node, &[target, value]),
            Kind::Assignment {
                sign,
                target,
                value,
            } => {
                let left = self.value(target);
                self.calculated(left, without_eq(sign), Some(value), node)
            }
            Kind::Conditional { then, other, .. } => self.one_of(node, &[then, other]),
            Kind::SwitchExpression { cases, .. } => {
                let values = cases.iter().filter_map(|case| match case.kind {
                    Kind::Case(case) => case.body.first().copied(),
                    _ => None,
                });
                let values: Vec<N> = values.collect();
                self.one_of(node, &values)
            }
            Kind::Is { .. } => self.of_core("bool", &[]),
            Kind::As { ty, .. } => self.written(ty),
            Kind::Await(value) => {
                let ty = self.value(value);
                self.awaited(ty)
            }
            Kind::Throw(_) => Ty::Never,
            Kind::Literal(literal) => match literal {
                Literal::Null => Ty::Null,
                Literal::Bool => self.of_core("bool", &[]),
                Literal::Double => self.of_core("double", &[]),
                Literal::Int => self.whole_number(node),
            },
            Kind::Symbol(_) => self.of_core("Symbol", &[]),
            Kind::Text(_) => self.of_core("String", &[]),
            Kind::ListLiteral { items, .. } => {
                let items = self.items(items);
                self.literal(node, "List", &[items])
            }
            Kind::SetOrMap { items, .. } => self.set_or_map(node, items),
            Kind::Record(fields) => self.record(fields),
            Kind::This => match class_around(node) {
                Some(class) => {
                    let usual = self.this(class);
                    self.narrowed(node, usual)
                }
                None => unknown("no class is around this", ""),
            },
            Kind::Super => match class_around(node) {
                Some(class) => Ty::Super(class),
                None => unknown("no class is around this", ""),
            },
            Kind::Postfix { operand: value, .. }
            | Kind::NullElement(value)
            | Kind::Argument { value, .. }
            | Kind::PatternAssignment { value, .. } => self.value(value),
            Kind::Error => Ty::Unknown(Doubt::new(
                Why::Syntax,
                "the text here is not understood",
                "",
            )),
            _ => unknown("this is no expression", ""),
        }
    }

    // ---- names

    /// What a name with nothing in front of it means in an expression.
    pub fn name(&mut self, node: N<'a>) -> Look<'a> {
        let word = node.word();
        if let Some(found) = self.world.lexical(word, node) {
            return self.in_scope(node, found);
        }
        let file = self.world.file_of(node);
        let top = self.project.top_level(file, word, Whose::Anybody);
        if let Ok(found @ [_, ..]) = top {
            return Look::Found(Member { found, with: &[] });
        }
        // Nobody around it declares it, so `this.name` is meant.
        match (self.of_this(node), top) {
            (Look::Nobody, Err(doubt)) => Look::Unknown(doubt),
            (look, _) => look,
        }
    }

    /// What a name would mean with `this` in front of it.
    pub fn of_this(&mut self, node: N<'a>) -> Look<'a> {
        let Some(class) = class_around(node) else {
            return Look::Nobody;
        };
        let narrower = self.narrower_this(node, class);
        let this = narrower.unwrap_or_else(|| self.this(class));
        let look = self.used(this, node.word(), node);
        if matches!(look, Look::Nobody) && self.may_this_be_narrower(node) {
            return Look::Unknown(Doubt::narrowed(node.word()));
        }
        look
    }

    fn in_scope(&mut self, node: N<'a>, found: Ns<'a>) -> Look<'a> {
        let Some(&one) = found.first() else {
            // `values` in an enum
            let mut around = node.ancestors();
            let class = around.find(|node| is_kind(node, ClassKind::Enum));
            return class.map_or(Look::Nobody, |class| self.values(class));
        };
        if let Some(class) = class_of(one).filter(|_| !one.has(Flags::STATIC)) {
            // `set text(v) { if (text != v) … }`: the class declares one half, and the other one is further up.
            let how = How::of(node);
            let is_half = how != How::Writes && !serves(found, false)
                || how != How::Reads && !serves(found, true);
            // `if (this is Circle) area`: a `Circle` can have its own. That says nothing about members of an extension.
            let narrower = (!is_kind(class, ClassKind::Extension))
                .then(|| self.narrower_this(node, class))
                .flatten();
            if is_half || narrower.is_some() {
                let this = narrower.unwrap_or_else(|| Ty::Instance(class, self.own_args(class)));
                if let look @ Look::Found(_) = self.used(this, node.word(), node) {
                    return look;
                }
            }
        }
        Look::Found(Member { found, with: &[] })
    }

    /// What `target.name` means.
    pub fn access(&mut self, node: N<'a>) -> Look<'a> {
        let Kind::Member { target, name, .. } = node.kind else {
            return Look::Unknown(Doubt::undecided("this has no name behind a dot", ""));
        };
        let ty = self.value(target);
        let look = self.used(ty, name.word(), node);
        if matches!(look, Look::Nobody | Look::Dynamic) && self.may_be_narrower(target) {
            let text = "{} stands on a value of type dynamic that is tested near by";
            return Look::Unknown(match look {
                Look::Nobody => Doubt::narrowed(name.word()),
                _ => Doubt::undecided(text, name.word()),
            });
        }
        look
    }

    /// A name on a value, where it is read, written or both. The halves of a property can be declared in two classes.
    fn used(&mut self, ty: Ty<'a>, name: &'a str, node: N<'a>) -> Look<'a> {
        let how = How::of(node);
        let look = self.look(ty, name, how == How::Writes, node);
        if how != How::Both {
            return look;
        }
        match (look, self.look(ty, name, true, node)) {
            (Look::Found(reads), Look::Found(writes)) => {
                let more = writes.found.iter().filter(|one| !reads.found.contains(one));
                let found: Vec<N> = reads.found.iter().chain(more).copied().collect();
                let with = [reads.with, writes.with].concat();
                Look::Found(Member {
                    found: self.world.arena.list(&found),
                    with: self.world.arena.list(&with),
                })
            }
            _ => look,
        }
    }

    /// `.name`: a static member or a constructor of the class that the place asks for.
    pub fn shorthand(&mut self, node: N<'a>) -> Look<'a> {
        let Kind::Shorthand { name } = node.kind else {
            return Look::Unknown(Doubt::undecided("this is no name behind a dot", ""));
        };
        // `.a.b(c)`: what the place asks for counts for all of it.
        let mut whole = node;
        while let Some(parent) = whole.parent()
            && match parent.kind {
                Kind::Member { target, .. }
                | Kind::Call { callee: target, .. }
                | Kind::Index { target, .. }
                | Kind::Instantiation { target, .. }
                | Kind::Postfix {
                    sign: T::Bang,
                    operand: target,
                } => target == whole,
                _ => false,
            }
        {
            whole = parent;
        }
        let wanted = match whole.parent().map(|parent| parent.kind) {
            Some(Kind::Binary {
                sign: T::EqEq | T::BangEq,
                left,
                right,
            }) if right == whole => self.value(left),
            _ => self.expected(whole),
        };
        let mut wanted = self.resolved(wanted);
        while let Ty::Instance(class, &[value]) = wanted
            && self.is_future_or(class)
        {
            wanted = self.resolved(value);
        }
        match wanted {
            Ty::Instance(class, _) => {
                let ask = self.ask(name.word(), false, node);
                self.member(Ty::Class(class, None), ask)
            }
            Ty::Unknown(doubt) => Look::Unknown(doubt),
            _ => Look::Unknown(Doubt::undecided(
                "nothing around .{} says which class it belongs to",
                name.word(),
            )),
        }
    }

    // ---- what a name gives

    /// The type of a value that a name leads to.
    pub(super) fn value_of(&mut self, look: Look<'a>, name: &'a str) -> Ty<'a> {
        match look {
            Look::Found(member) => self.read_of(member),
            Look::Given(_, ty) | Look::Implied(ty) => ty,
            Look::Dynamic => Ty::Dynamic,
            Look::Nobody => Ty::Unknown(Doubt::nobody(name)),
            Look::Unknown(doubt) => Ty::Unknown(doubt),
        }
    }

    /// The same where the name stands: tests around it can make its type narrower.
    fn read_there(&mut self, look: Look<'a>, name: &'a str, node: N<'a>) -> Ty<'a> {
        let ty = self.value_of(look, name);
        match look {
            Look::Found(member) if member.found.first().is_some_and(|one| can_narrow(one)) => {
                self.narrowed(node, ty)
            }
            _ => ty,
        }
    }

    // ---- operators

    /// The operator that a sign means on a value. `unary-` stands for `-a`.
    pub(super) fn operator_of(&mut self, ty: Ty<'a>, sign: &'a str, node: N<'a>) -> Callee<'a> {
        let look = self.look(ty, sign, false, node);
        match self.value_of(look, sign) {
            Ty::Function(signature) => Callee::Known(signature),
            Ty::Unknown(doubt) => Callee::Unknown(doubt),
            _ => Callee::Dynamic,
        }
    }

    fn operator(&mut self, ty: Ty<'a>, sign: &'a str, node: N<'a>) -> Ty<'a> {
        match self.operator_of(ty, sign, node) {
            Callee::Known(signature) => signature.returns,
            Callee::Dynamic => Ty::Dynamic,
            Callee::Unknown(doubt) => Ty::Unknown(doubt),
        }
    }

    /// What an operator gives back. That of a number depends on the other side too; nothing there means 1.
    fn calculated(
        &mut self,
        left: Ty<'a>,
        sign: &'a str,
        right: Option<N<'a>>,
        node: N<'a>,
    ) -> Ty<'a> {
        let number = match right {
            Some(right) => self.of_numbers(left, sign, &[right], node),
            None => self.is_a(left, "int").then_some(left),
        };
        number.unwrap_or_else(|| self.operator(left, sign, node))
    }

    // ---- several values

    /// The type of one of several values. When the place wants what all of them are, but what they have in common is
    /// something else, it is what the place wants.
    fn one_of(&mut self, node: N<'a>, values: &[N<'a>]) -> Ty<'a> {
        let types: Vec<Ty> = values.iter().map(|value| self.value(value)).collect();
        let all = types
            .iter()
            .copied()
            .reduce(|one, other| self.lub(one, other));
        let Some(all) = all else {
            return unknown("there is no value here", "");
        };
        let wanted = self.expected(node);
        if !matches!(wanted, Ty::Blank | Ty::Unknown(_))
            && self.subtype(all, wanted) == Some(false)
            && types
                .iter()
                .all(|&ty| self.subtype(ty, wanted) == Some(true))
        {
            return self.grounded(wanted);
        }
        all
    }

    fn record(&mut self, fields: Ns<'a>) -> Ty<'a> {
        let mut place = 0;
        let mut types: Vec<Param> = Vec::new();
        for &field in fields {
            let ty = ParamType::Known(self.value(field));
            types.push(match field.kind {
                Kind::Argument { name, .. } => record_field(name.word(), true, ty),
                _ => {
                    place += 1;
                    record_field(self.place_name(place), false, ty)
                }
            });
        }
        Ty::Record(self.world.arena.row(types.into_iter()))
    }

    // ---- lists, sets and maps

    /// A literal of this class of `dart:core`. Its type arguments are written, or its place says them, or they are what
    /// all items have in common.
    fn literal(&mut self, node: N<'a>, class: &'static str, items: &[Vec<Ty<'a>>]) -> Ty<'a> {
        let wanted = self.wanted_items(node, class);
        let mut args = Vec::new();
        for (at, items) in items.iter().enumerate() {
            args.push(match wanted.get(at) {
                Some(&ty) if self.is_known(ty) => ty,
                _ => {
                    let all = items.iter().copied();
                    let all = all.reduce(|one, other| self.lub(one, other));
                    all.unwrap_or(Ty::Dynamic)
                }
            });
        }
        self.of_core(class, &args)
    }

    fn items(&mut self, items: Ns<'a>) -> Vec<Ty<'a>> {
        let mut types = Vec::new();
        for item in leaves(items) {
            types.push(match item.kind {
                Kind::Spread(value) => match self.value(value) {
                    Ty::Null => Ty::Never,
                    ty => self.inner(ty, "Iterable"),
                },
                _ => self.value(item),
            });
        }
        types
    }

    fn set_or_map(&mut self, node: N<'a>, items: Ns<'a>) -> Ty<'a> {
        let is_map = match self.is_map(node) {
            Some(is_map) => is_map,
            None => match self.spreads_a_map(items) {
                Ok(is_map) => is_map,
                Err(doubt) => return Ty::Unknown(doubt),
            },
        };
        if !is_map {
            let items = self.items(items);
            return self.literal(node, "Set", &[items]);
        }
        let (mut keys, mut values) = (Vec::new(), Vec::new());
        for item in leaves(items) {
            match item.kind {
                Kind::Entry { key, value } => {
                    keys.push(self.value(key));
                    values.push(self.value(value));
                }
                Kind::Spread(value) => {
                    let ty = self.value(value);
                    match (self.seen_as_core(ty, "Map").args(), ty) {
                        (Some(&[key, value]), _) => {
                            keys.push(key);
                            values.push(value);
                        }
                        (_, Ty::Null) => {}
                        (_, Ty::Dynamic | Ty::Unknown(_)) => {
                            keys.push(ty);
                            values.push(ty);
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
        }
        self.literal(node, "Map", &[keys, values])
    }

    /// Only the values in `{...a, ...b}` can say whether it is a map.
    fn spreads_a_map(&mut self, items: Ns<'a>) -> Result<bool, Doubt<'a>> {
        let mut doubt = None;
        for item in leaves(items) {
            let Kind::Spread(value) = item.kind else {
                continue;
            };
            let ty = self.value(value);
            match self.seen_as_core(ty, "Map") {
                Below::Yes(_) => return Ok(true),
                Below::No => return Ok(false),
                Below::Unsure(reason) => doubt = Some(reason),
            }
        }
        doubt.map_or(Ok(false), Err)
    }

    /// Is `{…}` a map? Nothing: its text and its place do not say it.
    pub(super) fn is_map(&mut self, node: N<'a>) -> Option<bool> {
        let Kind::SetOrMap { type_args, items } = node.kind else {
            return Some(false);
        };
        if !type_args.is_empty() {
            return Some(type_args.len() == 2);
        }
        let leaves = leaves(items);
        if leaves
            .iter()
            .any(|item| matches!(item.kind, Kind::Entry { .. }))
        {
            return Some(true);
        }
        if leaves
            .iter()
            .any(|item| !matches!(item.kind, Kind::Spread(_)))
        {
            return Some(false);
        }
        let wanted = self.expected(node);
        let wanted = self.without_future(wanted);
        if self.seen_as_core(wanted, "Map").args().is_some() {
            return Some(true);
        }
        if self.seen_as_core(wanted, "Iterable").args().is_some() {
            return Some(false);
        }
        items.is_empty().then_some(true)
    }
}

/// The sign that `+=` calculates with.
pub(super) fn without_eq(sign: T) -> &'static str {
    sign.text().trim_end_matches('=')
}

/// The items of a literal, with those that stand behind `if` and `for`.
fn leaves<'a>(items: Ns<'a>) -> Vec<N<'a>> {
    let mut found = Vec::new();
    for item in items {
        item.walk(|node| {
            let goes_on = matches!(node.kind, Kind::IfElement(_) | Kind::ForElement(_));
            if !goes_on && is_item(node) {
                found.push(node);
            }
            goes_on
        });
    }
    found
}

/// Not the condition of an `if` or the head of a `for`.
fn is_item(node: N) -> bool {
    match node.parent().map(|parent| parent.kind) {
        Some(Kind::IfElement(test)) => test.then == node || test.other == Some(node),
        Some(Kind::ForElement(each)) => each.body == node,
        _ => true,
    }
}

/// Can a test make the type of this narrower? A field can only be trusted when nobody else can stand in for it.
fn can_narrow(node: N) -> bool {
    if class_of(node).is_some() {
        return node.has(Flags::FINAL) && !node.has(Flags::STATIC) && node.name().starts_with('_');
    }
    match node.kind {
        Kind::Parameter(_) | Kind::VariablePattern { .. } => true,
        Kind::Variable { .. } => {
            matches!(node.parent().map(|list| list.kind), Some(Kind::Locals(_)))
        }
        _ => false,
    }
}
