//! Types as they are written down.

use super::{Param, ParamType, Signature, Sub, Ty, Types, Tys, What, unknown};
use crate::doubt::Doubt;
use crate::names;
use crate::project::{Found, Whose};
use crate::syntax::ast::{Alias, Flags, Kind, N, Ns};

/// What `new`, `const` or a redirecting factory names.
pub struct Target<'a> {
    pub class: N<'a>,
    /// Nothing: they are not written, and have to be found out.
    pub args: Option<Tys<'a>>,
    /// Empty for the unnamed constructor.
    pub constructor: &'a str,
}

impl<'a> Types<'_, 'a> {
    /// The type that is written in this node.
    pub fn written(&mut self, node: N<'a>) -> Ty<'a> {
        let key = (node.id, What::Written);
        if let Some(&known) = self.known.get(&key) {
            return known;
        }
        let ty = self.read(node);
        self.known.insert(key, ty);
        ty
    }

    fn all_written(&mut self, nodes: Ns<'a>) -> Tys<'a> {
        let types: Vec<Ty> = nodes.iter().map(|node| self.written(node)).collect();
        self.world.arena.list(&types)
    }

    /// Type arguments, if there are any.
    pub(super) fn arguments(&mut self, nodes: Ns<'a>) -> Option<Tys<'a>> {
        (!nodes.is_empty()).then(|| self.all_written(nodes))
    }

    fn read(&mut self, node: N<'a>) -> Ty<'a> {
        let arena = self.world.arena;
        match node.kind {
            Kind::FunctionType {
                returns,
                type_params,
                params,
            } => {
                let returns = returns.map_or(Ty::Dynamic, |ty| self.written(ty));
                let params = params.iter().map(|&param| Param {
                    name: param.name(),
                    flags: param.flags(),
                    declaration: Some(param),
                    ty: match param.kind {
                        Kind::Parameter(param) => param
                            .ty
                            .map_or(ParamType::Known(Ty::Dynamic), ParamType::Written),
                        _ => ParamType::Known(Ty::Dynamic),
                    },
                });
                Ty::Function(arena.alloc(Signature {
                    returns,
                    params: arena.row(params),
                    type_params,
                    bounds: &[],
                }))
            }
            Kind::RecordType { fields } => {
                let mut place = 0;
                let fields: Vec<Param> = fields
                    .iter()
                    .filter_map(|field| match field.kind {
                        Kind::RecordTypeField {
                            named, ty, name, ..
                        } => Some(match name {
                            Some(name) if named => {
                                record_field(name.word(), true, ParamType::Written(ty))
                            }
                            _ => {
                                place += 1;
                                let name = self.place_name(place);
                                record_field(name, false, ParamType::Written(ty))
                            }
                        }),
                        _ => None,
                    })
                    .collect();
                Ty::Record(arena.row(fields.into_iter()))
            }
            Kind::NamedType {
                prefix, name, args, ..
            } => {
                if prefix.is_none() {
                    match name.word() {
                        "void" => return Ty::Void,
                        "Never" => return Ty::Never,
                        "Null" => return Ty::Null,
                        "Function" => return Ty::AnyFunction,
                        "dynamic" if self.world.lexical("dynamic", name).is_none() => {
                            return Ty::Dynamic;
                        }
                        _ => {}
                    }
                }
                match self.type_named(prefix, name) {
                    Ok(declaration) => {
                        let args = self.arguments(args);
                        self.instance(declaration, args)
                    }
                    Err(doubt) => Ty::Unknown(doubt),
                }
            }
            _ => unknown("this type is not understood", ""),
        }
    }

    /// What the field at this place of a record is called.
    pub(super) fn place_name(&self, place: usize) -> &'a str {
        self.world.arena.text(&format!("${place}"))
    }

    /// The class, typedef or type parameter that a name in a type means.
    fn type_named(&mut self, prefix: Option<N<'a>>, name: N<'a>) -> Result<N<'a>, Doubt<'a>> {
        let found = match prefix {
            Some(prefix) => {
                let file = self.world.file_of(name);
                let prefix = Some(prefix.word());
                self.project
                    .imported(file, prefix, name.word(), Whose::Anybody)
            }
            None => self.meant(name),
        };
        let is_type = |node: &N| {
            matches!(
                node.kind,
                Kind::Class(_) | Kind::Alias(_) | Kind::TypeParameter { .. }
            )
        };
        let found = found?.iter().copied().find(is_type);
        found.ok_or(Doubt::missing("the type {} is not found", name.word()))
    }

    /// What a name means that has nothing in front of it, as far as scopes and imports say it.
    pub(super) fn meant(&mut self, name: N<'a>) -> Found<'a> {
        if let Some(found) = self.world.lexical(name.word(), name) {
            return Ok(found);
        }
        let file = self.world.file_of(name);
        self.project.top_level(file, name.word(), Whose::Anybody)
    }

    /// A class, a typedef or a type parameter as a type. Arguments that nobody wrote are the bounds of the parameters.
    fn instance(&mut self, declaration: N<'a>, args: Option<Tys<'a>>) -> Ty<'a> {
        if matches!(declaration.kind, Kind::TypeParameter { .. }) {
            return Ty::Variable(declaration);
        }
        let params = type_params(declaration);
        let args = match args {
            Some(args) if args.len() == params.len() => args,
            _ => self.bounds(params),
        };
        match declaration.kind {
            Kind::Alias(alias) => {
                if !self.open.insert(declaration.id) {
                    return unknown("the typedef {} needs itself", alias.name.word());
                }
                let ty = self.written(alias.ty);
                self.open.remove(&declaration.id);
                self.fill(ty, self.pairs(params, args))
            }
            _ => Ty::Instance(declaration, args),
        }
    }

    /// The arguments of a type that is written without any: the bounds of its parameters, and `dynamic` where there is
    /// none or where one comes back to itself.
    pub(super) fn bounds(&mut self, params: Ns<'a>) -> Tys<'a> {
        let arena = self.world.arena;
        let none = arena.list(&vec![Ty::Dynamic; params.len()]);
        let Some(first) = params.first() else {
            return none;
        };
        if params.iter().all(|param| bound(param).is_none()) || !self.open.insert(first.id) {
            return none;
        }
        let bounds: Vec<Ty> = params
            .iter()
            .map(|param| bound(param).map_or(Ty::Dynamic, |bound| self.written(bound)))
            .collect();
        self.open.remove(&first.id);
        let bounds = arena.list(&bounds);
        let once = self.fill_all(bounds, self.pairs(params, none));
        self.fill_all(bounds, self.pairs(params, once))
    }

    /// What values of a type parameter are at least.
    pub(super) fn bound(&mut self, variable: N<'a>) -> Ty<'a> {
        match bound(variable) {
            Some(bound) => self.written(bound),
            None => self.of_core("Object", &[]),
        }
    }

    /// The type with its bound in place of a type parameter.
    pub(super) fn resolved(&mut self, ty: Ty<'a>) -> Ty<'a> {
        let mut ty = ty;
        // A parameter whose bound leads back to it is a mistake in the text.
        for _ in 0..8 {
            let Ty::Variable(variable) = ty else {
                return ty;
            };
            ty = self.bound(variable);
        }
        unknown("the bounds of type parameters need each other", "")
    }

    // ---- classes that are named

    /// The class that a declaration means where a static member or a constructor is asked for; a typedef leads to one.
    pub(super) fn class_named(
        &mut self,
        declaration: N<'a>,
        args: Option<Tys<'a>>,
    ) -> Option<(N<'a>, Option<Tys<'a>>)> {
        let Kind::Alias(alias) = declaration.kind else {
            return matches!(declaration.kind, Kind::Class(_)).then_some((declaration, args));
        };
        let open = args.is_none() && !alias.type_params.is_empty();
        let args = if open {
            // Nobody knows them yet.
            let blank = vec![Ty::Blank; alias.type_params.len()];
            Some(self.world.arena.list(&blank))
        } else {
            args
        };
        match self.instance(declaration, args) {
            Ty::Instance(class, _) if open && only_renames(alias) => Some((class, None)),
            Ty::Instance(class, args) => Some((class, Some(args))),
            _ => None,
        }
    }

    /// What a type in the place of a constructor means: `A`, `p.A`, `A.named`, `p.A<int>.named`.
    pub fn target(&mut self, node: N<'a>) -> Result<Target<'a>, Doubt<'a>> {
        let Kind::NamedType {
            prefix,
            name,
            args,
            constructor,
        } = node.kind
        else {
            return Err(Doubt::undecided("this type is not understood", ""));
        };
        // Of `a.b` the parser cannot know whether `a` is a class.
        let of_class = prefix.filter(|prefix| names::prefix(&mut self.project, prefix).is_none());
        let (declaration, name, constructor) = match of_class {
            Some(class) => (self.type_named(None, class)?, class, Some(name)),
            None => (self.type_named(prefix, name)?, name, constructor),
        };
        let args = self.arguments(args);
        let Some((class, args)) = self.class_named(declaration, args) else {
            return Err(Doubt::undecided("{} is no class", name.word()));
        };
        Ok(Target {
            class,
            args,
            constructor: constructor_name(constructor),
        })
    }

    /// What the type parameters of a class stand for in one of its values.
    pub(super) fn sub(&self, class: N<'a>, args: &[Ty<'a>]) -> Sub<'a> {
        self.pairs(type_params(class), args)
    }

    /// The type parameters of a class as its arguments, as they are seen from inside of it.
    pub(super) fn own_args(&self, class: N<'a>) -> Tys<'a> {
        let own = type_params(class).iter().map(|&param| Ty::Variable(param));
        self.world.arena.list(&own.collect::<Vec<_>>())
    }
}

/// A field of a record; `name` is `$1` and so on for one without a name.
pub(super) fn record_field<'a>(name: &'a str, named: bool, ty: ParamType<'a>) -> Param<'a> {
    Param {
        name,
        flags: if named { Flags::NAMED } else { Flags::NONE },
        declaration: None,
        ty,
    }
}

/// `A.new` is the unnamed constructor.
pub(super) fn constructor_name<'a>(name: Option<N<'a>>) -> &'a str {
    match name.map_or("", |name| name.word()) {
        "new" => "",
        name => name,
    }
}

pub(super) fn type_params<'a>(declaration: N<'a>) -> Ns<'a> {
    match declaration.kind {
        Kind::Class(class) => class.type_params,
        Kind::Alias(alias) => alias.type_params,
        _ => &[],
    }
}

fn bound<'a>(param: N<'a>) -> Option<N<'a>> {
    match param.kind {
        Kind::TypeParameter { bound, .. } => bound,
        _ => None,
    }
}

/// `typedef A<T> = B<T>;` gives `B` another name and nothing else.
fn only_renames(alias: &Alias) -> bool {
    let Kind::NamedType { args, .. } = alias.ty.kind else {
        return false;
    };
    let same = args.iter().zip(alias.type_params);
    args.len() == alias.type_params.len()
        && same.into_iter().all(|(arg, param)| match arg.kind {
            Kind::NamedType {
                prefix: None,
                name,
                args: [],
                ..
            } => name.word() == param.name(),
            _ => false,
        })
}
