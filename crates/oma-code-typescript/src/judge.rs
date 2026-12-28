//! Does a place with the name of the symbol mean it?
//!
//! For most places the compiler says at once what they mean. The others are keys: what `total` means in
//! `cart.total` depends on the type of `cart`, and in `{ total: 1 }` on where the object goes. The compiler
//! says these types, too. Nothing here repeats a rule of its type system, and when it does not know a type,
//! the place stays open. Then more has to be loaded, or the answer names the place.

use std::cell::{OnceCell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::mem;
use std::ops::Range;
use std::rc::Rc;

use oma_code_core::{ProjectPath, Refusal, UseKind, Why};
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};

use crate::definition::made::{Unseen, Unseens};
use crate::disk::is_declaration;
use crate::doubt::{Doubts, is_element, is_function, is_of_element, unknown};
use crate::filled::Filled;
use crate::graph::{Graph, is_script};
use crate::inferred::is_beside;
use crate::kin::{Kin, can_override, declared_by, home};
use crate::names::{Names, Reach};
use crate::own::is_output;
use crate::pinned::{Kind, Part, symbols, types};
use crate::program::{Checker, File, Handle, NoAnswer, Reply, Symbol, Type};
use crate::property::{Bound, Proposed, UNSAID};
use crate::references::Around;
use crate::role::{
    Role, bare_key, import_path, import_type, is_component, is_pattern, module_path, stands_for,
    taken_by,
};
use crate::statements::ALL;
use crate::subject::{Subject, given_by, passed_module};
use crate::tree::Node;
use crate::walk::Walk;
use crate::ways::Import;

mod chosen;
mod loaded;
mod page;
mod quoted;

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
    /// It names the symbol although nobody gets it there, see `judge/quoted.rs`.
    Named(UseKind),
    /// It certainly does not.
    Other,
    /// Nobody declares it: the compiler expects nothing of the objects with these keys, or a type takes every
    /// name. Something that is missing there can still do it, and the compiler does not say so, see
    /// [`Judge::doubt`].
    Undeclared(Vec<Handle>),
    /// The same with keys, and without any it is another one. But it counts only when nothing at all is missing there:
    /// the compiler does not say what it lacks, see [`Unseen::Unsaid`].
    Unsaid(Vec<Handle>),
    /// What is loaded does not say it.
    Open(Why, &'static str),
    /// Nobody can say it, and nothing that is missing would help.
    Undecided(&'static str),
    /// The compiler fails at this place, and says why.
    Failed(String),
    /// It is the declaration that somebody asks about.
    Itself(Itself),
}

/// A member and what it overrides.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Itself {
    /// Its declarations, and those in the repository that it overrides or implements.
    pub above: Vec<Handle>,
    /// One of these stands in a built file, and nothing says from what that was made.
    pub is_built: bool,
}

impl Verdict {
    /// Can more say something else?
    pub fn is_open(&self) -> bool {
        matches!(self, Self::Unsaid(_) | Self::Open(..) | Self::Failed(_))
    }

    /// The keys of objects that say what the place means, as long as nobody declares it.
    pub fn keys(&self) -> &[Handle] {
        match self {
            Self::Undeclared(keys) | Self::Unsaid(keys) => keys,
            _ => &[],
        }
    }

    /// Decides what is [`Unsaid`](Self::Unsaid).
    pub fn unless_missing(&mut self, is_missing: bool) {
        if let Self::Unsaid(keys) = self {
            *self = match is_missing {
                true => Self::Open(Why::Missing, UNSEEN),
                false => Self::undeclared(mem::take(keys)),
            };
        }
    }

    fn unsaid(self, is_unsaid: bool) -> Self {
        match self {
            Self::Other if is_unsaid => Self::Unsaid(Vec::new()),
            Self::Undeclared(keys) if is_unsaid => Self::Unsaid(keys),
            verdict => verdict,
        }
    }

    /// Nobody sees from which type a name is taken.
    fn unseen(unseen: Unseen) -> Self {
        match unseen {
            Unseen::Unsaid => Self::Unsaid(Vec::new()),
            Unseen::Beyond => Self::Undecided(UNSAID),
            Unseen::Any => Self::Open(Why::Untyped, UNSEEN),
            Unseen::Unknown(why) => Self::Open(why, UNSEEN),
        }
    }

    fn undeclared(names: Vec<Handle>) -> Self {
        match names.is_empty() {
            true => Self::Other,
            false => Self::Undeclared(names),
        }
    }
}

/// Is it certain what a place is, whatever a config says that nobody can read? See [`Judge::unsettled`].
enum Settled {
    Yes,
    No,
    /// What stands behind this member says it.
    Behind(Handle),
    /// Only when nobody says what the object around this key should be.
    Free(Handle),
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
    /// Where a build puts what it makes of the package that the symbol belongs to, once somebody has asked for it.
    built: OnceCell<Vec<String>>,
    /// The folders of all packages of which a build can make something with a copy of the symbol.
    copying: OnceCell<HashSet<String>>,
    /// None when the project does not have the file with the symbol, see [`Names::apart`]. Nothing there can
    /// mean it.
    declarations: HashSet<Handle>,
    /// It adds something to a package that is not loaded.
    is_lost: bool,
    /// It is an import itself: `const { total } = require("./cart")`.
    is_import: bool,
    found: OnceCell<HashSet<Handle>>,
    unseens: Unseens,
    /// What the members with its name override, once somebody has asked for it.
    overridden: RefCell<HashMap<Handle, Rc<[Handle]>>>,
}

/// The names of members at these places; nothing for a name that means the same whatever types there are. `graph`: see
/// [`member`].
///
/// # Errors
/// The question is over.
pub fn members(
    checker: Checker,
    places: &Places,
    graph: Option<&Graph>,
) -> Result<Vec<Option<Handle>>, Refusal> {
    let mut members = Vec::new();
    for (file, places) in places {
        let file = checker.find(|| checker.file(file))?;
        members.extend(places.iter().map(|place| {
            let file = file.as_ref().ok()?;
            Some(Handle::new(file, member(file, place, graph)?))
        }));
    }
    Ok(members)
}

/// The same for one place. `graph`: it counts what overrides the symbol. For `total` in
/// `class Row implements Cart { total = 1 }` the type behind `implements` says that.
pub fn member<'f>(file: &'f File, place: &Range<u32>, graph: Option<&Graph>) -> Option<Node<'f>> {
    let name = file.tree.name_at(place.end);
    let is_member = match Role::of(name) {
        _ if name.is_missing() => false,
        Role::Name => graph.is_some_and(|graph| can_override(declared_by(name), graph)),
        Role::Value => {
            // The chosen signature can bind a quoted key. Follow the callee to its declaration first.
            let (call, _) = key_argument(file, name)?;
            let called = call.child(Part::Expression);
            return match called.kind() {
                Kind::PROPERTY_ACCESS_EXPRESSION => Some(called.child(Part::Name)),
                Kind::IDENTIFIER => Some(called),
                _ => None,
            };
        }
        _ => true,
    };
    is_member.then_some(name)
}

/// A string literal can supply a key directly, as one branch of a choice or in a list.
fn key_argument<'t>(file: &File, text: Node<'t>) -> Option<(Node<'t>, usize)> {
    if !text.is_quoted()
        || file.path.as_ref().is_some_and(crate::graph::is_mixed)
        || crate::role::is_import_path(text)
    {
        return None;
    }
    let mut value = text;
    while matches!(
        value.parent().kind(),
        Kind::ARRAY_LITERAL_EXPRESSION
            | Kind::CONDITIONAL_EXPRESSION
            | Kind::PARENTHESIZED_EXPRESSION
    ) {
        if value.parent().kind() == Kind::CONDITIONAL_EXPRESSION
            && value.parent().children().next() == Some(value)
        {
            return None;
        }
        value = value.parent();
    }
    let call = value.parent();
    if !matches!(call.kind(), Kind::CALL_EXPRESSION | Kind::NEW_EXPRESSION) {
        return None;
    }
    let index = call
        .child(Part::Arguments)
        .children()
        .position(|one| one == value)?;
    Some((call, index))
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
                return Ok(Some((HashSet::default(), false, false)));
            }
            let file = checker.file(&subject.file)?;
            let is_lost = subject.adds && is_lost(checker, &file, subject.begin)?;
            let Some(symbol) = checker.symbol_at(&file, subject.begin)? else {
                return Ok(None);
            };
            let given = given_by(&file.tree, subject).into_iter();
            let given = given.map(|one| Handle::new(&file, one));
            // `export = class Cart {}` leads on to the class as well, but it is no import.
            let is_variable = |one: &Handle| {
                [Kind::BINDING_ELEMENT, Kind::VARIABLE_DECLARATION].contains(&one.kind())
            };
            let is_import =
                symbol.flags.has(symbols::ALIAS) && symbol.declarations.iter().any(is_variable);
            let declarations = symbol.declarations.into_iter().chain(given).collect();
            Ok(Some((declarations, is_lost, is_import)))
        };
        let known = checker.decide(&[subject], look)?.pop();
        let Some(Ok(Some((declarations, is_lost, is_import)))) = known else {
            return Ok(None);
        };
        Ok(Some(Self {
            checker,
            subject,
            names,
            around,
            is_complete,
            built: OnceCell::new(),
            copying: OnceCell::new(),
            declarations,
            is_lost,
            is_import,
            found: OnceCell::new(),
            unseens: Unseens::default(),
            overridden: RefCell::default(),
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
            let verdict = self.look(file, *end, symbol.as_ref())?;
            self.in_page(file, *end, verdict)
        })?;
        let verdicts = verdicts.into_iter();
        let verdicts = verdicts.map(|verdict| verdict.unwrap_or_else(Verdict::Failed));
        Ok(verdicts.collect())
    }

    /// The files with an import by which one of these places can be the symbol after all: only a config that nobody can
    /// read says where that leads, see [`Graph::is_hidden`](crate::graph::Graph::is_hidden).
    ///
    /// It counts only where it stands behind a place, in the same file or in another one. For a member that is the same
    /// question as with a file that is not loaded: the walk goes through everything that can decide what the member
    /// means. For a variable or an import the compiler says where it comes from. Such a config also hides that the
    /// project has more files. But these only add declarations, and that counts for what holds for everyone, see
    /// [`Names::gaps`].
    ///
    /// `walk`: one that has already gone from the members here.
    ///
    /// # Errors
    /// The question is over.
    pub fn unsettled(
        &self,
        places: &Places,
        verdicts: &[Verdict],
        walk: Option<&Walk>,
    ) -> Result<BTreeSet<ProjectPath>, Refusal> {
        let mut left = BTreeSet::new();
        let Some(Around { graph, ways, .. }) = self.around else {
            return Ok(left);
        };
        let hiding = &self.names.hiding;
        let (mut asked, mut all) = (Vec::new(), verdicts.iter());
        for (file, places) in places {
            let is_near = self.names.behind_hidden.contains(file);
            let can_count = is_near || self.names.gaps.contains_key(file);
            for (place, verdict) in places.iter().zip(all.by_ref()) {
                let is_no_use = matches!(
                    verdict,
                    Verdict::Other | Verdict::Undeclared(_) | Verdict::Itself(_)
                );
                if can_count && is_no_use {
                    asked.push((file, place.end, verdict));
                }
            }
        }
        if asked.is_empty() {
            return Ok(left);
        }
        let look = |(file, end, verdict): &(&ProjectPath, u32, &Verdict)| {
            self.is_settled(file, *end, verdict)
        };
        let settled = self.checker.decide(&asked, look)?;
        let (mut members, mut keys) = (Vec::new(), Vec::new());
        for ((file, ..), settled) in asked.into_iter().zip(settled) {
            match settled {
                Ok(Settled::Yes) => {}
                Ok(Settled::No) => {
                    left.insert(file.clone());
                }
                Ok(Settled::Behind(member)) if self.names.behind_hidden.contains(file) => {
                    members.push(member);
                }
                Ok(Settled::Behind(_)) => {}
                Ok(Settled::Free(key)) => keys.push((file, key)),
                Err(_) => {
                    left.insert(file.clone());
                    left.extend(hiding.iter().cloned());
                }
            }
        }
        if members.is_empty() && keys.is_empty() {
            return Ok(left);
        }
        let new;
        let walk = match walk {
            Some(walk) => walk,
            None => {
                let mut walk = Walk::new(ways).with_kin(self.names.kin.clone());
                let keys = keys.iter().map(|(_, key)| key.clone());
                let all: Vec<_> = members.iter().cloned().chain(keys).collect();
                walk.go(self.checker, &all)?;
                new = walk;
                &new
            }
        };
        let bound = keys.iter().filter(|(_, key)| !walk.behind(key).is_free);
        left.extend(bound.map(|(file, _)| (*file).clone()));
        let behind = walk.behind_all(&members);
        if behind.is_beyond() {
            left.extend(hiding.iter().cloned());
            return Ok(left);
        }
        for import in behind.imports() {
            let importer = ways.inside(&import.file);
            let importer = importer.filter(|importer| hiding.contains(importer));
            left.extend(importer.filter(|importer| graph.is_hidden(&import.path, importer)));
        }
        // To the compiler nothing is missing either where a file has
        // `declare module "$lib/cart" { interface Cart {} }`,
        let adding = walk
            .declares_itself()
            .flat_map(|name| graph.adding_to(name));
        let adding = adding.filter(|file| hiding.contains(file) && graph.adds_blindly(file));
        left.extend(adding.cloned());
        // nor where `declare module "$kit/*"` stands in for one.
        let stood_in = graph.stood_in();
        if !stood_in.is_empty() {
            let files = behind.files().filter_map(|file| self.checker.path(file));
            let files = files.filter(|file| hiding.contains(file) && stood_in.contains(file));
            left.extend(files.cloned());
        }
        Ok(left)
    }

    /// Is it certain what a place is that does not mean the symbol?
    fn is_settled(&self, path: &ProjectPath, end: u32, verdict: &Verdict) -> Reply<Settled> {
        let file = self.checker.file(path)?;
        let name = file.tree.name_at(end);
        let role = Role::of(name);
        if name.is_missing() || is_label(name) || role == Role::Value {
            return Ok(Settled::Yes);
        }
        let has_gap = self.names.gaps.contains_key(path);
        if (has_gap || self.names.hiding.contains(path)) && self.is_in_hidden(&file, name) {
            return Ok(Settled::No);
        }
        if role == Role::Name {
            let graph = self.around.map(|around| around.graph);
            let graph = graph.filter(|_| self.names.kin.is_some());
            if graph.is_some_and(|graph| can_override(declared_by(name), graph)) {
                return Ok(Settled::Behind(Handle::new(&file, name)));
            }
            let symbol = || self.checker.symbol_at(&file, end - 1);
            let is_certain = !has_gap || self.is_certain(&file, name, symbol()?)?;
            return Ok(if is_certain {
                Settled::Yes
            } else {
                Settled::No
            });
        }
        let entry = name.parent();
        if has_gap && !self.subject.is_member && entry.kind() == Kind::SHORTHAND_PROPERTY_ASSIGNMENT
        {
            // `{ total }` is a variable, too.
            let value = self.checker.shorthand_value(&file, entry)?;
            if !self.is_certain(&file, name, value)? {
                return Ok(Settled::No);
            }
        }
        let text = name.text();
        if !self.subject.is_member && !self.names.is_property(&text, Some(path)) {
            return Ok(Settled::Yes);
        }
        let place = Handle::new(&file, name);
        // With more files there can be more that holds for everyone.
        let can_grow = has_gap && self.names.for_everyone;
        let can_be_joined = can_grow
            && match role {
                Role::Key(_) | Role::Attribute(_) => {
                    let is_undeclared = matches!(verdict, Verdict::Undeclared(_));
                    if is_undeclared || self.speaks_for_everyone() {
                        return Ok(Settled::Free(place));
                    }
                    false
                }
                Role::Taken(of) | Role::Told(of) => {
                    let type_ = self.checker.type_at(&file, of)?;
                    let property = type_.map(|type_| self.checker.property(&type_, &text));
                    let value = match role {
                        Role::Taken(pattern) => taken_apart(pattern),
                        _ => of,
                    };
                    !self.is_declared(property.transpose()?.flatten())?
                        && !self.is_foreign(&file, value, &text)?
                }
                Role::Property(of) | Role::Indexed(of) => {
                    let property = self.checker.symbol_at(&file, end - 1)?;
                    !self.is_declared(property)? && !self.is_foreign(&file, of, &text)?
                }
                Role::Name | Role::Value => false,
            };
        Ok(match can_be_joined {
            true => Settled::No,
            false => Settled::Behind(place),
        })
    }

    /// `declare module "$lib/cart" { interface Cart { total: number } }`: all that stands in there is a part of that
    /// module, and only the config says which one it is.
    fn is_in_hidden(&self, file: &File, name: Node) -> bool {
        let module = added_to(file, name)
            .zip(file.path.as_ref())
            .zip(self.around);
        module.is_some_and(|((module, path), Around { graph, .. })| {
            graph.is_hidden(&module.child(Part::Name).text(), path)
        })
    }

    /// The same for a variable, or for what an import takes from its module. `symbol` is what the compiler knows of it.
    fn is_certain(&self, file: &File, name: Node, symbol: Option<Symbol>) -> Reply<bool> {
        let comes_from_here = |file: &File, name: Node| self.comes_from_here(file, name);
        let can_be_brought = match &symbol {
            Some(symbol) if symbol.flags.has(symbols::ALIAS) => {
                self.is_imported(symbol, comes_from_here)?
            }
            _ if is_passed(name) => comes_from_here(file, name).unwrap_or(true),
            // Without an import it could only be something that holds for everyone.
            _ => self.names.for_everyone,
        };
        Ok(!can_be_brought || self.is_declared(symbol)?)
    }

    /// Does the file of the symbol say something for files that do not import it?
    fn speaks_for_everyone(&self) -> bool {
        let file = &self.subject.file;
        self.around
            .is_some_and(|around| around.graph.speaks_for_everyone(file))
    }

    /// Is there a declaration behind this symbol that holds whatever else a project has?
    fn is_declared(&self, symbol: Option<Symbol>) -> Reply<bool> {
        let mut symbol = symbol.filter(|symbol| !symbol.is_made_up());
        if let Some(import) = symbol.take_if(|symbol| symbol.flags.has(symbols::ALIAS)) {
            symbol = self.checker.aliased(&import)?;
        }
        let declarations = symbol.map_or(Vec::new(), |symbol| symbol.declarations);
        for one in &declarations {
            let file = self.checker.file_by(one.file())?;
            let module = file.node(one).named_module();
            // `declare module "$lib/*"` counts only as long as nobody finds a file for the path.
            if module.is_some_and(|module| module.child(Part::Name).text().contains('*'))
                || self.speaks_for_everyone() && self.can_be_joined_by(one)?
            {
                return Ok(false);
            }
        }
        Ok(!declarations.is_empty())
    }

    /// Can the symbol be a part of the same thing as this declaration, as with `interface Theme {}` in two files that
    /// speak for everyone? What a module has it shares with nobody but those who add to it with
    /// `declare module "./cart"`.
    fn can_be_joined_by(&self, declaration: &Handle) -> Reply<bool> {
        for one in &self.declarations {
            let file = self.checker.file_by(one.file())?;
            if file.node(one).named_module().is_some() {
                return Ok(true);
            }
        }
        let path = self.checker.path(declaration.file());
        let is_module =
            |around: Around| path.is_some_and(|path| !around.graph.speaks_for_everyone(path));
        Ok(!self.around.is_some_and(is_module))
    }

    fn look(&self, file: &ProjectPath, end: u32, symbol: Option<&Symbol>) -> Reply<Verdict> {
        if self.names.kin.is_some() && *file == self.subject.file && end == self.subject.end {
            return Ok(Verdict::Itself(self.asked()?));
        }
        let mut loads = self.names.loads.get(file).into_iter().flatten();
        if let Some(load) = loads.find(|load| load.path.end == end) {
            return self.loaded(&*self.checker.file(file)?, load);
        }
        if self.around.is_none() && self.subject.reach == Reach::Private {
            let own = self.checker.file(file)?;
            let name = own.tree.name_at(end);
            return match name.is_missing() {
                true => Ok(Verdict::Other),
                false => self.alone(&own, name, || self.decided(file, end, symbol)),
            };
        }
        let verdict = self.decided(file, end, symbol)?;
        self.chosen(file, end, verdict)
    }

    fn decided(&self, file: &ProjectPath, end: u32, symbol: Option<&Symbol>) -> Reply<Verdict> {
        let own = self.checker.file(file)?;
        let name = own.tree.name_at(end);
        if name.is_missing() {
            // A comment, a text, or a word of the language. For one in a comment the compiler says what the code around it
            // means: in front of `.total` that is the total.
            return Ok(Verdict::Other);
        }
        let symbol = symbol.filter(|symbol| !symbol.is_made_up());
        if (symbol.is_none() || !self.is_complete) && self.can_be_element(file, end)? {
            let message = "it is not known which elements a tag can name here";
            return Ok(Verdict::Open(Why::Missing, message));
        }
        if let Some(symbol) = symbol
            && self.is_it(symbol)?
        {
            return match self.is_only_above(file, end, symbol)? {
                true => Ok(Verdict::Other),
                false => self.unless_shared(symbol),
            };
        }
        if self.is_lost && self.can_be_joined(file, end, symbol)? {
            let message = "several files add something to a package here, and that is not loaded";
            return Ok(Verdict::Open(Why::Missing, message));
        }
        if let Some(symbol) = symbol {
            if symbol.flags.has(symbols::ALIAS) {
                if let Some(target) = self.behind(symbol)? {
                    return self.meant(&target, &mut Vec::new());
                }
            } else if self.is_built(symbol)? {
                return Ok(BUILT);
            } else if let Some(verdict) = self.by_type(symbol, &mut Vec::new())? {
                // Where it is declared it only gets the name.
                let declared = Handle::new(&own, name.parent());
                return Ok(match symbol.declarations.contains(&declared) {
                    true => Verdict::Other,
                    false => verdict,
                });
            } else if !symbol.is_combined()
                && !symbol.declarations.iter().any(is_key)
                && !self.can_be_supplied(Some(file), Some(symbol))
            {
                return Ok(Verdict::Other);
            }
        }
        let verdict = self.follow(&own, name, symbol)?;
        Ok(
            match verdict != Verdict::Use && self.is_mocked(&own, name) {
                true => Verdict::Named(UseKind::Mock),
                false => verdict,
            },
        )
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
            if added_to(&file, file.node(one)).is_none() {
                return Ok(false);
            }
        }
        Ok(!declarations.is_empty())
    }

    /// Has this symbol a declaration of ours, or one that belongs to it?
    pub(crate) fn is_it(&self, symbol: &Symbol) -> Reply<bool> {
        for one in &symbol.declarations {
            if self.belongs(one)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Is this declaration ours, or one that it overrides, or one that overrides it?
    fn belongs(&self, declaration: &Handle) -> Reply<bool> {
        if self.declarations.contains(declaration) {
            return Ok(true);
        }
        let Some(kin) = &self.names.kin else {
            return Ok(false);
        };
        if kin.above.contains(declaration) {
            return Ok(true);
        }
        let upper = self.overridden(declaration)?;
        Ok(upper.iter().any(|one| self.declarations.contains(one)))
    }

    /// The members that this one overrides. Nothing where none of them can be ours.
    fn overridden(&self, declaration: &Handle) -> Reply<Rc<[Handle]>> {
        if let Some(known) = self.overridden.borrow().get(declaration) {
            return Ok(known.clone());
        }
        let file = self.checker.file_by(declaration.file())?;
        let type_ = home(file.node(declaration));
        let can_be_made = |kin: &Rc<Kin>| self.checker.can_be_made(&file, type_, kin);
        let found = match !type_.is_missing() && self.names.kin.as_ref().is_some_and(can_be_made) {
            true => self.checker.overridden(declaration, &self.subject.name)?,
            false => Vec::new(),
        };
        let found: Rc<[_]> = found.into();
        let mut known = self.overridden.borrow_mut();
        known.insert(declaration.clone(), found.clone());
        Ok(found)
    }

    /// What is there to say about the declaration itself?
    fn asked(&self) -> Reply<Itself> {
        let mut above: Vec<_> = self.declarations.iter().cloned().collect();
        let mut is_built = false;
        let graph = self.around.map(|around| around.graph);
        for one in &self.declarations {
            for upper in &*self.overridden(one)? {
                let file = upper.file();
                let is_made = self.checker.is_made(file);
                is_built |= is_made && graph.is_some_and(|graph| graph.is_product_of(file, None));
                let is_ours = is_made || self.checker.path(file).is_some();
                if is_ours && !above.contains(upper) {
                    above.push(upper.clone());
                }
            }
        }
        Ok(Itself { above, is_built })
    }

    /// `super.total()` means just what it says: the one above, and never one that overrides that.
    fn is_only_above(&self, file: &ProjectPath, end: u32, symbol: &Symbol) -> Reply<bool> {
        let above = self.names.kin.as_ref().map(|kin| &kin.above);
        let is_above = |one: &Handle| {
            let is_known = above.is_some_and(|above| above.contains(one));
            is_known && !self.declarations.contains(one)
        };
        if !symbol.declarations.iter().all(is_above) {
            return Ok(false);
        }
        let file = self.checker.file(file)?;
        Ok(match Role::of(file.tree.name_at(end)) {
            Role::Property(of) => of.kind() == Kind::SUPER_KEYWORD,
            _ => false,
        })
    }

    /// Does it stand in a built file? The symbol can be what that was made from. A build makes scripts and declarations.
    /// All other files that Git ignores are source, too: a program has written them, but not from ours.
    fn is_built(&self, symbol: &Symbol) -> Reply<bool> {
        let is_product = |file: &str| is_script(file) || is_declaration(file);
        let is_built = |file: &str| {
            is_product(file) && self.checker.is_made(file) && self.can_be_made_from_it(file)
        };
        for one in &symbol.declarations {
            if is_built(one.file()) {
                return Ok(true);
            }
            // It can override what was made from the symbol.
            let has_kin = self.names.kin.is_some() && !self.declarations.is_empty();
            if has_kin && self.overridden(one)?.iter().any(|one| is_built(one.file())) {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Can a build have put a copy of the symbol into this file? Bundlers copy what they take from other packages, too.
    fn can_be_made_from_it(&self, file: &str) -> bool {
        let Some(Around { graph, .. }) = self.around else {
            return false;
        };
        let built = self.built.get_or_init(|| {
            let built = graph.outputs(&self.subject.file).into_iter();
            built.map(|at| self.checker.key(&at)).collect()
        });
        let copying = self.copying.get_or_init(|| match self.subject.is_member {
            true => {
                // When the question is over, somebody else says so.
                let reach = graph.reach([self.subject.file.clone()]);
                graph.homes(&reach.unwrap_or_default())
            }
            false => graph.homes(self.names.through.files()),
        });
        is_output(file, built) || graph.is_product_of(file, Some(copying))
    }

    fn is_shared(&self, symbol: &Symbol) -> Reply<bool> {
        for one in &symbol.declarations {
            if !self.belongs(one)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// `pet.name` with a `Cat | Dog` in front is the member of both. As long as something is missing, one of
    /// them can be there by mistake.
    fn unless_shared(&self, symbol: &Symbol) -> Reply<Verdict> {
        let can_be_other = self.subject.is_member && !self.is_complete;
        Ok(match can_be_other && self.is_shared(symbol)? {
            true => SHARED,
            false => Verdict::Use,
        })
    }

    /// What the symbol of a name means. An import means what it leads to, and a key of `module.exports = { close }` means
    /// its value, in this module and in all others behind it: `const { close } = require("./shop")` and
    /// `module.exports = { close }` once more. `way`: the declarations from which it has already gone on.
    fn meant(&self, symbol: &Symbol, way: &mut Vec<Handle>) -> Reply<Verdict> {
        if self.is_it(symbol)? {
            return self.unless_shared(symbol);
        }
        if symbol.flags.has(symbols::ALIAS) {
            if symbol.declarations.iter().any(|one| way.contains(one)) {
                return Ok(Verdict::Other);
            }
            way.extend_from_slice(&symbol.declarations);
            return match self.behind(symbol)? {
                Some(target) => self.meant(&target, way),
                None => Ok(self.unresolved(symbol)?.unwrap_or(Verdict::Other)),
            };
        }
        if let Some(verdict) = self.by_type(symbol, way)? {
            return Ok(verdict);
        }
        for one in &symbol.declarations {
            if is_key(one) && !way.contains(one) {
                way.push(one.clone());
                let file = self.checker.file_by(one.file())?;
                let verdict = self.value_of(&file, file.node(one), way)?;
                if verdict != Verdict::Other {
                    return Ok(verdict);
                }
            }
            if self.is_passed_on(one)? {
                return Ok(Verdict::Use);
            }
        }
        Ok(if self.is_built(symbol)? {
            BUILT
        } else {
            Verdict::Other
        })
    }

    /// What an import leads to, if that is known. The compiler goes to the last one at once, but who asks for an import
    /// itself wants to know whether it is on the way: `exports.total = total` hands on `const { total } = require("./cart")`.
    fn behind(&self, import: &Symbol) -> Reply<Option<Symbol>> {
        // The `default` that `await import("./cart")` gets for `export = cart` is declared nowhere, and the compiler
        // knows only the end of it.
        let target = match self.is_import && !import.declarations.is_empty() {
            true => self.checker.next(import)?,
            false => self.checker.aliased(import)?,
        };
        Ok(target.filter(|target| !target.declarations.is_empty()))
    }

    /// `module.exports = require("./cart")`, where that is the symbol itself. This module is the same as the other one, but
    /// the compiler sees a new value in it.
    fn is_passed_on(&self, declaration: &Handle) -> Reply<bool> {
        let path = self.checker.path(declaration.file());
        let Some(loads) = path.and_then(|path| self.names.loads.get(path)) else {
            return Ok(false);
        };
        let file = self.checker.file_by(declaration.file())?;
        let Some(path) = passed_module(file.node(declaration)) else {
            return Ok(false);
        };
        let mut loads = loads.iter().filter(|load| load.is_itself);
        Ok(loads.any(|load| load.path.start == path.word().start))
    }

    /// What a key of `module.exports = { close, shut: close }` stands for.
    fn value_of(&self, file: &File, entry: Node, way: &mut Vec<Handle>) -> Reply<Verdict> {
        match self.checker.exported_by(file, entry)? {
            Some(value) => self.meant(&value, way),
            None => Ok(Verdict::Other),
        }
    }

    /// `declare global { const total: typeof import("./cart")["total"] }`: so a tool like Nuxt says which names it
    /// brings into every file without an import. Such a name means what its type names. Nothing for all others.
    fn by_type(&self, symbol: &Symbol, way: &mut Vec<Handle>) -> Reply<Option<Verdict>> {
        let through = self.names.through.files();
        let mut found = None;
        for one in &symbol.declarations {
            let Some(path) = self.checker.path(one.file()) else {
                continue;
            };
            if !through.contains(path) || way.contains(one) {
                continue;
            }
            let home = self.checker.file_by(one.file())?;
            let declared = home.node(one);
            let Some(name) = stands_for(declared, is_declaration(one.file())) else {
                continue;
            };
            way.push(one.clone());
            let meant = self.checker.symbol_at(&home, name.word().start)?;
            if let Some(meant) = &meant
                && self.meant(meant, way)? == Verdict::Use
            {
                return Ok(Some(Verdict::Use));
            }
            match self.follow(&home, name, meant.as_ref())? {
                Verdict::Use => return Ok(Some(Verdict::Use)),
                Verdict::Other => {}
                verdict => {
                    if found.is_none() || matches!(found, Some(Verdict::Undeclared(_))) {
                        found = Some(verdict);
                    }
                }
            }
        }
        Ok(found)
    }

    /// Can a tool bring the symbol in where the compiler knows this one? It brings in what nothing declares, and its
    /// names count more than those of the library.
    fn can_be_supplied(&self, file: Option<&ProjectPath>, symbol: Option<&Symbol>) -> bool {
        let is_built_in = |symbol: &Symbol| {
            let mut declarations = symbol.declarations.iter();
            declarations.all(|one| self.checker.is_built_in(one.file()))
        };
        !self.subject.is_member
            && file.is_some_and(|file| self.names.supplied.contains(file))
            && symbol.is_none_or(is_built_in)
    }

    /// Looks at a place whose symbol does not say it.
    fn follow(&self, file: &File, name: Node, symbol: Option<&Symbol>) -> Reply<Verdict> {
        let role = Role::of(name);
        let entry = name.parent();
        let is_short =
            matches!(role, Role::Key(_)) && entry.kind() == Kind::SHORTHAND_PROPERTY_ASSIGNMENT;
        if !is_short {
            return self.by_role(file, name, role, symbol);
        }
        // `{ total }` is a key and a variable, and the variable means what it means everywhere else.
        let is_declared = |value: &Symbol| !self.can_be_supplied(file.path.as_ref(), Some(value));
        let value = self.checker.shorthand_value(file, entry)?;
        let value = match value.filter(is_declared) {
            Some(value) => self.meant(&value, &mut Vec::new())?,
            None if self.subject.is_member => Verdict::Other,
            None => self.by_import(file, name, None)?,
        };
        if value == Verdict::Use {
            return Ok(value);
        }
        // What the key says for sure counts more than a doubt about the variable.
        match self.by_role(file, name, role, symbol)? {
            verdict if value == Verdict::Other || verdict == Verdict::Use => Ok(verdict),
            _ => Ok(value),
        }
    }

    /// What a place means by what it is to the things around it.
    fn by_role(
        &self,
        file: &File,
        name: Node,
        role: Role,
        symbol: Option<&Symbol>,
    ) -> Reply<Verdict> {
        // `const { total } = await import("./cart")` names it like an import does.
        let is_taken = matches!(role, Role::Taken(_) | Role::Property(_))
            && self.comes_from_here(file, name) == Some(true);
        let is_behind = |path: &ProjectPath| self.names.behind_lost.contains(path);
        let can_be_property = self.subject.is_member
            || self.names.is_property(&name.text(), file.path.as_ref())
            || is_taken
            || file.path.as_ref().is_some_and(is_behind);
        match role {
            Role::Value if is_component(name) && self.can_be_supplied(file.path.as_ref(), None) => {
                self.missed(file, name, BROUGHT)
            }
            Role::Value if self.subject.is_member && name.is_quoted() => {
                self.by_key_argument(file, name)
            }
            Role::Value => Ok(Verdict::Other),
            Role::Told(of) if can_be_property => self.by_text(file, name, of),
            Role::Name if self.subject.is_member => Ok(Verdict::Other),
            Role::Name => self.by_import(file, name, symbol),
            _ if !can_be_property => Ok(Verdict::Other),
            Role::Property(of) | Role::Indexed(of) => self.property(file, name, of, symbol),
            _ => self.key(file, name, role, &mut Vec::new()),
        }
    }

    /// A quoted argument names a member only when the selected signature takes its key.
    /// A union of literal strings can have the same spelling without ever referring to the type.
    fn by_key_argument(&self, file: &File, text: Node) -> Reply<Verdict> {
        let Some((call, index)) = key_argument(file, text) else {
            return Ok(Verdict::Other);
        };
        let Some(form) = self.checker.called_at(file, call)? else {
            return Ok(Verdict::Other);
        };
        let written = self.checker.written_parameters(&form)?;
        let Some(at) = written
            .get(index)
            .or(written.last())
            .and_then(|param| param.declarations.first())
        else {
            return Ok(Verdict::Other);
        };
        let home = self.checker.file_by(at.file())?;
        let parameter = home.node(at);
        if index >= written.len() && parameter.child(Part::DotDotDotToken).is_missing() {
            return Ok(Verdict::Other);
        }
        let Some(of) = self.source_of_keys(&home, parameter.child(Part::Type), 5)? else {
            return Ok(Verdict::Other);
        };
        // A key of an imported type can be inherited. Follow the name of that type before ruling the text out.
        if !self.is_complete && crate::doubt::is_missing(&of) {
            let names = parameter
                .child(Part::Type)
                .below()
                .filter(|one| one.is_word() && one.parent().kind() == Kind::TYPE_REFERENCE);
            return Ok(Verdict::undeclared(
                names.map(|one| Handle::new(&home, one)).collect(),
            ));
        }
        let of = if of.flags.has(types::TYPE_PARAMETER) {
            self.filled_key(file, call, &form, &written, &of)?
        } else {
            Some(of)
        };
        // An intersection with a type from an unloaded package can make the inferred type any.
        if !self.is_complete
            && !self.checker.has_library()
            && of.as_ref().is_some_and(|of| of.flags.has(types::ANY))
        {
            return Ok(Verdict::Open(
                Why::Missing,
                "the argument can take its type from a package",
            ));
        }
        if self.leads(file, text, of.as_ref(), true)? == Verdict::Use {
            return Ok(Verdict::Named(UseKind::Text));
        }
        Ok(Verdict::Other)
    }

    /// Follow the written constraint: K extends keyof T, including an array of such keys.
    fn source_of_keys(&self, file: &File, node: Node, depth: u8) -> Reply<Option<Type>> {
        let Some(depth) = depth.checked_sub(1) else {
            return Ok(None);
        };
        let mut parts = node.children();
        let Some(first) = parts.next() else {
            return Ok(None);
        };
        match node.kind() {
            Kind::TYPE_OPERATOR => {
                let Some(path) = file.path.as_ref() else {
                    return Ok(None);
                };
                let source = self.checker.text(path);
                let start = source.from_utf16(node.begin());
                let word = source.as_str()[start..].trim_start();
                if word.starts_with("keyof") {
                    self.checker.type_at(file, first)
                } else if word.starts_with("readonly") {
                    self.source_of_keys(file, first, depth)
                } else {
                    Ok(None)
                }
            }
            Kind::ARRAY_TYPE | Kind::PARENTHESIZED_TYPE | Kind::INTERSECTION_TYPE => {
                self.source_of_keys(file, first, depth)
            }
            Kind::TYPE_REFERENCE if first.text() == "Extract" => {
                // A local alias with this name need not preserve any keys.
                let Some(symbol) = self
                    .checker
                    .symbol_at(file, first.end().saturating_sub(1))?
                else {
                    return Ok(None);
                };
                if !symbol
                    .declarations
                    .iter()
                    .any(|at| self.checker.is_built_in(at.file()))
                {
                    return Ok(None);
                }
                let Some(target) = node.child(Part::TypeArguments).children().next() else {
                    return Ok(None);
                };
                self.source_of_keys(file, target, depth)
            }
            Kind::TYPE_REFERENCE => {
                let Some(symbol) = self
                    .checker
                    .symbol_at(file, first.end().saturating_sub(1))?
                else {
                    return Ok(None);
                };
                let Some(declared) = symbol
                    .declarations
                    .iter()
                    .find(|at| at.kind() == Kind::TYPE_PARAMETER)
                else {
                    return Ok(None);
                };
                let from = self.checker.file_by(declared.file())?;
                self.source_of_keys(&from, from.node(declared).child(Part::Constraint), depth)
            }
            _ => Ok(None),
        }
    }

    /// A parameter used as T in the written signature carries the inferred type in the selected signature.
    /// For a method of Table<T> the receiver supplies T, even in a chain of calls.
    fn filled_key(
        &self,
        file: &File,
        call: Node,
        form: &crate::program::Signature,
        written: &[Symbol],
        of: &Type,
    ) -> Reply<Option<Type>> {
        let actual = self.checker.parameters(form)?;
        for (before, after) in written.iter().zip(&actual) {
            let Some(expected) = self.checker.type_of(before)? else {
                continue;
            };
            if expected == *of {
                return self.checker.type_of(after);
            }
            if self.checker.arguments(&expected)?.as_slice() == std::slice::from_ref(of)
                && let Some(given) = self.checker.type_of(after)?
                && let [argument] = self.checker.arguments(&given)?.as_slice()
            {
                return Ok(Some(argument.clone()));
            }
        }
        let member = call.child(Part::Expression);
        if member.kind() != Kind::PROPERTY_ACCESS_EXPRESSION {
            return Ok(None);
        }
        let Some(receiver) = self.checker.type_at(file, member.child(Part::Expression))? else {
            return Ok(None);
        };
        let Some(symbol) = self.checker.symbol_of(&receiver)? else {
            return Ok(None);
        };
        let args = self.checker.arguments(&receiver)?;
        for at in &symbol.declarations {
            let from = self.checker.file_by(at.file())?;
            let params = from
                .node(at)
                .children()
                .filter(|part| part.kind() == Kind::TYPE_PARAMETER);
            for (param, argument) in params.zip(&args) {
                if self.checker.type_at(&from, param)?.as_ref() == Some(of) {
                    return Ok(Some(argument.clone()));
                }
            }
        }
        Ok(None)
    }

    /// `cart.total`
    fn property(
        &self,
        file: &File,
        name: Node,
        of: Node,
        symbol: Option<&Symbol>,
    ) -> Reply<Verdict> {
        let mut by_key = Verdict::Other;
        if let Some(symbol) = symbol {
            if let Some(verdict) = self.unresolved(symbol)? {
                return Ok(verdict);
            }
            let place = Handle::new(file, name.parent());
            let inside = of.kind() == Kind::THIS_KEYWORD;
            by_key = self.by_key(&place, symbol, inside, &mut Vec::new())?;
            // `{ total: 1, ...cart }.total`: this key is not all that the name can mean.
            let is_open = matches!(
                by_key,
                Verdict::Use | Verdict::Open(..) | Verdict::Failed(_)
            );
            if is_open || !symbol.is_combined() {
                return Ok(by_key);
            }
        }
        // The compiler had no symbol when it was asked in passing. Asked for the type it can know one, for a
        // parameter that gets its type from the call around it. And one that is made from others needs a closer look.
        let is_type = matches!(Role::of(name), Role::Indexed(_));
        let left = self.checker.type_at(file, of)?;
        match self.leads(file, name, left.as_ref(), is_type)? {
            Verdict::Other if symbol.is_none() => {}
            Verdict::Other => return Ok(by_key),
            Verdict::Unsaid(_) => return Ok(by_key.unsaid(true)),
            verdict => return Ok(verdict),
        }
        let why = match &left {
            Some(left) => self.doubts().vague_value(left, &name.text())?,
            None => Some(Why::Undecided),
        };
        let Some(why) = why else {
            if self.can_have_more(left.as_ref(), &name.text())? {
                return Ok(BUILT);
            }
            let place = Handle::new(file, name);
            let is_undeclared = self.is_undeclared(left.as_ref(), &name.text(), &place)?;
            let undeclared = is_undeclared.then_some(place);
            return Ok(Verdict::undeclared(undeclared.into_iter().collect()));
        };
        if self.is_out_of_sight(file, Some(why)) || self.is_foreign(file, of, &name.text())? {
            return Ok(Verdict::Other);
        }
        let message = "the type of what stands in front of the name is not known";
        Ok(Verdict::Open(why, message))
    }

    /// Is this what a file has that a build makes of a module, and can it have this name although the module does not? The
    /// compiler knows only the module, but somebody takes from that file what is not in there, so a build makes it of
    /// something else as well.
    fn can_have_more(&self, of: Option<&Type>, name: &str) -> Reply<bool> {
        let parts = self.around.map(|around| around.graph.parts_of_more());
        let parts = parts.filter(|parts| !parts.is_empty() && !self.subject.is_member);
        let (Some(of), Some(parts)) = (of, parts) else {
            return Ok(false);
        };
        let module = self.checker.symbol_of(of)?;
        let mut modules = module.iter().flat_map(|module| &module.declarations);
        let is_part = |module: &Handle| {
            let path = self.checker.path(module.file());
            module.kind() == Kind::SOURCE_FILE && path.is_some_and(|path| parts.contains(path))
        };
        Ok(modules.any(is_part) && self.checker.property(of, name)?.is_none())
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
        let (mut ours, mut others) = (false, false);
        let (mut open, mut is_unsaid) = (None, false);
        let text = name.text();
        if self.is_import {
            // A module can hand on the import that is asked for, see [`Self::behind`].
            let passed = |part: &Type| self.checker.passed(part, &text);
            for import in self.checker.each(of, passed)? {
                if self.meant(&import, &mut Vec::new())? == Verdict::Use {
                    return Ok(Verdict::Use);
                }
            }
        }
        let property = |part: &Type| {
            let Some(found) = self.checker.property(part, &text)? else {
                return Ok(None);
            };
            let unseen = match !found.is_combined() || self.is_it(&found)? {
                true => None,
                false => self.unseens.why(self.checker, &text, part)?,
            };
            Ok(Some((found, unseen)))
        };
        for (found, unseen) in self.checker.each(of, property)? {
            if self.is_it(&found)? {
                ours = true;
                others |= of.flags.has(types::UNION) && self.is_shared(&found)?;
            } else {
                others = true;
                if self.is_built(&found)? {
                    open = Some(BUILT);
                } else if let Some(verdict) = self.unresolved(&found)? {
                    open = Some(verdict);
                } else {
                    match unseen.map(Verdict::unseen) {
                        None => {}
                        Some(Verdict::Unsaid(_)) => is_unsaid = true,
                        verdict => open = verdict,
                    }
                }
            }
        }
        Ok(match (ours, others && self.subject.is_member) {
            (false, _) => open.unwrap_or(Verdict::Other.unsaid(is_unsaid)),
            (true, false) => Verdict::Use,
            (true, true) if !self.is_complete => SHARED,
            (true, true) if is_expected => match Role::of(name) {
                // The compiler does not say what it expects in a list that is spread, and its own search knows nothing there.
                Role::Key(object) if self.checker.said_at(file, object)?.is_none() => Verdict::Use,
                _ => self.searched(file, name)?,
            },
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
            // The compiler has no symbol for the keys of `({ total } = cart)`.
            Role::Key(pattern) if is_pattern(pattern) => {
                return self.assigned(file, name, pattern, way);
            }
            Role::Key(of) | Role::Attribute(of) => self.checker.expected_at(file, of)?,
            Role::Taken(pattern) => self.checker.type_at(file, pattern)?,
            _ => return Ok(Verdict::Other),
        };
        let is_taken = matches!(role, Role::Taken(_));
        let verdict = self.leads(file, name, of.as_ref(), !is_taken)?;
        let mut is_unsaid = matches!(verdict, Verdict::Unsaid(_));
        if !is_unsaid && verdict != Verdict::Other {
            return Ok(verdict);
        }
        let mut undeclared = Vec::new();
        if let Role::Key(object) | Role::Attribute(object) = role {
            match self.inferred(file, name, object, of.as_ref(), way)? {
                Verdict::Other => {}
                Verdict::Unsaid(names) => {
                    is_unsaid = true;
                    undeclared.extend(names);
                }
                verdict => return Ok(verdict),
            }
        }
        let entry = Handle::new(file, name.parent());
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
        if is_taken && why.is_none() && self.can_have_more(of.as_ref(), &text)? {
            return Ok(BUILT);
        }
        let value = match role {
            Role::Taken(pattern) => taken_apart(pattern),
            _ => name.missing(),
        };
        let why = match why {
            Some(why) if self.is_out_of_sight(file, is_taken.then_some(why)) => None,
            Some(_) if self.is_foreign(file, value, &text)? => None,
            why => why,
        };
        if let Some(of) = of.filter(|_| is_taken)
            && let Some(symbol) = self.checker.property(&of, &text)?
        {
            match self.by_key(&entry, &symbol, false, way)? {
                Verdict::Other => {}
                Verdict::Undeclared(names) => undeclared.extend(names),
                Verdict::Unsaid(names) => {
                    is_unsaid = true;
                    undeclared.extend(names);
                }
                verdict => return Ok(verdict),
            }
        }
        let verdict = why.map_or(Verdict::undeclared(undeclared), |why| {
            Verdict::Open(why, message)
        });
        Ok(verdict.unsaid(is_unsaid))
    }

    /// A key of a pattern without a declaration: `({ total } = cart)`, `[{ total }] = carts`,
    /// `for ({ total } of carts)`. The compiler has no symbol for it.
    fn assigned(
        &self,
        file: &File,
        name: Node,
        pattern: Node,
        way: &mut Vec<Handle>,
    ) -> Reply<Verdict> {
        let text = name.text();
        let taken = self.checker.taken_apart(file, pattern)?;
        let entry = Handle::new(file, name.parent());
        let mut undeclared = Vec::new();
        let mut is_unsaid = false;
        let mut open = None;
        let mut why = None;

        let direct = taken
            .exact
            .iter()
            .map(|of| (of, false))
            .chain(taken.defaults.iter().map(|of| (of, true)));
        for (of, is_default) in direct {
            match self.leads(file, name, Some(of), false)? {
                Verdict::Use => return Ok(Verdict::Use),
                Verdict::Other => {}
                Verdict::Unsaid(names) => {
                    is_unsaid = true;
                    undeclared.extend(names);
                }
                verdict if open.is_none() => open = Some(verdict),
                _ => {}
            }
            if !of.flags.has(types::ANY) && !of.flags.has(types::UNKNOWN) {
                let properties = self
                    .checker
                    .each(of, |part| self.checker.property(part, &text))?;
                for symbol in properties {
                    match self.by_key(&entry, &symbol, false, way)? {
                        Verdict::Use => return Ok(Verdict::Use),
                        Verdict::Other => {}
                        Verdict::Undeclared(names) => undeclared.extend(names),
                        Verdict::Unsaid(names) => {
                            is_unsaid = true;
                            undeclared.extend(names);
                        }
                        verdict if open.is_none() => open = Some(verdict),
                        _ => {}
                    }
                }
            }
            if self.is_undeclared(Some(of), &text, &entry)? {
                undeclared.push(Handle::new(file, name));
            }
            if why.is_none() {
                why = match is_default {
                    true => self.doubts().vague_default(of, &text)?,
                    false => self.doubts().vague_value(of, &text)?,
                };
            }
        }

        let mut loose_matches = false;
        for of in &taken.loose {
            if let Some(reason) =
                unknown(of).or_else(|| of.flags.has(types::UNKNOWN).then_some(Why::Undecided))
            {
                why.get_or_insert(reason);
                continue;
            }
            if self.leads(file, name, Some(of), false)? != Verdict::Other {
                loose_matches = true;
            }
        }

        if let Some(verdict) = open {
            return Ok(verdict);
        }

        if taken.is_partial || (taken.exact.is_empty() && taken.defaults.is_empty()) {
            if self.is_complete {
                let found = self.searched(file, name)?;
                if found != Verdict::Other {
                    return Ok(found);
                }
            }
            if let Some(why) = why {
                let message = "the type that this pattern takes apart is not known";
                return Ok(Verdict::Open(why, message));
            }
            // The compiler's search does not follow every module that is an object, nor `require` in scripts.
            let is_known = self.is_complete
                && self.subject.is_member
                && !loose_matches
                && !is_script(&file.key)
                && (!taken.loose.is_empty() || !is_script(self.subject.file.as_str()));
            if !is_known {
                return Ok(Verdict::Open(
                    Why::Undecided,
                    "a pattern without a declaration",
                ));
            }
            return Ok(Verdict::undeclared(undeclared).unsaid(is_unsaid));
        }

        let verdict = why.map_or(Verdict::undeclared(undeclared), |why| {
            Verdict::Open(why, "the type that this pattern takes apart is not known")
        });
        Ok(verdict.unsaid(is_unsaid))
    }

    /// `freeze({ total: 1 })`: the compiler can have made the type from the object itself. Then only what the object has to
    /// fit says what the key means.
    fn inferred(
        &self,
        file: &File,
        name: Node,
        object: Node,
        of: Option<&Type>,
        way: &mut Vec<Handle>,
    ) -> Reply<Verdict> {
        let mut above = std::iter::once(name).chain(name.above());
        let entry = above.find(|outer| outer.parent() == object);
        let entry = entry.unwrap_or(name.missing());
        let is_own = |declared: &Handle| is_beside(file, entry, declared);
        let found = self.checker.declared_in(of.cloned(), &name.text())?;
        let declared: Vec<_> = found.iter().flat_map(|one| &one.declarations).collect();
        // In `new Set([order, { total: 1 }])` the type is made from the object, too.
        let is_made = declared.is_empty() || declared.iter().any(|one| is_own(one));
        if !is_made {
            return Ok(Verdict::Other);
        }
        let fits = self.checker.fits(file, entry, of, Some(&self.unseens))?;
        let Some(fits) = fits.all else {
            return Ok(Verdict::Other);
        };
        let mut is_ours = false;
        for fit in &fits {
            if self.is_it(&fit.property)? {
                if fit.is_certain {
                    return Ok(Verdict::Use);
                }
                is_ours = true;
            }
        }
        if is_ours {
            return Ok(LOOSE);
        }
        let unseen = fits.iter().filter_map(|fit| fit.unseen).max();
        // The compiler proposes what the function takes in this call, and there it knows what stands for a type parameter.
        let is_unsaid = unseen == Some(Unseen::Unsaid);
        if let Some(unseen) = unseen.filter(|_| !is_unsaid) {
            return Ok(Verdict::unseen(unseen));
        }
        if found.is_empty() {
            return Ok(Verdict::Other.unsaid(is_unsaid));
        }
        let place = Handle::new(file, entry);
        if !declared.contains(&&place) {
            // `pick(is_full ? { total: 1 } : cart, show, { total: 2 })`: nothing is left of the first object there, and the
            // compiler compares it with the second one.
            let mut others = Vec::new();
            for one in &found {
                for key in &one.declarations {
                    let mut one = one.clone();
                    one.declarations = vec![key.clone()];
                    others.push(match self.by_key(&place, &one, false, way)? {
                        Verdict::Undeclared(_) => Verdict::Other,
                        verdict => verdict,
                    });
                }
            }
            others.dedup();
            match others.pop() {
                Some(_) if !others.is_empty() => return Ok(LOOSE),
                Some(verdict) if verdict != Verdict::Other => return Ok(verdict),
                _ => {}
            }
        }
        let verdict = match self.checker.proposed(file, name)? {
            Proposed::By(proposed) if self.is_it(&proposed)? => match self.is_next(file, object)? {
                true => Verdict::Other,
                false => LOOSE,
            },
            Proposed::Unknown if fits.is_empty() || is_unsaid => Verdict::Undecided(UNSAID),
            _ => Verdict::Other,
        };
        Ok(verdict.unsaid(is_unsaid))
    }

    /// Does a function make this object for the next one, as in `load().then((cart) => ({ total: cart.sum }))`? For the
    /// `R` in `then<R = Cart>` the compiler proposes a `Cart`, but whatever the function gives back stands for it. So
    /// what the promise had before says nothing about the object.
    fn is_next(&self, file: &File, object: Node) -> Reply<bool> {
        let through = [
            Kind::ARRAY_LITERAL_EXPRESSION,
            Kind::BINARY_EXPRESSION,
            Kind::CONDITIONAL_EXPRESSION,
            Kind::OBJECT_LITERAL_EXPRESSION,
            Kind::PARENTHESIZED_EXPRESSION,
            Kind::PROPERTY_ASSIGNMENT,
        ];
        let mut above = object.above();
        let outer = above.find(|outer| !through.contains(&outer.kind()));
        let function = match outer.map(Node::kind) {
            Some(Kind::ARROW_FUNCTION) => outer,
            Some(Kind::RETURN_STATEMENT) => above.find(|outer| is_function(*outer)),
            _ => None,
        };
        let Some(call) = function.map(Node::parent) else {
            return Ok(false);
        };
        let called = call.child(Part::Expression);
        let is_then = call.kind() == Kind::CALL_EXPRESSION
            && called.kind() == Kind::PROPERTY_ACCESS_EXPRESSION
            && ["then", "catch"].contains(&&*called.child(Part::Name).text());
        if !is_then {
            return Ok(false);
        }
        let called = self.checker.called_at(file, call)?;
        let declared = called.and_then(|called| called.declaration);
        Ok(declared.is_some_and(|one| self.checker.is_built_in(one.file())))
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
        let (mut undeclared, mut is_unsaid) = (Vec::new(), false);
        for handle in symbol.declarations.iter().filter(|one| is_key(one)) {
            let is_package = handle.file().contains("/node_modules/");
            // A key that leads to itself says nothing.
            if handle == place || is_package || way.contains(handle) {
                continue;
            }
            way.push(handle.clone());
            let file = self.checker.file_by(handle.file())?;
            let entry = file.node(handle);
            let value = self.value_of(&file, entry, &mut vec![handle.clone()])?;
            if value == Verdict::Use {
                return Ok(value);
            }
            let name = bare_key(entry);
            let mut verdict = self.key(&file, name, Role::of(name), way)?;
            is_unsaid |= matches!(verdict, Verdict::Unsaid(_));
            if let Verdict::Undeclared(names) | Verdict::Unsaid(names) = verdict {
                undeclared.extend(names);
                verdict = Verdict::Other;
            }
            if inside && matches!(verdict, Verdict::Other | Verdict::Undecided(_)) {
                let bound = self.by_constraint(&file, entry, &name.text())?;
                if bound != Verdict::Other {
                    verdict = bound;
                }
            }
            if verdict == Verdict::Other {
                verdict = value;
            }
            if verdict != Verdict::Other {
                return Ok(verdict);
            }
        }
        Ok(Verdict::undeclared(undeclared).unsaid(is_unsaid))
    }

    /// `register({ total: 1, run() { this.total } })` with `register<T extends Cart>(cart: T)`: the compiler
    /// makes `T` from the object, so what a key means stands in the constraint of `T`.
    fn by_constraint(&self, file: &File, entry: Node, name: &str) -> Reply<Verdict> {
        let bound = match self.checker.bound(file, entry.parent())? {
            Bound::By(bound) | Bound::Partly(bound) => bound,
            Bound::No => return Ok(Verdict::Other),
            Bound::Unknown => {
                let message = "the function that takes this object is not known";
                return Ok(Verdict::Open(Why::Undecided, message));
            }
        };
        let found = self.checker.property(&bound, name)?;
        if let Some(found) = found
            && self.is_it(&found)?
        {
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
        let can_be_supplied = |symbol| self.can_be_supplied(file.path.as_ref(), symbol);
        let symbol = symbol.filter(|symbol| !can_be_supplied(Some(*symbol)));
        let Some(symbol) = symbol else {
            let comes = is_passed(name).then(|| self.comes_from_here(file, name));
            return Ok(match comes.flatten() {
                Some(true) => NOWHERE,
                Some(false) if self.is_filled(file, name) => FILLED,
                Some(false) => Verdict::Other,
                None if is_element(name) || is_label(name) => Verdict::Other,
                None if self.is_known_to_all() => self.missed(file, name, UNKNOWN)?,
                None if can_be_supplied(None) => self.missed(file, name, BROUGHT)?,
                None => Verdict::Other,
            });
        };
        if import_type(name).is_some() && symbol.declarations.iter().any(is_key) {
            // `typeof import("./cart").total` leads right to the key.
            return self.meant(symbol, &mut Vec::new());
        }
        Ok(self.unresolved(symbol)?.unwrap_or(Verdict::Other))
    }

    /// What there is to say about a name that nothing here declares. The compiler says that it is missing only when somebody
    /// asks for its type. Then somebody looks for a package that declares it, see [`crate::demand`].
    fn missed(&self, file: &File, name: Node, verdict: Verdict) -> Reply<Verdict> {
        self.checker.type_at(file, name)?;
        Ok(verdict)
    }

    /// Does the import or export around this name take from its module what the text of that does not say, and can it be
    /// the symbol?
    fn is_filled(&self, file: &File, name: Node) -> bool {
        let taken = import_path(name).zip(taken_by(name));
        taken.is_some_and(|(path, there)| self.can_be_filled(file, &path, &there))
    }

    /// Can the module behind this path have the symbol by this name without saying so?
    fn can_be_filled(&self, file: &File, path: &str, name: &str) -> bool {
        let Some((Around { graph, texts, .. }, file)) = self.around.zip(file.path.as_ref()) else {
            return false;
        };
        let filled = Filled {
            graph,
            texts,
            holds: &|module: &ProjectPath| self.names.is_held(module),
        };
        filled.can_have(path, file, name)
    }

    /// Why an import or an export can bring in the symbol. Who asks knows that it leads to nothing. It can be in another
    /// file, as with `cart.total` where `cart` has `export { total } from "./gone"`.
    fn unresolved(&self, symbol: &Symbol) -> Reply<Option<Verdict>> {
        let can_be_it = self.around.is_some() && !self.subject.is_member;
        if !can_be_it || !symbol.flags.has(symbols::ALIAS) {
            return Ok(None);
        }
        if self.is_imported(symbol, |file, name| self.comes_from_here(file, name))? {
            return Ok(Some(NOWHERE));
        }
        let is_filled = |file: &File, name: Node| Some(self.is_filled(file, name));
        Ok(self.is_imported(symbol, is_filled)?.then_some(FILLED))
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
            if can(&file, file.node(handle)).unwrap_or(true) {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Can the import path of the statement around this name lead to the symbol? Nothing when there is none.
    fn comes_from_here(&self, file: &File, name: Node) -> Option<bool> {
        self.leads_from(file, &import_path(name)?)
    }

    /// Can a name of the module behind this path be the symbol?
    fn leads_from(&self, file: &File, path: &str) -> Option<bool> {
        let Around { graph, own, .. } = self.around?;
        let file = file.path.as_ref()?;
        if path.starts_with('#') && self.names.supplied.contains(file) {
            // Behind `#imports` a tool like Nuxt has whatever it brings in without an import, too.
            return Some(true);
        }
        let through = &self.names.through;
        // What somebody adds to a package, others can pass on, and packages are the last to be loaded.
        if self.for_everyone() && graph.adds_elsewhere(through) {
            return Some(true);
        }
        // `declare module "*.svg"` says what something elsewhere is.
        let is_here = || !own.is_elsewhere(path, file) || graph.is_described(path, file, through);
        Some(graph.means(path, file, through) && is_here())
    }

    /// Can what an import brings in have the symbol somewhere inside? Also a file that does not pass on a name can
    /// have its module as a value: `import * as cart from "./cart"; export const shop = { cart }`. And nobody knows
    /// what is in a file that is not there, because somebody has moved it or a build makes it.
    fn can_hold_it(&self, file: &File, path: &str) -> Option<bool> {
        let Around { graph, ways, .. } = self.around?;
        let from = file.path.as_ref()?;
        let is_elsewhere = || {
            let import = Import::new(&self.checker.full(file), path, ALL);
            self.subject.is_member && !graph.is_meant_here(path, from) || ways.is_elsewhere(&import)
        };
        Some(graph.is_known(path, from) || !is_elsewhere() || self.leads_from(file, path)?)
    }

    /// Can nothing in this file have the type to which the member belongs? A type gets into a file only by its imports, at
    /// whatever depth, or by what holds for everyone. A package that is not there knows nothing of this repository, so
    /// what comes from it has the type only when the file has given it one. That is enough for a key of an object, where
    /// only the expected type counts. But a value of which somebody has written `any` can be everything.
    fn is_out_of_sight(&self, file: &File, value: Option<Why>) -> bool {
        let typed = self.names.typed.as_ref();
        let is_seen = |typed: &BTreeSet<ProjectPath>| {
            file.path.as_ref().is_none_or(|path| {
                typed.contains(path)
                    || self.names.supplied.contains(path)
                    || crate::graph::is_mixed(path)
                    || path.name().starts_with('+')
            })
        };
        self.subject.is_member
            && !self.names.for_everyone
            && value.is_none_or(|why| why == Why::Missing)
            && typed.is_some_and(|typed| !is_seen(typed))
    }

    /// Does `thing.a.b` come from a package, or from a global name that nobody here declares? Such a thing
    /// has no type of this repository, as nothing here that holds for everyone knows the symbol. And in
    /// `(await import("./other")).total` the `name` is one that the module exports: this one has nothing of the symbol, and
    /// it cannot get it while the program runs.
    fn is_foreign(&self, file: &File, thing: Node, name: &str) -> Reply<bool> {
        // A link in a comment leads to what has the name in its file. Nobody checks that, so a name that is not known
        // there is no sign that something is missing. With everything loaded, it is no name that holds for everyone,
        // either.
        let is_link = || self.is_complete && thing.above().any(|at| LINKS.contains(&at.kind()));
        if self.for_everyone() && !is_link() {
            return Ok(false);
        }
        let mut first = thing;
        let mut is_inside = self.subject.is_member;
        loop {
            is_inside |= first.kind() == Kind::PROPERTY_ACCESS_EXPRESSION;
            first = match first.kind() {
                Kind::PROPERTY_ACCESS_EXPRESSION
                | Kind::PARENTHESIZED_EXPRESSION
                | Kind::NON_NULL_EXPRESSION
                | Kind::AWAIT_EXPRESSION => first.child(Part::Expression),
                Kind::QUALIFIED_NAME => first.child(Part::Left),
                Kind::IDENTIFIER => break,
                _ => {
                    let path = module_path(first);
                    let can = path.and_then(|path| match is_inside {
                        true => self.can_hold_it(file, &path),
                        false => Some(
                            self.leads_from(file, &path)? || self.can_be_filled(file, &path, name),
                        ),
                    });
                    return Ok(can == Some(false));
                }
            };
        }
        let symbol = self
            .checker
            .symbol_at(file, first.end().saturating_sub(1))?;
        let Some(symbol) = symbol.filter(|symbol| !symbol.is_made_up()) else {
            // A tool can bring it in, and a framework, like `Astro.props`.
            let is_supplied = |path: &ProjectPath| {
                self.names.supplied.contains(path) || self.names.pages.contains_key(path)
            };
            let is_supplied = file.path.as_ref().is_some_and(is_supplied);
            // `import("kit").Shop.Cart`
            let path = import_path(first);
            let can_hold_it = path.and_then(|path| self.can_hold_it(file, &path));
            return Ok(!is_supplied && can_hold_it != Some(true));
        };
        if !symbol.flags.has(symbols::ALIAS) {
            return Ok(false);
        }
        let target = self.checker.aliased(&symbol)?;
        if target.is_some_and(|target| !target.declarations.is_empty()) {
            return Ok(false);
        }
        let can_hold_it = |file: &File, name: Node| self.can_hold_it(file, &import_path(name)?);
        Ok(self.around.is_none() || !self.is_imported(&symbol, can_hold_it)?)
    }
}

/// What links to a name in a comment. A type in a comment is another thing: in JavaScript the compiler checks it.
const LINKS: [Kind; 4] = [
    Kind::JS_DOC_LINK,
    Kind::JS_DOC_LINK_CODE,
    Kind::JS_DOC_LINK_PLAIN,
    Kind::JS_DOC_SEE_TAG,
];

const SHARED: Verdict = Verdict::Open(Why::Undecided, "only one of several possible types has it");

const LOOSE: Verdict = Verdict::Undecided(
    "the type is made from this object, and the compiler can take it with another key, too",
);

const UNKNOWN: Verdict = Verdict::Open(Why::Missing, "nothing that is loaded declares this name");

pub const UNSEEN: &str = "the type from which this name is taken is not known";

pub const SUPPLIED: &str =
    "nothing here declares this name, and a tool like Nuxt can have brought it in";

const BROUGHT: Verdict = Verdict::Open(Why::Missing, SUPPLIED);

const NOWHERE: Verdict = Verdict::Open(
    Why::Missing,
    "the import that this name comes from leads nowhere",
);

const FILLED: Verdict = Verdict::Open(
    Why::Undecided,
    "the module that this name comes from makes its exports while the program runs",
);

/// See [`Itself::is_built`].
pub const MADE: &str =
    "what it overrides stands in a built file, and nothing says from what that was made";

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
    node.named_module().filter(|_| file.tree.is_module())
}

/// The value that a pattern takes apart, when a variable is declared with it.
fn taken_apart(pattern: Node) -> Node {
    let declaration = pattern.parent();
    match declaration.kind() {
        Kind::VARIABLE_DECLARATION => declaration.child(Part::Initializer),
        _ => pattern.missing(),
    }
}

/// Does this name say what an import or an export takes from a module?
fn is_passed(name: Node) -> bool {
    let entries = [Kind::IMPORT_SPECIFIER, Kind::EXPORT_SPECIFIER];
    entries.contains(&name.parent().kind()) || import_type(name).is_some()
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
pub fn is_label(name: Node) -> bool {
    let owners = [
        Kind::LABELED_STATEMENT,
        Kind::BREAK_STATEMENT,
        Kind::CONTINUE_STATEMENT,
    ];
    owners.contains(&name.parent().kind()) && name.parent().child(Part::Label) == name
}
