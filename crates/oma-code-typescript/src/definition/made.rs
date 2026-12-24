//! Names that only a mapped type makes.
//!
//! `Record<Kind, Cart>` has a property for each text in `Kind`, and for the compiler nothing declares it. What comes
//! nearest to a declaration is that text: `"full"` in `type Kind = "full" | "empty"`. For `keyof Shop` it is the
//! property of the shop, and for `Record<string, Cart>` the word `string`.
//!
//! The compiler says which part of a type has the name. This only looks for the place where the name is written,
//! from one part to the next. Where it takes more to say which text it is, there is still the key of the mapped
//! type itself: `K in Kind`.

use std::borrow::Cow;
use std::collections::HashMap;
use std::rc::Rc;

use super::leads::Lead;
use crate::pinned::{Kind, Part, symbols, types};
use crate::program::{Checker, File, Handle, Reply, Symbol, Type};
use crate::tree::Node;
use crate::walk::is_const;

/// So many names of types are followed. A type can be made from itself, so this has to end somewhere.
const MOST_NAMES: usize = 200;

/// Where a type has a name from that nothing declares.
#[derive(Debug, Default)]
pub struct Made {
    /// The text that is the name, or what declares it in another type.
    pub names: Vec<Handle>,
    /// `string` in `Record<string, Cart>` allows every name.
    all: Vec<Handle>,
    /// `K in Kind` in the mapped type.
    keys: Vec<Handle>,
    /// It has every name, and not this one more than the others.
    pub is_any: bool,
}

impl Made {
    /// The type is that of the value from which this name is taken.
    pub fn find(lead: Lead, of: &Type) -> Reply<Self> {
        let mut search = Search {
            lead,
            checker: lead.checker,
            name: lead.name.text(),
            left: vec![(Aim::Itself, Piece::Known(of.clone()))],
            followed: 0,
            made: Self::default(),
        };
        while let Some((aim, piece)) = search.left.pop() {
            match piece {
                Piece::Known(of) => search.known(aim, &of)?,
                Piece::Written(at, given) => {
                    let file = lead.checker.file_by(at.file())?;
                    search.written(aim, &file, file.tree.node(at.index()), &given)?;
                }
            }
        }
        let mut made = search.made;
        for found in [&mut made.names, &mut made.all, &mut made.keys] {
            // Two ways can lead to the same place.
            found.sort();
            found.dedup();
        }
        Ok(made)
    }

    /// The best there is.
    pub fn best(self) -> Vec<Handle> {
        let mut found = [self.names, self.all, self.keys].into_iter();
        found.find(|found| !found.is_empty()).unwrap_or_default()
    }
}

/// A part of a type.
#[derive(Debug, Clone)]
enum Piece {
    /// As it is written at a node, and what the type parameters in it stand for.
    Written(Handle, Rc<Given>),
    /// As only the compiler knows it.
    Known(Type),
}

type Given = HashMap<Handle, Piece>;

/// What is looked for in a part of a type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Aim {
    /// It is the type that has the name, or a part of it.
    Itself,
    /// `Shop` in `keyof Shop`: its names are those of the type.
    Names,
    /// `"full" | "empty"`: its texts are the names of the type.
    Texts,
}

struct Search<'l> {
    lead: Lead<'l>,
    checker: Checker<'l>,
    name: Cow<'l, str>,
    left: Vec<(Aim, Piece)>,
    followed: usize,
    made: Made,
}

impl Search<'_> {
    fn known(&mut self, aim: Aim, of: &Type) -> Reply<()> {
        if aim != Aim::Texts && self.is_done(of)? {
            return Ok(());
        }
        let (symbol, alias) = (self.checker.symbol_of(of), self.checker.alias_of(of));
        let (symbol, alias) = (symbol?, alias?);
        let wanted = match aim {
            Aim::Itself | Aim::Names => &[Kind::MAPPED_TYPE][..],
            Aim::Texts => &[Kind::ENUM_DECLARATION, Kind::ENUM_MEMBER],
        };
        let all = symbol.map_or(Vec::new(), |symbol| symbol.declarations);
        let declared = all.iter().filter(|one| wanted.contains(&one.kind()));
        let declared: Vec<_> = declared.cloned().collect();
        // All texts of a type with a name are written where it is declared.
        if aim != Aim::Texts || alias.is_none() && declared.is_empty() {
            let parts = self.parts(of, &all)?.into_iter().rev();
            let parts = parts.map(|part| (aim, Piece::Known(part)));
            self.left.extend(parts);
        }
        for one in declared.iter().filter(|_| aim == Aim::Itself) {
            let file = self.checker.file_by(one.file())?;
            let key = key_of(file.tree.node(one.index()));
            self.made.keys.push(Handle::new(&file, key));
        }
        let Some(alias) = alias else {
            return self.follow(aim, &declared, &[]);
        };
        let given = self.checker.alias_arguments(of)?;
        if !given.is_empty()
            && let Some(at) = self.reference(of, &alias)?
        {
            self.left.push((aim, Piece::Written(at, Rc::default())));
            return Ok(());
        }
        let given: Vec<_> = given.into_iter().map(Piece::Known).collect();
        self.follow(aim, &alias.declarations, &given)
    }

    /// The parts of a type that can have the name.
    fn parts(&self, of: &Type, declared: &[Handle]) -> Reply<Vec<Type>> {
        if of.flags.has(types::UNION) || of.flags.has(types::INTERSECTION) {
            let mut parts = self.checker.parts(of)?;
            // Nobody knows where a text like `"full"` is written.
            parts.retain(Type::has_origin);
            return Ok(parts);
        }
        if of.flags.has(types::TYPE_PARAMETER) {
            return Ok(Vec::from_iter(self.checker.constraint(of)?));
        }
        let mut kinds = declared.iter().map(Handle::kind);
        match kinds.any(|kind| kind == Kind::INTERFACE_DECLARATION) {
            true => self.checker.bases(of),
            false => Ok(Vec::new()),
        }
    }

    /// Does something declare the name in this type, or has the type no such name? `{ [K in keyof Shop]: 1 }` has
    /// its names from the shop.
    fn is_done(&mut self, of: &Type) -> Reply<bool> {
        if let Some(property) = self.checker.property(of, &self.name)? {
            let is_declared = !property.declarations.is_empty();
            self.made.names.extend(property.declarations);
            return Ok(is_declared);
        }
        let indexes = self.checker.indexes(of)?.into_iter();
        let indexes: Vec<_> = indexes.filter(|index| index.fits(&self.name)).collect();
        self.made.is_any |= !indexes.is_empty();
        let is_absent = indexes.is_empty();
        let declared = indexes.into_iter().filter_map(|index| index.declaration);
        let before = self.made.all.len();
        self.made.all.extend(declared);
        Ok(is_absent || self.made.all.len() > before)
    }

    /// Where this type is written on the way to the value: `Record<"full" | "empty", Cart>`. Only there the texts in
    /// it have a place.
    fn reference(&self, of: &Type, alias: &Symbol) -> Reply<Option<Handle>> {
        let mut found = Vec::new();
        for name in self.lead.names() {
            let file = self.checker.file_by(name.file())?;
            let node = file.tree.node(name.index());
            if REFERENCES.contains(&node.parent().kind()) && node.text() == alias.name {
                let known = self.checker.type_at(&file, node.parent());
                found.push((known, Handle::new(&file, node.parent())));
            }
        }
        // All of them are asked at once.
        for (known, at) in found {
            if known?.as_ref() == Some(of) {
                return Ok(Some(at));
            }
        }
        Ok(None)
    }

    /// Goes on where something is declared. `given`: what stands behind its name, `<Kind, Cart>`.
    fn follow(&mut self, aim: Aim, declared: &[Handle], given: &[Piece]) -> Reply<()> {
        self.followed += 1;
        if self.followed > MOST_NAMES {
            return Ok(());
        }
        for one in declared.iter().rev() {
            let file = self.checker.file_by(one.file())?;
            let node = file.tree.node(one.index());
            let mut inner = Given::new();
            let mut next = node;
            if ALIASES.contains(&node.kind()) {
                next = node.child(Part::Type);
                let mut given = given.iter().cloned();
                let parameters = node.children();
                for one in parameters.filter(|one| one.kind() == Kind::TYPE_PARAMETER) {
                    // `<Of, K = keyof Of>`
                    let other = Handle::new(&file, one.child(Part::DefaultType));
                    let other = Piece::Written(other, Rc::new(inner.clone()));
                    inner.insert(Handle::new(&file, one), given.next().unwrap_or(other));
                }
            }
            let next = Piece::Written(Handle::new(&file, next), Rc::new(inner));
            self.left.push((aim, next));
        }
        Ok(())
    }

    fn written(&mut self, aim: Aim, file: &File, node: Node, given: &Rc<Given>) -> Reply<()> {
        let mut then = aim;
        let next = match node.kind() {
            Kind::TYPE_REFERENCE
            | Kind::EXPRESSION_WITH_TYPE_ARGUMENTS
            | Kind::TYPE_QUERY
            | Kind::IDENTIFIER
            | Kind::PROPERTY_ACCESS_EXPRESSION => return self.named(aim, file, node, given),
            Kind::MAPPED_TYPE => {
                self.mapped(aim, file, node, given);
                return Ok(());
            }
            Kind::INDEXED_ACCESS_TYPE if aim == Aim::Texts => {
                return self.indexed(file, node, given);
            }
            Kind::UNION_TYPE | Kind::INTERSECTION_TYPE | Kind::PARENTHESIZED_TYPE => {
                node.children().collect()
            }
            // `K extends "empty" ? never : K`. When both ways lead somewhere, only the compiler knows which one.
            Kind::CONDITIONAL_TYPE => {
                let ways = [Part::TrueType, Part::FalseType].map(|part| node.child(part));
                let mut ways = Vec::from(ways);
                ways.retain(|way| way.kind() != Kind::NEVER_KEYWORD);
                ways.truncate(if ways.len() == 1 { 1 } else { 0 });
                ways
            }
            // `keyof Shop`, and `readonly ["full"]`
            Kind::TYPE_OPERATOR => {
                let of = node.children().next().unwrap_or(node.missing());
                if ![Kind::ARRAY_TYPE, Kind::TUPLE_TYPE].contains(&of.kind()) {
                    then = Aim::Names;
                }
                vec![of]
            }
            _ if aim != Aim::Texts => {
                let known = self.checker.type_at(file, node)?;
                self.left.extend(known.map(|of| (aim, Piece::Known(of))));
                Vec::new()
            }
            _ => self.texts(file, node),
        };
        let next = next.into_iter().rev();
        let next = next.map(|one| (then, Piece::Written(Handle::new(file, one), given.clone())));
        self.left.extend(next);
        Ok(())
    }

    /// Is this the text itself? Otherwise says what it is made of.
    fn texts<'t>(&mut self, file: &File, node: Node<'t>) -> Vec<Node<'t>> {
        match node.kind() {
            Kind::STRING_KEYWORD | Kind::ANY_KEYWORD => {
                self.made.all.push(Handle::new(file, node));
                Vec::new()
            }
            _ if node.is_quoted() => {
                if node.text() == self.name {
                    self.made.names.push(Handle::new(file, node));
                }
                Vec::new()
            }
            Kind::LITERAL_TYPE
            | Kind::ARRAY_TYPE
            | Kind::TUPLE_TYPE
            | Kind::ARRAY_LITERAL_EXPRESSION
            | Kind::OBJECT_LITERAL_EXPRESSION
            | Kind::TYPE_LITERAL => node.children().collect(),
            Kind::ENUM_DECLARATION => {
                let parts = node.children();
                parts
                    .filter(|one| one.kind() == Kind::ENUM_MEMBER)
                    .collect()
            }
            // `["full", "empty"] as const satisfies Kind[]`
            Kind::SATISFIES_EXPRESSION => vec![node.child(Part::Expression)],
            Kind::AS_EXPRESSION if is_const(node.child(Part::Type)) => {
                vec![node.child(Part::Expression)]
            }
            // `kind: "full" | "empty"`, `Full = "full"`
            _ => {
                let parts = [Part::Type, Part::Initializer, Part::Expression];
                let mut parts = parts.iter().map(|part| node.child(*part));
                parts.find(|part| !part.is_missing()).into_iter().collect()
            }
        }
    }

    /// `Kind`, `Record<Kind, Cart>`, `typeof KINDS`
    fn named(&mut self, aim: Aim, file: &File, node: Node, given: &Rc<Given>) -> Reply<()> {
        let mut parts = node.children();
        let is_name = [Kind::IDENTIFIER, Kind::PROPERTY_ACCESS_EXPRESSION].contains(&node.kind());
        let name = parts.next().filter(|_| !is_name).unwrap_or(node);
        let Some(symbol) = self.meant(file, name)? else {
            return Ok(());
        };
        if let Some(known) = symbol.declarations.iter().find_map(|one| given.get(one)) {
            self.left.push((aim, known.clone()));
            return Ok(());
        }
        let behind = parts.filter(|_| !is_name);
        let behind = behind.map(|one| Piece::Written(Handle::new(file, one), given.clone()));
        let behind: Vec<_> = behind.collect();
        if aim != Aim::Texts && behind.is_empty() {
            let known = self.checker.type_at(file, node)?;
            self.left.extend(known.map(|of| (aim, Piece::Known(of))));
            return Ok(());
        }
        self.follow(aim, &symbol.declarations, &behind)
    }

    /// What a name in a type means, through imports.
    fn meant(&self, file: &File, name: Node) -> Reply<Option<Symbol>> {
        match self.checker.symbol_at(file, name.end() - 1)? {
            Some(symbol) if symbol.flags.has(symbols::ALIAS) => self.checker.aliased(&symbol),
            symbol => Ok(symbol),
        }
    }

    /// `[K in Kind]: Cart`, also with other names, as in ``[K in Kind as `on${K}`]``.
    fn mapped(&mut self, aim: Aim, file: &File, node: Node, given: &Rc<Given>) {
        let key = key_of(node);
        let kinds = key.child(Part::Constraint);
        let name = node.child(Part::NameType);
        let next = match aim {
            // `{ [K in Kind]: K }[Kind]`
            Aim::Texts => node.child(Part::Type),
            _ if name.is_missing() => kinds,
            _ => name,
        };
        let mut inner = Given::clone(given);
        let kinds = Piece::Written(Handle::new(file, kinds), given.clone());
        inner.insert(Handle::new(file, key), kinds);
        let next = Piece::Written(Handle::new(file, next), Rc::new(inner));
        self.left.push((Aim::Texts, next));
    }

    /// `Cart["kind"]` is what the cart says about it, `(typeof KINDS)[number]` one of the kinds.
    fn indexed(&mut self, file: &File, node: Node, given: &Rc<Given>) -> Reply<()> {
        let of = node.child(Part::ObjectType);
        let key = node.child(Part::IndexType).children().next();
        let Some(key) = key.filter(|key| key.is_quoted()) else {
            let of = Piece::Written(Handle::new(file, of), given.clone());
            self.left.push((Aim::Texts, of));
            return Ok(());
        };
        if let Some(of) = self.type_of(file, of, given)?
            && let Some(property) = self.checker.property(&of, &key.text())?
        {
            let declared = property.declarations.into_iter().rev();
            let next = declared.map(|one| (Aim::Texts, Piece::Written(one, Rc::default())));
            self.left.extend(next);
        }
        Ok(())
    }

    /// The type that is written here, or what stands for it when it is a type parameter.
    fn type_of(&self, file: &File, node: Node, given: &Given) -> Reply<Option<Type>> {
        let name = node.children().next().unwrap_or(node);
        let symbol = match node.kind() {
            Kind::TYPE_REFERENCE => self.meant(file, name)?,
            _ => None,
        };
        let mut declared = symbol.iter().flat_map(|symbol| &symbol.declarations);
        match declared.find_map(|one| given.get(one)) {
            Some(Piece::Known(of)) => Ok(Some(of.clone())),
            Some(Piece::Written(at, given)) => {
                let file = self.checker.file_by(at.file())?;
                self.type_of(&file, file.tree.node(at.index()), given)
            }
            None => self.checker.type_at(file, node),
        }
    }
}

const REFERENCES: [Kind; 2] = [Kind::TYPE_REFERENCE, Kind::EXPRESSION_WITH_TYPE_ARGUMENTS];

const ALIASES: [Kind; 2] = [
    Kind::TYPE_ALIAS_DECLARATION,
    Kind::JS_TYPE_ALIAS_DECLARATION,
];

/// `K in Kind`
fn key_of(mapped: Node) -> Node {
    let mut parts = mapped.children();
    let key = parts.find(|one| one.kind() == Kind::TYPE_PARAMETER);
    key.unwrap_or(mapped.missing())
}
