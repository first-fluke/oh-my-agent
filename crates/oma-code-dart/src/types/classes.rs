//! Classes: what stands above them, and which members their values have.

use super::{Signature, Sub, Ty, Types, Tys, unknown};
use crate::doubt::Doubt;
use crate::names;
use crate::project::Whose;
use crate::scope::class_of;
use crate::syntax::ast::{Class, ClassKind, Flags, Kind, N, Ns};
use crate::world::{L, is_final};

/// A name that is looked up on a value.
#[derive(Clone, Copy)]
pub struct Ask<'a> {
    pub name: &'a str,
    /// It is given a value, so a setter is wanted.
    pub writes: bool,
    /// The library that asks. It does not see names with `_` of others.
    pub from: L<'a>,
}

/// Declarations as somebody finds them on a type.
#[derive(Clone, Copy)]
pub struct Member<'a> {
    /// One declaration, or a getter and a setter.
    pub found: Ns<'a>,
    /// What the type parameters in it stand for.
    pub with: Sub<'a>,
}

/// What a name leads to.
#[derive(Clone, Copy)]
pub enum Look<'a> {
    Found(Member<'a>),
    /// Something of this type that a class has without declaring it, like `values` of an enum or a constructor. The class
    /// stands for it.
    Given(Ns<'a>, Ty<'a>),
    /// Something of this type that nobody declares, like a field of a record.
    Implied(Ty<'a>),
    Nobody,
    /// On a value of type `dynamic`: it can be anything with this name.
    Dynamic,
    Unknown(Doubt<'a>),
}

/// A member of a class with all that it overrides.
#[derive(Default)]
pub struct Family<'a> {
    /// It is the first.
    pub found: Vec<N<'a>>,
    /// Why it can override something else in the project.
    pub ours: Option<Doubt<'a>>,
    /// Why it can override something else in a package.
    pub others: Option<Doubt<'a>>,
}

/// How a class or the type of a value stands to a class that may be above it.
#[derive(Clone, Copy)]
pub(super) enum Below<'a> {
    /// With these type arguments of the upper class. For a class they are in terms of its own type parameters.
    Yes(Tys<'a>),
    No,
    /// Something above the class is not known.
    Unsure(Doubt<'a>),
}

impl<'a> Below<'a> {
    pub fn args(self) -> Option<Tys<'a>> {
        match self {
            Below::Yes(args) => Some(args),
            _ => None,
        }
    }
}

/// What every object has. No other name needs a look at the class `Object`.
const OF_OBJECT: [&str; 5] = ["hashCode", "runtimeType", "toString", "noSuchMethod", "=="];

impl<'a> Types<'_, 'a> {
    /// The types directly above a class. Whoever comes first wins: the mixins from the last to the first, the
    /// superclass, the interfaces.
    pub(super) fn above(&mut self, node: N<'a>) -> Tys<'a> {
        if let Some(known) = self.above.get(&node.id) {
            return known;
        }
        // Whoever comes back to it has gone round in a circle, which is a mistake in the text.
        self.above.insert(node.id, &[]);
        let Kind::Class(class) = node.kind else {
            return &[];
        };
        let mut all = Vec::new();
        let base = class.extends.map(|ty| self.written(ty));
        for mixin in class.with.iter().rev() {
            all.push(self.mixed_in(mixin, base));
        }
        all.extend(base);
        if class.kind == ClassKind::Enum {
            all.push(self.of_core("Enum", &[]));
        }
        for ty in class.on.iter().chain(class.implements) {
            all.push(self.written(ty));
        }
        if self.is_in_sdk(node) {
            // The SDK is whole: what it names and does not have is only there for those who make it.
            let object = self.of_core("Object", &[]);
            let missing = all.iter_mut().filter(|ty| matches!(ty, Ty::Unknown(_)));
            missing.for_each(|ty| *ty = object);
        }
        if class.kind == ClassKind::Extension {
            // What it stands on is not above it.
            all.clear();
        }
        let all = self.world.arena.list(&all);
        self.above.insert(node.id, all);
        all
    }

    /// `with M` where nobody wrote the type arguments of `M`: they follow from the superclass that `M` asks for.
    fn mixed_in(&mut self, mixin: N<'a>, base: Option<Ty<'a>>) -> Ty<'a> {
        let ty = self.written(mixin);
        if let (Ty::Instance(class, usual), Some(base)) = (ty, base)
            && let Kind::Class(declared) = class.kind
            && !declared.type_params.is_empty()
            && matches!(mixin.kind, Kind::NamedType { args: [], .. })
        {
            let on: Vec<Ty> = declared.on.iter().map(|ty| self.written(ty)).collect();
            let args = self.args_that_fit(declared.type_params, usual, base, &on);
            return Ty::Instance(class, args);
        }
        ty
    }

    // ---- below and above

    pub(super) fn below(&mut self, class: N<'a>, upper: N<'a>) -> Below<'a> {
        if class == upper {
            return Below::Yes(self.own_args(class));
        }
        let key = (class.id, upper.id);
        if let Some(&known) = self.below.get(&key) {
            return known;
        }
        self.below.insert(key, Below::No);
        let mut found = Below::No;
        for &ty in self.above(class) {
            let doubt = match ty {
                Ty::Instance(next, args) => match self.below(next, upper) {
                    Below::Yes(up) => {
                        found = Below::Yes(self.fill_all(up, self.sub(next, args)));
                        break;
                    }
                    Below::Unsure(doubt) => doubt,
                    Below::No => continue,
                },
                _ => no_class(ty),
            };
            if matches!(found, Below::No) {
                found = Below::Unsure(doubt);
            }
        }
        if !matches!(found, Below::Yes(_)) && self.is_core(upper, "Object") {
            found = Below::Yes(&[]);
        }
        self.below.insert(key, found);
        found
    }

    /// The type arguments that a value has when it is taken as one of `upper`.
    pub(super) fn seen_as(&mut self, ty: Ty<'a>, upper: N<'a>) -> Below<'a> {
        match self.resolved(ty) {
            Ty::Instance(class, args) => match self.below(class, upper) {
                Below::Yes(up) => Below::Yes(self.fill_all(up, self.sub(class, args))),
                other => other,
            },
            Ty::Unknown(doubt) => Below::Unsure(doubt),
            _ => Below::No,
        }
    }

    /// The same for a class of `dart:core`.
    pub(super) fn seen_as_core(&mut self, ty: Ty<'a>, upper: &'static str) -> Below<'a> {
        match self.of_core(upper, &[]) {
            Ty::Instance(upper, _) => self.seen_as(ty, upper),
            ty => Below::Unsure(no_class(ty)),
        }
    }

    /// The first type argument of a value that is taken as one of this class of `dart:core`: what a loop gets.
    pub(super) fn inner(&mut self, ty: Ty<'a>, class: &'static str) -> Ty<'a> {
        match (self.seen_as_core(ty, class), self.resolved(ty)) {
            (Below::Yes(&[item]), _) => item,
            (Below::Unsure(doubt), _) => Ty::Unknown(doubt),
            (_, Ty::Dynamic) => Ty::Dynamic,
            _ => unknown("this is no {}", class),
        }
    }

    // ---- `FutureOr`

    pub(super) fn is_future_or(&mut self, class: N<'a>) -> bool {
        self.is_core(class, "FutureOr")
    }

    pub(super) fn future_or(&mut self, value: Ty<'a>) -> Ty<'a> {
        self.of_core("FutureOr", &[value])
    }

    /// The type of the values themselves for a place that also takes futures of them.
    pub(super) fn without_future(&mut self, ty: Ty<'a>) -> Ty<'a> {
        let mut ty = self.resolved(ty);
        while let Ty::Instance(class, &[value]) = ty
            && self.is_future_or(class)
        {
            ty = self.resolved(value);
        }
        ty
    }

    /// The type of `this` in a class.
    pub(super) fn this(&mut self, node: N<'a>) -> Ty<'a> {
        match node.kind {
            Kind::Class(Class {
                kind: ClassKind::Extension,
                on: [on, ..],
                ..
            }) => self.written(on),
            _ => Ty::Instance(node, self.own_args(node)),
        }
    }

    /// The declarations of a member's name in its class and in everything above it.
    pub fn family(&mut self, member: N<'a>) -> Family<'a> {
        let ask = self.ask(member.name(), false, member);
        let mut family = Family::default();
        let mut classes: Vec<N> = class_of(member).into_iter().collect();
        if OF_OBJECT.contains(&ask.name) {
            classes.extend(self.core("Object"));
        }
        let mut next = 0;
        while let Some(&class) = classes.get(next) {
            next += 1;
            family.found.extend(self.own_members(class, ask));
            let mut is_whole = true;
            for &ty in self.above(class) {
                match ty {
                    Ty::Instance(above, _) if classes.contains(&above) => {}
                    Ty::Instance(above, _) => classes.push(above),
                    _ => is_whole = false,
                }
            }
            if let (Kind::Class(class), false) = (class.kind, is_whole) {
                let lists = [class.with, class.on, class.implements];
                let all = class.extends.iter().chain(lists.into_iter().flatten());
                for ty in all.copied() {
                    let Ty::Unknown(doubt) = self.written(ty) else {
                        continue;
                    };
                    let slot = if self.may_be_ours(ty) {
                        &mut family.ours
                    } else {
                        &mut family.others
                    };
                    slot.get_or_insert(doubt);
                }
            }
        }
        family
    }

    /// Can a type that is not found be one of the project? A package that is not there has none of them.
    fn may_be_ours(&mut self, ty: N<'a>) -> bool {
        let Kind::NamedType { name, .. } = ty.kind else {
            return true;
        };
        let ours = names::by_scope(&mut self.project, name, Whose::Ours);
        !matches!(ours, Some(Ok([])))
    }

    // ---- members

    /// What a type itself has under this name. Extensions are not asked.
    pub(super) fn member(&mut self, ty: Ty<'a>, ask: Ask<'a>) -> Look<'a> {
        let of_object = OF_OBJECT.contains(&ask.name);
        match self.resolved(ty) {
            // Only what both a value and a future of it have.
            Ty::Instance(class, _) if self.is_future_or(class) && !of_object => Look::Nobody,
            Ty::Instance(class, args) => {
                let with = self.sub(class, args);
                self.find(class, ask, with, &mut Vec::new())
            }
            Ty::Super(class) => {
                // What a class only implements is no part of it.
                let all = self.above(class);
                let own = &all[..all.len() - implemented(class)];
                self.find_in(class, own, ask, &[], &mut Vec::new())
            }
            Ty::Class(class, args) => self.of_class(class, args, ask),
            Ty::Prefix(import) => self.of_import(import, ask),
            Ty::Function(_) if ask.name == "call" => Look::Implied(ty),
            Ty::Function(_) | Ty::AnyFunction => self.of_core_class("Function", ask),
            Ty::Record(fields) => match fields.iter().find(|field| field.name == ask.name) {
                Some(field) => Look::Implied(self.type_of(field)),
                None => self.of_core_class("Record", ask),
            },
            Ty::Null => self.of_core_class("Null", ask),
            Ty::Dynamic if of_object => self.of_core_class("Object", ask),
            Ty::Dynamic => Look::Dynamic,
            Ty::Unknown(doubt) => Look::Unknown(doubt),
            Ty::Void | Ty::Never | Ty::Blank | Ty::Variable(_) => {
                Look::Unknown(Doubt::undecided("{} stands on nothing", ask.name))
            }
        }
    }

    /// What values have that are no instances of a class in the text.
    fn of_core_class(&mut self, class: &'static str, ask: Ask<'a>) -> Look<'a> {
        if !OF_OBJECT.contains(&ask.name) {
            return Look::Nobody;
        }
        match self.of_core(class, &[]) {
            Ty::Instance(class, _) => self.find(class, ask, &[], &mut Vec::new()),
            ty => Look::Unknown(no_class(ty)),
        }
    }

    /// `A.name`: a static member or a constructor. Static members are not inherited.
    fn of_class(&mut self, class: N<'a>, args: Option<Tys<'a>>, ask: Ask<'a>) -> Look<'a> {
        let world = self.world;
        let own = world.member(class, ask.name).iter().copied();
        let own: Vec<N> = own.filter(|member| member.has(Flags::STATIC)).collect();
        if !own.is_empty() {
            return found(world.arena.list(&own), &[]);
        }
        let name = if ask.name == "new" { "" } else { ask.name };
        match self.constructor_named(class, name) {
            Look::Found(one) => {
                let with = args.map_or(&[][..], |args| self.sub(class, args));
                return found(one.found, with);
            }
            Look::Unknown(doubt) => return Look::Unknown(doubt),
            _ => {}
        }
        if name.is_empty() {
            return match self.implicit(class, args) {
                Some(signature) => Look::Given(world.arena.list(&[class]), Ty::Function(signature)),
                None => Look::Nobody,
            };
        }
        if name == "values" && is_kind(class, ClassKind::Enum) {
            return self.values(class);
        }
        self.of_core_class("Type", ask)
    }

    /// `values` of an enum.
    pub(super) fn values(&mut self, class: N<'a>) -> Look<'a> {
        let this = self.this(class);
        let list = self.of_core("List", &[this]);
        Look::Given(self.world.arena.list(&[class]), list)
    }

    fn of_import(&mut self, import: N<'a>, ask: Ask<'a>) -> Look<'a> {
        let file = self.world.file_of(import);
        let prefix = Some(import.name());
        let given = self
            .project
            .imported(file, prefix, ask.name, Whose::Anybody);
        match given {
            Ok([]) if ask.name == "loadLibrary" => {
                let returns = self.of_core("Future", &[Ty::Void]);
                Look::Implied(Ty::Function(self.world.arena.alloc(Signature {
                    returns,
                    params: &[],
                    type_params: &[],
                    bounds: &[],
                })))
            }
            Ok([]) => Look::Nobody,
            Ok(all) => found(all, &[]),
            Err(doubt) => Look::Unknown(doubt),
        }
    }

    /// A member of the values of a class: its own, or one from above.
    pub(super) fn find(
        &mut self,
        class: N<'a>,
        ask: Ask<'a>,
        with: Sub<'a>,
        seen: &mut Vec<N<'a>>,
    ) -> Look<'a> {
        if seen.contains(&class) {
            return Look::Nobody;
        }
        seen.push(class);
        let own = self.own_members(class, ask);
        if own.is_empty() {
            if self.world.may_have(class, sign(ask.name)) {
                return Look::Unknown(not_understood(ask.name));
            }
            return self.find_above(class, ask, with, seen);
        }
        if !serves(own, ask.writes) {
            // The class declares only the other half, like `set last` in `List`: the getter is further up.
            for &ty in self.above(class) {
                if let Ty::Instance(next, args) = ty {
                    let up = self.sub(next, self.fill_all(args, with));
                    if let Look::Found(member) = self.find(next, ask, up, seen)
                        && serves(member.found, ask.writes)
                    {
                        return Look::Found(member);
                    }
                }
            }
        }
        found(own, with)
    }

    /// What a class itself declares for its values.
    pub(super) fn own_members(&mut self, class: N<'a>, ask: Ask<'a>) -> Ns<'a> {
        let is_hidden = ask.name.starts_with('_') && {
            let file = self.world.file_of(class);
            self.project.library(file) != ask.from
        };
        if is_hidden {
            return &[];
        }
        let all = self.world.member(class, sign(ask.name));
        let is_meant = |member: &&N<'a>| {
            !member.has(Flags::STATIC)
                && match member.kind {
                    // `-a` and `a - b` are two operators with one sign.
                    Kind::Function(function) if function.word == "-" => {
                        function.params.is_empty() == (ask.name == "unary-")
                    }
                    _ => true,
                }
        };
        if all.iter().all(|member| is_meant(&member)) {
            return all;
        }
        let own = all.iter().filter(is_meant);
        self.world.arena.list(&own.copied().collect::<Vec<_>>())
    }

    /// A member that a class has from above.
    pub(super) fn find_above(
        &mut self,
        class: N<'a>,
        ask: Ask<'a>,
        with: Sub<'a>,
        seen: &mut Vec<N<'a>>,
    ) -> Look<'a> {
        let all = self.above(class);
        self.find_in(class, all, ask, with, seen)
    }

    fn find_in(
        &mut self,
        class: N<'a>,
        above: Tys<'a>,
        ask: Ask<'a>,
        with: Sub<'a>,
        seen: &mut Vec<N<'a>>,
    ) -> Look<'a> {
        let mixins = match class.kind {
            Kind::Class(class) => class.with.len(),
            _ => 0,
        };
        let mut doubt = None;
        let mut later = Vec::new();
        for (at, &ty) in above.iter().enumerate() {
            let Ty::Instance(next, args) = ty else {
                doubt = doubt.or(Some(no_class(ty)));
                continue;
            };
            let up = self.sub(next, self.fill_all(args, with));
            // What a mixin only takes from its own superclass is served by the class that it is mixed into.
            if at < mixins && !serves(self.own_members(next, ask), ask.writes) {
                later.push((next, up));
                continue;
            }
            match self.find(next, ask, up, seen) {
                Look::Unknown(reason) => doubt = doubt.or(Some(reason)),
                Look::Nobody => {}
                look => return look,
            }
        }
        for (next, up) in later {
            match self.find(next, ask, up, seen) {
                Look::Unknown(reason) => doubt = doubt.or(Some(reason)),
                Look::Nobody => {}
                look => return look,
            }
        }
        if let Some(doubt) = doubt {
            return Look::Unknown(doubt);
        }
        if !OF_OBJECT.contains(&ask.name) || is_kind(class, ClassKind::Extension) {
            return Look::Nobody;
        }
        match self.of_core("Object", &[]) {
            Ty::Instance(object, _) => self.find(object, ask, &[], seen),
            ty => Look::Unknown(no_class(ty)),
        }
    }
}

pub(super) fn found<'a>(found: Ns<'a>, with: Sub<'a>) -> Look<'a> {
    Look::Found(Member { found, with })
}

/// Does one of these declarations serve reading, or with `writes` writing?
pub(super) fn serves(found: Ns, writes: bool) -> bool {
    found.iter().any(|member| match member.kind {
        _ if !writes => !member.has(Flags::SETTER),
        Kind::Variable { .. } | Kind::Parameter(_) => !is_final(member),
        _ => member.has(Flags::SETTER),
    })
}

pub(super) fn is_kind(node: N, kind: ClassKind) -> bool {
    matches!(node.kind, Kind::Class(class) if class.kind == kind)
}

/// Why a type that should be a class is none.
pub(super) fn no_class(ty: Ty<'_>) -> Doubt<'_> {
    match ty {
        Ty::Unknown(doubt) => doubt,
        Ty::Variable(variable) => Doubt::undecided("{} is no class", variable.name()),
        _ => Doubt::undecided("a type above the class is no class", ""),
    }
}

pub(super) fn not_understood(name: &str) -> Doubt<'_> {
    Doubt::new(
        oma_code_core::Why::Syntax,
        "{} stands in a part of a class that was not understood",
        name,
    )
}

/// How the name of an operator is written: `unary-` stands for `-a`.
pub(super) fn sign(name: &str) -> &str {
    if name == "unary-" { "-" } else { name }
}

/// How many types a class only implements. They come last above it.
fn implemented(class: N) -> usize {
    match class.kind {
        Kind::Class(class) => class.implements.len(),
        _ => 0,
    }
}
