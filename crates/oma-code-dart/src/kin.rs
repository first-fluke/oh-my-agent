//! Which declarations belong to the one that is asked about.
//!
//! A member belongs to those that it overrides, and to those that override it: a call of one can end in the other. Two
//! that only override the same third one have nothing to do with each other. A parameter `this.x` stands for its field,
//! and `super.x` for the parameter of the constructor above.

use oma_code_core::Why;
use rustc_hash::FxHashMap;

use crate::doubt::Doubt;
use crate::scope::class_of;
use crate::syntax::ast::{ClassKind, Flags, Kind, N, Ns};
use crate::types::{Family, Types};

/// How a declaration stands to the one that is asked about.
#[derive(Clone, Copy)]
pub enum Belongs<'a> {
    /// It is the same, or it overrides the asked one.
    Yes,
    /// The asked one overrides it.
    Above,
    No,
    Unsure(Doubt<'a>),
}

pub struct Kin<'a> {
    /// What is asked about, with both halves of a property.
    pub wanted: Ns<'a>,
    /// The members that decide who belongs to it: `wanted`, or the method of a parameter with a label. Empty when nothing
    /// can override them.
    members: Vec<N<'a>>,
    /// The same members with what they override.
    above: Family<'a>,
    /// Where these two are found from outside, or `wanted` when nothing can override it. Empty when there is only one
    /// project, which has no other copy of anything. A test cannot be found from outside, but what it overrides can.
    addresses: Vec<Address<'a>>,
    addresses_above: Vec<Address<'a>>,
    known: FxHashMap<(usize, u32), Belongs<'a>>,
}

/// Where a declaration is found from outside. It is the same in every copy of its package.
#[derive(PartialEq, Eq)]
struct Address<'a> {
    /// Nothing for the SDK, which is one for the reader wherever a project takes it from: Flutter brings a second copy.
    package: Option<&'a str>,
    path: &'a str,
    names: String,
}

impl<'a> Kin<'a> {
    /// `types` are those of the project that `wanted` lies in. Of several projects each can have a copy of its own of a
    /// package.
    pub fn new(types: &mut Types<'_, 'a>, wanted: Ns<'a>, are_several: bool) -> Self {
        let members: Vec<N> = wanted.iter().filter_map(|node| overridable(node)).collect();
        let above = members.first().map(|member| types.family(member));
        let above = above.unwrap_or_default();
        let addresses = |nodes: &[N<'a>]| {
            let nodes = nodes.iter().filter(|_| are_several);
            nodes.filter_map(|node| address(types, node)).collect()
        };
        Kin {
            wanted,
            addresses: addresses(if members.is_empty() { wanted } else { &members }),
            addresses_above: addresses(&above.found),
            members,
            above,
            known: FxHashMap::default(),
        }
    }

    /// The asked member and all that it overrides.
    pub fn overrides(&self) -> &[N<'a>] {
        &self.above.found
    }

    /// `types` are those of the project with this number, in which somebody uses the declaration.
    pub fn has(&mut self, number: usize, types: &mut Types<'_, 'a>, node: N<'a>) -> Belongs<'a> {
        if self.wanted.contains(&node) {
            return Belongs::Yes;
        }
        let key = (number, node.id);
        if let Some(&known) = self.known.get(&key) {
            return known;
        }
        // Whoever comes back to it has gone round in a circle, which is a mistake in the text.
        self.known.insert(key, Belongs::No);
        let found = self.find(number, types, node);
        self.known.insert(key, found);
        found
    }

    fn find(&mut self, number: usize, types: &mut Types<'_, 'a>, node: N<'a>) -> Belongs<'a> {
        if is_parameter(node) && node.has(Flags::THIS | Flags::SUPER) {
            let leads_to = if node.has(Flags::THIS) {
                Ok(types.field_named(node, node.name()))
            } else {
                types.super_parameter(node).map(|param| param.declaration)
            };
            return match leads_to {
                Ok(Some(leads_to)) => match self.has(number, types, leads_to) {
                    // Whoever calls a constructor says which class it is, so nothing that overrides the field is meant.
                    Belongs::Above => Belongs::No,
                    found => found,
                },
                Ok(None) => Belongs::No,
                Err(doubt) => Belongs::Unsure(doubt),
            };
        }
        let is_like =
            |one: N<'a>| is_parameter(one) == is_parameter(node) && one.name() == node.name();
        if !self.wanted.first().is_some_and(|one| is_like(one)) {
            return Belongs::No;
        }
        let mut doubt = None;
        let mut family = Family::default();
        if let Some(member) = overridable(node).filter(|_| !self.members.is_empty()) {
            family = types.family(member);
            if family.found.iter().any(|one| self.members.contains(one)) {
                return Belongs::Yes;
            }
            if self.above.found.contains(&member) {
                return Belongs::Above;
            }
            doubt = family.ours.or(self.above.ours);
            if types.project.world.file_of(node).own.is_none() {
                doubt = doubt.or(self.above.others);
            }
        }
        if !(self.addresses.is_empty() && self.addresses_above.is_empty()) {
            let own = overridable(node).unwrap_or(node);
            for &one in std::iter::once(&own).chain(&family.found) {
                let Some(address) = address(types, one) else {
                    continue;
                };
                let is_above = one == own && self.addresses_above.contains(&address);
                match address.package {
                    // There is one SDK for all.
                    None if is_above => return Belongs::Above,
                    Some(package) if is_above || self.addresses.contains(&address) => {
                        let text = "the project of this file uses another copy of the package {}";
                        doubt = Some(Doubt::new(Why::Undecided, text, package));
                    }
                    _ => {}
                }
            }
        }
        doubt.map_or(Belongs::No, Belongs::Unsure)
    }
}

/// A parameter that is no field at the same time.
fn is_parameter(node: N) -> bool {
    matches!(node.kind, Kind::Parameter(_)) && class_of(node).is_none()
}

/// The member that decides who belongs to this one because it can be overridden: itself, or the method of a parameter
/// with a label.
fn overridable<'a>(node: N<'a>) -> Option<N<'a>> {
    let member = if is_parameter(node) {
        node.parent().filter(|_| node.has(Flags::NAMED))?
    } else {
        node
    };
    let can_be = match member.kind {
        Kind::Function(_) | Kind::Variable { .. } | Kind::Parameter(_) => {
            !member.has(Flags::STATIC)
        }
        _ => false,
    };
    let class = class_of(member).filter(|_| can_be)?;
    // What an extension or an extension type has is found without looking at the value.
    let is_fixed = matches!(
        class.kind,
        Kind::Class(class) if matches!(class.kind, ClassKind::Extension | ClassKind::ExtensionType)
    );
    (!is_fixed).then_some(member)
}

fn address<'a>(types: &Types<'_, 'a>, node: N<'a>) -> Option<Address<'a>> {
    let world = types.project.world;
    let packages = &types.project.packages;
    let file = world.file_of(node);
    let (package, path) = match packages.in_sdk(world, file) {
        Some(path) => (None, path),
        None => {
            let (package, folder) = packages.home(file)?;
            (Some(package), file.path.strip_prefix(folder)?)
        }
    };
    let around = std::iter::successors(Some(node), |node| node.parent());
    let names = around.map(|node| node.name());
    let names: Vec<&str> = names.filter(|name| !name.is_empty()).collect();
    Some(Address {
        package,
        path,
        names: names.join(" in "),
    })
}
