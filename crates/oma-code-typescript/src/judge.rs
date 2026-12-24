//! Does a place with the name of the symbol mean it?
//!
//! For most places the compiler says at once what they mean. The others are keys: what `total` means in
//! `cart.total` depends on the type of `cart`, and in `{ total: 1 }` on where the object goes. The compiler
//! says these types, too. Nothing here repeats a rule of its type system, and when it does not know a type,
//! the place stays open. Then more has to be loaded, or the answer names the place.

use std::cell::OnceCell;
use std::collections::{BTreeMap, HashSet};
use std::ops::Range;

use oma_code_core::{ProjectPath, Refusal, Why};

use crate::disk::is_below;
use crate::graph::Graph;
use crate::names::{Names, Reach};
use crate::own::Own;
use crate::pinned::{Kind, Part, symbols, types};
use crate::program::{Checker, File, Handle, NoAnswer, Reply, Symbol, Type};
use crate::role::{Role, import_path, is_pattern, key};
use crate::subject::Subject;
use crate::tree::Node;

/// Declarations that get their meaning from outside: keys of objects and patterns, and attributes.
const KEYS: [Kind; 7] = [
    Kind::BINDING_ELEMENT,
    Kind::JSX_ATTRIBUTE,
    Kind::PROPERTY_ASSIGNMENT,
    Kind::SHORTHAND_PROPERTY_ASSIGNMENT,
    Kind::METHOD_DECLARATION,
    Kind::GET_ACCESSOR,
    Kind::SET_ACCESSOR,
];

/// Places in the files, in UTF-16 units and without quotes.
pub type Places = BTreeMap<ProjectPath, Vec<Range<u32>>>;

/// What a place is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// It means the symbol.
    Use,
    /// It certainly does not.
    Other,
    /// What is loaded does not say it.
    Open(Why, &'static str),
    /// The compiler fails at this place, and says why.
    Failed(String),
}

/// Looks at places in one of the loaded projects.
pub struct Judge<'q> {
    pub(crate) checker: Checker<'q>,
    pub(crate) subject: &'q Subject,
    pub(crate) names: &'q Names,
    /// Nothing for a symbol that no import can lead to, and as long as only its own file is loaded.
    imports: Option<(&'q Graph<'q>, &'q Own<'q>)>,
    /// Everything is loaded, so what is missing is not there at all.
    is_complete: bool,
    /// The folders with the built files of the package that the symbol belongs to.
    built: Vec<String>,
    declarations: HashSet<Handle>,
    found: OnceCell<HashSet<Handle>>,
}

impl<'q> Judge<'q> {
    /// Gets to know the symbol in this project; nothing when the compiler sees none at its declaration.
    ///
    /// # Errors
    /// The question is over.
    pub fn new(
        checker: Checker<'q>,
        subject: &'q Subject,
        names: &'q Names,
        imports: Option<(&'q Graph<'q>, &'q Own<'q>)>,
        is_complete: bool,
    ) -> Result<Option<Self>, Refusal> {
        let look = |subject: &&Subject| {
            let file = checker.file(&subject.file)?;
            checker.symbol_at(&file, subject.begin)
        };
        let symbol = checker.decide(&[subject], look)?.pop();
        let Some(Ok(Some(symbol))) = symbol else {
            return Ok(None);
        };
        let built = imports.map(|(_, own)| own.outputs(&subject.file));
        let built = built.unwrap_or_default().into_iter();
        Ok(Some(Self {
            checker,
            subject,
            names,
            imports,
            is_complete,
            built: built.map(|folder| checker.key(&folder)).collect(),
            declarations: symbol.declarations.into_iter().collect(),
            found: OnceCell::new(),
        }))
    }

    /// What each of these places is, in the same order.
    ///
    /// # Errors
    /// The question is over.
    pub fn verdicts(&self, places: &Places) -> Result<Vec<Verdict>, Refusal> {
        let symbols = self.checker.symbols_at(places)?;
        let mut all = Vec::new();
        for ((file, places), symbols) in places.iter().zip(symbols) {
            match symbols {
                Ok(symbols) => {
                    let known = places.iter().zip(symbols);
                    all.extend(known.map(|(place, symbol)| (file, place.end, Ok(symbol))));
                }
                Err(why) => {
                    let unknown = places
                        .iter()
                        .map(|place| (file, place.end, Err(why.clone())));
                    all.extend(unknown);
                }
            }
        }
        let verdicts = self.checker.decide(&all, |(file, end, symbol)| {
            let symbol = symbol.as_ref();
            let symbol = symbol.map_err(|why| NoAnswer::Failed(why.clone()))?;
            self.look(file, *end, symbol.as_ref())
        })?;
        let verdicts = verdicts.into_iter();
        let verdicts = verdicts.map(|verdict| verdict.unwrap_or_else(Verdict::Failed));
        Ok(verdicts.collect())
    }

    fn look(&self, file: &ProjectPath, end: u32, symbol: Option<&Symbol>) -> Reply<Verdict> {
        if self.imports.is_none() && self.subject.reach == Reach::Private {
            let own = self.checker.file(file)?;
            let name = own.tree.name_at(end);
            return match name.is_missing() {
                true => Ok(Verdict::Other),
                false => self.alone(&own, name, || self.decided(file, end, symbol)),
            };
        }
        self.decided(file, end, symbol)
    }

    fn decided(&self, file: &ProjectPath, end: u32, symbol: Option<&Symbol>) -> Reply<Verdict> {
        if let Some(symbol) = symbol {
            if self.is_it(symbol) {
                return Ok(self.unless_shared(symbol));
            }
            if symbol.flags.has(symbols::ALIAS) {
                let target = self.checker.aliased(symbol)?;
                if let Some(target) = target.filter(|target| !target.declarations.is_empty()) {
                    return self.imported(&target);
                }
            } else if self.is_built(symbol) {
                return Ok(BUILT);
            } else if !symbol.declarations.is_empty() && !symbol.declarations.iter().any(is_key) {
                return Ok(Verdict::Other);
            }
        }
        let file = self.checker.file(file)?;
        let name = file.tree.name_at(end);
        if name.is_missing() {
            // A comment, a text, or a word of the language.
            return Ok(Verdict::Other);
        }
        self.follow(&file, name, symbol)
    }

    /// Has this symbol a declaration of ours?
    pub(crate) fn is_it(&self, symbol: &Symbol) -> bool {
        let mut declarations = symbol.declarations.iter();
        declarations.any(|one| self.declarations.contains(one))
    }

    /// Does it stand in a built file of the package? The symbol can be what that was made from.
    fn is_built(&self, symbol: &Symbol) -> bool {
        let built = |file: &str| {
            let mut folders = self.built.iter();
            folders.any(|at| is_below(file, at)) && self.checker.is_made(file)
        };
        symbol.declarations.iter().any(|one| built(one.file()))
    }

    fn is_shared(&self, symbol: &Symbol) -> bool {
        let mut declarations = symbol.declarations.iter();
        declarations.any(|one| !self.declarations.contains(one))
    }

    /// `pet.name` with a `Cat | Dog` in front is the member of both. As long as something is missing, one of
    /// them can be there by mistake.
    fn unless_shared(&self, symbol: &Symbol) -> Verdict {
        if self.subject.is_member && !self.is_complete && self.is_shared(symbol) {
            return SHARED;
        }
        Verdict::Use
    }

    /// What an import leads to can be a key: `module.exports = { close }`. Then the value counts.
    fn imported(&self, target: &Symbol) -> Reply<Verdict> {
        if self.is_it(target) {
            return Ok(Verdict::Use);
        }
        for key in target.declarations.iter().filter(|one| is_key(one)) {
            let file = self.checker.file_by(key.file())?;
            if self.is_value_of(&file, file.tree.node(key.index()))? {
                return Ok(Verdict::Use);
            }
        }
        Ok(if self.is_built(target) {
            BUILT
        } else {
            Verdict::Other
        })
    }

    /// Does a key of `module.exports = { close, shut: close }` stand for the symbol?
    fn is_value_of(&self, file: &File, entry: Node) -> Reply<bool> {
        let object = entry.parent();
        let exports = |node: Node| {
            let left = node.child(Part::Left);
            let name = left.child(Part::Name);
            let name = if name.is_missing() { left } else { name };
            node.kind() == Kind::BINARY_EXPRESSION && name.text() == "exports"
        };
        if object.kind() != Kind::OBJECT_LITERAL_EXPRESSION || !exports(object.parent()) {
            return Ok(false);
        }
        let value = entry.child(Part::Initializer);
        let value = match entry.kind() {
            Kind::SHORTHAND_PROPERTY_ASSIGNMENT => self.checker.shorthand_value(file, entry)?,
            _ if value.kind() == Kind::IDENTIFIER => {
                self.checker.symbol_at(file, value.end() - 1)?
            }
            _ => None,
        };
        self.leads_here(value)
    }

    /// Is it ours, or an import of ours?
    fn leads_here(&self, symbol: Option<Symbol>) -> Reply<bool> {
        let symbol = match symbol {
            Some(symbol) if symbol.flags.has(symbols::ALIAS) => self.checker.aliased(&symbol)?,
            symbol => symbol,
        };
        Ok(symbol.is_some_and(|symbol| self.is_it(&symbol)))
    }

    /// Looks at a place whose symbol does not say it.
    fn follow(&self, file: &File, name: Node, symbol: Option<&Symbol>) -> Reply<Verdict> {
        let role = Role::of(name);
        if let Role::Key(_) = role {
            let entry = name.parent();
            // `{ total }` is a key and a variable.
            if entry.kind() == Kind::SHORTHAND_PROPERTY_ASSIGNMENT {
                let value = self.checker.shorthand_value(file, entry)?;
                if self.leads_here(value)? {
                    return Ok(Verdict::Use);
                }
            }
        }
        // `const { total } = await import("./cart")` names it like an import does.
        let is_taken = matches!(role, Role::Taken(_) | Role::Property(_))
            && self.comes_from_here(file, name) == Some(true);
        let can_be_property = self.subject.is_member || self.names.as_property || is_taken;
        match role {
            Role::Value => Ok(Verdict::Other),
            Role::Name if self.subject.is_member => Ok(Verdict::Other),
            Role::Name => self.by_import(file, name, symbol),
            _ if !can_be_property => Ok(Verdict::Other),
            Role::Property(of) | Role::Indexed(of) => self.property(file, name, of, symbol),
            _ => self.key(file, name, role, &mut Vec::new()),
        }
    }

    /// `cart.total`
    fn property(
        &self,
        file: &File,
        name: Node,
        of: Node,
        symbol: Option<&Symbol>,
    ) -> Reply<Verdict> {
        if let Some(symbol) = symbol {
            let place = Handle::new(file, name.parent());
            let inside = of.kind() == Kind::THIS_KEYWORD;
            return self.by_key(&place, symbol, inside, &mut Vec::new());
        }
        // The compiler had no symbol when it was asked in passing. Asked for the type it can know one, for a
        // parameter that gets its type from the call around it.
        let is_type = matches!(Role::of(name), Role::Indexed(_));
        let left = self.checker.type_at(file, of)?;
        let verdict = self.leads(file, name, left.as_ref(), is_type)?;
        if verdict != Verdict::Other {
            return Ok(verdict);
        }
        let why = match &left {
            Some(left) => self.vague_value(left, &name.text())?,
            None => Some(Why::Undecided),
        };
        let Some(why) = why else {
            return Ok(Verdict::Other);
        };
        if self.subject.is_member && !self.names.for_everyone && self.is_foreign(file, of)? {
            return Ok(Verdict::Other);
        }
        let message = "the type of what stands in front of the name is not known";
        Ok(Verdict::Open(why, message))
    }

    /// Does the property with this name in a type lead to the symbol? One in several types of a union can do
    /// so while others have one of their own. In a type that is only expected the compiler's own search has
    /// to say then which of them is meant.
    fn leads(
        &self,
        file: &File,
        name: Node,
        of: Option<&Type>,
        is_expected: bool,
    ) -> Reply<Verdict> {
        let Some(of) = of.filter(|of| !of.flags.has(types::ANY) && !of.flags.has(types::UNKNOWN))
        else {
            return Ok(Verdict::Other);
        };
        let (mut ours, mut others, mut built) = (false, false, false);
        let mut parts = vec![of.clone()];
        while let Some(part) = parts.pop() {
            match self.checker.property(&part, &name.text())? {
                Some(found) if self.is_it(&found) => {
                    ours = true;
                    others |= of.flags.has(types::UNION) && self.is_shared(&found);
                }
                None if part.flags.has(types::UNION) => parts.extend(self.checker.parts(&part)?),
                found => {
                    others |= found.is_some();
                    built |= found.is_some_and(|found| self.is_built(&found));
                }
            }
        }
        Ok(match (ours, others && self.subject.is_member) {
            (false, _) if built => BUILT,
            (false, _) => Verdict::Other,
            (true, false) => Verdict::Use,
            (true, true) if !self.is_complete => SHARED,
            (true, true) if is_expected => self.searched(file, name)?,
            (true, true) => Verdict::Use,
        })
    }

    /// What the compiler's own search says about a place, once everything is loaded.
    fn searched(&self, file: &File, name: Node) -> Reply<Verdict> {
        if self.found.get().is_none() {
            let home = self.checker.file(&self.subject.file)?;
            let own = home.tree.name_at(self.subject.end);
            let found = self.checker.references(&home, own, self.subject.begin)?;
            self.found.set(found.into_iter().collect()).ok();
        }
        let found = self.found.get();
        let is_there = found.is_some_and(|found| found.contains(&Handle::new(file, name)));
        Ok(if is_there {
            Verdict::Use
        } else {
            Verdict::Other
        })
    }

    /// A key of an object or of a pattern means the property of the type that is expected there. `way` are
    /// the keys that led to this one.
    fn key(&self, file: &File, name: Node, role: Role, way: &mut Vec<Handle>) -> Reply<Verdict> {
        let text = name.text();
        let (type_, why, message) = match role {
            Role::Key(object) if is_pattern(object) => {
                // The compiler has no symbol for the keys of `({ total } = cart)`.
                return match self.is_complete {
                    true => self.searched(file, name),
                    false => Ok(Verdict::Open(
                        Why::Undecided,
                        "a pattern without a declaration",
                    )),
                };
            }
            Role::Key(object) => {
                let verdict = self.expected(file, name, object)?;
                if verdict != Verdict::Other {
                    return Ok(verdict);
                }
                let message = "the type that is expected of this object is not known";
                (
                    None,
                    self.vague_context(file, object, Some(&text))?,
                    message,
                )
            }
            Role::Attribute(attributes) => {
                let verdict = self.expected(file, name, attributes)?;
                if verdict != Verdict::Other {
                    return Ok(verdict);
                }
                let message = "the attributes that this tag takes are not known";
                (
                    None,
                    self.vague_attribute(file, attributes, &text)?,
                    message,
                )
            }
            Role::Taken(pattern) => {
                let taken = self.checker.type_at(file, pattern)?;
                let verdict = self.leads(file, name, taken.as_ref(), false)?;
                if verdict != Verdict::Other {
                    return Ok(verdict);
                }
                let message = "the type that this pattern takes apart is not known";
                (taken, self.vague_pattern(file, pattern, &text)?, message)
            }
            _ => return Ok(Verdict::Other),
        };
        if let Some(type_) = type_
            && let Some(symbol) = self.checker.property(&type_, &text)?
        {
            let place = Handle::new(file, name.parent());
            let verdict = self.by_key(&place, &symbol, false, way)?;
            if verdict != Verdict::Other {
                return Ok(verdict);
            }
        }
        Ok(why.map_or(Verdict::Other, |why| Verdict::Open(why, message)))
    }

    fn expected(&self, file: &File, name: Node, of: Node) -> Reply<Verdict> {
        let expected = self.checker.expected_at(file, of)?;
        self.leads(file, name, expected.as_ref(), true)
    }

    /// A place that leads to a key of an object means what that key means. `inside`: it is `this.total` in
    /// the object itself.
    fn by_key(
        &self,
        place: &Handle,
        symbol: &Symbol,
        inside: bool,
        way: &mut Vec<Handle>,
    ) -> Reply<Verdict> {
        for handle in symbol.declarations.iter().filter(|one| is_key(one)) {
            let is_package = handle.file().contains("/node_modules/");
            // A key that leads to itself says nothing.
            if handle == place || is_package || way.contains(handle) {
                continue;
            }
            way.push(handle.clone());
            let file = self.checker.file_by(handle.file())?;
            let entry = file.tree.node(handle.index());
            if self.is_value_of(&file, entry)? {
                return Ok(Verdict::Use);
            }
            let name = key(entry);
            let name = match name.kind() {
                Kind::COMPUTED_PROPERTY_NAME => name.child(Part::Expression),
                _ => name,
            };
            let mut verdict = self.key(&file, name, Role::of(name), way)?;
            if verdict == Verdict::Other && inside {
                verdict = self.by_constraint(&file, entry, &name.text())?;
            }
            if verdict != Verdict::Other {
                return Ok(verdict);
            }
        }
        Ok(Verdict::Other)
    }

    /// `register({ total: 1, run() { this.total } })` with `register<T extends Cart>(cart: T)`: the compiler
    /// makes `T` from the object, so what a key means stands in the constraint of `T`.
    fn by_constraint(&self, file: &File, entry: Node, name: &str) -> Reply<Verdict> {
        let object = entry.parent();
        let call = object.parent();
        let arguments = call.child(Part::Arguments);
        let Some(position) = arguments.children().position(|one| one == object) else {
            return Ok(Verdict::Other);
        };
        let Some(signature) = self.checker.called_at(file, call)? else {
            let message = "the function that takes this object is not known";
            return Ok(Verdict::Open(Why::Undecided, message));
        };
        let parameters = self.checker.parameters(&signature)?;
        let Some(parameter) = parameters.get(position).or(parameters.last()) else {
            return Ok(Verdict::Other);
        };
        let type_ = self.checker.type_of(parameter)?;
        let Some(type_) = type_.filter(|one| one.flags.has(types::TYPE_PARAMETER)) else {
            return Ok(Verdict::Other);
        };
        let Some(bound) = self.checker.constraint(&type_)? else {
            return Ok(Verdict::Other);
        };
        let found = self.checker.property(&bound, name)?;
        if found.is_some_and(|found| self.is_it(&found)) {
            return Ok(Verdict::Use);
        }
        let message = "the type that this function expects is not known";
        let why = super::doubt::unknown(&bound);
        Ok(why.map_or(Verdict::Other, |why| Verdict::Open(why, message)))
    }

    /// A name whose import leads to nothing can mean anything, unless its path cannot lead to the symbol.
    fn by_import(&self, file: &File, name: Node, symbol: Option<&Symbol>) -> Reply<Verdict> {
        if self.imports.is_none() {
            return Ok(Verdict::Other);
        }
        let open = Verdict::Open(
            Why::Missing,
            "the import that this name comes from leads nowhere",
        );
        let Some(symbol) = symbol else {
            let is_passed = [Kind::IMPORT_SPECIFIER, Kind::EXPORT_SPECIFIER];
            let is_passed = is_passed.contains(&name.parent().kind());
            let is_open = is_passed && self.comes_from_here(file, name) == Some(true);
            return Ok(if is_open { open } else { Verdict::Other });
        };
        if !symbol.flags.has(symbols::ALIAS) {
            return Ok(Verdict::Other);
        }
        // `look` has asked whether it leads somewhere.
        for handle in &symbol.declarations {
            let file = self.checker.file_by(handle.file())?;
            // Without a path it is something like `import Cart = Shop.Cart`.
            let comes = self.comes_from_here(&file, file.tree.node(handle.index()));
            if comes.unwrap_or(true) {
                return Ok(open);
            }
        }
        Ok(Verdict::Other)
    }

    /// Can the import path of the statement around this name lead to the symbol? Nothing when there is none.
    fn comes_from_here(&self, file: &File, name: Node) -> Option<bool> {
        let (graph, own) = self.imports?;
        let file = file.path.as_ref()?;
        let path = import_path(name)?;
        let through = &self.names.through;
        // `declare module "kit"` adds to what lies elsewhere.
        let is_here = || !own.is_elsewhere(&path, file) || graph.is_described(&path, file, through);
        Some(graph.means(&path, file, through) && is_here())
    }

    /// Does `thing.a.b` come from a package, or from a global name that nobody here declares? Such a thing
    /// has no type of this repository, as nothing here that holds for everyone knows the symbol.
    fn is_foreign(&self, file: &File, thing: Node) -> Reply<bool> {
        let through = [
            Kind::PROPERTY_ACCESS_EXPRESSION,
            Kind::PARENTHESIZED_EXPRESSION,
            Kind::NON_NULL_EXPRESSION,
        ];
        let mut first = thing;
        while through.contains(&first.kind()) {
            first = first.child(Part::Expression);
        }
        if first.kind() != Kind::IDENTIFIER {
            return Ok(false);
        }
        let Some(symbol) = self.checker.symbol_at(file, first.end() - 1)? else {
            return Ok(true);
        };
        if !symbol.flags.has(symbols::ALIAS) {
            return Ok(false);
        }
        let target = self.checker.aliased(&symbol)?;
        let is_there = target.is_some_and(|target| !target.declarations.is_empty());
        Ok(!is_there && self.by_import(file, first, Some(&symbol))? == Verdict::Other)
    }
}

const SHARED: Verdict = Verdict::Open(Why::Undecided, "only one of several possible types has it");

const BUILT: Verdict = Verdict::Open(
    Why::Undecided,
    "it leads to a built file, and nothing says from what that was made",
);

fn is_key(declaration: &Handle) -> bool {
    KEYS.contains(&declaration.kind())
}
