//! Names that only a mapped type makes.
//!
//! `Record<Kind, Cart>` has a property for each text in `Kind`, and for the compiler nothing declares it. What comes
//! nearest to a declaration is that text: `"full"` in `type Kind = "full" | "empty"`. For `keyof Shop` it is the
//! property of the shop, and for `Record<string, Cart>` the word `string`.
//!
//! The compiler says which part of a type has the name. This only looks for the place where the name is written,
//! from one part to the next. Where it takes more to say which text it is, there is still the key of the mapped
//! type itself: `K in Kind`.
//!
//! `Pick<Rect, "left">` is another matter. There the rectangle declares `left`, and the text only takes it. But as long
//! as the compiler does not know the rectangle, all it has is the text, see [`Unseens`].

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::{iter, mem};

use oma_code_core::Why;

use super::leads::Lead;
use crate::doubt::Doubts;
use crate::pinned::{Kind, Part, symbols, types};
use crate::program::{Checker, File, Handle, NoAnswer, Reply, Symbol, Type};
use crate::tree::Node;
use crate::walk::is_const;

/// So many names of types are followed. A type can be made from itself, so this has to end somewhere.
const MOST_NAMES: usize = 200;

/// Why nobody sees from which type a name is taken. What is worse comes last.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Unseen {
    /// Somebody has written that type with a type parameter, `Omit<T & Priced, "id">`, and what comes out only the
    /// compiler knows. It says nothing about what it lacks there.
    Unsaid,
    /// That type is `any`: somebody has written it, or it follows from something that is missing.
    Any,
    Unknown(Why),
}

impl Unseen {
    /// Is it a reason only when something is missing?
    pub fn is_mild(self) -> bool {
        matches!(self, Self::Unsaid | Self::Any)
    }

    fn new(why: Why) -> Self {
        match why {
            Why::Untyped => Self::Any,
            why => Self::Unknown(why),
        }
    }
}

/// [`Unseen`] for many types. Thousands of places can have the same few, and those are often made from the same others, like
/// the parts of a union. So each type is looked at only once.
#[derive(Default)]
pub struct Unseens {
    /// What stands in a type itself, and the types behind it.
    looked: RefCell<HashMap<(Type, String), Rc<Made>>>,
    /// How much the compiler had said when that was not enough for a type. As long as it says no more, nobody looks again.
    waiting: RefCell<HashMap<(Type, String), usize>>,
}

impl Unseens {
    /// Does the type, or a part of it, take this name from another one, as in `Pick<Rect, "left">`, and why does nobody
    /// see it there? What else declares the name does not count.
    pub fn why(&self, checker: Checker, name: &str, of: &Type) -> Reply<Option<Unseen>> {
        let key = (of.clone(), name.to_owned());
        self.wait(checker, &key)?;
        let (mut unseen, mut is_known) = (None, true);
        let (mut left, mut seen) = (vec![of.clone()], HashSet::new());
        while let Some(next) = left.pop() {
            if !seen.insert(next.clone()) {
                continue;
            }
            match self.look(checker, name, next) {
                // The others can ask at the same time.
                Err(NoAnswer::Yet) => is_known = false,
                looked => {
                    let looked = looked?;
                    unseen = unseen.max(looked.unseen);
                    left.extend(looked.behind.iter().cloned());
                }
            }
        }
        if !is_known {
            self.set_waiting(checker, key);
            return Err(NoAnswer::Yet);
        }
        // Whoever comes to this type need not go further.
        let all = Made {
            unseen,
            ..Made::default()
        };
        self.looked.borrow_mut().insert(key, Rc::new(all));
        Ok(unseen)
    }

    fn look(&self, checker: Checker, name: &str, of: Type) -> Reply<Rc<Made>> {
        let key = (of, name.to_owned());
        if let Some(looked) = self.looked.borrow().get(&key) {
            return Ok(looked.clone());
        }
        self.wait(checker, &key)?;
        let mut search = Search::new(checker, name, None, Piece::Known(key.0.clone()));
        let made = match has_parts(&key.0) {
            true => search.divided(&key.0),
            false => search.run(),
        };
        if matches!(made, Err(NoAnswer::Yet)) {
            self.set_waiting(checker, key);
            return Err(NoAnswer::Yet);
        }
        let made = Rc::new(made?);
        self.looked.borrow_mut().insert(key, made.clone());
        Ok(made)
    }

    fn wait(&self, checker: Checker, key: &(Type, String)) -> Reply<()> {
        match self.waiting.borrow().get(key) == Some(&checker.count_answers()) {
            true => Err(NoAnswer::Yet),
            false => Ok(()),
        }
    }

    fn set_waiting(&self, checker: Checker, key: (Type, String)) {
        let answers = checker.count_answers();
        self.waiting.borrow_mut().insert(key, answers);
    }
}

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
    unseen: Option<Unseen>,
    /// Only for [`Unseens`]: the type has the name from these, and they have it from others, like the parts of a union and
    /// `Partial<Pick<Rect, "left">>` in `Pick<Partial<Pick<Rect, "left">>, "left">`. A type can lead back to itself.
    behind: Vec<Type>,
}

impl Made {
    /// The type is that of the value from which this name is taken.
    pub fn find(lead: Lead, of: &Type) -> Reply<Self> {
        let of = Piece::Known(of.clone());
        let mut made = Search::new(lead.checker, &lead.name.text(), Some(lead), of).run()?;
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
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Aim {
    /// It is the type that has the name, or a part of it.
    Itself,
    /// `Shop` in `keyof Shop`: its names are those of the type.
    Names,
    /// `"full" | "empty"`: its texts are the names of the type.
    Texts,
}

/// Which declarations of the name are known in a type?
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Declared {
    /// All there are. The type can also lack the name.
    All,
    /// Some, but the type has the name from others, and nobody has looked at those.
    Some,
    /// None, although the type has the name.
    Nothing,
}

struct Search<'l> {
    /// Nothing for [`Unseens`]: nobody asks for the places of texts then.
    lead: Option<Lead<'l>>,
    checker: Checker<'l>,
    name: &'l str,
    left: Vec<(Aim, Piece)>,
    seen: HashSet<(Aim, Type)>,
    followed: usize,
    made: Made,
}

impl<'l> Search<'l> {
    fn new(checker: Checker<'l>, name: &'l str, lead: Option<Lead<'l>>, of: Piece) -> Self {
        Self {
            lead,
            checker,
            name,
            left: vec![(Aim::Itself, of)],
            seen: HashSet::new(),
            followed: 0,
            made: Made::default(),
        }
    }

    fn run(&mut self) -> Reply<Made> {
        let mut is_known = true;
        while let Some((aim, piece)) = self.left.pop() {
            match self.step(aim, piece) {
                // The others can ask at the same time.
                Err(NoAnswer::Yet) => is_known = false,
                step => step?,
            }
        }
        match is_known {
            true => Ok(mem::take(&mut self.made)),
            false => Err(NoAnswer::Yet),
        }
    }

    /// The parts of a type are all there is, and each of them is looked at by itself.
    fn divided(&mut self, of: &Type) -> Reply<Made> {
        let behind = match self.declared(of)? {
            Declared::All => Vec::new(),
            Declared::Some | Declared::Nothing => self.parts(of, &[])?,
        };
        Ok(Made {
            behind,
            ..Made::default()
        })
    }

    fn step(&mut self, aim: Aim, piece: Piece) -> Reply<()> {
        match piece {
            Piece::Known(of) => self.known(aim, &of),
            Piece::Written(at, given) => {
                let file = self.checker.file_by(at.file())?;
                self.written(aim, &file, file.tree.node(at.index()), &given)
            }
        }
    }

    fn known(&mut self, aim: Aim, of: &Type) -> Reply<()> {
        if !self.seen.insert((aim, of.clone())) {
            return Ok(());
        }
        let known = match aim {
            Aim::Itself | Aim::Names => self.declared(of)?,
            Aim::Texts => Declared::Nothing,
        };
        if known == Declared::All {
            return Ok(());
        }
        let (symbol, alias) = (self.checker.symbol_of(of), self.checker.alias_of(of));
        let (symbol, alias) = (symbol?, alias?);
        let wanted = match aim {
            Aim::Itself | Aim::Names => &[Kind::MAPPED_TYPE, Kind::OBJECT_LITERAL_EXPRESSION][..],
            Aim::Texts => &[Kind::ENUM_DECLARATION, Kind::ENUM_MEMBER],
        };
        let all = symbol.map_or(Vec::new(), |symbol| symbol.declarations);
        let declared = all.iter().filter(|one| wanted.contains(&one.kind()));
        // `take(cart, "total")`: something declares the name, but only the compiler knows from which type it is taken.
        let is_said = known == Declared::Some && alias.is_none();
        let declared = declared.filter(|one| !is_said || one.kind() != Kind::MAPPED_TYPE);
        let declared: Vec<_> = declared.cloned().collect();
        // All texts of a type with a name are written where it is declared.
        if aim != Aim::Texts || alias.is_none() && declared.is_empty() {
            let parts = self.parts(of, &all)?.into_iter().rev();
            let parts = parts.map(|part| (aim, Piece::Known(part)));
            self.left.extend(parts);
        }
        // Then the parts are all there is, with everything in them that stands for a type parameter.
        if has_parts(of) && self.lead.is_none() {
            return Ok(());
        }
        let mapped = declared
            .iter()
            .filter(|one| one.kind() == Kind::MAPPED_TYPE);
        for one in mapped.filter(|_| aim == Aim::Itself) {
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
        if has_parts(of) {
            let mut parts = self.checker.parts(of)?;
            // Nobody knows where a text like `"full"` is written.
            parts.retain(|part| part.has_origin() || part.flags.has(types::INTERSECTION));
            return Ok(parts);
        }
        if of.flags.has(types::TYPE_PARAMETER) {
            return Ok(Vec::from_iter(self.checker.constraint(of)?));
        }
        let mut kinds = declared.iter().map(Handle::kind);
        match kinds.any(|kind| EXTENDING.contains(&kind)) {
            true => self.checker.bases(of),
            false => Ok(Vec::new()),
        }
    }

    /// `{ [K in keyof Shop]: 1 }` has its names from the shop.
    fn declared(&mut self, of: &Type) -> Reply<Declared> {
        if let Some(property) = self.checker.property(of, self.name)? {
            let known = match property.is_combined() && self.lead.is_none() {
                _ if property.declarations.is_empty() => Declared::Nothing,
                true => Declared::Some,
                false => Declared::All,
            };
            self.made.names.extend(property.declarations);
            return Ok(known);
        }
        let indexes = self.checker.indexes(of)?.into_iter();
        let indexes: Vec<_> = indexes.filter(|index| index.fits(self.name)).collect();
        self.made.is_any |= !indexes.is_empty();
        let is_absent = indexes.is_empty();
        let declared = indexes.into_iter().filter_map(|index| index.declaration);
        let before = self.made.all.len();
        self.made.all.extend(declared);
        Ok(match is_absent || self.made.all.len() > before {
            true => Declared::All,
            false => Declared::Nothing,
        })
    }

    /// Where this type is written on the way to the value: `Record<"full" | "empty", Cart>`. Only there the texts in
    /// it have a place.
    fn reference(&self, of: &Type, alias: &Symbol) -> Reply<Option<Handle>> {
        let mut found = Vec::new();
        for name in self.lead.map_or(Vec::new(), Lead::names) {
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
            self.made.unseen = self.made.unseen.max(Some(Unseen::Unsaid));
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
        if self.lead.is_none() && aim != Aim::Texts && self.is_general(file, node, given)? {
            match node.kind() {
                Kind::UNION_TYPE | Kind::INTERSECTION_TYPE => {
                    return self.each(file, node, given);
                }
                kind if FOLLOWED.contains(&kind) => {}
                // `T["cart"]`
                _ => return Ok(()),
            }
        }
        let next = match node.kind() {
            Kind::TYPE_REFERENCE
            | Kind::EXPRESSION_WITH_TYPE_ARGUMENTS
            | Kind::TYPE_QUERY
            | Kind::IDENTIFIER
            | Kind::PROPERTY_ACCESS_EXPRESSION => return self.named(aim, file, node, given),
            Kind::MAPPED_TYPE => return self.mapped(aim, file, node, given),
            Kind::OBJECT_LITERAL_EXPRESSION if aim != Aim::Texts => {
                return self.spread(aim, file, node);
            }
            Kind::INDEXED_ACCESS_TYPE if aim == Aim::Texts => {
                return self.indexed(file, node, given);
            }
            Kind::PARENTHESIZED_TYPE => node.children().collect(),
            Kind::UNION_TYPE | Kind::INTERSECTION_TYPE
                if aim == Aim::Texts || self.lead.is_some() =>
            {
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

    /// `{ ...carts, ...(is_full && more) }`
    fn spread(&mut self, aim: Aim, file: &File, node: Node) -> Reply<()> {
        let spread = node.children();
        for one in spread.filter(|one| one.kind() == Kind::SPREAD_ASSIGNMENT) {
            let known = self.checker.type_at(file, one.child(Part::Expression))?;
            let parts = match known {
                Some(of) if of.flags.has(types::UNION) => self.checker.parts(&of)?,
                known => Vec::from_iter(known),
            };
            let parts = parts.into_iter().map(|part| (aim, Piece::Known(part)));
            self.left.extend(parts);
        }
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
    fn mapped(&mut self, aim: Aim, file: &File, node: Node, given: &Rc<Given>) -> Reply<()> {
        let key = key_of(node);
        let kinds = key.child(Part::Constraint);
        let name = node.child(Part::NameType);
        if aim != Aim::Texts && self.lead.is_none() {
            self.made.unseen = self.made.unseen.max(self.unseen(file, kinds, given)?);
        }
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
        Ok(())
    }

    /// `[P in K]` with `K extends keyof T`: for the compiler `T` declares the names. Why does it not see this one there?
    fn unseen(&mut self, file: &File, kinds: Node, given: &Rc<Given>) -> Reply<Option<Unseen>> {
        if kinds.kind() != Kind::TYPE_REFERENCE {
            return Ok(None);
        }
        let name = kinds.children().next().unwrap_or(kinds);
        let declared = self.meant(file, name)?.map(|kinds| kinds.declarations);
        let mut declared = declared.into_iter().flatten();
        let Some(declared) = declared.find(|one| one.kind() == Kind::TYPE_PARAMETER) else {
            return Ok(None);
        };
        let file = self.checker.file_by(declared.file())?;
        let limit = file.tree.node(declared.index()).child(Part::Constraint);
        // `K extends string`, and `keyof any` for `Record`, say nothing about where the names are from.
        let is_from = |limit: Type| limit.flags.has(types::INDEX);
        if limit.is_missing() || !self.checker.type_at(&file, limit)?.is_some_and(is_from) {
            return Ok(None);
        }
        let from = limit.children().next();
        let Some(from) = from.filter(|_| limit.kind() == Kind::TYPE_OPERATOR) else {
            return Ok(Some(Unseen::Unsaid));
        };
        let from = self.meaning(&file, from, given)?;
        if let Piece::Written(at, given) = &from {
            let file = self.checker.file_by(at.file())?;
            if self.is_general(&file, file.tree.node(at.index()), given)? {
                return Ok(self.inside(from)?.unseen);
            }
        }
        let Some(from) = self.type_of(&from)? else {
            return Ok(Some(Unseen::Unsaid));
        };
        match self.checker.property(&from, self.name)? {
            Some(found) => {
                self.made.behind.extend(found.is_combined().then_some(from));
                Ok(None)
            }
            // Only the compiler knows what stands for this `T`.
            None if from.flags.has(types::TYPE_PARAMETER) => Ok(Some(Unseen::Unsaid)),
            None => {
                let doubts = Doubts {
                    checker: self.checker,
                    for_everyone: true,
                };
                let why = doubts.vague_value(&from, self.name)?;
                Ok(why.map(Unseen::new))
            }
        }
    }

    /// Looks for the name in a type apart from the others. When it is not there, only the compiler can say why.
    fn inside(&mut self, of: Piece) -> Reply<Made> {
        let mut inner = Search::new(self.checker, self.name, None, of);
        inner.followed = self.followed;
        let mut made = inner.run()?;
        self.followed = inner.followed;
        self.made.behind.append(&mut made.behind);
        if made.names.is_empty() && !made.is_any {
            made.unseen = made.unseen.max(Some(Unseen::Unsaid));
        }
        Ok(made)
    }

    /// `T & Priced`: each part has to have the name, or to list all that it has.
    fn each(&mut self, file: &File, node: Node, given: &Rc<Given>) -> Reply<()> {
        for one in node.children() {
            let made = self.inside(Piece::Written(Handle::new(file, one), given.clone()))?;
            if !LISTED.contains(&one.kind()) {
                self.made.unseen = self.made.unseen.max(made.unseen);
            }
            self.made.names.extend(made.names);
            self.made.is_any |= made.is_any;
        }
        Ok(())
    }

    /// Does this name a type parameter for which something is given? At this place the compiler does not know what that is.
    fn is_general(&self, file: &File, node: Node, given: &Given) -> Reply<bool> {
        let mut parameters = HashSet::new();
        for one in given.keys() {
            let file = self.checker.file_by(one.file())?;
            let name = file.tree.node(one.index()).child(Part::Name);
            parameters.insert(name.text().into_owned());
        }
        let mut names: Vec<_> = iter::once(node).chain(node.below()).collect();
        names.retain(|one| one.kind() == Kind::IDENTIFIER && parameters.contains(&*one.text()));
        // `{ T: string }` and `<T>(one: T) => void` have a `T` of their own. All of them are asked at once.
        let meant: Vec<_> = names.iter().map(|name| self.meant(file, *name)).collect();
        for symbol in meant {
            let symbol = symbol?;
            let mut declared = symbol.iter().flat_map(|symbol| &symbol.declarations);
            if declared.any(|one| given.contains_key(one)) {
                return Ok(true);
            }
        }
        Ok(false)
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
        let of = self.meaning(file, of, given)?;
        if let Some(of) = self.type_of(&of)?
            && let Some(property) = self.checker.property(&of, &key.text())?
        {
            let declared = property.declarations.into_iter().rev();
            let next = declared.map(|one| (Aim::Texts, Piece::Written(one, Rc::default())));
            self.left.extend(next);
        }
        Ok(())
    }

    /// What is written here, or what stands for it when it is a type parameter.
    fn meaning(&self, file: &File, node: Node, given: &Rc<Given>) -> Reply<Piece> {
        let name = node.children().next().unwrap_or(node);
        let symbol = match node.kind() {
            Kind::TYPE_REFERENCE => self.meant(file, name)?,
            _ => None,
        };
        let mut declared = symbol.iter().flat_map(|symbol| &symbol.declarations);
        match declared.find_map(|one| given.get(one)) {
            Some(Piece::Written(at, given)) => {
                let file = self.checker.file_by(at.file())?;
                self.meaning(&file, file.tree.node(at.index()), given)
            }
            Some(known) => Ok(known.clone()),
            None => Ok(Piece::Written(Handle::new(file, node), given.clone())),
        }
    }

    fn type_of(&self, piece: &Piece) -> Reply<Option<Type>> {
        match piece {
            Piece::Known(of) => Ok(Some(of.clone())),
            Piece::Written(at, _) => {
                let file = self.checker.file_by(at.file())?;
                self.checker.type_at(&file, file.tree.node(at.index()))
            }
        }
    }
}

/// These are followed also when there are type parameters in them.
const FOLLOWED: [Kind; 6] = [
    Kind::TYPE_REFERENCE,
    Kind::EXPRESSION_WITH_TYPE_ARGUMENTS,
    Kind::MAPPED_TYPE,
    Kind::PARENTHESIZED_TYPE,
    Kind::CONDITIONAL_TYPE,
    Kind::TYPE_LITERAL,
];

/// What stands in one of these is all there is: `{ kind: string }`, `null`.
const LISTED: [Kind; 2] = [Kind::TYPE_LITERAL, Kind::LITERAL_TYPE];

const EXTENDING: [Kind; 3] = [
    Kind::INTERFACE_DECLARATION,
    Kind::CLASS_DECLARATION,
    Kind::CLASS_EXPRESSION,
];

const REFERENCES: [Kind; 2] = [Kind::TYPE_REFERENCE, Kind::EXPRESSION_WITH_TYPE_ARGUMENTS];

const ALIASES: [Kind; 2] = [
    Kind::TYPE_ALIAS_DECLARATION,
    Kind::JS_TYPE_ALIAS_DECLARATION,
];

fn has_parts(of: &Type) -> bool {
    of.flags.has(types::UNION) || of.flags.has(types::INTERSECTION)
}

/// `K in Kind`
fn key_of(mapped: Node) -> Node {
    let mut parts = mapped.children();
    let key = parts.find(|one| one.kind() == Kind::TYPE_PARAMETER);
    key.unwrap_or(mapped.missing())
}
