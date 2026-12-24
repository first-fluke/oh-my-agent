//! Static types of expressions, worked out when somebody needs them.
//!
//! What was not found out is [`Ty::Unknown`] and says why; nobody may conclude anything from it. Whether a value can be
//! null is not looked at: `T?` counts as `T`.

mod calls;
mod classes;
mod declared;
mod expected;
mod expressions;
mod extensions;
mod guess;
mod numbers;
mod patterns;
mod promotion;
mod relations;
mod written;

use std::cell::Cell;

use rustc_hash::{FxHashMap, FxHashSet};

pub use classes::{Family, Look};

use crate::doubt::Doubt;
use crate::project::Project;
use crate::syntax::ast::{Flags, N, Ns};
use crate::world::World;

pub type Tys<'a> = &'a [Ty<'a>];
/// What type parameters stand for.
pub type Sub<'a> = &'a [(N<'a>, Ty<'a>)];

#[derive(Clone, Copy)]
pub enum Ty<'a> {
    /// A value of a class, mixin, enum or extension type, with its type arguments.
    Instance(N<'a>, Tys<'a>),
    Function(&'a Signature<'a>),
    /// Fields without a name are called `$1`, `$2` and so on.
    Record(&'a [Param<'a>]),
    /// A type parameter.
    Variable(N<'a>),
    /// Not a value: a class that is named, and its type arguments when they are written.
    Class(N<'a>, Option<Tys<'a>>),
    /// Not a value: the prefix of an import.
    Prefix(N<'a>),
    /// `super` in this class.
    Super(N<'a>),
    Dynamic,
    Void,
    Null,
    Never,
    /// `Function`, which does not say what it takes.
    AnyFunction,
    /// Nobody says anything about it: a place that expects no type, or a type argument that is still to be found.
    Blank,
    Unknown(Doubt<'a>),
}

pub struct Signature<'a> {
    pub returns: Ty<'a>,
    pub params: &'a [Param<'a>],
    pub type_params: Ns<'a>,
    /// What the type parameters around it stand for in the bounds of its own.
    bounds: Sub<'a>,
}

/// A parameter of a function, or a field of a record.
pub struct Param<'a> {
    pub name: &'a str,
    pub flags: Flags,
    /// Where it is declared. Nothing for a field of a record, and for a parameter that stands for those of two functions.
    pub declaration: Option<N<'a>>,
    ty: ParamType<'a>,
}

/// Most calls never need the types of all parameters, so they are worked out when somebody asks.
enum ParamType<'a> {
    Known(Ty<'a>),
    Written(N<'a>),
    Declared(N<'a>),
    /// That of another parameter, with type arguments filled in.
    Filled {
        like: &'a Param<'a>,
        with: Sub<'a>,
        known: Cell<Option<Ty<'a>>>,
    },
}

/// What can be asked about a node.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum What {
    /// The type that is written there.
    Written,
    /// The type of what it declares.
    Declared,
    /// The type of its value.
    Value,
    /// The type that its place asks for.
    Expected,
}

/// The types of one project.
pub struct Types<'w, 'a> {
    pub project: Project<'w, 'a>,
    world: &'w World<'a>,
    known: FxHashMap<(u32, What), Ty<'a>>,
    above: FxHashMap<u32, Tys<'a>>,
    below: FxHashMap<(u32, u32), classes::Below<'a>>,
    depths: FxHashMap<u32, u32>,
    core: FxHashMap<&'static str, Option<N<'a>>>,
    tests: promotion::Tests<'a>,
    /// Lists of type parameters and typedefs that are being looked at, against going round in circles.
    open: FxHashSet<u32>,
    /// What is being worked out, with its depth.
    busy: FxHashMap<(u32, What), usize>,
    /// The outermost of them that something further in has come back to.
    circle: usize,
    steps: u32,
    is_over: bool,
}

/// A text can nest as deeply as it is long, for example in `a + b + c`.
const DEEPEST: usize = 2000;

const NO_CIRCLE: usize = usize::MAX;

impl<'w, 'a> Types<'w, 'a> {
    pub fn new(project: Project<'w, 'a>) -> Self {
        Types {
            world: project.world,
            project,
            known: FxHashMap::default(),
            above: FxHashMap::default(),
            below: FxHashMap::default(),
            depths: FxHashMap::default(),
            core: FxHashMap::default(),
            tests: FxHashMap::default(),
            open: FxHashSet::default(),
            busy: FxHashMap::default(),
            circle: NO_CIRCLE,
            steps: 0,
            is_over: false,
        }
    }

    /// Works something out, unless it is known already. What needs itself on its way stays unknown.
    fn once(&mut self, node: N<'a>, what: What, find: impl FnOnce(&mut Self) -> Ty<'a>) -> Ty<'a> {
        let key = (node.id, what);
        if let Some(&known) = self.known.get(&key) {
            return known;
        }
        if let Some(&depth) = self.busy.get(&key) {
            self.circle = self.circle.min(depth);
            return unknown("the types here need each other", "");
        }
        let depth = self.busy.len();
        if depth == DEEPEST {
            return unknown("the text is nested too deeply here", "");
        }
        if self.step() {
            return unknown("the question is over", "");
        }
        self.busy.insert(key, depth);
        let around = std::mem::replace(&mut self.circle, NO_CIRCLE);
        let ty = find(self);
        self.busy.remove(&key);
        // A circle that leads further out can have another end when it is asked from there.
        if self.circle >= depth {
            self.known.insert(key, ty);
            self.circle = NO_CIRCLE;
        }
        self.circle = self.circle.min(around);
        ty
    }

    /// Counts the work, and looks now and then whether the question may go on.
    fn step(&mut self) -> bool {
        self.steps += 1;
        if self.steps.is_multiple_of(1024) {
            self.is_over |= self.world.context.check().is_err();
        }
        self.is_over
    }

    // ---- classes of the SDK

    fn is_in_sdk(&self, node: N<'a>) -> bool {
        let file = self.world.file_of(node);
        self.project.packages.in_sdk(self.world, file).is_some()
    }

    /// A class of `dart:core`, or the only one that types need from another library.
    fn core(&mut self, name: &'static str) -> Option<N<'a>> {
        if let Some(&known) = self.core.get(name) {
            return known;
        }
        let library = if name == "FutureOr" { "async" } else { "core" };
        let class = self.project.of_sdk(library, name);
        self.core.insert(name, class);
        class
    }

    fn of_core(&mut self, name: &'static str, args: &[Ty<'a>]) -> Ty<'a> {
        match self.core(name) {
            Some(class) => Ty::Instance(class, self.world.arena.list(args)),
            None => Ty::Unknown(Doubt::missing("{} of the Dart SDK is not found", name)),
        }
    }

    fn is_core(&mut self, class: N<'a>, name: &'static str) -> bool {
        class.name() == name && self.core(name) == Some(class)
    }

    // ---- type arguments

    fn pairs(&self, params: Ns<'a>, args: &[Ty<'a>]) -> Sub<'a> {
        let pairs = params.iter().copied().zip(args.iter().copied());
        self.world.arena.list(&pairs.collect::<Vec<_>>())
    }

    /// The type with its type parameters replaced.
    fn fill(&self, ty: Ty<'a>, with: Sub<'a>) -> Ty<'a> {
        if with.is_empty() {
            return ty;
        }
        let arena = self.world.arena;
        match ty {
            Ty::Variable(variable) => {
                let found = with.iter().find(|(param, _)| *param == variable);
                found.map_or(ty, |&(_, ty)| ty)
            }
            Ty::Instance(class, args) => Ty::Instance(class, self.fill_all(args, with)),
            Ty::Class(class, Some(args)) => Ty::Class(class, Some(self.fill_all(args, with))),
            Ty::Function(signature) => {
                let bounds = if signature.type_params.is_empty() {
                    &[]
                } else {
                    let own = signature.bounds.iter();
                    let own = own.map(|&(param, ty)| (param, self.fill(ty, with)));
                    arena.list(&own.chain(with.iter().copied()).collect::<Vec<_>>())
                };
                Ty::Function(arena.alloc(Signature {
                    returns: self.fill(signature.returns, with),
                    params: self.fill_params(signature.params, with),
                    type_params: signature.type_params,
                    bounds,
                }))
            }
            Ty::Record(fields) => Ty::Record(self.fill_params(fields, with)),
            _ => ty,
        }
    }

    fn fill_all(&self, args: Tys<'a>, with: Sub<'a>) -> Tys<'a> {
        if with.is_empty() || args.is_empty() {
            return args;
        }
        let args: Vec<Ty> = args.iter().map(|&ty| self.fill(ty, with)).collect();
        self.world.arena.list(&args)
    }

    fn fill_params(&self, params: &'a [Param<'a>], with: Sub<'a>) -> &'a [Param<'a>] {
        let filled = params.iter().map(|like| Param {
            name: like.name,
            flags: like.flags,
            declaration: like.declaration,
            ty: match like.ty {
                ParamType::Known(ty) => ParamType::Known(self.fill(ty, with)),
                _ => ParamType::Filled {
                    like,
                    with,
                    known: Cell::new(None),
                },
            },
        });
        self.world.arena.row(filled)
    }

    /// The type of a parameter or of a field.
    pub fn type_of(&mut self, param: &'a Param<'a>) -> Ty<'a> {
        match &param.ty {
            ParamType::Known(ty) => *ty,
            ParamType::Written(node) => self.written(node),
            ParamType::Declared(node) => self.declared(node),
            ParamType::Filled { like, with, known } => {
                if let Some(ty) = known.get() {
                    return ty;
                }
                let around = std::mem::replace(&mut self.circle, NO_CIRCLE);
                let ty = self.type_of(like);
                let ty = self.fill(ty, with);
                if self.circle == NO_CIRCLE {
                    known.set(Some(ty));
                }
                self.circle = self.circle.min(around);
                ty
            }
        }
    }
}

fn unknown<'a>(text: &'static str, name: &'a str) -> Ty<'a> {
    Ty::Unknown(Doubt::undecided(text, name))
}

/// The parameters that arguments without a label go to.
fn by_place<'a>(params: &'a [Param<'a>]) -> impl DoubleEndedIterator<Item = &'a Param<'a>> {
    params.iter().filter(|param| !param.flags.has(Flags::NAMED))
}

/// The parameter for a label. `this._x` is called `x` from outside.
fn by_label<'a>(params: &'a [Param<'a>], label: &str) -> Option<&'a Param<'a>> {
    let mut named = params.iter().filter(|param| param.flags.has(Flags::NAMED));
    named.clone().find(|param| param.name == label).or_else(|| {
        named.find(|param| {
            param.name.strip_prefix('_') == Some(label)
                && param.flags.has(Flags::THIS | Flags::DECLARING)
        })
    })
}
