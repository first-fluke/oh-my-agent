//! Whose member a class of the project has by the asked name. `ty` says it wherever it knows a declaration, and
//! this is for the places where it does not: the names of arguments, and attributes that a subclass sets.

use std::collections::BTreeMap;

use oma_code_core::{Flag, Refusal, SourceText, SymbolKind};
use oma_code_syntax::Outline;

use super::Search;
use crate::ty::{Spot, Target, Ty, Type};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Whose {
    /// The asked one.
    Ours,
    /// The class declares another one, or a class above it does.
    Other,
    /// No class of the project tells it.
    Unknown,
    /// None of them tells it, and one answers to every name, by `__getattr__`.
    Any,
    /// None of them tells it, and nobody knows what else the class is made from.
    Unclear,
}

/// What `total` is asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Way {
    /// `cart.total`, and `case Cart(total=1)` as well.
    Attribute,
    /// `getattr(Cart, "total")`, which means that of `Cart` and never that of a class below it.
    OfClass,
    /// `Cart(total=1)`, and `partial(Cart, total=1)` as well.
    Call,
    /// The same for `cls(total=1)`, which can make an object of a class below this one.
    AnyCall,
}

/// What a class says itself about the asked name.
#[derive(Debug, Clone, Copy, Default)]
struct Own {
    /// It is the class of the asked member, or of one that overrides it.
    is_owner: bool,
    /// It is the class of one that the asked member overrides.
    is_above: bool,
    /// The name is declared in its body. This hides what the classes above it have.
    declares: bool,
    /// Only a method sets it. An object has one attribute with this name, so it is the inherited one if there is any.
    sets: bool,
    /// Somebody has written what it does with its arguments.
    has_constructor: bool,
    /// One of them has the name of the asked member.
    takes: bool,
    /// Somebody has written what it does with names that it does not have.
    answers_to_all: bool,
}

/// A class and all that it is made from.
#[derive(Debug, Clone, Default)]
struct Line {
    /// In the order in which Python looks for a member. Classes of packages are left out: none of them is made
    /// from one of the project.
    classes: Vec<Spot>,
    /// Nobody knows what else it is made from.
    is_open: bool,
}

/// The classes that were looked at.
#[derive(Default)]
pub(super) struct Classes {
    own: BTreeMap<Spot, Own>,
    lines: BTreeMap<Spot, Line>,
}

impl Classes {
    /// Another `ty` can know more.
    pub(super) fn forget_open(&mut self) {
        self.lines.retain(|_, line| !line.is_open);
    }

    /// Nothing that `ty` has said about them is certain.
    pub(super) fn forget(&mut self) {
        self.lines.clear();
    }
}

impl Search<'_> {
    pub(super) fn whose(&mut self, ty: &mut Ty, class: &Spot, way: Way) -> Result<Whose, Refusal> {
        let line = self.line(ty, class)?;
        self.whose_is(&line, way)
    }

    fn whose_is(&mut self, line: &Line, way: Way) -> Result<Whose, Refusal> {
        let (mut is_set, mut answers_to_all) = (false, false);
        for class in &line.classes {
            let own = self.own(class)?;
            if matches!(way, Way::Call | Way::AnyCall) && own.has_constructor {
                return Ok(if own.takes {
                    Whose::Other
                } else {
                    Whose::Unknown
                });
            }
            if own.is_owner || own.is_above && matches!(way, Way::Attribute | Way::AnyCall) {
                return Ok(Whose::Ours);
            }
            if own.declares {
                return Ok(Whose::Other);
            }
            is_set |= own.sets;
            answers_to_all |= own.answers_to_all;
        }
        Ok(match (is_set, line.is_open) {
            (true, false) => Whose::Other,
            (false, _) if answers_to_all => Whose::Any,
            (_, true) => Whose::Unclear,
            (false, false) => Whose::Unknown,
        })
    }

    fn line(&mut self, ty: &mut Ty, class: &Spot) -> Result<Line, Refusal> {
        if let Some(known) = self.classes.lines.get(class) {
            return Ok(known.clone());
        }
        // Until more is known, so that a circle ends.
        self.classes.lines.insert(class.clone(), Line::default());
        let (bases, is_open) = self.bases(ty, class)?;
        let mut line = Line {
            classes: vec![],
            is_open,
        };
        for can_be in bases {
            let mut base = Line::default();
            for one in can_be {
                let one = self.line(ty, &one)?;
                line.is_open |= one.is_open;
                // It can be each of them, so one that has the asked member counts.
                let is_first = base.classes.is_empty();
                if is_first || self.whose_is(&one, Way::Attribute)? == Whose::Ours {
                    base = one;
                }
            }
            // What two bases have in common comes behind both.
            line.classes.retain(|one| !base.classes.contains(one));
            line.classes.extend(base.classes);
        }
        line.classes.insert(0, class.clone());
        self.classes.lines.insert(class.clone(), line.clone());
        Ok(line)
    }

    /// The classes of the project that everything in the brackets behind a class can be, and whether there can be
    /// others.
    fn bases(&self, ty: &mut Ty, class: &Spot) -> Result<(Vec<Vec<Spot>>, bool), Refusal> {
        let tokens = self.files.tokens(&class.path)?;
        let name = tokens.at(class.offset);
        let names = name.map_or(vec![], |name| tokens.bases(name));
        let spot = |name: &usize| Spot::new(&class.path, tokens.range(*name).start);
        let spots: Vec<_> = names.iter().flatten().map(spot).collect();
        let led = ty.definitions(&spots)?.into_iter();
        let mut led = led.map(Result::unwrap_or_default);
        let (mut bases, mut is_open) = (Vec::new(), false);
        for name in names {
            let led = name.and_then(|_| led.next()).unwrap_or_default();
            is_open |= led.is_empty();
            let mut can_be = Vec::new();
            for target in led {
                let Target::Inside(spot) = target else {
                    continue;
                };
                if self.is_class(&spot)? {
                    can_be.push(spot);
                } else if !self.is_foreign(&spot)? {
                    // `Base = Cart if new() else Order`. But `BASES["cart"]` is something else than `BASES`.
                    let is_item = name.is_some_and(|name| tokens.is(name + 1, "["));
                    let types = if is_item {
                        None
                    } else {
                        ty.types(&[spot])?.pop()
                    };
                    let types = types.and_then(Result::ok).unwrap_or_default();
                    is_open |= types.is_empty();
                    for one in types {
                        match one {
                            Type::Class(Target::Inside(class)) => can_be.push(class),
                            Type::Class(_) | Type::Object => {}
                            Type::Any | Type::Never | Type::Other => is_open = true,
                        }
                    }
                }
            }
            bases.push(can_be);
        }
        if is_open {
            // It can know what a call gives, and does not say when that is not all.
            let known = ty.bases(class)?.unwrap_or_default().into_iter();
            bases.extend(known.filter_map(|base| match base {
                Target::Inside(class) => Some(vec![class]),
                Target::Module(_) | Target::Outside(..) => None,
            }));
        }
        Ok((bases, is_open))
    }

    fn own(&mut self, class: &Spot) -> Result<Own, Refusal> {
        if let Some(known) = self.classes.own.get(class) {
            return Ok(*known);
        }
        let mut own = Own::default();
        let tokens = self.files.tokens(&class.path)?;
        let name = tokens.at(class.offset);
        if self.asked.is_member() {
            own.is_owner = self.asked.owns(class);
            own.is_above = self.asked.kin.above.classes.contains(class);
            let mut functions = tokens.with_parameter(&self.asked.name);
            own.takes = functions.any(|(function, _)| {
                is_constructor(tokens.text(function))
                    && tokens.class_around(function) == name
                    && tokens.taking(function, &self.asked.name).is_some()
            });
        }
        if let Some(name) = name {
            // The class alone, and not its file, which can be large.
            let text = tokens.block(name);
            let is_inside = text.starts_with([' ', '\t']);
            let around = if is_inside { "if around:\n" } else { "" };
            let outline = Outline::read(&class.path, &SourceText::new(format!("{around}{text}")))?;
            let mut all = outline.all().iter();
            let class = all.find(|one| one.kind == SymbolKind::Class);
            for member in all {
                let name = class.and_then(|class| member.name.strip_prefix(&*class.name));
                let Some(name) = name.and_then(|name| name.strip_prefix('/')) else {
                    continue;
                };
                if name == self.asked.name {
                    let is_set = member.flags.contains(&Flag::SelfAttribute);
                    own.sets |= is_set;
                    own.declares |= !is_set;
                }
                own.has_constructor |= is_constructor(name);
                own.answers_to_all |= matches!(name, "__getattr__" | "__getattribute__");
            }
        }
        self.classes.own.insert(class.clone(), own);
        Ok(own)
    }
}

fn is_constructor(name: &str) -> bool {
    matches!(name, "__init__" | "__new__")
}
