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
use crate::doubt::{Doubts, is_element, is_of_element, unknown};
use crate::names::{Names, Reach};
use crate::pinned::{Kind, Part, symbols, types};
use crate::program::{Checker, File, Handle, NoAnswer, Reply, Symbol, Type};
use crate::property::Bound;
use crate::references::Around;
use crate::role::{Role, import_path, import_type, is_pattern, key};
use crate::statements::ALL;
use crate::subject::Subject;
use crate::tree::Node;
use crate::ways::Import;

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
    /// Nobody declares it: the compiler expects nothing of the objects with these keys, or a type takes every
    /// name. Something that is missing there can still do it, and the compiler does not say so, see
    /// [`Judge::doubt`].
    Undeclared(Vec<Handle>),
    /// What is loaded does not say it.
    Open(Why, &'static str),
    /// The compiler fails at this place, and says why.
    Failed(String),
}

impl Verdict {
    /// Can more say something else?
    pub fn is_open(&self) -> bool {
        matches!(self, Self::Open(..) | Self::Failed(_))
    }

    /// The keys of objects that say what the place means, as long as nobody declares it.
    pub fn keys(&self) -> &[Handle] {
        match self {
            Self::Undeclared(keys) => keys,
            _ => &[],
        }
    }

    fn undeclared(names: Vec<Handle>) -> Self {
        match names.is_empty() {
            true => Self::Other,
            false => Self::Undeclared(names),
        }
    }
}

/// Looks at places in one of the loaded projects.
pub struct Judge<'q> {
    pub(crate) checker: Checker<'q>,
    pub(crate) subject: &'q Subject,
    pub(crate) names: &'q Names,
    /// Nothing for a symbol that no import can lead to, and as long as only its own file is loaded.
    around: Option<Around<'q>>,
    /// Everything is loaded, so what is missing is not there at all.
    pub(crate) is_complete: bool,
    /// The folders with the built files of the package that the symbol belongs to.
    built: Vec<String>,
    /// None when the project does not have the file with the symbol, see [`Names::apart`]. Nothing there can
    /// mean it.
    declarations: HashSet<Handle>,
    /// It adds something to a package that is not loaded.
    is_lost: bool,
    found: OnceCell<HashSet<Handle>>,
}

/// The names of members at these places; nothing for a name that means the same whatever types there are.
///
/// # Errors
/// The question is over.
pub fn members(checker: Checker, places: &Places) -> Result<Vec<Option<Handle>>, Refusal> {
    let files: Vec<_> = places.keys().collect();
    let files = checker.decide(&files, |file| checker.file(file))?;
    let places = places.values().zip(&files);
    let places = places.flat_map(|(places, file)| places.iter().map(move |at| (file, at)));
    let members = places.map(|(file, place)| {
        let file = file.as_ref().ok()?;
        let name = file.tree.name_at(place.end);
        let is_member = !name.is_missing() && !matches!(Role::of(name), Role::Name | Role::Value);
        is_member.then(|| Handle::new(file, name))
    });
    Ok(members.collect())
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
        around: Option<Around<'q>>,
        is_complete: bool,
    ) -> Result<Option<Self>, Refusal> {
        let look = |subject: &&Subject| {
            if !checker.has_own(&subject.file)? {
                return Ok(Some((HashSet::new(), false)));
            }
            let file = checker.file(&subject.file)?;
            let is_lost = subject.adds && is_lost(checker, &file, subject.begin)?;
            let symbol = checker.symbol_at(&file, subject.begin)?;
            let declarations = symbol.map(|symbol| symbol.declarations.into_iter().collect());
            Ok(declarations.map(|declarations| (declarations, is_lost)))
        };
        let known = checker.decide(&[subject], look)?.pop();
        let Some(Ok(Some((declarations, is_lost)))) = known else {
            return Ok(None);
        };
        let built = around.map(|around| around.own.outputs(&subject.file));
        let built = built.unwrap_or_default().into_iter();
        Ok(Some(Self {
            checker,
            subject,
            names,
            around,
            is_complete,
            built: built.map(|folder| checker.key(&folder)).collect(),
            declarations,
            is_lost,
            found: OnceCell::new(),
        }))
    }

    fn doubts(&self) -> Doubts<'q> {
        Doubts {
            checker: self.checker,
            for_everyone: self.for_everyone(),
        }
    }

    /// Can something that holds for everyone in this project know the symbol?
    fn for_everyone(&self) -> bool {
        self.names.for_everyone && !self.declarations.is_empty()
    }

    /// Does everyone in this project know the symbol by its name? Then a name of which nobody knows what it means can
    /// be the same one. `declare namespace jest { interface Matchers {} }` only adds types, and what `jest.fn()` calls
    /// a package says.
    fn is_known_to_all(&self) -> bool {
        self.subject.is_global && !self.declarations.is_empty()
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
        if self.around.is_none() && self.subject.reach == Reach::Private {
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
        let symbol = symbol.filter(|symbol| !symbol.is_made_up());
        if (symbol.is_none() || !self.is_complete) && self.can_be_element(file, end)? {
            let message = "it is not known which elements a tag can name here";
            return Ok(Verdict::Open(Why::Missing, message));
        }
        if let Some(symbol) = symbol
            && self.is_it(symbol)
        {
            return Ok(self.unless_shared(symbol));
        }
        if self.is_lost && self.can_be_joined(file, end, symbol)? {
            let message = "several files add something to a package here, and that is not loaded";
            return Ok(Verdict::Open(Why::Missing, message));
        }
        if let Some(symbol) = symbol {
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

    /// `<shop-card />` is a member of `JSX.IntrinsicElements`. What that has only the whole project says: one file can
    /// add to it for everyone, another one to a package, and the options decide which of the two counts.
    fn can_be_element(&self, file: &ProjectPath, end: u32) -> Reply<bool> {
        let has_elements = self
            .around
            .is_some_and(|around| around.graph.has_elements());
        if !self.subject.is_member || !has_elements {
            return Ok(false);
        }
        Ok(is_element(self.checker.file(file)?.tree.name_at(end)))
    }

    /// Can this be a part of what the symbol adds to a package? What several files say with `declare module "kit"`
    /// becomes one only when the compiler has the package. Until then nobody knows that one is the other, and what
    /// names there mean. The path does not have to be the same, because packages pass on what others have.
    fn can_be_joined(&self, file: &ProjectPath, end: u32, symbol: Option<&Symbol>) -> Reply<bool> {
        let file = self.checker.file(file)?;
        if added_to(&file, file.tree.name_at(end)).is_some() {
            return Ok(true);
        }
        let declarations = symbol.map_or(&[][..], |symbol| &symbol.declarations);
        for one in declarations {
            let file = self.checker.file_by(one.file())?;
            if added_to(&file, file.tree.node(one.index())).is_none() {
                return Ok(false);
            }
        }
        Ok(!declarations.is_empty())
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
        self.leads_here(self.checker.exported_by(file, entry)?)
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
                if value.is_none() && self.is_known_to_all() {
                    return Ok(UNKNOWN);
                }
                if self.leads_here(value)? {
                    return Ok(Verdict::Use);
                }
            }
        }
        // `const { total } = await import("./cart")` names it like an import does.
        let is_taken = matches!(role, Role::Taken(_) | Role::Property(_))
            && self.comes_from_here(file, name) == Some(true);
        let is_behind = |path: &ProjectPath| self.names.behind_lost.contains(path);
        let can_be_property = self.subject.is_member
            || self.names.as_property
            || is_taken
            || file.path.as_ref().is_some_and(is_behind);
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
            Some(left) => self.doubts().vague_value(left, &name.text())?,
            None => Some(Why::Undecided),
        };
        let Some(why) = why else {
            let place = Handle::new(file, name);
            let is_undeclared = self.is_undeclared(left.as_ref(), &name.text(), &place)?;
            let undeclared = is_undeclared.then_some(place);
            return Ok(Verdict::undeclared(undeclared.into_iter().collect()));
        };
        if !self.for_everyone() && self.is_foreign(file, of)? {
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
        let property = |part: &Type| self.checker.property(part, &name.text());
        for found in self.checker.each(of, property)? {
            if self.is_it(&found) {
                ours = true;
                others |= of.flags.has(types::UNION) && self.is_shared(&found);
            } else {
                others = true;
                built |= self.is_built(&found);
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
        if self.declarations.is_empty() {
            return Ok(Verdict::Other);
        }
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
        let of = match role {
            Role::Key(object) if is_pattern(object) => {
                // The compiler has no symbol for the keys of `({ total } = cart)`.
                let message = "a pattern without a declaration";
                return match self.is_complete {
                    true => self.searched(file, name),
                    false => Ok(Verdict::Open(Why::Undecided, message)),
                };
            }
            Role::Key(of) | Role::Attribute(of) => self.checker.expected_at(file, of)?,
            Role::Taken(pattern) => self.checker.type_at(file, pattern)?,
            _ => return Ok(Verdict::Other),
        };
        let is_taken = matches!(role, Role::Taken(_));
        let verdict = self.leads(file, name, of.as_ref(), !is_taken)?;
        if verdict != Verdict::Other {
            return Ok(verdict);
        }
        let entry = Handle::new(file, name.parent());
        let mut undeclared = Vec::new();
        if !matches!(role, Role::Attribute(of) if is_of_element(of))
            && self.is_undeclared(of.as_ref(), &text, &entry)?
        {
            undeclared.push(Handle::new(file, name));
        }
        let doubts = self.doubts();
        let (why, message) = match role {
            Role::Attribute(attributes) => (
                doubts.vague_attribute(file, attributes, &text)?,
                "the attributes that this tag takes are not known",
            ),
            Role::Taken(pattern) => (
                doubts.vague_pattern(file, pattern, &text)?,
                "the type that this pattern takes apart is not known",
            ),
            Role::Key(object) => (
                doubts.vague_context(file, object, Some(&text))?,
                "the type that is expected of this object is not known",
            ),
            _ => return Ok(Verdict::Other),
        };
        if let Some(of) = of.filter(|_| is_taken)
            && let Some(symbol) = self.checker.property(&of, &text)?
        {
            match self.by_key(&entry, &symbol, false, way)? {
                Verdict::Other => {}
                Verdict::Undeclared(names) => undeclared.extend(names),
                verdict => return Ok(verdict),
            }
        }
        Ok(why.map_or(Verdict::undeclared(undeclared), |why| {
            Verdict::Open(why, message)
        }))
    }

    /// Is this name one that nobody declares in a type? `[name: string]: Cart` and `unknown` take every name, and
    /// the compiler can have made the type from the object with this very `entry`. Nothing at all takes it, too.
    fn is_undeclared(&self, of: Option<&Type>, name: &str, entry: &Handle) -> Reply<bool> {
        let Some(of) = of.filter(|_| !self.is_complete) else {
            return Ok(!self.is_complete);
        };
        let parts = self.checker.each(of, |part| {
            let is_nothing = part.flags.has(types::UNDEFINED) || part.flags.has(types::NULL);
            Ok(match self.checker.property(part, name)? {
                Some(found) => Some(found.declarations.iter().all(|one| one == entry)),
                None if part.flags.has(types::UNION) => None,
                None => Some(!is_nothing),
            })
        })?;
        Ok(parts.contains(&true))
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
        let mut undeclared = Vec::new();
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
            if let Verdict::Undeclared(names) = verdict {
                undeclared.extend(names);
                verdict = Verdict::Other;
            }
            if verdict == Verdict::Other && inside {
                verdict = self.by_constraint(&file, entry, &name.text())?;
            }
            if verdict != Verdict::Other {
                return Ok(verdict);
            }
        }
        Ok(Verdict::undeclared(undeclared))
    }

    /// `register({ total: 1, run() { this.total } })` with `register<T extends Cart>(cart: T)`: the compiler
    /// makes `T` from the object, so what a key means stands in the constraint of `T`.
    fn by_constraint(&self, file: &File, entry: Node, name: &str) -> Reply<Verdict> {
        let bound = match self.checker.bound(file, entry.parent())? {
            Bound::By(bound) => bound,
            Bound::No => return Ok(Verdict::Other),
            Bound::Unknown => {
                let message = "the function that takes this object is not known";
                return Ok(Verdict::Open(Why::Undecided, message));
            }
        };
        let found = self.checker.property(&bound, name)?;
        if found.is_some_and(|found| self.is_it(&found)) {
            return Ok(Verdict::Use);
        }
        let message = "the type that this function expects is not known";
        let why = unknown(&bound);
        Ok(why.map_or(Verdict::Other, |why| Verdict::Open(why, message)))
    }

    /// A name whose import leads to nothing can mean anything, unless its path cannot lead to the symbol.
    fn by_import(&self, file: &File, name: Node, symbol: Option<&Symbol>) -> Reply<Verdict> {
        if self.around.is_none() {
            return Ok(Verdict::Other);
        }
        let open = Verdict::Open(
            Why::Missing,
            "the import that this name comes from leads nowhere",
        );
        let Some(symbol) = symbol else {
            let is_passed = [Kind::IMPORT_SPECIFIER, Kind::EXPORT_SPECIFIER];
            let is_passed =
                is_passed.contains(&name.parent().kind()) || import_type(name).is_some();
            let comes = is_passed.then(|| self.comes_from_here(file, name));
            return Ok(match comes.flatten() {
                Some(true) => open,
                Some(false) => Verdict::Other,
                None if self.is_known_to_all() && !is_element(name) && !is_label(name) => UNKNOWN,
                None => Verdict::Other,
            });
        };
        // `look` has asked whether it leads somewhere.
        let is_alias = symbol.flags.has(symbols::ALIAS);
        let can_be_it =
            is_alias && self.is_imported(symbol, |file, name| self.comes_from_here(file, name))?;
        Ok(if can_be_it { open } else { Verdict::Other })
    }

    /// Can an import behind this name bring in what counts? `can` says it for one of them.
    fn is_imported(
        &self,
        symbol: &Symbol,
        can: impl Fn(&File, Node) -> Option<bool>,
    ) -> Reply<bool> {
        for handle in &symbol.declarations {
            let file = self.checker.file_by(handle.file())?;
            // Without a path it is something like `import Cart = Shop.Cart`.
            if can(&file, file.tree.node(handle.index())).unwrap_or(true) {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Can the import path of the statement around this name lead to the symbol? Nothing when there is none.
    fn comes_from_here(&self, file: &File, name: Node) -> Option<bool> {
        let Around { graph, own, .. } = self.around?;
        let file = file.path.as_ref()?;
        let path = import_path(name)?;
        let through = &self.names.through;
        // What somebody adds to a package, others can pass on, and packages are the last to be loaded.
        if self.for_everyone() && graph.adds_elsewhere(through) {
            return Some(true);
        }
        // `declare module "*.svg"` says what something elsewhere is.
        let is_here = || !own.is_elsewhere(&path, file) || graph.is_described(&path, file, through);
        Some(graph.means(&path, file, through) && is_here())
    }

    /// Can what an import brings in have the symbol somewhere inside? Also a file that does not pass on a name can
    /// have its module as a value: `import * as cart from "./cart"; export const shop = { cart }`. And nobody knows
    /// what is in a file that is not there, because somebody has moved it or a build makes it.
    fn can_hold_it(&self, file: &File, name: Node) -> Option<bool> {
        let Around { graph, ways, .. } = self.around?;
        let (path, from) = (import_path(name)?, file.path.as_ref()?);
        let is_elsewhere = || {
            let import = Import::new(&self.checker.full(file), &path, ALL);
            self.subject.is_member && !graph.is_meant_here(&path, from)
                || ways.is_elsewhere(&import)
        };
        Some(graph.is_known(&path, from) || !is_elsewhere() || self.comes_from_here(file, name)?)
    }

    /// Does `thing.a.b` come from a package, or from a global name that nobody here declares? Such a thing
    /// has no type of this repository, as nothing here that holds for everyone knows the symbol.
    fn is_foreign(&self, file: &File, thing: Node) -> Reply<bool> {
        let mut first = thing;
        loop {
            first = match first.kind() {
                Kind::PROPERTY_ACCESS_EXPRESSION
                | Kind::PARENTHESIZED_EXPRESSION
                | Kind::NON_NULL_EXPRESSION => first.child(Part::Expression),
                Kind::QUALIFIED_NAME => first.child(Part::Left),
                Kind::IDENTIFIER => break,
                _ => return Ok(false),
            };
        }
        let symbol = self.checker.symbol_at(file, first.end() - 1)?;
        let Some(symbol) = symbol.filter(|symbol| !symbol.is_made_up()) else {
            // `import("kit").Shop.Cart`
            return Ok(self.can_hold_it(file, first) != Some(true));
        };
        if !symbol.flags.has(symbols::ALIAS) {
            return Ok(false);
        }
        let target = self.checker.aliased(&symbol)?;
        if target.is_some_and(|target| !target.declarations.is_empty()) {
            return Ok(false);
        }
        let can_hold_it = |file: &File, name: Node| self.can_hold_it(file, name);
        Ok(self.around.is_none() || !self.is_imported(&symbol, can_hold_it)?)
    }
}

const SHARED: Verdict = Verdict::Open(Why::Undecided, "only one of several possible types has it");

const UNKNOWN: Verdict = Verdict::Open(Why::Missing, "nothing that is loaded declares this name");

const BUILT: Verdict = Verdict::Open(
    Why::Undecided,
    "it leads to a built file, and nothing says from what that was made",
);

fn is_key(declaration: &Handle) -> bool {
    KEYS.contains(&declaration.kind())
}

/// The `declare module "kit"` around a node with which a module adds something to another one. In a script it says all
/// that there is.
fn added_to<'t>(file: &'t File, node: Node<'t>) -> Option<Node<'t>> {
    let is_addition =
        |at: &Node| at.kind() == Kind::MODULE_DECLARATION && at.child(Part::Name).is_quoted();
    let module = node.above().find(is_addition);
    module.filter(|_| file.tree.is_module())
}

/// Does the declaration at this place add to a module that is not loaded? If it were, the compiler would have put
/// both together.
fn is_lost(checker: Checker, file: &File, begin: u32) -> Reply<bool> {
    let Some(module) = added_to(file, file.tree.around(begin)) else {
        return Ok(false);
    };
    let symbol = checker.symbol_at(file, module.child(Part::Name).end() - 1)?;
    let declarations = symbol.map_or(Vec::new(), |symbol| symbol.declarations);
    Ok(declarations.iter().all(|one| one.file() == file.key))
}

/// Is it the name of a loop, as in `continue outer`?
fn is_label(name: Node) -> bool {
    let owners = [
        Kind::LABELED_STATEMENT,
        Kind::BREAK_STATEMENT,
        Kind::CONTINUE_STATEMENT,
    ];
    owners.contains(&name.parent().kind()) && name.parent().child(Part::Label) == name
}
