//! Questions that the text alone answers, without `ty`.
//!
//! What a module makes is used where its name stands for itself, where an import takes it, and behind the name of the
//! module. All of this is settled before the program runs. Where a value stands in front of the name, the text can say what
//! it is as well: in a method `self` is an object of the class around it. `ty` is needed where it does not.

pub(super) mod django;
mod paths;

use std::cell::LazyCell;
use std::collections::BTreeSet;
use std::rc::Rc;

use oma_code_core::ProjectPath;
use rustc_hash::FxHashSet as HashSet;

pub use self::paths::in_paths;

use super::Left;
use crate::definition::unknown;
use crate::environment::{Alike, Group};
use crate::files::Files;
use crate::kin::is_exact;
use crate::mentions::{Asked, Look, Mention, Mentions, Scope as Reach, is_usual, module_path};
use crate::origins::{Origin, Origins, Read};
use crate::scopes::Scope;
use crate::tokens::{Kind, Role, in_name};
use crate::ty::Spot;
use crate::values::{Nature, Value, Values};

/// Functions of `unittest` and of the package `mock` that find what they replace by its path.
const BY_PATH: [&str; 3] = ["mock.patch", "mock.patch.dict", "mock.patch.multiple"];

/// What a place with the name is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Verdict {
    Use,
    /// The name is given as text, and something looks for it when the program runs.
    Text,
    /// Nobody says what the value in front of the name is, so no type can tell it.
    Unknown,
    Other,
    Unclear,
}

/// Known uses, places that nobody can settle and those that still need a type.
#[derive(Default)]
pub struct Told {
    pub uses: BTreeSet<Spot>,
    pub open: Vec<Left>,
    pub unclear: Vec<Mention>,
}

/// Does the question ask for something that a module or a class makes itself? A fixture is more than its name.
pub fn can_be_told(files: &Files, asked: &Asked) -> bool {
    #[cfg(test)]
    if crate::random::full_search() {
        return false;
    }
    let is_made = |spot: &Spot| {
        let tokens = files.tokens(&spot.path).ok()?;
        let token = tokens.at(spot.offset)?;
        let is_import = tokens.import_at(token).is_some();
        let owners = Read::new(&spot.path, tokens).owners(&asked.name)?;
        if asked.is_member() {
            return Some(true);
        }
        let known = owners.at(token)?;
        Some(known.is_made && known.by == Scope::Module && !is_import)
    };
    let can_be = match &asked.scope {
        Reach::Module => true,
        Reach::Member(owner) => !owner.is_dictionary,
        Reach::File(_) | Reach::Parameter | Reach::Local => false,
    };
    let mut declared = asked.declared.iter();
    can_be && asked.fixture.is_none() && declared.all(|spot| is_made(spot) == Some(true))
}

/// Keep the places that need a type separate. If an alias or the body of a class
/// cannot be accounted for, let `ty` look at every place with the name.
pub fn told<'f>(
    files: &'f Files<'f>,
    asked: &Asked,
    mentions: &Mentions,
    alike: &[Alike<'f>],
) -> Option<Told> {
    let mut told = Told::default();
    for alike in alike {
        let origins = Origins::new(files, Rc::clone(&alike.around));
        let judge = Judge::new(asked, &mentions.modules, &origins);
        let paths = alike.numbers.iter().map(|number| &mentions.files[*number]);
        for path in paths {
            let read = judge.origins.read(path)?;
            // A class import binds an attribute, visible through instances and
            // subclasses in other files as well. Check the bound name for aliases.
            for import in read.tokens.imports() {
                for (parts, alias) in &import.names {
                    let bound = alias.unwrap_or(parts[0]);
                    let name = read.tokens.text(bound);
                    if !mentions.names.contains(name) {
                        continue;
                    }
                    let owners = read.owners(name)?;
                    let scope = owners.at(bound)?.by;
                    if matches!(scope, Scope::Class(_)) {
                        return None;
                    }
                    // A standard module can hide a file in another package of the
                    // project. Let ty check that the module really exports the name.
                    if !asked.is_member()
                        && import.is_from()
                        && matches!(origins.at(&read, bound), Origin::Foreign(_))
                        && !files.is_foreign(&read.tokens, bound).ok()?
                    {
                        return None;
                    }
                    // An assignment can supply the same name at runtime as an
                    // import under TYPE_CHECKING. Only a references request
                    // finds that binding when its branch is unreachable.
                    if !asked.is_member()
                        && owners
                            .made_by(scope)
                            .any(|at| read.tokens.role_of(at) == Role::Name)
                        && !matches!(judge.of(&origins.at(&read, bound)), Verdict::Other)
                    {
                        return None;
                    }
                }
            }
            let before = mentions.all.partition_point(|one| one.spot.path < *path);
            let here = mentions.all[before..].iter();
            for mention in here.take_while(|one| one.spot.path == *path) {
                match judge.verdict(&read, mention) {
                    Verdict::Use => {
                        told.uses.insert(mention.spot.clone());
                    }
                    Verdict::Text => told.open.push(Left::text(mention.clone())),
                    Verdict::Unknown => {
                        let (why, message) = unknown(&read.tokens, mention.spot.offset);
                        told.open.push(Left::new(mention.clone(), why, message));
                    }
                    Verdict::Other => {}
                    Verdict::Unclear => {
                        // A quoted name can lead to a different module too. Ask ty
                        // about the string itself if we know the binding. A local
                        // value or competing imports still need all the names.
                        match mention.look {
                            Look::Text => return None,
                            Look::Type | Look::Quoted => {
                                let origin =
                                    origins.in_type(&read, mention.token, mention.spot.offset);
                                if asked.is_member()
                                    || !matches!(origin, Origin::Made(..) | Origin::Foreign(_))
                                    || matches!(judge.of(&origin), Verdict::Unclear)
                                {
                                    return None;
                                }
                            }
                            _ => {}
                        }
                        told.unclear.push(mention.clone());
                    }
                }
            }
            // `amount` in `from shop import total as amount` is a use as well.
            for spot in mentions.renamed.iter().filter(|spot| spot.path == *path) {
                let origin = judge.origins.at(&read, read.tokens.at(spot.offset)?);
                match judge.of(&origin) {
                    Verdict::Use => {
                        told.uses.insert(spot.clone());
                    }
                    Verdict::Text | Verdict::Unknown | Verdict::Other => {}
                    Verdict::Unclear => return None,
                }
            }
            if asked.is_member() {
                told.uses.extend(in_class(&read, asked)?);
            }
        }
    }
    Some(told)
}

/// An unrelated import or quoted type can require a full search. `ty` can
/// still leave a qualified name, a lookup on a known module or a keyword
/// passed on through another function open.
pub fn resolve<'f>(
    files: &'f Files<'f>,
    (asked, modules): (&Asked, &[ProjectPath]),
    group: &Group<'f>,
    left: &mut Vec<Left>,
    uses: &mut BTreeSet<Spot>,
) {
    let is_told = LazyCell::new(|| can_be_told(files, asked));
    let candidate = |left: &Left| match left.mention.look {
        Look::Text | Look::Member => left.why == super::Why::Text && *is_told,
        Look::Name
            if left.why == super::Why::Untyped
                && (asked.scope == Reach::Parameter || asked.is_member() && *is_told) =>
        {
            let tokens = files.tokens(&left.mention.spot.path);
            tokens.is_ok_and(|tokens| tokens.role_of(left.mention.token) == Role::Argument)
        }
        _ => false,
    };
    if !left.iter().any(candidate) {
        return;
    }
    let origins = Origins::new(files, Rc::clone(&group.around));
    let judge = Judge::new(asked, modules, &origins);
    left.retain(|left| {
        if !candidate(left) {
            return true;
        }
        let one = &left.mention;
        let read = origins.read(&one.spot.path);
        let known = read.and_then(|read| match one.look {
            Look::Name => Some(judge.member(&read, one)),
            Look::Member => Some(judge.verdict(&read, one)),
            _ => judge.in_path(&read, one),
        });
        match known {
            Some(Verdict::Use) => {
                uses.insert(one.spot.clone());
                false
            }
            Some(Verdict::Other) => false,
            _ => true,
        }
    });
}

/// Where the body of a class takes its own member by the bare name, as in `@total.setter`.
fn in_class(read: &Read, asked: &Asked) -> Option<Vec<Spot>> {
    let tokens = &read.tokens;
    let own = asked.owners_in(&read.path);
    let classes = own.filter_map(|spot| Some(tokens.statement(tokens.at(spot.offset)?)));
    let classes: HashSet<_> = classes.collect();
    if classes.is_empty() {
        return Some(vec![]);
    }
    let owners = read.owners(&asked.name)?;
    let mut uses = Vec::new();
    for known in &owners.places {
        match known.by {
            Scope::Class(class) if classes.contains(&class) => {}
            Scope::Either(class) if classes.contains(&class) => {
                let made: Vec<_> = owners.made_by(Scope::Class(class)).collect();
                if tokens.is_of_module(known.token, &made) {
                    // A forward annotation can refer to the member even before the
                    // class binds it, in a stub or when the module has no such name.
                    if tokens.is_in_type(known.token) {
                        return None;
                    }
                    continue;
                }
            }
            _ => continue,
        }
        uses.push(Spot::new(&read.path, tokens.range(known.token).start));
    }
    Some(uses)
}

pub struct Judge<'q, 'o, 'f> {
    asked: &'q Asked,
    /// The files that declare one of the names or import it.
    modules: &'q [ProjectPath],
    origins: &'o Origins<'f>,
    values: Values<'o, 'f>,
}

impl<'q, 'o, 'f> Judge<'q, 'o, 'f> {
    pub fn new(asked: &'q Asked, modules: &'q [ProjectPath], origins: &'o Origins<'f>) -> Self {
        Self {
            asked,
            modules,
            origins,
            values: Values::new(origins),
        }
    }

    fn of(&self, origin: &Origin) -> Verdict {
        let mut declared = self.asked.declared.iter();
        match origin {
            Origin::Unclear => Verdict::Unclear,
            Origin::Module(there) if self.asked.is_file(there) => Verdict::Use,
            // Only ty can tell whether the standard module exports the name.
            Origin::Foreign(whole)
                if whole.rsplit_once('.').is_some_and(|(module, name)| {
                    name == self.asked.name && self.asked.hidden_by(module)
                }) =>
            {
                Verdict::Unclear
            }
            Origin::Made(path, name)
                if *name == self.asked.name && declared.any(|spot| spot.path == *path) =>
            {
                Verdict::Use
            }
            _ => Verdict::Other,
        }
    }

    /// The same for a member of a class.
    fn member(&self, read: &Read, mention: &Mention) -> Verdict {
        let (tokens, token) = (&read.tokens, mention.token);
        let is_exact = LazyCell::new(|| is_exact(self.origins, read, mention));
        let above = &self.asked.kin.above.classes;
        let is_owner = |class: &Spot| self.asked.owns(class) || above.contains(class) && !*is_exact;
        let is_of = |value: Option<Value>| {
            value.and_then(|value| self.values.is_of(&value, &self.asked.name, is_owner))
        };
        let is_ours = match (mention.look, tokens.role_of(token)) {
            (Look::Listed, _) => Some(true),
            // Attribute lookups and paths through the owner have their own
            // mentions. A remaining string may still be a quoted type.
            (Look::Quoted, _)
                if self.origins.is_type(read, token) == Some(false)
                    && !self.uses_path(read, token) =>
            {
                Some(false)
            }
            (Look::Name, Role::Attribute) => {
                let value = self.values.before(read, token - 1);
                let is_known = || self.values.nature(read, token - 1) != Nature::Unknown;
                if value.is_none() && !is_known() {
                    return Verdict::Unknown;
                }
                is_of(value)
            }
            (Look::Name, Role::Argument) if !tokens.in_pattern(token) => {
                let parameters = match self.asked.scope {
                    Reach::Parameter => self.asked.declared.as_slice(),
                    _ => &[],
                };
                // At a second call, the class that the function names counts.
                // The name of the original function need not say which one.
                let owner = |class: &Spot, forwarded: bool| {
                    if forwarded {
                        self.asked.owns(class)
                    } else {
                        is_owner(class)
                    }
                };
                tokens.called(token).and_then(|called| {
                    self.values
                        .is_given(read, called, &self.asked.name, owner, parameters)
                })
            }
            // `getattr(cart, "total")`
            (Look::Member, _) => {
                let value = tokens.subject(token);
                is_of(value.and_then(|value| self.values.named(read, value)))
            }
            // `attrgetter("cart.total")`: no type leads there.
            (Look::Text, _)
                if self.is_followed(read, token)
                    || self.origins.is_type(read, token) == Some(false) =>
            {
                return Verdict::Text;
            }
            _ => None,
        };
        match is_ours {
            Some(true) => Verdict::Use,
            Some(false) => Verdict::Other,
            None => Verdict::Unclear,
        }
    }

    /// Which argument actually names the attribute? A later string can be
    /// the default value. A function shadowing a builtin has its own rules.
    fn attribute_argument(&self, read: &Read, token: usize) -> Option<bool> {
        let tokens = &read.tokens;
        let open = tokens.bracket(token)?;
        let called = open.checked_sub(1)?;
        let name = tokens.text(called);
        if !matches!(name, "getattr" | "setattr" | "hasattr" | "delattr") {
            return None;
        }
        let builtin = self.origins.at(read, called) == Origin::Foreign(format!("builtins.{name}"));
        if !builtin && crate::fixtures::patches(read, called) != Some(true) {
            return None;
        }
        // A starred argument can supply both the object and its name.
        // Only exclude a default after two ordinary arguments.
        if tokens.is(open + 1, "*") {
            return None;
        }
        let comma = tokens.end_of_part(open + 1, &[",", ")"])?;
        if token == comma + 1 && matches!(tokens.text(token + 1), "," | ")") {
            return Some(true);
        }
        let next = tokens.end_of_part(comma + 1, &[",", ")"])?;
        (builtin && !tokens.is(comma + 1, "*") && next < token).then_some(false)
    }

    /// Does this function look for the first argument by its whole path?
    fn follows(&self, read: &Read, called: usize) -> bool {
        match self.origins.at(read, called) {
            Origin::Foreign(whole) => {
                BY_PATH.contains(&whole.strip_prefix("unittest.").unwrap_or(&whole))
            }
            _ => crate::fixtures::patches(read, called) == Some(true),
        }
    }

    /// Does a known function look for what this text says, by its whole path?
    fn is_followed(&self, read: &Read, token: usize) -> bool {
        let tokens = &read.tokens;
        let open = tokens.bracket(token);
        open.is_some_and(|open| {
            token == open + 1
                && tokens.is(open, "(")
                && matches!(tokens.text(token + 1), ")" | ",")
                && open
                    .checked_sub(1)
                    .is_some_and(|called| self.follows(read, called))
        })
    }

    /// A key or comparison can identify an object by its qualified name.
    /// A call needs a known API and the correct argument position.
    fn uses_path(&self, read: &Read, token: usize) -> bool {
        let tokens = &read.tokens;
        if !tokens.text(token).starts_with(['\'', '"'])
            || tokens.is_in_type(token)
            || self.origins.is_type(read, token) == Some(true)
        {
            return false;
        }
        let compared = |at| matches!(tokens.before(at), "==" | "!=" | "in");
        let end = matches!(
            tokens.kind(token + 1),
            None | Some(crate::tokens::Kind::End)
        ) || matches!(
            tokens.text(token + 1),
            "," | ")" | "]" | "}" | ":" | "and" | "or"
        );
        if compared(token) && end
            || matches!(tokens.text(token + 1), "==" | "!=")
                && (tokens.statement(token) == token
                    || matches!(
                        tokens.before(token),
                        "if" | "elif" | "while" | "and" | "or" | "("
                    ))
        {
            return true;
        }
        let Some(open) = tokens.bracket(token) else {
            return false;
        };
        if tokens.is(open, "[") && tokens.is_behind_value(open) {
            let base = self.origins.at(read, open - 1);
            return token == open + 1
                && tokens.is(token + 1, "]")
                && crate::quoted::typing(&base) != Some("Literal");
        }
        if matches!(tokens.text(open), "(" | "[" | "{")
            && compared(open)
            && matches!(tokens.before(token), "(" | "[" | "{" | ",")
            && end
        {
            return true;
        }
        self.is_followed(read, token)
    }

    /// What the name at a place of a whole path is, when `ways` says what the names in front of it can lead to: `Cart` in
    /// `"shop.cart.Cart.add"` and `"shop.cart:Cart"`. Nothing when somebody can read it in another way.
    pub fn on_path(
        &self,
        parts: &[&str],
        count: usize,
        ways: impl Fn(&[&str]) -> Option<Vec<(Origin, usize)>>,
    ) -> Option<Verdict> {
        // `cart` in `shop.cart.total` is a module or stands in one, and is no member of anything.
        let is_in_module =
            || ways(parts).is_some_and(|ways| ways.iter().all(|(_, led)| count < *led));
        if self.asked.is_member() && (count == 0 || is_in_module()) {
            return Some(Verdict::Other);
        }
        let above = parts.get(..count).filter(|_| count < parts.len())?;
        let ways = match &self.asked.scope {
            // A path can begin with a file. More names can tell that it is none of ours: `redis.client` beside our
            // `redis.py`.
            Reach::File(_) => {
                let whole = parts.join(".");
                let is_foreign =
                    |(origin, _): &(Origin, usize)| *origin == Origin::Foreign(whole.clone());
                if ways(parts).is_some_and(|ways| ways.iter().all(is_foreign)) {
                    return Some(Verdict::Other);
                }
                ways(&parts[..=count])?
            }
            _ if above.is_empty() => return None,
            Reach::Module => ways(&parts[..=count])?,
            _ => ways(above)?,
        };
        let known = ways.into_iter().map(|way| self.lead(way, parts, count));
        let mut known = known.map(|known| known.unwrap_or(Verdict::Unclear));
        match known.next()? {
            Verdict::Use => Some(Verdict::Use),
            Verdict::Other if known.all(|other| other == Verdict::Other) => Some(Verdict::Other),
            _ => None,
        }
    }

    /// The same in a text of the settings that nobody has to follow.
    pub fn in_settings(&self, from: &ProjectPath, parts: &[&str], count: usize) -> Verdict {
        let known = self.on_path(parts, count, |parts| self.origins.in_path(from, parts));
        let can_be_end =
            || self.asked.scope == Reach::Module && self.can_be_end(&parts[..count], parts[count]);
        let is_file = matches!(self.asked.scope, Reach::File(_));
        match known {
            Some(Verdict::Other) if !can_be_end() => Verdict::Other,
            _ if is_file && !self.goes_on(known, parts, count) => Verdict::Other,
            _ => Verdict::Text,
        }
    }

    /// What a name means in a text that is a whole path. Nothing for a text of another form.
    fn in_path(&self, read: &Read, mention: &Mention) -> Option<Verdict> {
        let (parts, count) = names_around(read, mention)?;
        let known = self.on_path(&parts, count, |parts| {
            self.origins.in_path(&read.path, parts)
        })?;
        match known {
            Verdict::Use => self.uses_path(read, mention.token).then_some(Verdict::Use),
            // Nobody knows who reads the other texts. But this one is the path of something else.
            _ => {
                let is_known = self.is_followed(read, mention.token)
                    || self.asked.scope == Reach::Module
                        && self.origins.is_type(read, mention.token) == Some(false)
                        && !self.can_be_end(&parts[..count], parts[count]);
                is_known.then_some(Verdict::Other)
            }
        }
    }

    /// Is this the asked member of what stands in front of it in a path? The `names` lead there from the origin.
    fn is_of_path(&self, origin: &Origin, names: &[&str], name: &str) -> Option<bool> {
        let object = self.origins.object(origin, name);
        let (path, first) = match object.as_ref().unwrap_or(origin) {
            // Something of a module, or of a package.
            Origin::Module(_) if self.origins.is_given(origin, name) => return None,
            Origin::Module(_) | Origin::Foreign(_) => return Some(false),
            Origin::Made(path, first) => (path, first),
            Origin::Inner | Origin::Value | Origin::Unclear => return None,
        };
        let there = self.origins.read(path)?;
        let [at] = there.made(first)[..] else {
            return None;
        };
        let mut value = self.values.named(&there, at)?;
        for name in names {
            value = self.values.member(&value, name)?;
        }
        // What is taken from a class by its name is never a member that overrides it.
        let above = &self.asked.kin.above.classes;
        let can_be_below = !matches!(value, Value::Class(_));
        let is_owner =
            |class: &Spot| self.asked.owns(class) || can_be_below && above.contains(class);
        self.values.is_of(&value, name, is_owner)
    }

    /// Can a longer path that ends like this lead to what was asked: `"cart.total"` to `total` in `shop/cart.py`? Django
    /// knows `Order` in `shop/models.py` as `shop.Order`.
    fn can_be_end(&self, above: &[&str], name: &str) -> bool {
        self.modules.iter().any(|path| {
            let parts: Vec<_> = module_path(path).split('/').collect();
            let is_label = self.asked.is_class && above.len() == 1 && parts.contains(&above[0]);
            let own = || self.origins.own(path, name);
            (parts.ends_with(above) || is_label)
                && own().is_some_and(|own| self.of(&own) != Verdict::Other)
        })
    }

    /// What a place is when the question is about a whole file.
    pub fn of_file(&self, read: &Read, mention: &Mention) -> Verdict {
        let (tokens, token) = (&read.tokens, mention.token);
        let content = || &tokens.source().as_str()[tokens.content(token)];
        let origin = match mention.look {
            Look::Name => match self.origins.at(read, token) {
                Origin::Unclear if self.origins.folder(read, token).is_some() => {
                    return Verdict::Other;
                }
                // A package has the name of a module of its own as soon as somebody has loaded that.
                Origin::Foreign(_)
                    if tokens.role_of(token) == Role::Name
                        && self.is_part(read, tokens.text(token)) =>
                {
                    Origin::Unclear
                }
                Origin::Unclear if tokens.role_of(token) == Role::Attribute => {
                    match self.values.before(read, token - 1) {
                        Some(Value::Module(there)) => {
                            let taken = self
                                .origins
                                .member(&Origin::Module(there), tokens.text(token));
                            taken.unwrap_or(Origin::Unclear)
                        }
                        // `self.cart` is what the class says, also when that holds the module.
                        Some(_) => return Verdict::Other,
                        None => {
                            return self.listed_modules(read, token).unwrap_or(Verdict::Unclear);
                        }
                    }
                }
                origin => origin,
            },
            Look::Dots => {
                let import = tokens.import_at(token);
                import.map_or(Origin::Unclear, |import| self.origins.package(read, import))
            }
            // A package has its modules without an import, too.
            Look::Listed => match self.origins.own(&read.path, content()) {
                Some(own) => own,
                None if self.is_part(read, content()) => return Verdict::Use,
                None => return Verdict::Other,
            },
            // `getattr(shop, "cart")`
            Look::Member => {
                let commas = tokens.beside(token).filter(|at| tokens.is(*at, ","));
                let called = tokens.bracket(token).map(|bracket| tokens.before(bracket));
                // In `setattr(settings, "BACKEND", "cart")` it is a value.
                if commas.count() > 1 && called != Some("attrgetter") {
                    return Verdict::Other;
                }
                let value = tokens.subject(token);
                value.map_or(Origin::Unclear, |value| {
                    self.origins.taken(read, value, content())
                })
            }
            _ => match self.origins.is_type(read, token) {
                Some(true) => self.origins.in_type(read, token, mention.spot.offset),
                Some(false) => return self.of_file_in_path(read, mention),
                None if mention.look == Look::Text => return self.of_file_in_path(read, mention),
                None => Origin::Unclear,
            },
        };
        match self.of(&origin) {
            Verdict::Unclear if mention.look == Look::Member => Verdict::Text,
            verdict => verdict,
        }
    }

    /// In `for route in [web, api]` or a test with the same list of modules,
    /// both can say what `route.app` means even if `route` has no type.
    fn listed_modules(&self, read: &Read, token: usize) -> Option<Verdict> {
        let tokens = &read.tokens;
        let [receiver] = tokens.chain(token - 1)[..] else {
            return None;
        };
        let name = tokens.text(receiver);
        let owners = read.owners(name)?;
        let mut made = owners.made_by(owners.at(receiver)?.by);
        let at = made.next()?;
        if made.next().is_some() {
            return None;
        }
        let (list, after) = if tokens.role_of(at) == Role::Parameter {
            let test = crate::fixtures::asking(tokens, at)?;
            if self.values.decorators(read, test)? != ["pytest.mark.parametrize()"] {
                return None;
            }
            let call = tokens.decorators(test).find(|at| tokens.is(*at, "("))?;
            let first = call + 1;
            if tokens.kind(first) != Some(Kind::Text)
                || tokens.is_bytes(first)
                || &tokens.source().as_str()[tokens.content(first)] != name
                || !tokens.is(first + 1, ",")
            {
                return None;
            }
            (first + 2, ")")
        } else if tokens.before(at) == "for" && tokens.is(at + 1, "in") {
            (at + 2, ":")
        } else {
            return None;
        };
        if !tokens.is(list, "[") {
            return None;
        }
        let end = tokens.end_of_part(list + 1, &["]"])?;
        // With `indirect` the parameter comes from a fixture instead.
        let comma = after == ")" && tokens.is(end + 1, ",");
        if !tokens.is(end + 1 + usize::from(comma), after) {
            return None;
        }
        let mut verdict = None;
        for at in (list + 1..end).step_by(2) {
            if tokens.kind(at) != Some(Kind::Name) || !matches!(tokens.text(at + 1), "," | "]") {
                return None;
            }
            let module @ Origin::Module(_) = self.origins.at(read, at) else {
                return None;
            };
            let member = self.origins.member(&module, tokens.text(token))?;
            let one = self.of(&member);
            if verdict.is_some_and(|known| known != one) {
                return None;
            }
            verdict = Some(one);
        }
        verdict
    }

    /// Does the package that this file makes have one of the asked files under this name?
    fn is_part(&self, read: &Read, name: &str) -> bool {
        let package = Origin::Module(module_path(&read.path).to_owned());
        read.path.name().starts_with("__init__.")
            && self.of(&self.origins.behind(package, &[name])) == Verdict::Use
    }

    /// The same for a text that is a whole path, like `cart` in `"shop.cart.total"`. In one of another form `named` looks
    /// for the file, unless a call gets it to load a module.
    fn of_file_in_path(&self, read: &Read, mention: &Mention) -> Verdict {
        match names_around(read, mention) {
            Some(_) => self.elsewhere(read, mention),
            None if read.tokens.names_module(mention.token) => Verdict::Text,
            None => Verdict::Other,
        }
    }

    /// Can one of the asked files be meant by a name in a path, with what comes behind it? One name alone can be that of
    /// many things: `config.yaml` is nothing in `config.py`. `shop.config` is the file, whatever somebody wants from it.
    fn goes_on(&self, known: Option<Verdict>, parts: &[&str], count: usize) -> bool {
        let is_whole = count > 0 && known == Some(Verdict::Use);
        let mut files = self.asked.modules().iter();
        is_whole
            || parts.get(count + 1).is_none_or(|next| {
                let is_in = |there| {
                    let is_there = self.origins.member(&there, next).is_some();
                    is_there || self.origins.is_given(&there, next)
                };
                is_usual(next) || files.any(|module| is_in(Origin::Module(module.clone())))
            })
    }

    /// The same for a name that is taken from a value: `cart.total`. What a module makes is taken from the module, or from
    /// what stands for it.
    fn behind(&self, read: &Read, token: usize) -> Verdict {
        let origin = match self.values.before(read, token - 1) {
            Some(Value::Module(there)) => Origin::Module(there),
            Some(Value::Foreign(whole)) => Origin::Foreign(whole),
            _ => {
                return match self.values.nature(read, token - 1) {
                    Nature::Thing => Verdict::Other,
                    Nature::Unknown => Verdict::Unknown,
                    Nature::Unclear => Verdict::Unclear,
                };
            }
        };
        let taken = self.origins.member(&origin, read.tokens.text(token));
        taken.map_or(Verdict::Unclear, |origin| self.of(&origin))
    }

    fn verdict(&self, read: &Read, mention: &Mention) -> Verdict {
        if mention.look == Look::Text
            && let Some(known) = self.in_path(read, mention)
        {
            return known;
        }
        let argument = if mention.look == Look::Member {
            self.attribute_argument(read, mention.token)
        } else {
            None
        };
        if argument == Some(false) {
            return Verdict::Other;
        }
        if self.asked.is_member() {
            return self.member(read, mention);
        }
        let (tokens, token) = (&read.tokens, mention.token);
        let content = &tokens.source().as_str()[tokens.content(token)];
        match mention.look {
            Look::Name => {
                // An augmented assignment in a class can read the module name
                // before it binds the class attribute.
                if tokens.is_update(token + 1) {
                    let owners = read.owners(tokens.text(token));
                    let by = owners.as_ref().and_then(|owners| owners.at(token));
                    if by.is_some_and(|place| matches!(place.by, Scope::Class(_))) {
                        return Verdict::Unclear;
                    }
                }
                match self.of(&self.origins.at(read, token)) {
                    Verdict::Unclear if tokens.role_of(token) == Role::Attribute => {
                        self.behind(read, token)
                    }
                    known => known,
                }
            }
            Look::Listed => {
                let own = self.origins.own(&read.path, content);
                own.map_or(Verdict::Other, |own| self.of(&own))
            }
            Look::Type | Look::Quoted | Look::Text => match self.origins.is_type(read, token) {
                Some(true) => self.of(&self.origins.in_type(read, token, mention.spot.offset)),
                Some(false) if mention.look == Look::Text => Verdict::Text,
                Some(false) => Verdict::Other,
                None => Verdict::Unclear,
            },
            // `getattr(cart, "total")`
            Look::Member => {
                let taken = tokens.subject(token);
                let taken = taken.map(|value| self.origins.taken(read, value, content));
                match taken.map_or(Verdict::Unclear, |taken| self.of(&taken)) {
                    Verdict::Use if argument.is_none() => Verdict::Text,
                    other => other,
                }
            }
            Look::Dots
            | Look::Key
            | Look::Module
            | Look::Decorator
            | Look::Request
            | Look::Value => Verdict::Unclear,
        }
    }
}

/// The names of the whole path that a text is, and the number of the one that is meant. Nothing for a text of another form.
fn names_around<'r>(read: &'r Read, mention: &Mention) -> Option<(Vec<&'r str>, usize)> {
    let tokens = &read.tokens;
    let content = tokens.content(mention.token);
    let text = &tokens.source().as_str()[content.clone()];
    let before = text.get(..mention.spot.offset - content.start)?;
    let count = before.matches(['.', ':']).count();
    let parts: Vec<_> = text.split(['.', ':']).collect();
    let is_name = |part: &&str| !part.is_empty() && part.chars().all(in_name);
    parts.iter().all(is_name).then_some((parts, count))
}
