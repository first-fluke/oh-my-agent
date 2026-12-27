//! Which members of classes and interfaces belong to the one that is asked about.
//!
//! A member belongs to those that it overrides or implements, and to those that override or implement it: a call of one
//! can end in the other. Two that only override the same third one have nothing to do with each other.
//!
//! The compiler says what stands behind `extends` and `implements`. That can also be another name for a type, one that is
//! made of others like `Pick<Cart, "total">`, or a call that gives back a class. Nothing here goes by what two types only
//! have in common.

use std::collections::BTreeSet;
use std::rc::Rc;

use oma_code_core::ProjectPath;
use rustc_hash::FxHashSet as HashSet;

use crate::class::is_class;
use crate::graph::Graph;
use crate::pinned::{Kind, Part, types};
use crate::program::{Checker, File, Handle, Reply, Type};
use crate::statements::DEFAULT;
use crate::subject::{has_modifier, is_member};
use crate::tree::Node;

/// What is known about a member before anybody looks at its places.
#[derive(Debug, Default)]
pub struct Kin {
    pub name: String,
    /// Its declarations, and those of all members that it overrides. Nothing as long as nobody knows these, and when it
    /// cannot override anything.
    pub above: HashSet<Handle>,
    /// The files that can have a value of a type with one of these. Nothing when each file can.
    pub reach: Option<Rc<BTreeSet<ProjectPath>>>,
    /// The names of what these files can say of others: `declare module "./row" { interface Row extends Cart {} }`.
    pub added: BTreeSet<String>,
    /// See [`Names::hiding`](crate::names::Names::hiding).
    pub hiding: BTreeSet<ProjectPath>,
}

impl Kin {
    /// Can the type that a file has by this name be made from one with the member?
    pub fn is_near(&self, file: &ProjectPath, name: &str) -> bool {
        let is_in_reach = self.reach.as_ref().is_none_or(|reach| reach.contains(file));
        is_in_reach || self.added.contains(name) || name == DEFAULT && !self.added.is_empty()
    }
}

/// Is it a class or an interface? Only these say what they are made from.
pub fn has_heritage(kind: Kind) -> bool {
    let kinds = [
        Kind::CLASS_DECLARATION,
        Kind::CLASS_EXPRESSION,
        Kind::INTERFACE_DECLARATION,
    ];
    kinds.contains(&kind)
}

/// Everything that stands behind `extends` and `implements`.
pub fn heritage<'t>(type_: Node<'t>) -> impl Iterator<Item = Node<'t>> {
    let clauses = type_.children();
    let clauses = clauses.filter(|part| part.kind() == Kind::HERITAGE_CLAUSE);
    clauses.flat_map(Node::children)
}

/// The class or the interface whose values have this member. Nothing for a static one, and for the keys of an object.
pub fn home(declared: Node) -> Node {
    let outer = declared.parent();
    match declared.kind() {
        _ if has_modifier(declared, Kind::STATIC_KEYWORD) => declared.missing(),
        _ if has_heritage(outer.kind()) => outer,
        // `constructor(public total: number) {}`
        Kind::PARAMETER if is_member(declared) => outer.parent(),
        // `this.total = 1` in a JavaScript file
        Kind::BINARY_EXPRESSION => of_this(declared.child(Part::Left)),
        Kind::PROPERTY_ACCESS_EXPRESSION | Kind::ELEMENT_ACCESS_EXPRESSION => of_this(declared),
        _ => declared.missing(),
    }
}

/// The class that `this` stands for in `this.total`.
fn of_this(access: Node) -> Node {
    if access.child(Part::Expression).kind() != Kind::THIS_KEYWORD {
        return access.missing();
    }
    let methods = [
        Kind::CONSTRUCTOR,
        Kind::METHOD_DECLARATION,
        Kind::GET_ACCESSOR,
        Kind::SET_ACCESSOR,
    ];
    let others = [
        Kind::FUNCTION_DECLARATION,
        Kind::FUNCTION_EXPRESSION,
        Kind::CLASS_STATIC_BLOCK_DECLARATION,
    ];
    let has_own = |outer: &Node| {
        let kind = outer.kind();
        is_class(*outer) || methods.contains(&kind) || others.contains(&kind)
    };
    let holder = access.above().find(has_own);
    let holder = holder.unwrap_or(access.missing());
    if is_class(holder) {
        // `total = this.sum`
        return holder;
    }
    let class = holder.parent();
    let is_its = methods.contains(&holder.kind())
        && is_class(class)
        && !has_modifier(holder, Kind::STATIC_KEYWORD);
    if is_its { class } else { access.missing() }
}

/// The member that a name without anything in front of it declares or stands for, when that belongs to a class or an
/// interface: `total` in `class Row { total = 1 }`, and both in `constructor(public total: number) { run(total); }`.
pub fn declared_by(name: Node) -> Node {
    let mut own = name;
    if own.parent().kind() == Kind::COMPUTED_PROPERTY_NAME {
        own = own.parent();
    }
    let declared = own.parent();
    if declared.child(Part::Name) == own && !home(declared).is_missing() {
        return declared;
    }
    if name.kind() != Kind::IDENTIFIER {
        return name.missing();
    }
    let around = name.above().find(|outer| outer.kind() == Kind::CONSTRUCTOR);
    let around = around.unwrap_or(name.missing());
    let mut parameters = around.children().filter(|one| is_member(*one));
    let own = parameters.find(|one| one.child(Part::Name).text() == name.text());
    own.unwrap_or(name.missing())
}

/// Can another member override or implement the one that this name declares? Only values of a type have such ones, so a
/// static member has none, and neither have those of an enum and what `Page.layout = wide` declares.
pub fn can_be_overridden(name: Node) -> bool {
    let mut declared = name.parent();
    if declared.kind() == Kind::COMPUTED_PROPERTY_NAME {
        declared = declared.parent();
    }
    match declared.kind() {
        Kind::ENUM_MEMBER => false,
        Kind::PROPERTY_ACCESS_EXPRESSION | Kind::ELEMENT_ACCESS_EXPRESSION => {
            let of = declared.child(Part::Expression);
            of.kind() == Kind::THIS_KEYWORD || of.child(Part::Name).text() == "prototype"
        }
        _ => !has_modifier(declared, Kind::STATIC_KEYWORD),
    }
}

/// Does something say what the class or the interface of this member is made from? That can stand in another file:
/// `declare module "./row" { interface Row extends Cart {} }`.
pub fn can_override(declared: Node, graph: &Graph) -> bool {
    let home = home(declared);
    if home.is_missing() {
        return false;
    }
    let name = home.child(Part::Name).text();
    let is_like = |one: &Node| has_heritage(one.kind()) && one.child(Part::Name).text() == name;
    let has_bases = |one: Node| heritage(one).next().is_some();
    has_bases(home)
        || home.parent().children().filter(is_like).any(has_bases)
        || graph.adds_bases(&name)
}

impl Checker<'_> {
    /// Can this class or interface, or what this other name for a type stands for, be made from one with the member?
    /// Nothing in a package is made from what is here, unless a file of the repository adds to it.
    pub fn can_be_made(&self, file: &File, type_: Node, kin: &Kin) -> bool {
        let is_near = |path| kin.is_near(path, &type_.child(Part::Name).text());
        !self.is_library(&file.key) && file.path.as_ref().is_none_or(is_near)
    }

    /// The class or the interface whose values have this member, with each of its declarations: several files can
    /// declare one together.
    fn homes(&self, member: &Handle) -> Reply<Vec<Handle>> {
        if self.is_library(member.file()) {
            return Ok(Vec::new());
        }
        let file = self.file_by(member.file())?;
        let home = home(file.node(member));
        if home.is_missing() {
            return Ok(Vec::new());
        }
        let own = Handle::new(&file, home);
        let mut all = self.others(&file, home)?;
        if !all.contains(&own) {
            all.push(own);
        }
        Ok(all)
    }

    /// The classes and interfaces that are one with this one.
    pub fn others(&self, file: &File, type_: Node) -> Reply<Vec<Handle>> {
        let name = type_.child(Part::Name);
        if name.is_missing() {
            return Ok(Vec::new());
        }
        let symbol = self.symbol_at(file, name.end() - 1)?;
        let mut declared = symbol.map_or(Vec::new(), |symbol| symbol.declarations);
        declared.retain(|one| has_heritage(one.kind()));
        Ok(declared)
    }

    /// What a type is made of when it is one like `Cart & Order`, each with the classes and interfaces that it stands for.
    pub fn classes_in(&self, type_: Option<Type>) -> Reply<Vec<(Type, Vec<Handle>)>> {
        let mut parts = Vec::from_iter(type_);
        let mut found = Vec::new();
        while let Some(part) = parts.pop() {
            if part.flags.has(types::INTERSECTION) {
                parts.extend(self.parts(&part)?);
                continue;
            }
            let symbol = self.symbol_of(&part)?;
            let mut declared = symbol.map_or(Vec::new(), |symbol| symbol.declarations);
            declared.retain(|one| has_heritage(one.kind()));
            found.push((part, declared));
        }
        Ok(found)
    }

    /// Every member with this name that this one overrides or implements, at any depth.
    pub fn overridden(&self, member: &Handle, name: &str) -> Reply<Vec<Handle>> {
        let mut found = Vec::new();
        let mut homes = self.homes(member)?;
        let is_ours = |one: &Handle| self.path(one.file()).is_some() || self.is_made(one.file());
        if !homes.iter().any(is_ours) {
            // Nothing in a package is made from what is here.
            return Ok(found);
        }
        let mut done = 0;
        while let Some(home) = homes.get(done).cloned() {
            done += 1;
            if self.is_library(home.file()) {
                continue;
            }
            let file = self.file_by(home.file())?;
            for base in heritage(file.node(&home)) {
                for (part, mut next) in self.classes_in(self.type_at(&file, base)?)? {
                    let Some(property) = self.property(&part, name)? else {
                        continue;
                    };
                    // What the first type of several has hides what the next ones have, so each of them counts.
                    for one in property.declarations {
                        next.extend(self.homes(&one)?);
                        if one != *member && !found.contains(&one) {
                            found.push(one);
                        }
                    }
                    for one in next {
                        if !homes.contains(&one) {
                            homes.push(one);
                        }
                    }
                }
            }
        }
        Ok(found)
    }
}
