//! What a key picks out of a type: `Shelf[K]`, `shelf[name]`.
//!
//! Nobody writes the name of the member there, so no name leads to it. And the shelf and its key can be type
//! parameters. What stands for them nobody writes down either: the calls and the types on the way say it. So the walk
//! looks at these places at the end, as at conditional types, and goes on at each member that the key can mean with
//! anything that somebody gives on the way.

use oma_code_core::Refusal;
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};

use super::{FUNCTIONS, Look, called};
use crate::class::is_class;
use crate::pinned::{Kind, Part, symbols, types};
use crate::program::{Checker, File, Handle, Reply, Symbol, Type};
use crate::role::{bare_key, is_pattern, key};
use crate::tree::Node;
use crate::walk::guards::{member, owner};
use crate::walk::{Choice, Lack, Seen, Step, Walk};

/// Of a type with more members than this nobody looks at each of them.
const MOST_MEMBERS: usize = 500;

/// So often one key can lead to the next one, as in `Shop[A][K]`.
const MOST_PICKED: usize = 100;

/// Types and values that nobody declares. Numbers and texts are others.
const WRITTEN: [&str; 10] = [
    "string",
    "number",
    "boolean",
    "bigint",
    "symbol",
    "true",
    "false",
    "null",
    "undefined",
    "void",
];

/// Members that have the type, or the value, that stands there.
const PROPERTIES: [Kind; 3] = [
    Kind::PROPERTY_SIGNATURE,
    Kind::PROPERTY_DECLARATION,
    Kind::PROPERTY_ASSIGNMENT,
];

/// What gives something to a function, and to its type parameters.
const CALLS: [Kind; 5] = [
    Kind::CALL_EXPRESSION,
    Kind::NEW_EXPRESSION,
    Kind::TAGGED_TEMPLATE_EXPRESSION,
    Kind::JSX_OPENING_ELEMENT,
    Kind::JSX_SELF_CLOSING_ELEMENT,
];

/// What stands for the type parameters on the way. It holds for one program.
#[derive(Default)]
pub struct Given {
    /// The places that somebody asks.
    places: Vec<Handle>,
    /// By the declaration of the parameter.
    types: HashMap<Handle, Vec<Type>>,
    /// The parameters of functions that somebody hands on, as in `names.map(get)`. Nobody sees what these are called with.
    open: HashSet<Handle>,
    /// The steps and the calls that have been asked.
    steps: HashSet<usize>,
    calls: HashSet<Handle>,
}

/// What counts for a type parameter?
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Counts {
    /// What somebody gives for it on the way. When nobody does, what it is at least.
    Given,
    /// Both, because nobody knows from which side the walk came: from inside of its function, or from a call.
    Both,
    /// Only what it is at least. By that the compiler goes inside of its function.
    Least,
}

impl Given {
    pub(in crate::walk) fn new(places: &[Handle]) -> Self {
        Self {
            places: places.to_vec(),
            ..Self::default()
        }
    }

    fn add(&mut self, given: Vec<(Handle, Type)>) {
        for (parameter, type_) in given {
            let types = self.types.entry(parameter).or_default();
            if !types.contains(&type_) {
                types.push(type_);
            }
        }
    }
}

/// What a key can be.
#[derive(Default)]
struct Keys {
    /// Types like `"total"`, each for one name.
    names: Vec<Type>,
    /// It can be every name that the type has.
    are_all: bool,
    /// It can be any name at all: `string`.
    are_any: bool,
}

/// What a key picks out of a type.
#[derive(Default)]
struct Found {
    members: Vec<Symbol>,
    /// What `[name: string]: Cart` has for each other name, and what stands in a list.
    others: Vec<Type>,
}

/// From what has something been picked by what? A type can lead to itself, and also to new ones without an end.
type Picked = HashSet<(Type, Type, Counts)>;

impl Walk<'_> {
    /// Looks at each place with a key on the way: which members can it mean?
    pub(in crate::walk) fn keys(&mut self, checker: Checker) -> Result<Vec<usize>, Refusal> {
        if self.keyed.is_empty() {
            return Ok(Vec::new());
        }
        self.collect(checker)?;
        let keyed: Vec<_> = self.keyed.iter().cloned().collect();
        let found = checker.decide(&keyed, |at| {
            let file = checker.file_by(at.file())?;
            let mut look = Look {
                walk: self,
                checker,
                file: &file,
                seen: Seen::default(),
            };
            look.by_key(file.node(at))?;
            Ok(look.seen)
        })?;
        let mut next = Vec::new();
        for (at, seen) in keyed.into_iter().zip(found) {
            let step = self.steps.number(&Step::Keyed(at));
            next.extend(self.keep(checker, step, seen.unwrap_or_else(|_| Seen::unknown())));
        }
        Ok(next)
    }

    /// Asks the names and the calls that are new on the way what they give to type parameters.
    fn collect(&mut self, checker: Checker) -> Result<(), Refusal> {
        let (mut names, mut calls) = (Vec::new(), Vec::new());
        for (number, (step, kept)) in self.steps.all().iter().zip(&self.kept).enumerate() {
            let is_built_in = checker.is_library(step.at().file());
            let Some(kept) = kept.as_ref().filter(|_| !is_built_in) else {
                continue;
            };
            if self.given.steps.insert(number) {
                let is_name = matches!(&**step, Step::Name(_) | Step::Shorthand(_));
                names.extend(is_name.then(|| step.at()));
                let new = kept.seen.calls.iter();
                calls.extend(new.filter(|call| self.given.calls.insert((*call).clone())));
            }
        }
        let by_names = checker.decide(&names, |name| checker.given_to(name))?;
        let by_calls = checker.decide(&calls, |call| checker.given_by(call))?;
        names.extend(calls);
        let handed_on = checker.decide(&names, |one| checker.handed_on(one))?;
        let all = by_names.into_iter().chain(by_calls);
        all.flatten().for_each(|given| self.given.add(given));
        let handed_on = handed_on.into_iter().flatten().flatten();
        self.given.open.extend(handed_on);
        Ok(())
    }
}

impl<'l> Look<'l, '_> {
    /// Goes on at what the key of this entry means, when it is one like in `{ [name]: cart }`.
    pub(super) fn by_entry(&mut self, entry: Node<'l>) {
        let is_computed = key(entry).kind() == Kind::COMPUTED_PROPERTY_NAME;
        if is_computed && !bare_key(entry).is_quoted() {
            self.go(Step::Keyed, entry);
        }
    }

    /// The name in `Shelf["box"]` leads to all that it can mean. But of `S["box"]` somebody else says what the `S` is.
    pub(super) fn by_spelled(&mut self, of: Node<'l>) -> Reply<()> {
        let type_ = self.checker.type_at(self.file, of)?;
        if self.checker.is_open(Vec::from_iter(type_))? {
            self.go(Step::Keyed, of.parent());
        }
        Ok(())
    }

    /// `Shelf[K]`, `shelf[name]`, `const { [name]: cart } = shelf` and the entry of `{ [name]: cart }`.
    fn by_key(&mut self, node: Node<'l>) -> Reply<()> {
        self.seen.is_typed = true;
        let (all, by) = match node.kind() {
            Kind::INDEXED_ACCESS_TYPE => {
                let (of, by) = (node.child(Part::ObjectType), node.child(Part::IndexType));
                let each = for_each(self.checker, self.file, of, by)?;
                if let Some(each) = each
                    && !self.is_asked_inside(&each)?
                {
                    return Ok(());
                }
                (Vec::from_iter(self.checker.type_at(self.file, of)?), by)
            }
            Kind::ELEMENT_ACCESS_EXPRESSION => {
                let of = self.checker.type_at(self.file, owner(node))?;
                (Vec::from_iter(of), member(node))
            }
            Kind::BINDING_ELEMENT => (self.apart(node.parent())?, bare_key(node)),
            _ if is_pattern(node.parent()) => (self.apart(node.parent())?, bare_key(node)),
            _ => {
                let of = self.checker.expected_at(self.file, node.parent())?;
                if let Some(of) = &of {
                    self.unknown_key(bare_key(node), of)?;
                }
                (Vec::from_iter(of), bare_key(node))
            }
        };
        let by = self.checker.type_at(self.file, by)?;
        let Some(by) = by.filter(|_| !all.is_empty()) else {
            self.seen.is_blind = true;
            return Ok(());
        };
        let mut picked = Picked::default();
        let mut found = Vec::new();
        for of in all {
            found.extend(self.pick_by(&of, &by, Counts::Given, &mut picked)?);
            if is_inside(node) && self.checker.is_open(vec![of.clone(), by.clone()])? {
                found.extend(self.pick_by(&of, &by, Counts::Least, &mut picked)?);
            }
        }
        for member in found.into_iter().flat_map(|found| found.members) {
            if !self.is_settled(&member)? {
                self.declarations(&member, false)?;
            }
        }
        Ok(())
    }

    /// `{ [name.trim()]: cart }`: without the library nobody knows if that is a text, a number or a symbol, and which name
    /// `{ [KEY]: cart }` has only its file says. The compiler takes something of this type all the same.
    fn unknown_key(&mut self, key: Node<'l>, of: &Type) -> Reply<()> {
        let type_ = self.checker.type_at(self.file, key)?;
        let is_unknown = type_.is_some_and(|type_| type_.flags.has(types::ANY));
        if is_unknown && !self.is_same_for_all(of)? {
            self.names(key);
            self.choose(Choice::Here);
        }
        Ok(())
    }

    /// Does each key that fits this type mean the same there? It does when the type has nothing but `[name: string]: Cart`.
    /// Otherwise it can be the name of a member, or a number for which there is another one, or it does not begin with `cart`.
    /// And as long as nobody knows the type, the key says nothing.
    fn is_same_for_all(&self, of: &Type) -> Reply<bool> {
        let mut kinds = Vec::new();
        for part in self.checker.with_members(std::slice::from_ref(of))? {
            if self.checker.has_properties(&part)? {
                return Ok(false);
            }
            let indexes = self.checker.indexes(&part)?.into_iter();
            kinds.extend(indexes.map(|index| index.key_type));
        }
        kinds.dedup();
        // A text can be a number, too.
        let mut each = kinds.iter().map(|kind| kind.flags);
        let is_plain = each.all(|kind| kind.has(types::STRING) || kind.has(types::NUMBER));
        Ok(is_plain && kinds.len() < 2)
    }

    /// Does somebody write out what this member is, as in `{ LEFT: "left" }`? Then nothing else decides about it.
    fn is_settled(&self, member: &Symbol) -> Reply<bool> {
        for one in &member.declarations {
            let file = self.checker.file_by(one.file())?;
            let node = file.node(one);
            let type_ = node.child(Part::Type);
            let value = match type_.is_missing() {
                true => node.child(Part::Initializer),
                false => type_,
            };
            if !PROPERTIES.contains(&node.kind()) || !is_written(value) {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// What a key can mean of a type. Nothing when it has been asked before.
    fn pick_by(
        &mut self,
        of: &Type,
        key: &Type,
        counts: Counts,
        picked: &mut Picked,
    ) -> Reply<Option<Found>> {
        if !picked.insert((of.clone(), key.clone(), counts)) {
            return Ok(None);
        }
        let mut found = Found::default();
        let mut is_too_much = picked.len() > MOST_PICKED;
        if !is_too_much {
            let mut keys = Keys::default();
            self.keys(key, counts, &mut keys)?;
            for owner in self.owners(of, counts, picked)? {
                self.pick_from(&owner, &keys, &mut found)?;
            }
            is_too_much = found.members.len() > MOST_MEMBERS;
        }
        if is_too_much {
            found = Found::default();
            self.seen.lacks.push(Lack::Unknown);
        }
        Ok(Some(found))
    }

    /// Adds what these keys can mean of one type.
    fn pick_from(&mut self, owner: &Type, keys: &Keys, found: &mut Found) -> Reply<()> {
        self.typed(Some(owner))?;
        let mut members = Vec::new();
        if keys.are_all {
            members.extend(self.checker.properties(owner)?);
        }
        let named = keys.names.iter();
        let named = named.map(|name| self.checker.property_by(owner, name));
        // All of them are asked at once.
        let named: Vec<_> = named.collect();
        let mut is_without = false;
        for one in named {
            let one = one?;
            is_without |= one.is_none();
            members.extend(one);
        }
        found.members.extend(members);
        if is_without {
            self.names_elsewhere(owner)?;
        }
        if keys.are_all || keys.are_any || is_without {
            let indexes = self.checker.indexes(owner)?;
            found
                .others
                .extend(indexes.into_iter().map(|index| index.value_type));
        }
        Ok(())
    }

    /// `[name: string]: Cart` also stands for a name that something missing can declare: what the type extends, or the names in
    /// `{ [N in Names]: Cart }`. When only a value in the type lacks something, that is not about the name.
    fn names_elsewhere(&mut self, owner: &Type) -> Reply<()> {
        let symbol = self.checker.symbol_of(owner)?;
        let mut declared = symbol.iter().flat_map(|symbol| &symbol.declarations);
        if declared.any(|one| one.kind() == Kind::MAPPED_TYPE) {
            self.choose(Choice::Here);
        }
        self.based(std::slice::from_ref(owner))
    }

    /// Adds what a key of this type can be.
    fn keys(&mut self, of: &Type, counts: Counts, keys: &mut Keys) -> Reply<()> {
        // The last one is what else a condition says about a part.
        let (mut parts, mut seen) = (vec![(of.clone(), counts, None)], HashSet::default());
        while let Some((part, counts, known)) = parts.pop() {
            if !seen.insert((part.clone(), known.clone())) {
                continue;
            }
            let is = |flags| part.flags.has(flags);
            let is_any = is_any_name(&part);
            if self.checker.is_name(&part) {
                keys.names.push(part);
            } else if is(types::UNION) {
                let inner = self.checker.parts(&part)?.into_iter();
                parts.extend(inner.map(|one| (one, counts, known.clone())));
            } else if is(types::INTERSECTION) {
                // In `K & keyof Shelf` and `K & string` the `K` says more.
                let inner = self.checker.parts(&part)?.into_iter();
                let is_wide = |one: &Type| one.flags.has(types::INDEX) || is_any_name(one);
                let (wide, mut own): (Vec<_>, Vec<_>) = inner.partition(is_wide);
                let mut all = wide.iter().filter(|one| one.flags.has(types::INDEX));
                let known = all.next().cloned().or(known);
                if own.is_empty() {
                    own = wide;
                }
                parts.extend(own.into_iter().map(|one| (one, counts, known.clone())));
            } else if is(types::TYPE_PARAMETER) {
                let (given, is_told) = self.standing_for(&part, counts)?;
                // Whatever somebody gives, it is one of those that it is at least.
                keys.are_all |= !is_told && self.checker.constraint(&part)?.is_none();
                let given = given.into_iter();
                parts.extend(given.map(|(one, counts)| (one, counts, known.clone())));
            } else if let Some([bare, known]) = self.checker.behind_condition(&part) {
                parts.push((bare, counts, Some(known)));
            } else if let Some(known) = known.filter(|_| is_any) {
                parts.push((known, counts, None));
            } else {
                keys.are_any |= is_any;
                // `keyof Shelf` can be each name that a shelf has. A shelf is no key: somebody gives it for the `T` in
                // `T extends keyof Shop ? Shop[T] : T`.
                keys.are_all |= !is_any && !is(types::NEVER) && !is(types::OBJECT);
            }
        }
        Ok(())
    }

    /// The types with members of their own from which a key picks something here.
    fn owners(&mut self, of: &Type, counts: Counts, picked: &mut Picked) -> Reply<Vec<Type>> {
        let mut found = Vec::new();
        let mut parts = vec![(of.clone(), counts)];
        let mut seen = HashSet::default();
        while let Some((part, counts)) = parts.pop() {
            if !seen.insert(part.clone()) {
                continue;
            }
            let is = |flags| part.flags.has(flags);
            let with = |one| (one, counts);
            if is(types::OBJECT) {
                parts.extend(self.passed_on(&part)?.into_iter().map(with));
                found.push(part);
            } else if is(types::UNION) || is(types::INTERSECTION) {
                parts.extend(self.checker.parts(&part)?.into_iter().map(with));
            } else if is(types::TYPE_PARAMETER) {
                let (given, is_told) = self.standing_for(&part, counts)?;
                self.seen.is_blind |= !is_told;
                parts.extend(given);
            } else if let Some(both) = self.checker.behind_condition(&part) {
                parts.extend(both.map(with));
            } else if let Some([of, key]) = self.checker.indexed(&part) {
                // `Shop[A][K]`, `Shops[number][K]`
                let Some(inner) = self.pick_by(&of, &key, counts, picked)? else {
                    continue;
                };
                self.seen.is_blind |= inner.members.is_empty() && inner.others.is_empty();
                parts.extend(inner.others.into_iter().map(with));
                for member in inner.members {
                    parts.extend(self.checker.type_of(&member)?.map(with));
                }
            } else {
                // Is it missing?
                self.typed(Some(&part))?;
                self.seen.is_blind |= self.checker.is_undecided(&part);
            }
        }
        Ok(found)
    }

    /// The types from which a mapped type has its members when it has none itself: the `S` of `{ [N in keyof S]: … }` and of
    /// `{ [N in K]: S[N] }`, as in `Partial<S>` and `Pick<Shelf, K>`.
    fn passed_on(&self, of: &Type) -> Reply<Vec<Type>> {
        let mut found = Vec::new();
        let mapped = self.checker.mapped(of)?.into_iter();
        let mut parts: Vec<_> = mapped.flat_map(|of| [of.names, of.each]).collect();
        while let Some(part) = parts.pop() {
            if part.flags.has(types::UNION) {
                // `S[N] | undefined`, when each is only perhaps there.
                parts.extend(self.checker.parts(&part)?);
            } else {
                let by_key = self.checker.indexed(&part).map(|[of, _]| of);
                found.extend(by_key.or_else(|| self.checker.named_by(&part)));
            }
        }
        Ok(found)
    }

    /// What stands for a type parameter, each with what counts for that in turn. And is this all that can stand for it?
    fn standing_for(
        &mut self,
        parameter: &Type,
        counts: Counts,
    ) -> Reply<(Vec<(Type, Counts)>, bool)> {
        let declared = self.checker.declares(parameter)?;
        let given = declared.as_ref().filter(|_| counts != Counts::Least);
        let given = given.and_then(|declared| self.walk.given.types.get(declared));
        let given = given.into_iter().flatten();
        let mut all: Vec<_> = given.map(|one| (one.clone(), Counts::Both)).collect();
        let is_told = match &declared {
            // When it can be anything, nobody picks something out of it there.
            _ if counts == Counts::Least => true,
            None => false,
            Some(declared) if all.is_empty() => self.is_asked_inside(declared)?,
            // Whoever gets a function that somebody hands on can give something else.
            Some(declared) => !self.walk.given.open.contains(declared),
        };
        if all.is_empty() || !is_told || counts == Counts::Both {
            let least = self.checker.constraint(parameter)?;
            all.extend(least.map(|one| (one, counts)));
            if let Some(declared) = &declared {
                // `K extends keyof Shelf`: each name that another file adds to the shelf is one more.
                let file = self.checker.file_by(declared.file())?;
                let bound = file.node(declared).child(Part::Constraint);
                self.seen.takes_all |= bound.source().contains("keyof");
            }
        }
        Ok((all, is_told))
    }

    /// Nobody gives something for this type parameter. When somebody asks inside of its function, that is no wonder, and there
    /// the compiler goes by what it is at least. Otherwise it stands for something that the walk does not see: somebody hands
    /// the function on, or a condition takes it out of another type.
    fn is_asked_inside(&self, parameter: &Handle) -> Reply<bool> {
        let file = self.checker.file_by(parameter.file())?;
        let whole = Handle::new(&file, file.node(parameter).parent());
        let mut places = self.walk.given.places.iter();
        Ok(places.any(|place| place.is_inside(&whole)))
    }
}

/// The `K` of `{ [K in keyof Shelf]: Shelf[K] }`: this type has the members of the shelf, and each is declared there. So a name
/// leads to it.
fn for_each(checker: Checker, file: &File, of: Node, key: Node) -> Reply<Option<Handle>> {
    let name = key.children().next().unwrap_or(key.missing());
    if key.kind() != Kind::TYPE_REFERENCE || !name.is_word() {
        return Ok(None);
    }
    let symbol = checker.symbol_at(file, name.end() - 1)?;
    let declared = symbol.and_then(|symbol| symbol.declarations.into_iter().next());
    Ok(declared.filter(|declared| {
        if declared.file() != file.key {
            return false;
        }
        let parameter = file.node(declared);
        let mapped = parameter.parent();
        // With `as` the members have other names, and nobody declares them.
        let is_plain =
            mapped.kind() == Kind::MAPPED_TYPE && mapped.child(Part::NameType).is_missing();
        is_plain && each_of(parameter).is_some_and(|all| all.source() == of.source())
    }))
}

/// The `Shelf` of `K in keyof Shelf`.
fn each_of(parameter: Node) -> Option<Node> {
    let bound = parameter.child(Part::Constraint);
    let is_all = bound.kind() == Kind::TYPE_OPERATOR && bound.source().starts_with("keyof");
    bound.children().next().filter(|_| is_all)
}

/// Can somebody have a value there whose type still has the type parameters in it? They can in a function with a body, and in
/// a class with such functions.
fn is_inside(key: Node) -> bool {
    let runs = |one: Node| {
        let has_body = FUNCTIONS.contains(&one.kind()) && !one.child(Part::Body).is_missing();
        has_body || !one.child(Part::Initializer).is_missing()
    };
    let mut above = key.above();
    key.kind() != Kind::INDEXED_ACCESS_TYPE
        || above.any(|outer| runs(outer) || is_class(outer) && outer.children().any(runs))
}

/// Does somebody else get what has this name, as in `names.map(get)`? Or does only its type count: `typeof get`?
fn is_handed_on(name: Node) -> bool {
    let is_tag = name.parent().child(Part::TagName) == name;
    let mut above = name.above().map(Node::kind);
    let takes =
        |kind| CALLS.contains(&kind) || [Kind::JSX_ELEMENT, Kind::TYPE_QUERY].contains(&kind);
    !is_tag && above.any(takes)
}

/// Is it a type or a value like `number`, `"left" | "right"` and `true`?
fn is_written(of: Node) -> bool {
    match of.kind() {
        Kind::LITERAL_TYPE | Kind::UNION_TYPE | Kind::PARENTHESIZED_TYPE => {
            of.children().all(is_written)
        }
        kind => of.is_quoted() || kind == Kind::NUMERIC_LITERAL || WRITTEN.contains(&of.source()),
    }
}

/// `string`, `number`, `symbol`
fn is_any_name(of: &Type) -> bool {
    let names = [types::STRING, types::NUMBER, types::ES_SYMBOL];
    names.into_iter().any(|name| of.flags.has(name))
}

impl Checker<'_> {
    /// Does only a call or another type say what one of these is, as for `S` and `S | Shelf`?
    fn is_open(&self, mut parts: Vec<Type>) -> Reply<bool> {
        while let Some(part) = parts.pop() {
            if part.flags.has(types::UNION) || part.flags.has(types::INTERSECTION) {
                parts.extend(self.parts(&part)?);
            } else if part.flags.has(types::TYPE_PARAMETER)
                || !part.flags.has(types::OBJECT) && self.at_least(&part)?.is_some()
            {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Where somebody has written this type parameter.
    fn declares(&self, parameter: &Type) -> Reply<Option<Handle>> {
        let symbol = self.symbol_of(parameter)?;
        Ok(symbol.and_then(|symbol| symbol.declarations.into_iter().next()))
    }

    /// Type parameters by their declarations, each with what stands for it.
    fn both(&self, parameters: Vec<Type>, given: Vec<Type>) -> Reply<Vec<(Handle, Type)>> {
        let mut both = Vec::new();
        for (parameter, given) in parameters.iter().zip(given) {
            let declared = self.declares(parameter)?;
            both.extend(declared.map(|declared| (declared, given)));
        }
        Ok(both)
    }

    /// What a call or a tag gives.
    fn given_by(&self, call: &Handle) -> Reply<Vec<(Handle, Type)>> {
        if !CALLS.contains(&call.kind()) {
            // A class above: its name says it.
            let file = self.file_by(call.file())?;
            let name = called(file.node(call));
            let name = match name.child(Part::Name) {
                last if last.is_missing() => name,
                last => last,
            };
            return self.given_to(&Handle::new(&file, name));
        }
        let file = self.file_by(call.file())?;
        let Some(function) = self.called_at(&file, file.node(call))? else {
            return Ok(Vec::new());
        };
        let [parameters, given] = self.filled_in(&function)?;
        self.both(parameters, given)
    }

    /// What stands behind the name of a type, as in `Store<Shelf>`, and what the type itself takes when nobody writes it.
    fn given_to(&self, name: &Handle) -> Reply<Vec<(Handle, Type)>> {
        let file = self.file_by(name.file())?;
        let name = file.node(name);
        let mut above = name.above();
        let paths = [Kind::QUALIFIED_NAME, Kind::PROPERTY_ACCESS_EXPRESSION];
        let outer = above.find(|outer| !paths.contains(&outer.kind()));
        let named = [
            Kind::TYPE_REFERENCE,
            Kind::EXPRESSION_WITH_TYPE_ARGUMENTS,
            Kind::IMPORT_TYPE,
        ];
        let Some(outer) = outer.filter(|outer| name.is_word() && named.contains(&outer.kind()))
        else {
            return Ok(Vec::new());
        };
        let symbol = match self.symbol_at(&file, name.end() - 1)? {
            Some(symbol) if symbol.flags.has(symbols::ALIAS) => self.aliased(&symbol)?,
            symbol => symbol,
        };
        let parameters = symbol.map_or(Ok(Vec::new()), |symbol| self.parameters_of(&symbol))?;
        let mut written = outer.child(Part::TypeArguments).children();
        let mut found = Vec::new();
        for parameter in parameters {
            let given = match written.next() {
                Some(given) => self.type_at(&file, given)?,
                None => self.default_of(&parameter)?,
            };
            found.extend(self.both(vec![parameter], Vec::from_iter(given))?);
        }
        Ok(found)
    }

    /// The type parameters of functions, or of classes, that somebody hands on by this name or in this call.
    fn handed_on(&self, by: &Handle) -> Reply<Vec<Handle>> {
        let file = self.file_by(by.file())?;
        let by = file.node(by);
        let values = match by.kind() {
            kind if CALLS.contains(&kind) => by.child(Part::Arguments).children().collect(),
            _ if !is_handed_on(by) => Vec::new(),
            Kind::SHORTHAND_PROPERTY_ASSIGNMENT => vec![by.child(Part::Name)],
            _ => vec![by],
        };
        let (mut found, mut parts) = (Vec::new(), Vec::new());
        for value in values {
            parts.extend(self.type_at(&file, value)?);
        }
        while let Some(part) = parts.pop() {
            if part.flags.has(types::UNION) || part.flags.has(types::INTERSECTION) {
                parts.extend(self.parts(&part)?);
                continue;
            }
            for with_new in [false, true] {
                for function in self.signatures(&part, with_new)? {
                    for parameter in self.type_parameters(&function) {
                        found.extend(self.declares(&parameter)?);
                    }
                }
            }
        }
        Ok(found)
    }
}
