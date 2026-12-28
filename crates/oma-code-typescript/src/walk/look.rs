//! One step of the walk: what decides here, and what of it is missing?

mod around;
mod calculated;
mod calls;
mod forms;
mod found;
mod joined;
mod keyed;
mod kin;
mod picked;

use calculated::is_calculated;
use forms::returned;
pub use forms::{called, given, parameters};
use found::can_find;
pub use keyed::Given;

use std::rc::Rc;
use std::slice;

use rustc_hash::FxHashSet as HashSet;

use super::branch::BRANCHES;
use super::compare::{Sides, is_known};
use super::guards::{By, Test, field, member, owner, reference, way};
use super::{Choice, Lack, Ordered, Seen, Step, Typed, Walk};
use crate::class::is_class;
use crate::doubt::is_missing;
use crate::graph::is_script;
use crate::pinned::{self, Kind, Part, symbols, types};
use crate::program::{Checker, File, Handle, Reply, Symbol, Type};
use crate::property::Proposed;
use crate::role::{
    Role, bare_key, import_path, is_import_path, is_pattern, is_spelled, key, spelled,
};
use crate::statements::{ALL, DEFAULT};
use crate::tree::Node;
use crate::ways::{FILE, Import, Way};

/// A name with more declarations than this is one that everybody adds to.
const MOST_DECLARATIONS: usize = 60;

pub fn look(walk: &Walk, checker: Checker, step: &Step) -> Reply<Seen> {
    let file = checker.file_by(step.at().file())?;
    let node = file.node(step.at());
    let mut look = Look {
        walk,
        checker,
        file: &file,
        seen: Seen::default(),
    };
    match step {
        Step::Place(_) => look.place(node)?,
        Step::Name(_) => look.name(node, false)?,
        Step::Called(_) => look.name(node, true)?,
        Step::Shorthand(_) => {
            let name = node.child(Part::Name);
            let value = checker.shorthand_value(&file, node)?;
            look.tested(name, value.as_ref())?;
            look.pick(name);
            look.as_whole(name);
            look.leads(value, name, false)?;
        }
        Step::Whole(_) => {
            look.seen.is_typed = true;
            look.narrowed(node, None)?;
        }
        Step::Module(_) => look.module(node, ALL)?,
        Step::Declared(_) => look.declared(node),
        Step::Parameters(_) => look.parameters(node)?,
        Step::Call(_) => look.call(node)?,
        Step::Taken(_, name) => look.taken_out(node, name)?,
        Step::Expected(_, name) => {
            let type_ = checker.expected_at(&file, node)?;
            if look.typed(type_.as_ref())? {
                look.go(Step::Around, node);
            }
            // `clone({ total: 1 })`: a function can take an object that has more than it asks for.
            let lack = Some(Lack::Property(name.clone()));
            let found = look.property(type_.clone(), name, lack)?;
            look.parted(node, type_.as_ref(), name, &found)?;
            look.proposed(node, name, &found, type_.as_ref())?;
            look.added(node, &found)?;
        }
        Step::Around(_) => {
            if !look.around(node)? {
                look.seen = Seen {
                    is_free: true,
                    ..Seen::default()
                };
            }
        }
        Step::Told(_) => {
            look.choose(Choice::Here);
            look.go(Step::Around, node);
        }
        Step::Inside(_) => look.names(node),
        Step::Test(_, by) => look.test(node, *by)?,
        Step::Found(_) => look.found(node)?,
        Step::Picked(_) => look.picked(node)?,
        Step::Based(_) => {
            look.choose(Choice::Here);
            extended(node).for_each(|base| look.names(base));
        }
        Step::Element(_) => {
            let type_ = checker.type_at(&file, node)?;
            match type_.filter(|type_| !type_.flags.has(types::ANY)) {
                Some(type_) => {
                    let named = checker.symbol_of(&type_)?;
                    named.map_or(Ok(()), |named| look.declarations(&named, false))?;
                }
                None => look.untold(Lack::Plain("JSX".to_owned()))?,
            }
        }
        Step::Joined(_) => look.joined(node)?,
        Step::Spread(_) => {
            let copied = node.children().next().unwrap_or(node.missing());
            let type_ = checker.type_at(&file, copied)?;
            look.typed(type_.as_ref())?;
            look.names(copied);
        }
        Step::Calculated(_) => look.calculated(node)?,
        Step::Constant(_) => look.constant(node)?,
        Step::Kin(_) => look.kin(node)?,
        Step::Through(_) => look.through(node)?,
        // These are for `Walk::branch` and `Walk::keys`.
        Step::Branch(_) | Step::Keyed(_) => {}
    }
    Ok(look.seen)
}

/// Functions with a body.
pub const FUNCTIONS: [Kind; 7] = [
    Kind::FUNCTION_DECLARATION,
    Kind::FUNCTION_EXPRESSION,
    Kind::ARROW_FUNCTION,
    Kind::METHOD_DECLARATION,
    Kind::CONSTRUCTOR,
    Kind::GET_ACCESSOR,
    Kind::SET_ACCESSOR,
];

/// Functions that are only described.
const SIGNATURES: [Kind; 5] = [
    Kind::METHOD_SIGNATURE,
    Kind::CALL_SIGNATURE,
    Kind::CONSTRUCT_SIGNATURE,
    Kind::FUNCTION_TYPE,
    Kind::CONSTRUCTOR_TYPE,
];

/// Declarations with a type and a value.
pub const VALUES: [Kind; 5] = [
    Kind::VARIABLE_DECLARATION,
    Kind::PROPERTY_DECLARATION,
    Kind::PROPERTY_SIGNATURE,
    Kind::PROPERTY_ASSIGNMENT,
    Kind::PARAMETER,
];

pub const TYPES: [Kind; 6] = [
    Kind::CLASS_DECLARATION,
    Kind::CLASS_EXPRESSION,
    Kind::INTERFACE_DECLARATION,
    Kind::TYPE_ALIAS_DECLARATION,
    Kind::JS_TYPE_ALIAS_DECLARATION,
    Kind::ENUM_DECLARATION,
];

const CLASSES: [Kind; 2] = [Kind::CLASS_DECLARATION, Kind::CLASS_EXPRESSION];

/// What several files can declare together.
pub const GROWING: [Kind; 5] = [
    Kind::CLASS_DECLARATION,
    Kind::INTERFACE_DECLARATION,
    Kind::ENUM_DECLARATION,
    Kind::MODULE_DECLARATION,
    Kind::FUNCTION_DECLARATION,
];

/// Keys of objects and patterns, and attributes: they mean what somebody else says.
const KEYS: [Kind; 7] = [
    Kind::BINDING_ELEMENT,
    Kind::JSX_ATTRIBUTE,
    Kind::PROPERTY_ASSIGNMENT,
    Kind::SHORTHAND_PROPERTY_ASSIGNMENT,
    Kind::METHOD_DECLARATION,
    Kind::GET_ACCESSOR,
    Kind::SET_ACCESSOR,
];

/// Operators whose result is one of the values beside them. With the others it is calculated.
const HANDING_ON: [Kind; 8] = [
    Kind::EQUALS_TOKEN,
    Kind::COMMA_TOKEN,
    Kind::AMPERSAND_AMPERSAND_TOKEN,
    Kind::BAR_BAR_TOKEN,
    Kind::QUESTION_QUESTION_TOKEN,
    Kind::AMPERSAND_AMPERSAND_EQUALS_TOKEN,
    Kind::BAR_BAR_EQUALS_TOKEN,
    Kind::QUESTION_QUESTION_EQUALS_TOKEN,
];

/// Those whose result is one or the other.
const JOINING: [Kind; 4] = [
    Kind::BAR_BAR_TOKEN,
    Kind::QUESTION_QUESTION_TOKEN,
    Kind::BAR_BAR_EQUALS_TOKEN,
    Kind::QUESTION_QUESTION_EQUALS_TOKEN,
];

/// The types that say what a tag gives, and which tags there are.
const TAGS: [&str; 2] = ["Element", "IntrinsicElements"];

/// The functions that give something in a loop, and that take what `yield` gives back.
const STEPS: [&str; 3] = ["next", "return", "throw"];

/// Names that nobody declares.
pub const WITHOUT_DECLARATION: [&str; 4] = ["undefined", "globalThis", "arguments", "const"];

/// Looks at one step in its file.
struct Look<'l, 'q> {
    walk: &'l Walk<'q>,
    checker: Checker<'l>,
    file: &'l File,
    seen: Seen,
}

impl<'l> Look<'l, '_> {
    fn at(&self, node: Node) -> Handle {
        Handle::new(self.file, node)
    }

    fn go(&mut self, step: impl Fn(Handle) -> Step, node: Node) {
        self.seen.next.push(step(self.at(node)));
    }

    fn choose(&mut self, choice: Choice) {
        self.seen.choice = self.seen.choice.max(choice);
    }

    /// Remembers when this type should be another one: the compiler has not found what stands there. Then the walk has
    /// to go on at what can say why.
    fn check(&mut self, type_: Option<&Type>) -> bool {
        let is_blind = type_.is_some_and(is_missing);
        self.seen.is_blind |= is_blind;
        is_blind
    }

    /// The compiler compares these types here. They come from these values.
    fn compare(&mut self, pairs: Vec<Sides>, values: &[Node]) {
        self.seen.is_typed = true;
        self.seen.compared.pairs.extend(pairs);
        let values = values.iter().map(|value| Handle::new(self.file, *value));
        self.seen.compared.values.extend(values);
    }

    /// What decides which thing a name means. Its own type has nothing to do with that.
    fn place(&mut self, name: Node<'l>) -> Reply<()> {
        match Role::of(name) {
            Role::Property(left) => {
                self.names(left);
                let symbol = self.checker.symbol_at(self.file, name.end() - 1)?;
                self.typed_owner(left)?;
                self.narrowed(left, Some((&name.text(), symbol.as_slice())))?;
                let symbol = self.target(symbol, name)?;
                if is_by_index(symbol.as_ref()) {
                    self.choose(Choice::Here);
                }
                self.belong(&symbol)?;
                self.meant(symbol.as_ref())?;
            }
            Role::Indexed(type_) => {
                self.names(type_);
                let of = self.checker.type_at(self.file, type_)?;
                self.typed(of.as_ref())?;
                self.belong_in(of, &name.text())?;
            }
            Role::Told(of) => {
                self.names(of);
                let type_ = self.checker.type_at(self.file, of)?;
                self.typed(type_.as_ref())?;
                self.narrowed(of, None)?;
                self.belong_in(type_, &name.text())?;
            }
            Role::Attribute(attributes) => {
                self.tag(attributes.parent())?;
                let found = self.keyed(attributes, &name.text())?;
                self.added(attributes, &found)?;
            }
            Role::Taken(pattern) => {
                self.go(Step::Declared, pattern.parent());
                let type_ = self.checker.type_at(self.file, pattern)?;
                self.typed(type_.as_ref())?;
                let found = self.checker.declared_in(type_, &name.text())?;
                self.narrowed(taken_apart(pattern), Some((&name.text(), &found)))?;
                self.belong(&found)?;
                self.meant_all(&found)?;
            }
            Role::Key(object) => {
                self.go(Step::Around, object);
                if name.parent().kind() == Kind::SHORTHAND_PROPERTY_ASSIGNMENT {
                    self.go(Step::Shorthand, name.parent());
                }
                if is_pattern(object) {
                    for type_ in self.apart(object)? {
                        self.typed(Some(&type_))?;
                        let found = self.checker.declared_in(Some(type_), &name.text())?;
                        self.belong(&found)?;
                        self.meant_all(&found)?;
                    }
                } else {
                    let found = self.keyed(object, &name.text())?;
                    self.meant_all(&found)?;
                }
            }
            Role::Name if name.kind() == Kind::THIS_KEYWORD => {
                // Here all of it is asked for, whatever is named behind it.
                self.with_tests(name);
                self.this(name);
            }
            Role::Name => {
                let symbol = self.checker.symbol_at(self.file, name.end() - 1)?;
                self.belong(&symbol)?;
                if self.target(symbol, name)?.is_some()
                    && name.parent().child(Part::TagName) == name
                    && is_element(name)
                    && !self.checker.has_everything()
                {
                    // More of its declarations can stand elsewhere.
                    self.seen.lacks.push(Lack::Tag(name.text().into_owned()));
                }
            }
            Role::Value if is_import_path(name) => self.module(name, FILE)?,
            Role::Value => {}
        }
        Ok(())
    }

    /// Goes on at the property that a pattern takes out of something.
    fn taken_out(&mut self, pattern: Node<'l>, name: &str) -> Reply<()> {
        let mut all = Vec::new();
        for type_ in self.apart(pattern)? {
            // From a pattern without a declaration the way goes on upwards by itself.
            if self.typed(Some(&type_))? && !is_pattern(pattern) {
                self.go(Step::Declared, pattern.parent());
            }
            let lack = self.without(Some(&type_), name)?;
            all.extend(self.property(Some(type_), name, lack)?);
        }
        self.narrowed(taken_apart(pattern), Some((name, &all)))
    }

    /// The types that a pattern takes apart. One without a declaration, as in `({ cart } = shop)`, can have several.
    fn apart(&mut self, pattern: Node<'l>) -> Reply<Vec<Type>> {
        if !is_pattern(pattern) {
            return Ok(Vec::from_iter(self.checker.type_at(self.file, pattern)?));
        }
        let taken = self.checker.taken_apart(self.file, pattern)?;
        let all = taken.exact.into_iter().chain(taken.defaults);
        let all: Vec<_> = all.chain(taken.loose).collect();
        if all.is_empty() {
            self.seen.lacks.push(Lack::Unknown);
        }
        Ok(all)
    }

    /// Goes on at the type of a value whose members matter. The compiler finds it also where no name leads to it: by a
    /// key, as for `shop.get("cart")` with `Shop[K]`, or in what a function is given. When such a type extends
    /// something that is not loaded, the compiler does not say so: `[name: string]: unknown` has every name, and the
    /// next type that it extends can have the same one. Is something missing in the type itself, as for
    /// [`check`](Self::check)?
    pub fn typed(&mut self, type_: Option<&Type>) -> Reply<bool> {
        let Some(type_) = type_ else {
            return Ok(false);
        };
        let typed = self.declaring(type_)?;
        self.seen.next.extend(typed.steps.iter().cloned());
        self.seen.is_blind |= typed.is_blind;
        Ok(typed.is_blind)
    }

    /// The same for what stands in front of a member. The enum in the type `Size.Small` has no type of its own there,
    /// and when that of a value is missing, nobody finds the member either: see [`nowhere`](Self::nowhere).
    fn typed_owner(&mut self, owner: Node<'l>) -> Reply<()> {
        let type_ = self.checker.type_at(self.file, owner)?;
        if self.typed(type_.as_ref().filter(|type_| !is_missing(type_)))? {
            self.names(owner);
        }
        Ok(())
    }

    /// The steps to the classes and interfaces from which a type has its members.
    fn declaring(&self, type_: &Type) -> Reply<Rc<Typed>> {
        if let Some(known) = self.walk.typed.borrow().get(type_) {
            return Ok(known.clone());
        }
        let (mut typed, mut parts) = (Typed::default(), vec![type_.clone()]);
        let mut seen = HashSet::default();
        while let Some(part) = parts.pop() {
            if !seen.insert(part.clone()) {
                continue;
            }
            typed.is_blind |= is_missing(&part);
            if part.flags.has(types::UNION) || part.flags.has(types::INTERSECTION) {
                parts.extend(self.checker.parts(&part)?);
                continue;
            }
            if !part.flags.has(types::OBJECT) {
                // `Shop[K]`
                parts.extend(self.checker.at_least(&part)?);
                continue;
            }
            let symbol = self.checker.symbol_of(&part)?;
            let declared = symbol.map_or(Vec::new(), |symbol| symbol.declarations);
            let is_own = |one: &&Handle| !self.checker.is_library(one.file());
            let has_bases = [
                Kind::CLASS_DECLARATION,
                Kind::CLASS_EXPRESSION,
                Kind::INTERFACE_DECLARATION,
            ];
            let class = declared.iter().filter(is_own);
            let class = class.filter(|one| CLASSES.contains(&one.kind()));
            for class in class.take(1) {
                // `typeof Shop`: what `new` takes belongs to it, too.
                if !self.checker.signatures(&part, true)?.is_empty() {
                    typed.steps.push(Step::Parameters(class.clone()));
                }
            }
            let mut own = declared.iter().filter(is_own);
            if let Some(own) = own.find(|one| has_bases.contains(&one.kind())) {
                typed.steps.push(self.by_name(own)?);
            } else if let Some(made) = declared.iter().find(|one| one.kind() == Kind::MAPPED_TYPE) {
                // `Readonly<Cart>`, `{ [K in keyof Cart]: Cart[K] }`
                let alias = self.checker.alias_of(&part)?;
                let alias = alias.map_or(Vec::new(), |alias| alias.declarations);
                if let Some(alias) = alias.iter().find(is_own) {
                    typed.steps.push(self.by_name(alias)?);
                }
                let made = Some(made).filter(is_own).cloned();
                typed.steps.extend(made.map(Step::Inside));
                parts.extend(self.checker.alias_arguments(&part)?);
            }
        }
        let typed = Rc::new(typed);
        let mut all = self.walk.typed.borrow_mut();
        all.insert(type_.clone(), typed.clone());
        Ok(typed)
    }

    /// The step to all declarations of the thing that this one declares.
    fn by_name(&self, declared: &Handle) -> Reply<Step> {
        let file = self.checker.file_by(declared.file())?;
        let name = file.node(declared).child(Part::Name);
        Ok(match name.is_missing() {
            true => Step::Declared(declared.clone()),
            false => Step::Name(Handle::new(&file, name)),
        })
    }

    /// The properties that a key of this object can mean.
    fn keyed(&mut self, object: Node<'l>, name: &str) -> Reply<Vec<Symbol>> {
        let type_ = self.checker.expected_at(self.file, object)?;
        self.typed(type_.as_ref())?;
        let found = self.checker.declared_in(type_.clone(), name)?;
        self.parted(object, type_.as_ref(), name, &found)?;
        self.belong_by_key(object, name, &found, type_.as_ref())?;
        Ok(found)
    }

    /// When a key can mean the properties of several parts of a union, all that stands in the object says which part
    /// it is.
    fn parted(
        &mut self,
        object: Node<'l>,
        type_: Option<&Type>,
        name: &str,
        found: &[Symbol],
    ) -> Reply<()> {
        let is_shared = || type_.map_or(Ok(true), |type_| self.is_shared_in(type_, name));
        if found.is_empty() || is_single(found) && is_shared()? {
            return Ok(());
        }
        self.names(object);
        for entry in object.children() {
            let expected = Step::Expected(self.at(object), spelled(entry));
            self.seen.next.push(expected);
        }
        Ok(())
    }

    /// Have all parts of a type the same property?
    fn is_shared_in(&self, type_: &Type, name: &str) -> Reply<bool> {
        if !type_.flags.has(types::UNION) {
            return Ok(true);
        }
        let parts = self.checker.with_members(slice::from_ref(type_))?;
        // All of them are asked at once.
        let found = parts.iter().map(|part| self.checker.property(part, name));
        let found: Vec<_> = found.collect();
        let found: Reply<Vec<_>> = found.into_iter().collect();
        self.is_shared(found?.iter().flatten())
    }

    /// Are these the same property with the same type? What a `Shelf<Full>` has is declared where it is for all
    /// shelves.
    fn is_shared<'s>(&self, all: impl Iterator<Item = &'s Symbol>) -> Reply<bool> {
        let all: Vec<_> = all.collect();
        let Some(first) = all.first() else {
            return Ok(true);
        };
        if all.iter().any(|one| is_by_index(Some(one))) {
            return Ok(false);
        }
        if all.iter().all(|one| one.is(first)) {
            return Ok(true);
        }
        if all.iter().any(|one| one.declarations != first.declarations) {
            return Ok(false);
        }
        // All of them are asked at once.
        let types = all.iter().map(|one| self.checker.type_of(one));
        let types: Vec<_> = types.collect();
        let types: Reply<Vec<_>> = types.into_iter().collect();
        let types = types?;
        Ok(is_known(types[0].as_ref()) && types.iter().all(|one| *one == types[0]))
    }

    /// Goes on at what the compiler proposes for a key, see [`suggested`](Self::suggested).
    fn proposed(
        &mut self,
        object: Node<'l>,
        name: &str,
        found: &[Symbol],
        expected: Option<&Type>,
    ) -> Reply<()> {
        let Some(suggested) = self.suggested(object, name, found, expected)? else {
            self.seen.lacks.push(Lack::Unknown);
            return Ok(());
        };
        for one in &suggested {
            self.declarations(one, false)?;
        }
        Ok(())
    }

    /// `register({ cart: { total: 1 } })`: when the type is made from the object, the property `cart` is the key
    /// itself. What it should be is what the compiler proposes there. Nothing when it does not know that.
    fn suggested(
        &mut self,
        object: Node<'l>,
        name: &str,
        found: &[Symbol],
        expected: Option<&Type>,
    ) -> Reply<Option<Vec<Symbol>>> {
        let mut entries = object.children();
        let Some(entry) = entries.find(|entry| bare_key(*entry).text() == name) else {
            return Ok(Some(Vec::new()));
        };
        let itself = self.at(entry);
        let mut declared = found.iter().flat_map(|one| &one.declarations).peekable();
        if declared.peek().is_some() && !declared.any(|one| *one == itself) {
            return Ok(Some(Vec::new()));
        }
        let fits = self.checker.fits(self.file, entry, expected, None)?;
        // What the object has to fit also says which files are needed.
        self.on(fits.steps.into_iter());
        let Some(fits) = fits.all else {
            return Ok(Some(Vec::new()));
        };
        if !fits.is_empty() || expected.is_none() {
            return Ok(Some(fits.into_iter().map(|fit| fit.property).collect()));
        }
        Ok(match self.checker.proposed(self.file, bare_key(entry))? {
            Proposed::By(mut proposed) => {
                proposed.declarations.retain(|one| *one != itself);
                Some(vec![proposed])
            }
            Proposed::Unknown => None,
            Proposed::No => Some(Vec::new()),
        })
    }

    /// A property can be declared by a key. That means something else in turn.
    fn meant(&mut self, symbol: Option<&Symbol>) -> Reply<()> {
        let declarations = symbol.map_or(&[][..], |symbol| &symbol.declarations);
        for one in declarations.iter().filter(|one| KEYS.contains(&one.kind())) {
            if !self.checker.is_library(one.file()) {
                let file = self.checker.file_by(one.file())?;
                let name = bare_key(file.node(one));
                let is_key = !matches!(Role::of(name), Role::Name | Role::Value);
                if is_key {
                    self.seen.next.push(Step::Place(Handle::new(&file, name)));
                }
            }
        }
        Ok(())
    }

    fn meant_all(&mut self, symbols: &[Symbol]) -> Reply<()> {
        symbols
            .iter()
            .try_for_each(|symbol| self.meant(Some(symbol)))
    }

    /// Goes on at the property with this name. `lack`: what is missing when nobody declares it.
    fn property(
        &mut self,
        type_: Option<Type>,
        name: &str,
        lack: Option<Lack>,
    ) -> Reply<Vec<Symbol>> {
        self.seen.is_typed = true;
        let found = self.checker.declared_in(type_, name)?;
        if found.is_empty() {
            self.seen.lacks.extend(lack);
        }
        for property in &found {
            self.declarations(property, false)?;
        }
        Ok(found)
    }

    /// Goes on at what a name means.
    fn name(&mut self, name: Node<'l>, is_called: bool) -> Reply<()> {
        let symbol = self.checker.symbol_at(self.file, name.end() - 1)?;
        let declared = name.parent();
        self.seen.is_by_value = TYPES.contains(&declared.kind())
            && declared.child(Part::Name) == name
            && !self.checker.is_built_in(&self.file.key)
            && !is_taken_by_name(self.file, declared);
        if let Role::Property(left) = Role::of(name) {
            self.seen.is_typed = true;
            self.typed_owner(left)?;
            self.narrowed(left, Some((&name.text(), symbol.as_slice())))?;
            if is_by_index(symbol.as_ref()) {
                self.choose(Choice::Here);
                self.names(left);
            }
        } else {
            if let Role::Indexed(of) = Role::of(name) {
                self.seen.is_typed = true;
                self.by_spelled(of)?;
            }
            self.tested(name, symbol.as_ref())?;
        }
        let value = match Role::of(name) {
            Role::Property(_) => name.parent(),
            _ => name,
        };
        self.pick(value);
        self.as_whole(value);
        self.leads(symbol, name, is_called)
    }

    /// Goes on at a value when more of it matters than the member that is named behind it.
    fn as_whole(&mut self, value: Node<'l>) {
        if is_whole(value) {
            self.with_tests(value);
        }
    }

    /// Goes on at all of a value when there are tests about it.
    fn with_tests(&mut self, value: Node<'l>) {
        if !self.about(value).is_empty() {
            self.go(Step::Whole, value);
        }
    }

    /// What a name or the last name of `shop.Cart` and `shop["Cart"]` means, through imports.
    fn symbol(&self, named: Node<'l>) -> Reply<Option<Symbol>> {
        let name = match Role::of(member(named)) {
            Role::Property(_) => member(named),
            _ if named.is_word() => named,
            _ => return Ok(None),
        };
        match self.checker.symbol_at(self.file, name.end() - 1)? {
            Some(symbol) if symbol.flags.has(symbols::ALIAS) => self.checker.aliased(&symbol),
            symbol => Ok(symbol),
        }
    }

    fn leads(&mut self, symbol: Option<Symbol>, name: Node<'l>, is_called: bool) -> Reply<()> {
        let Some(target) = self.target(symbol, name)? else {
            return Ok(());
        };
        self.declarations(&target, is_called)?;
        if !is_called && is_given(name) {
            let own = |one: &Handle| !self.checker.is_built_in(one.file());
            let mut classes = target.declarations;
            classes.retain(|one| CLASSES.contains(&one.kind()) && own(one));
            self.seen
                .next
                .extend(classes.into_iter().map(Step::Parameters));
        }
        Ok(())
    }

    /// What is missing when a type has no property with this name that somebody declares?
    fn without(&self, type_: Option<&Type>, name: &str) -> Reply<Option<Lack>> {
        Ok(match type_.filter(|type_| is_known(Some(type_))) {
            Some(type_) if self.checker.makes(type_, name)? => None,
            // The compiler knows `Shop[K]`, but perhaps not what a shop has.
            Some(type_) if !self.declaring(type_)?.is_blind => Some(Lack::Absent(name.to_owned())),
            _ => Some(Lack::Property(name.to_owned())),
        })
    }

    /// What a name means, through imports. Nothing when no loaded file declares it.
    fn target(&mut self, symbol: Option<Symbol>, name: Node<'l>) -> Reply<Option<Symbol>> {
        let Some(symbol) = symbol.filter(|symbol| !symbol.declarations.is_empty()) else {
            self.nowhere(name)?;
            return Ok(None);
        };
        if !symbol.flags.has(symbols::ALIAS) {
            return Ok(Some(symbol));
        }
        // Another file adds to it by the name that its module has for it.
        let imports = self.imports(&symbol)?.into_iter();
        self.seen.declares.extend(imports.map(|import| import.name));
        let target = self.checker.aliased(&symbol)?;
        let target = target.filter(|target| !target.declarations.is_empty());
        match &target {
            Some(target) => self.beside(target)?,
            None => self.lost(&symbol, name)?,
        }
        Ok(target)
    }

    /// A name can only come out of a namespace by an import when a module says `export = core`. When `core` is a
    /// variable, too, the compiler takes what its type has with this name before what the namespace has. That it knows
    /// only with the files for this type.
    fn beside(&mut self, target: &Symbol) -> Reply<()> {
        for one in target.declarations.iter().take(MOST_DECLARATIONS) {
            let file = self.checker.file_by(one.file())?;
            let mut above = file.node(one).above();
            let around = above.find(|at| at.kind() == Kind::MODULE_DECLARATION);
            let name = around.map(|namespace| namespace.child(Part::Name));
            // Not `declare module "./core"`.
            let Some(name) = name.filter(|name| name.is_word()) else {
                continue;
            };
            let namespace = self.checker.symbol_at(&file, name.end() - 1)?;
            let declarations = namespace.map_or(Vec::new(), |namespace| namespace.declarations);
            let is_variable = |one: &Handle| one.kind() == Kind::VARIABLE_DECLARATION;
            let variables = declarations.into_iter().filter(is_variable);
            self.seen.next.extend(variables.map(Step::Declared));
        }
        Ok(())
    }

    /// Goes on at the declarations of a symbol. Those of the library are the end: everything there is loaded.
    fn declarations(&mut self, symbol: &Symbol, is_called: bool) -> Reply<()> {
        let (mut forms, mut bases) = (0, 0);
        let (mut ordered, mut extending) = (Vec::new(), Vec::new());
        if symbol.declarations.len() > MOST_DECLARATIONS {
            self.seen.lacks.push(Lack::Unknown);
        }
        for one in symbol.declarations.iter().take(MOST_DECLARATIONS) {
            let kind = one.kind();
            let is_function = FUNCTIONS.contains(&kind) || SIGNATURES.contains(&kind);
            forms += usize::from(is_function);
            if self.checker.is_library(one.file()) {
                continue;
            }
            if self.checker.stands_in(one.file()) {
                let file = self.checker.file_by(one.file())?;
                let name = file.node(one).child(Part::Name).text();
                self.seen.lacks.push(Lack::StandIn(name.into_owned()));
                continue;
            }
            if VALUES.contains(&kind) || is_function && !is_called {
                ordered.push(one.clone());
            }
            if TYPES.contains(&kind) {
                let file = self.checker.file_by(one.file())?;
                let own = extended(file.node(one)).count();
                bases += own;
                if own > 0 {
                    extending.push(one.clone());
                }
            }
            self.seen.next.push(Step::Declared(one.clone()));
            if is_function && !is_called {
                self.seen.next.push(Step::Parameters(one.clone()));
            }
        }
        if bases > 1 {
            // What the first one has hides what the others have.
            self.choose(Choice::Here);
        }
        if forms > 1 && !is_called {
            self.choose(Choice::Anywhere);
        }
        self.hide(&extending)?;
        self.in_order(ordered)
    }

    /// Of the types that one type extends the first one hides what the next ones have. When several files say what it
    /// extends, it counts which of them comes first, but only when two of these types have a member with the same name.
    fn hide(&mut self, extending: &[Handle]) -> Reply<()> {
        let files: HashSet<_> = extending.iter().map(Handle::file).collect();
        if files.len() < 2 {
            return Ok(());
        }
        // All of them are asked at once.
        let bases: Vec<_> = extending.iter().map(|one| self.bases(one)).collect();
        let bases = bases.into_iter().collect::<Reply<Vec<_>>>()?;
        let hiding = self.checker.hiding(extending, &bases)?;
        self.seen.ordered.extend(hiding);
        Ok(())
    }

    /// The types that a declaration extends.
    fn bases(&self, declared: &Handle) -> Reply<Vec<Type>> {
        let file = self.checker.file_by(declared.file())?;
        let bases = extended(file.node(declared));
        let bases: Vec<_> = bases
            .map(|base| self.checker.type_at(&file, base))
            .collect();
        bases.into_iter().filter_map(Reply::transpose).collect()
    }

    /// Several files can declare one thing. Of variables the first one says the type, and functions are tried one
    /// after the other. The library comes before all of them.
    fn in_order(&mut self, declarations: Vec<Handle>) -> Reply<()> {
        let is_own = |one: &Handle| !self.checker.is_library(one.file());
        let declarations: Vec<_> = declarations.into_iter().filter(is_own).collect();
        let pairs = declarations.windows(2);
        let pairs = pairs.filter(|pair| pair[0].file() != pair[1].file());
        // All of them are asked at once.
        let pairs = pairs.map(|pair| (pair, self.is_ordered(&pair[0], &pair[1])));
        for (pair, is_ordered) in pairs.collect::<Vec<_>>() {
            if is_ordered? {
                let both = [pair[0].clone(), pair[1].clone()];
                let members = None;
                self.seen.ordered.push(Ordered { both, members });
            }
        }
        Ok(())
    }

    /// Does it count which of these two comes first? What a union has can be declared twice, too, but these are two
    /// things. And variables of one name have the same type as a rule.
    fn is_ordered(&self, one: &Handle, other: &Handle) -> Reply<bool> {
        let declared = |at: &Handle| {
            let file = self.checker.file_by(at.file())?;
            let mut node = file.node(at);
            if [Kind::CALL_SIGNATURE, Kind::CONSTRUCT_SIGNATURE].contains(&node.kind()) {
                // `interface Load { (name: string): Cart }`
                node = node.parent();
            }
            let (name, type_) = (node.child(Part::Name), node.child(Part::Type));
            let symbol = match name.is_missing() {
                true => Ok(None),
                false => self.checker.symbol_at(&file, name.end() - 1),
            };
            let type_ = match VALUES.contains(&node.kind()) && !type_.is_missing() {
                true => self.checker.type_at(&file, type_),
                false => Ok(None),
            };
            Ok((symbol?, type_?.filter(|type_| is_known(Some(type_)))))
        };
        let (one, other) = (declared(one), declared(other));
        let ((one, type_), (other, other_type)) = (one?, other?);
        let is_one = one.zip(other).is_some_and(|(one, other)| one.is(&other));
        Ok(is_one && (type_.is_none() || type_ != other_type))
    }

    /// Nobody knows this name.
    fn nowhere(&mut self, name: Node<'l>) -> Reply<()> {
        let text = name.text().into_owned();
        let role = Role::of(name);
        if [Kind::IMPORT_SPECIFIER, Kind::EXPORT_SPECIFIER].contains(&name.parent().kind()) {
            // `import { total as sum } from "./shop"`
            return match self.import_by(self.file, name.parent()) {
                Some(import) => self.missing(&import),
                None => Ok(()),
            };
        }
        if let Role::Property(left) = role {
            // `import * as shop from "./shop"`: that only passes the name on, from a file that is not loaded.
            if let Some(import) = self.whole_module(left)? {
                return self.missing(&Import::new(&import.file, &import.path, &text));
            }
        }
        let mut above = name.above();
        let outer = above.find(|node| node.kind() != Kind::QUALIFIED_NAME);
        let outer = outer.filter(|_| role == Role::Name);
        let outer = outer.unwrap_or(name.missing());
        if outer.kind() == Kind::IMPORT_TYPE {
            // `import("./cart").Cart`
            return self.missing(&self.import(outer, &text));
        }
        if let Some(import) = self.added_to(name).filter(|_| role == Role::Name) {
            let way = self.walk.ways.follow(&import);
            if !(way.foreign.is_empty() && self.has_all(&way)?) {
                return self.missing(&import);
            }
        }
        let lack = match outer.kind() {
            // Nobody else declares labels, the names in `[start: number, end: number]` and `import.meta`.
            Kind::BREAK_STATEMENT
            | Kind::CONTINUE_STATEMENT
            | Kind::LABELED_STATEMENT
            | Kind::META_PROPERTY
            | Kind::NAMED_TUPLE_MEMBER => return Ok(()),
            _ if role != Role::Name => {
                let type_ = match role {
                    Role::Property(of) | Role::Indexed(of) => {
                        let type_ = self.checker.type_at(self.file, of)?;
                        if self.check(type_.as_ref()) {
                            self.names(of);
                        }
                        type_
                    }
                    _ => None,
                };
                match self.without(type_.as_ref(), &text)? {
                    Some(lack) => lack,
                    None => return Ok(()),
                }
            }
            _ if WITHOUT_DECLARATION.contains(&text.as_str()) => return Ok(()),
            _ if outer.child(Part::TagName) == name && is_element(name) => {
                return self.untold(Lack::Tag(text));
            }
            Kind::TYPE_REFERENCE if pinned::is_plain(&text) => Lack::Plain(text),
            _ => Lack::Global(text),
        };
        self.seen.lacks.push(lack);
        Ok(())
    }

    /// A name in `declare module "./cart" { ... }` can be one of that module, although nothing imports it.
    fn added_to(&self, name: Node<'l>) -> Option<Import> {
        let is_added = |outer: &Node| {
            let name = outer.child(Part::Name);
            outer.kind() == Kind::MODULE_DECLARATION && name.is_quoted()
        };
        let mut above = name.above().filter(|_| self.file.tree.is_module());
        let path = above.find(is_added)?.child(Part::Name).text();
        let file = self.checker.full(self.file);
        Some(Import::new(&file, &path, &name.text()))
    }

    /// The import of a name by `import("./cart")`.
    fn import(&self, node: Node<'l>, name: &str) -> Import {
        let path = node.below().find(|node| node.is_quoted());
        let path = path.map_or("".into(), Node::text);
        Import::new(&self.checker.full(self.file), &path, name)
    }

    /// Nobody says this about tags as long as the types for them are missing.
    fn untold(&mut self, lack: Lack) -> Reply<()> {
        self.seen.lacks.push(lack);
        let config = self.checker.project().config.as_deref();
        let import = self.walk.ways.tags(config, &self.checker.full(self.file));
        let way = import.as_ref().map(|import| self.walk.ways.follow(import));
        for path in way.iter().flat_map(|way| &way.files) {
            if self.checker.has(path)? {
                // `interface IntrinsicElements extends React.JSX.IntrinsicElements {}`
                let file = self.checker.file_by(&self.checker.key(path))?;
                let types = file.tree.root().below().filter(|node| {
                    let is_type = TYPES.contains(&node.kind());
                    is_type && TAGS.contains(&&*node.child(Part::Name).text())
                });
                let types = types.map(|node| Step::Declared(Handle::new(&file, node)));
                self.seen.next.extend(types);
            }
        }
        self.seen.tags = import;
        Ok(())
    }

    /// When a tag like `<div>` does not know one of its attributes, another file can still add it.
    fn added(&mut self, attributes: Node<'l>, found: &[Symbol]) -> Reply<()> {
        let tag = attributes.parent().child(Part::TagName);
        let is_told = !found.is_empty() || self.checker.has_everything();
        match is_told || tag.is_missing() || !is_element(tag) {
            true => Ok(()),
            false => self.untold(Lack::Tag(tag.text().into_owned())),
        }
    }

    /// The import of a module that has this name as a whole.
    fn whole_module(&self, name: Node<'l>) -> Reply<Option<Import>> {
        if name.kind() != Kind::IDENTIFIER {
            return Ok(None);
        }
        let symbol = self.checker.symbol_at(self.file, name.end() - 1)?;
        let Some(symbol) = symbol.filter(|symbol| symbol.flags.has(symbols::ALIAS)) else {
            return Ok(None);
        };
        let imports = self.imports(&symbol)?;
        Ok(imports.into_iter().find(|import| import.name == ALL))
    }

    /// The import leads nowhere.
    fn lost(&mut self, symbol: &Symbol, name: Node<'l>) -> Reply<()> {
        let imports = self.imports(symbol)?;
        for one in &symbol.declarations {
            // `import total = shop.total`
            let file = self.checker.file_by(one.file())?;
            let of = file.node(one).child(Part::ModuleReference);
            if !of.is_missing() && imports.is_empty() {
                let of = Handle::new(&file, of);
                self.seen.next.push(Step::Inside(of));
                return Ok(());
            }
        }
        if imports.is_empty() {
            self.seen.lacks.push(Lack::Unknown);
        }
        for mut import in imports {
            // Of `shop.Cart` only the cart is needed.
            let outer = name.parent();
            let (left, last) = match outer.kind() {
                Kind::QUALIFIED_NAME => (Part::Left, Part::Right),
                _ => (Part::Expression, Part::Name),
            };
            let inner = outer.child(last);
            if import.name == ALL && outer.child(left) == name && inner.is_word() {
                import.name = inner.text().into_owned();
            }
            self.missing(&import)?;
        }
        Ok(())
    }

    /// The imports by which a file got a name.
    fn imports(&self, symbol: &Symbol) -> Reply<Vec<Import>> {
        let mut found = Vec::new();
        for one in &symbol.declarations {
            let file = self.checker.file_by(one.file())?;
            found.extend(self.import_by(&file, file.node(one)));
        }
        Ok(found)
    }

    fn import_by(&self, file: &File, node: Node) -> Option<Import> {
        let name = match node.kind() {
            Kind::IMPORT_SPECIFIER | Kind::EXPORT_SPECIFIER | Kind::BINDING_ELEMENT => {
                let there = node.child(Part::PropertyName);
                let there = match there.is_missing() {
                    true => node.child(Part::Name),
                    false => there,
                };
                there.text().into_owned()
            }
            Kind::IMPORT_CLAUSE => DEFAULT.to_owned(),
            // `export default cart`
            Kind::EXPORT_ASSIGNMENT => node.child(Part::Expression).text().into_owned(),
            Kind::VARIABLE_DECLARATION => {
                // `require("./cart").total`
                let taken = node.child(Part::Initializer).child(Part::Name);
                match taken.is_missing() {
                    true => ALL.to_owned(),
                    false => taken.text().into_owned(),
                }
            }
            _ => ALL.to_owned(),
        };
        let full = self.checker.full(file);
        match import_path(node) {
            Some(path) => Some(Import::new(&full, &path, &name)),
            // `export { total }`, with an import of its own.
            None => self.walk.ways.imported(&full, &name),
        }
    }

    /// What is missing behind an import that leads nowhere?
    fn missing(&mut self, import: &Import) -> Reply<()> {
        let ways = self.walk.ways;
        let way = ways.follow(import);
        let is_loaded = self.has_all(&way)?;
        self.seen.lacks.push(match way.foreign.first() {
            _ if ways.is_elsewhere(import) => Lack::Package(import.clone()),
            // The files are there, and only pass on what a package has.
            Some(foreign) if is_loaded => Lack::Package(foreign.clone()),
            _ => Lack::File(import.clone()),
        });
        Ok(())
    }

    /// Are all files of the repository on this way loaded?
    fn has_all(&self, way: &Way) -> Reply<bool> {
        let mut is_loaded = true;
        for file in &way.files {
            is_loaded &= !self.walk.ways.is_own(file) || self.checker.has(file)?;
        }
        Ok(is_loaded)
    }

    fn module(&mut self, path: Node<'l>, name: &str) -> Reply<()> {
        let module = self.checker.symbol_at(self.file, path.end() - 1)?;
        match module.is_none_or(|module| module.declarations.is_empty()) {
            true => self.missing(&Import::new(
                &self.checker.full(self.file),
                &path.text(),
                name,
            )),
            false => Ok(()),
        }
    }

    /// All names in an expression or in a type that can decide what it is.
    fn names(&mut self, node: Node<'l>) {
        node.visit(|node| self.enter(node));
    }

    /// Takes what a node says. Does something that is inside of it matter, too?
    fn enter(&mut self, node: Node<'l>) -> bool {
        let parent = node.parent();
        if FUNCTIONS.contains(&parent.kind()) && parent.child(Part::Body) == node {
            if !parent.child(Part::Type).is_missing() {
                return false;
            }
            self.yields(parent);
            if !can_find(self.file, parent).is_empty() {
                self.go(Step::Found, parent);
            }
            if node.kind() == Kind::BLOCK {
                self.join(node);
                let values = returned(node);
                values.into_iter().for_each(|value| self.names(value));
                return false;
            }
        }
        if parent.kind() == Kind::TYPE_LITERAL && is_step(node) {
            self.go(Step::Through, node);
        }
        match node.kind() {
            Kind::IDENTIFIER | Kind::PRIVATE_IDENTIFIER => self.word(node),
            Kind::STRING_LITERAL | Kind::NO_SUBSTITUTION_TEMPLATE_LITERAL => self.text(node),
            Kind::ELEMENT_ACCESS_EXPRESSION => {
                self.pick(node);
                self.as_whole(node);
                let key = member(node);
                if !key.is_quoted() && key.kind() != Kind::NUMERIC_LITERAL {
                    self.go(Step::Keyed, node);
                }
            }
            // Those of the small library pass on what the shelf has by its names.
            Kind::INDEXED_ACCESS_TYPE
                if !is_spelled(node.child(Part::IndexType))
                    && !self.checker.is_small_library(&self.file.key) =>
            {
                self.go(Step::Keyed, node);
            }
            Kind::THIS_KEYWORD => {
                self.as_whole(node);
                self.this(node);
            }
            Kind::SUPER_KEYWORD => self.this(node),
            Kind::CALL_EXPRESSION | Kind::NEW_EXPRESSION | Kind::TAGGED_TEMPLATE_EXPRESSION => {
                self.calling(node);
                return false;
            }
            // Those of the small library say `any` for what is missing, and that shows.
            Kind::CONDITIONAL_TYPE if !self.checker.is_small_library(&self.file.key) => {
                self.choose(Choice::Anywhere);
                self.go(Step::Branch, node);
            }
            // `keyof Cart`, but not `readonly Cart[]`. In `K extends keyof Cart` and `[K in keyof Cart]` one more
            // name changes nothing for the others, nor in the `Omit` of the small library.
            Kind::TYPE_OPERATOR
                if parent.kind() != Kind::TYPE_PARAMETER
                    && !self.checker.is_small_library(&self.file.key) =>
            {
                let of = node.children().next().unwrap_or(node.missing());
                let is_list = [Kind::ARRAY_TYPE, Kind::TUPLE_TYPE].contains(&of.kind());
                self.seen.takes_all |= !is_list;
            }
            Kind::AS_EXPRESSION | Kind::TYPE_ASSERTION_EXPRESSION => {
                let type_ = node.child(Part::Type);
                if is_const(type_) {
                    return true;
                }
                self.names(type_);
                return false;
            }
            Kind::ARRAY_LITERAL_EXPRESSION | Kind::OBJECT_LITERAL_EXPRESSION => self.join(node),
            Kind::BINARY_EXPRESSION => {
                self.join(node);
                if is_calculated(node) {
                    self.go(Step::Calculated, node);
                    return false;
                }
            }
            Kind::CONDITIONAL_EXPRESSION => {
                self.join(node);
                self.values(node)
                    .into_iter()
                    .for_each(|value| self.names(value));
                return false;
            }
            Kind::SPREAD_ASSIGNMENT => {
                self.go(Step::Spread, node);
                return false;
            }
            Kind::CLASS_EXPRESSION => {
                self.go(Step::Declared, node);
                return false;
            }
            Kind::YIELD_EXPRESSION => {
                // Whoever takes what is given away says what comes back.
                let function = node.above().find(|outer| FUNCTIONS.contains(&outer.kind()));
                let function = function.unwrap_or(node.missing());
                let result = function.child(Part::Type);
                self.names(result);
                if result.is_missing() && is_inline(function) {
                    self.go(Step::Around, function);
                }
                // `yield* load()`
                return !node.child(Part::AsteriskToken).is_missing();
            }
            Kind::COMPUTED_PROPERTY_NAME => {
                self.computed(node);
                return false;
            }
            // `import.meta`
            Kind::META_PROPERTY => {
                self.seen.lacks.push(Lack::Global("ImportMeta".to_owned()));
                return false;
            }
            Kind::JSX_ELEMENT | Kind::JSX_SELF_CLOSING_ELEMENT | Kind::JSX_FRAGMENT => {
                self.go(Step::Element, node);
                return false;
            }
            Kind::PREFIX_UNARY_EXPRESSION | Kind::TEMPLATE_EXPRESSION => {
                self.go(Step::Calculated, node);
                return false;
            }
            Kind::JS_DOC => return false,
            _ => {}
        }
        true
    }

    /// `function* () {}` gives a type of the library, and the small one does not have it. The compiler needs it also to know
    /// what is expected of what the function yields.
    fn yields(&mut self, function: Node) {
        if !function.child(Part::AsteriskToken).is_missing() && !self.checker.has_library() {
            self.seen.lacks.push(Lack::Global("Generator".to_owned()));
        }
    }

    fn word(&mut self, word: Node<'l>) {
        let parent = word.parent();
        let is_shorthand = parent.kind() == Kind::SHORTHAND_PROPERTY_ASSIGNMENT;
        if is_shorthand && parent.child(Part::Name) == word {
            return self.go(Step::Shorthand, parent);
        }
        let is_name = parent.child(Part::Name) == word
            && parent.kind() != Kind::PROPERTY_ACCESS_EXPRESSION
            || [Part::PropertyName, Part::ParameterName]
                .iter()
                .any(|part| parent.child(*part) == word);
        if !is_name {
            self.go(Step::Name, word);
            // The `Omit` of the small library only takes names out.
            let is_branch = BRANCHES.contains(&word.text().as_ref())
                && !self.checker.is_small_library(&self.file.key);
            if is_branch && !parent.child(Part::TypeArguments).is_missing() {
                self.go(Step::Branch, parent);
            }
        }
    }

    fn text(&mut self, text: Node<'l>) {
        let of = text.parent().parent();
        if of.kind() == Kind::IMPORT_TYPE {
            // `typeof import("./cart")`. Of `import("./cart").Cart` only the name counts.
            let names = [Kind::IDENTIFIER, Kind::QUALIFIED_NAME];
            if !of.children().any(|part| names.contains(&part.kind())) {
                self.go(Step::Module, text);
            }
        } else if matches!(Role::of(text), Role::Property(_) | Role::Indexed(_)) {
            // `cart["total"]`
            self.go(Step::Name, text);
        }
    }

    /// Adds the tests about a value that begins with this variable. Another function can have a variable with the
    /// same name, and only the compiler tells them apart.
    fn tested(&mut self, name: Node<'l>, variable: Option<&Symbol>) -> Reply<()> {
        let value = reference(name);
        let tests = self.file.guards().about(&value, name.end() - 1);
        for test in self.same(tests.collect(), variable)? {
            self.by_test(test, &value);
        }
        Ok(())
    }

    /// The tests about just this value.
    fn about(&self, value: Node<'l>) -> Vec<&'l Test> {
        let Some(way) = way(value) else {
            return Vec::new();
        };
        let tests = self.file.guards().about(&way, value.end() - 1);
        tests.filter(|test| test.rest(&way) == Some("")).collect()
    }

    /// Goes on at a test.
    fn by(&mut self, test: Node<'l>, by: By) {
        self.go(|at| Step::Test(at, by), test);
    }

    /// Goes on at a test about the value that is reached in this way.
    fn by_test(&mut self, test: &Test, way: &str) {
        let tree = &self.file.tree;
        self.by(tree.node(test.node), test.by);
        if way.starts_with(&test.way) {
            return;
        }
        // `isFull(carts[KEY])` is about `carts.first` when the key is this name.
        let mut tested = tree.node(test.root);
        while owner(tested.parent()) == tested {
            tested = tested.parent();
            let key = member(tested);
            if !matches!(Role::of(key), Role::Property(_)) {
                self.names(key);
            }
        }
    }

    /// Goes on at the calls in the branches around a test about this value that may never come back.
    fn ends(&mut self, test: &Test, value: Node<'l>, variable: Option<&Symbol>) {
        let tree = &self.file.tree;
        let declared = variable.and_then(|variable| variable.declarations.first());
        let declared = declared.filter(|one| one.file() == self.file.key);
        let declared = declared.map_or(value.missing(), |one| self.file.node(one));
        let guards = self.file.guards();
        for call in guards.ends(test, tree, value.end() - 1, declared) {
            self.by(call, By::End);
        }
    }

    /// Those of these tests that are about this variable.
    fn same<'t>(&self, tests: Vec<&'t Test>, variable: Option<&Symbol>) -> Reply<Vec<&'t Test>> {
        // All of them are asked at once.
        let root = |test: &&Test| self.variable(self.file.tree.node(test.root));
        let others = tests.iter().map(root);
        let others: Vec<_> = others.collect();
        let mut found = Vec::new();
        for (test, other) in tests.into_iter().zip(others) {
            let (one, other) = (variable, other?);
            let both = one.zip(other.as_ref());
            if both.is_none_or(|(one, other)| one.declarations == other.declarations) {
                found.push(test);
            }
        }
        Ok(found)
    }

    /// What declares this variable. Nothing for `this`.
    fn variable(&self, name: Node) -> Reply<Option<Symbol>> {
        let outer = name.parent();
        match name.kind() {
            // `({ cart } = shop)`
            _ if outer.kind() == Kind::SHORTHAND_PROPERTY_ASSIGNMENT => {
                self.checker.shorthand_value(self.file, outer)
            }
            Kind::IDENTIFIER => self.checker.symbol_at(self.file, name.end() - 1),
            _ => Ok(None),
        }
    }

    fn this(&mut self, word: Node<'l>) {
        let value = reference(word);
        for test in self.file.guards().about(&value, word.end() - 1) {
            self.by_test(test, &value);
        }
        let mut is_own = false;
        for outer in word.above() {
            let kind = outer.kind();
            if is_class(outer) {
                return self.go(Step::Declared, outer);
            }
            if kind == Kind::OBJECT_LITERAL_EXPRESSION && is_own {
                self.go(Step::Inside, outer);
                return self.go(Step::Told, outer);
            }
            if !FUNCTIONS.contains(&kind) || kind == Kind::ARROW_FUNCTION {
                continue;
            }
            // `function show(this: Cart)`
            let parameters = outer.children().filter(|one| one.kind() == Kind::PARAMETER);
            let mut own = parameters.filter(|one| one.child(Part::Name).text() == "this");
            if let Some(own) = own.next() {
                return self.names(own.child(Part::Type));
            }
            is_own = true;
            let is_member = outer.parent().kind() == Kind::PROPERTY_ASSIGNMENT;
            if kind == Kind::FUNCTION_EXPRESSION && !is_member {
                // `listen(function () { this.total; })`: whoever takes the function can say it.
                return self.go(Step::Around, outer);
            }
            if kind == Kind::FUNCTION_DECLARATION {
                // Only a call says it.
                break;
            }
        }
        self.seen.lacks.push(Lack::Unknown);
    }

    /// What says the type of a declaration?
    fn declared(&mut self, node: Node<'l>) {
        let kind = node.kind();
        self.seen.is_own_type = TYPES.contains(&kind) && self.file.path.is_some();
        self.seen.can_grow = is_class(node) || kind == Kind::INTERFACE_DECLARATION;
        if GROWING.contains(&kind) {
            let name = node.child(Part::Name).text().into_owned();
            self.seen.is_of_library = pinned::in_library(&name) && is_global(self.file, node);
            self.seen.declares.push(name);
        }
        let (type_, value) = (node.child(Part::Type), node.child(Part::Initializer));
        match kind {
            _ if VALUES.contains(&kind) => match type_.is_missing() {
                true => self.valued(node, value),
                false => self.names(type_),
            },
            Kind::BINDING_ELEMENT => {
                self.names(value);
                self.join(node);
                let pattern = node.parent();
                if pattern.kind() == Kind::OBJECT_BINDING_PATTERN {
                    let taken = Step::Taken(self.at(pattern), spelled(node));
                    self.seen.next.push(taken);
                }
                self.by_entry(node);
                self.go(Step::Declared, pattern.parent());
            }
            Kind::SHORTHAND_PROPERTY_ASSIGNMENT => self.go(Step::Shorthand, node),
            Kind::JSX_ATTRIBUTE => self.names(value),
            Kind::EXPORT_ASSIGNMENT => self.names(node.child(Part::Expression)),
            _ if is_class(node) || kind == Kind::INTERFACE_DECLARATION => {
                for base in extended(node) {
                    self.names(base);
                }
                self.nameless(node);
            }
            Kind::TYPE_ALIAS_DECLARATION
            | Kind::JS_TYPE_ALIAS_DECLARATION
            | Kind::TYPE_PARAMETER => self.names(node),
            Kind::INDEX_SIGNATURE => self.names(type_),
            Kind::SET_ACCESSOR => self.go(Step::Parameters, node),
            _ if FUNCTIONS.contains(&kind) || SIGNATURES.contains(&kind) => {
                let body = node.child(Part::Body);
                match type_.is_missing() {
                    true => self.names(body),
                    false => self.names(type_),
                }
            }
            // Their type comes from nowhere else.
            Kind::ENUM_DECLARATION
            | Kind::ENUM_MEMBER
            | Kind::MODULE_DECLARATION
            | Kind::SOURCE_FILE => {}
            _ => {
                // `Cart.total = 1`, `exports.total = 1`
                let assigns = |node: Node| {
                    let operator = node.child(Part::OperatorToken);
                    operator.kind() == Kind::EQUALS_TOKEN
                };
                let assignment = if assigns(node) { node } else { node.parent() };
                match (type_.is_missing(), assigns(assignment)) {
                    (false, _) => self.names(type_),
                    (true, true) => self.names(assignment.child(Part::Right)),
                    (true, false) => self.seen.lacks.push(Lack::Unknown),
                }
            }
        }
    }

    /// What a loop goes through. `for await (const cart of carts)` waits for each of them, too: as the library says.
    fn looped(&mut self, whole: Node<'l>) {
        let holder = whole.parent();
        let is_loop = holder.kind() == Kind::FOR_OF_STATEMENT;
        let is_waiting =
            is_loop && holder.children().next() != Some(holder.child(Part::Initializer));
        if is_waiting && !self.checker.has_library() {
            self.seen
                .lacks
                .push(Lack::Global("AsyncIterable".to_owned()));
        }
        self.names(whole);
    }

    /// Goes on at the members that somebody can use without writing their names: `[name: string]: Cart`,
    /// `(cart: Cart): void`, `[names.total]: number`, `*[Symbol.iterator]()`. `await` calls `then`, and a loop calls [`STEPS`].
    /// What stands in a list has a number, and the `length` of a type says whether it is like a tuple.
    fn nameless(&mut self, type_: Node<'l>) {
        let is_own = !self.checker.is_built_in(&self.file.key);
        for member in type_.children() {
            let name = member.child(Part::Name);
            let is_computed = name.kind() == Kind::COMPUTED_PROPERTY_NAME;
            if is_computed {
                self.computed(name);
            }
            let spelled = spelled(member);
            let is_waited = is_own && spelled == "then";
            let is_step = is_own && is_step(member);
            let is_number = spelled.starts_with(|first: char| first.is_ascii_digit());
            let is_in_list = is_own && (is_number || spelled == "length");
            let is_called =
                [Kind::CALL_SIGNATURE, Kind::CONSTRUCT_SIGNATURE].contains(&member.kind());
            let is_called = is_called || is_waited || is_step;
            if is_called {
                self.go(Step::Parameters, member);
            }
            if is_computed || is_called || is_in_list || member.kind() == Kind::INDEX_SIGNATURE {
                self.go(Step::Declared, member);
            }
            if is_step {
                self.go(Step::Through, member);
            }
        }
    }

    /// Goes on at the `value` of what comes out of `[Symbol.iterator]()` and `next()`, also when a loop waits for that. `done`
    /// says whether the loop gets it.
    fn through(&mut self, member: Node<'l>) -> Reply<()> {
        self.seen.is_typed = true;
        let mut functions = Vec::from_iter(self.checker.type_at(self.file, member)?);
        // First comes what gives the values, and then each of them. In `interface Row<T> { next(): Row<T[]> }` there is no end.
        for _ in 0..2 {
            let mut given = Vec::new();
            for function in functions.drain(..) {
                for form in self.checker.signatures(&function, false)? {
                    given.extend(self.checker.result(&form)?);
                }
            }
            for one in std::mem::take(&mut given) {
                given.extend(self.checker.arguments(&one)?);
                given.push(one);
            }
            for one in given {
                self.typed(Some(&one))?;
                for name in ["value", "done"] {
                    self.property(Some(one.clone()), name, None)?;
                }
                for name in STEPS {
                    let next = self.checker.property(&one, name)?;
                    let next = next.map_or(Ok(None), |next| self.checker.type_of(&next))?;
                    functions.extend(next);
                }
            }
        }
        Ok(())
    }

    /// `[names.total]` can hide a member of the class above. When nobody knows `names`, the compiler takes that
    /// one. Loops and lists call `[Symbol.iterator]`, and only the library says that this is its name. Without the
    /// library the compiler knows what comes out of a real list, and for everything else it says `any`.
    fn computed(&mut self, name: Node<'l>) {
        let of = name.child(Part::Expression);
        if of.child(Part::Expression).text() != "Symbol" {
            self.choose(Choice::Here);
            self.names(of);
        } else if self.checker.has_library() {
            self.go(Step::Through, name.parent());
        } else {
            self.seen.lacks.push(Lack::Global("Symbol".to_owned()));
        }
    }

    /// The type of a variable, a field or a parameter comes from its value when nobody has written it.
    fn valued(&mut self, node: Node<'l>, value: Node<'l>) {
        self.names(value);
        let holder = node.parent().parent();
        match node.kind() {
            Kind::PARAMETER if is_inline(node.parent()) => {
                // Also `({ total = 1 }) => total` has a value.
                let has_value = |node: Node| !node.child(Part::Initializer).is_missing();
                let step = match has_value(node) || node.below().any(has_value) {
                    true => Step::Told,
                    false => Step::Around,
                };
                self.go(step, node.parent());
            }
            Kind::PARAMETER if node.parent().kind() == Kind::SET_ACCESSOR => {
                // `[KEY]` has the same name when it is written in the same way.
                let name = |accessor: Node<'l>| match spelled(accessor) {
                    name if name.is_empty() => key(accessor).source().to_owned(),
                    name => name,
                };
                let members = node.parent().parent().children();
                let mut getters = members.filter(|one| one.kind() == Kind::GET_ACCESSOR);
                if let Some(getter) = getters.find(|one| name(*one) == name(node.parent())) {
                    self.go(Step::Declared, getter);
                }
            }
            Kind::VARIABLE_DECLARATION
                if [Kind::FOR_OF_STATEMENT, Kind::FOR_IN_STATEMENT].contains(&holder.kind()) =>
            {
                self.looped(holder.child(Part::Expression));
            }
            // `let cart; cart = load();`, `const carts = []; carts.push(load());`
            Kind::VARIABLE_DECLARATION if says_nothing(value) => {
                self.join(node);
                self.assigned(&node.child(Part::Name).text());
            }
            Kind::PROPERTY_DECLARATION if value.is_missing() => {
                self.join(node);
                if let Some(way) = field(node) {
                    self.assigned(&way);
                }
            }
            _ => {}
        }
    }

    /// Everything that the file assigns to a variable or a field.
    fn assigned(&mut self, way: &str) {
        let guards = self.file.guards();
        for value in guards.assigned(way) {
            // Also for `for (cart of carts)`.
            self.looped(self.file.tree.node(*value));
        }
        for target in guards.placed(way) {
            self.go(Step::Around, self.file.tree.node(*target));
        }
    }
}

/// `[name: string]: unknown` takes a name that a class or an interface above can declare. When that is missing,
/// the compiler does not say so.
fn is_by_index(symbol: Option<&Symbol>) -> bool {
    let mut declared = symbol.iter().flat_map(|symbol| &symbol.declarations);
    declared.any(|one| one.kind() == Kind::INDEX_SIGNATURE)
}

/// Is there one declaration of all these? A union has one in each of its parts.
fn is_single(found: &[Symbol]) -> bool {
    let mut declared = found.iter().flat_map(|one| &one.declarations);
    declared.next().is_some() && declared.next().is_none()
}

/// Without the brackets and the `!` around it.
pub fn plain(node: Node) -> Node {
    let mut inner = node;
    let around = [Kind::PARENTHESIZED_EXPRESSION, Kind::NON_NULL_EXPRESSION];
    while around.contains(&inner.kind()) {
        inner = inner.child(Part::Expression);
    }
    inner
}

/// Does somebody get what has this name, as in `make(Shop)`, or is it about all of its type: `typeof Shop`? Then it also counts
/// what `new` takes. It does not for a shop that is there already, see [`by_name`](Look::by_name).
fn is_given(name: Node) -> bool {
    let mut whole = name;
    while matches!(Role::of(whole), Role::Property(_)) {
        whole = whole.parent();
    }
    let outer = whole.parent();
    match outer.kind() {
        Kind::CLASS_DECLARATION
        | Kind::CLASS_EXPRESSION
        | Kind::TYPE_REFERENCE
        | Kind::EXPRESSION_WITH_TYPE_ARGUMENTS
        | Kind::QUALIFIED_NAME
        | Kind::PROPERTY_ACCESS_EXPRESSION
        | Kind::ELEMENT_ACCESS_EXPRESSION => false,
        Kind::IMPORT_TYPE => outer.is_typeof(),
        Kind::BINARY_EXPRESSION => {
            outer.child(Part::OperatorToken).kind() != Kind::INSTANCE_OF_KEYWORD
        }
        _ => true,
    }
}

/// Is this member one of [`STEPS`]?
fn is_step(member: Node) -> bool {
    STEPS.contains(&&*bare_key(member).text())
}

/// Does more of a value matter than the member that is named behind it? Nobody names one in `carts[0]`.
fn is_whole(value: Node) -> bool {
    let around = [Kind::PARENTHESIZED_EXPRESSION, Kind::NON_NULL_EXPRESSION];
    let mut above = value.above();
    let outer = above.find(|outer| !around.contains(&outer.kind()));
    let outer = outer.unwrap_or(value.missing());
    let name = member(outer);
    let is_named = name.is_quoted() || outer.kind() != Kind::ELEMENT_ACCESS_EXPRESSION;
    name.is_missing() || !is_named || !owner(outer).covers(value)
}

/// The value that a whole pattern takes apart.
fn taken_apart(pattern: Node) -> Node {
    match pattern.parent().kind() {
        Kind::VARIABLE_DECLARATION => pattern.parent().child(Part::Initializer),
        _ => pattern.missing(),
    }
}

/// What a class or an interface extends.
fn extended<'t>(node: Node<'t>) -> impl Iterator<Item = Node<'t>> {
    let clauses = node.children().filter(|part| {
        let is_clause = part.kind() == Kind::HERITAGE_CLAUSE;
        is_clause && !part.implements()
    });
    clauses.flat_map(Node::children)
}

/// Does this function get its type from what stands around it?
fn is_inline(function: Node) -> bool {
    match function.kind() {
        Kind::FUNCTION_EXPRESSION | Kind::ARROW_FUNCTION => true,
        Kind::METHOD_DECLARATION | Kind::GET_ACCESSOR | Kind::SET_ACCESSOR => {
            function.parent().kind() == Kind::OBJECT_LITERAL_EXPRESSION
        }
        _ => false,
    }
}

/// Can other files add to this declaration without a word about it? Those of an interface and of a namespace are
/// one when both hold for everyone.
pub fn holds_for_everyone(checker: Checker, declared: &Handle) -> Reply<bool> {
    if ![Kind::INTERFACE_DECLARATION, Kind::MODULE_DECLARATION].contains(&declared.kind()) {
        return Ok(false);
    }
    let file = checker.file_by(declared.file())?;
    Ok(is_global(&file, file.node(declared)))
}

/// Does the compiler itself ask for this type by its name, as it does for tags, or its library, as for the `Window` of a
/// document? No file on the way writes the name then.
fn is_taken_by_name(file: &File, declared: Node) -> bool {
    let mut above = declared.above();
    let holder = above.find(|outer| outer.kind() == Kind::MODULE_DECLARATION);
    let is_for_tags = holder.is_some_and(|holder| holder.child(Part::Name).text() == "JSX");
    let name = declared.child(Part::Name).text();
    is_for_tags || pinned::in_library(&name) && is_global(file, declared)
}

/// Does this declaration hold for every file?
fn is_global(file: &File, declared: Node) -> bool {
    let mut above = declared.above();
    let holder = above.find(|outer| outer.kind() != Kind::MODULE_BLOCK);
    let holder = holder.unwrap_or(declared.missing());
    match holder.kind() {
        Kind::SOURCE_FILE => !file.tree.is_module(),
        Kind::MODULE_DECLARATION => holder.child(Part::Name).text() == "global",
        _ => false,
    }
}

/// `as const`
pub fn is_const(type_: Node) -> bool {
    let mut names = type_.children();
    type_.kind() == Kind::TYPE_REFERENCE && names.next().is_some_and(|name| name.text() == "const")
}

/// Does this first value of a variable say nothing about its type?
fn says_nothing(value: Node) -> bool {
    value.is_missing()
        || value.kind() == Kind::NULL_KEYWORD
        || value.text() == "undefined"
        || value.kind() == Kind::ARRAY_LITERAL_EXPRESSION && value.children().next().is_none()
}

/// `<div>`, not `<Cart>`.
fn is_element(tag: Node) -> bool {
    tag.kind() != Kind::PROPERTY_ACCESS_EXPRESSION && !tag.text().starts_with(char::is_uppercase)
}
