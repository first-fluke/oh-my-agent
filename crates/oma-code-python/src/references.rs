//! Where something is used.
//!
//! Ask `ty` about places where the source leaves a doubt. For fixtures, unresolved imports and quoted members, first ask
//! it about every place with one of the names, and follow from each to the declaration. Check each remaining place on
//! its own. Try unresolved names again with the installed packages and leave them open if those do not help.

mod alone;
mod classes;
mod doubt;
mod entries;
mod kind;
#[cfg(test)]
mod tests;
mod whole;

use std::collections::{BTreeMap, BTreeSet};
use std::mem;
use std::ops::Range;

use oma_code_core::{
    Answer, Context, Found, Open, Place, ProjectPath, Refusal, Symbol, Use, UseKind, Why,
};
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};

use self::classes::Classes;
pub use self::whole::uses as uses_of_files;
use crate::attributes::by_own;
use crate::decorators;
use crate::definition::{UNREACHED, nowhere};
use crate::environment::{Environments, Group, Order, ROUNDS, next_round};
use crate::files::Files;
use crate::fixtures::{asking, is_given};
use crate::influence::Doubts;
use crate::kin;
use crate::meaning::{self, Led, is_of_module};
use crate::mentions::{Asked, Look, Mention, Mentions, Scope, imports, quoted};
use crate::setup::{Setup, Step};
use crate::tokens::{Kind, Role, Tokens};
use crate::ty::{Spot, Target, Ty, Type};
use crate::walk::{About, Unsure};

pub fn references(context: &Context, symbol: &Symbol) -> Answer<Vec<Use>> {
    let files = Files::new(context);
    let mut asked = Asked::new(&files, symbol)?;
    let environments = Environments::new(&files);
    let mut mentions = Mentions::find(&files, &mut asked, &environments)?;
    let (entries, open) = entries::uses(&files, &asked, &mentions, &environments)?;
    mentions.open.extend(open);
    let mut paths = alone::in_paths(&files, &asked, &mentions, &environments)?;
    alone::django::uses(&files, &asked, &mut mentions, &environments, &mut paths)?;
    let root = ProjectPath::root();
    let (step, _) = ROUNDS[0];
    let alike = environments.alike(&files, &mentions.files, &root, step)?;
    let told = if alone::can_be_told(&files, &asked) {
        alone::told(&files, &asked, &mentions, &alike)
    } else {
        None
    };
    let mut search = Search {
        files: &files,
        asked: &asked,
        uses: BTreeSet::new(),
        entries,
        paths,
        open: mentions.open,
        classes: Classes::default(),
        unclear: BTreeMap::new(),
        exact: HashSet::default(),
        modules: mentions.modules,
    };
    let mut rest = Rest::default();
    let list = told.is_none();
    if let Some(told) = told {
        search.uses = told.uses;
        if told.unclear.is_empty() {
            // Only this process has read the files.
            return search.finish(told.open, &[]);
        }
        rest.open = told.open;
        mentions.all = told.unclear;
    }
    if !asked.kin.above.places.is_empty() {
        search.exact = kin::exact(&files, &mentions.files, &alike, &mentions.all);
    }
    let mut names = mentions.names.clone();
    // Nobody searches the files for a name that only its function knows.
    names.insert(asked.name.clone());
    let about = About {
        names: mentions.names,
        fixtures: asked.fixture.is_some(),
    };
    let environments = environments.about(about, mentions.plain);
    // The search order depends on the imports of every file in a group.
    // Keep them all when only some places still need types.
    let mut first = Some((mentions.files.clone(), mentions.all, alike));
    for (round, (step, order)) in ROUNDS.into_iter().enumerate() {
        let (paths, all, alike) = match first.take() {
            Some(first) => first,
            None => {
                let (paths, all) = rest.again(round);
                let alike = environments.alike(&files, &paths, &root, step)?;
                (paths, all, alike)
            }
        };
        for group in environments.groups_of(alike, &paths, order) {
            let inside: BTreeSet<_> = group.numbers.iter().map(|at| &paths[*at]).collect();
            let here = all.iter();
            let here = here.filter(|mention| inside.contains(&mention.spot.path));
            let mut here: Vec<_> = here.cloned().collect();
            if !list && here.is_empty() {
                continue;
            }
            let mut setup = Setup::for_names(&group.modules, step)?;
            if asked.fixture.is_some() {
                setup.know_fixtures()?;
            }
            if order == Order::Own {
                let mut unsure = Vec::new();
                here = search.doubt(&environments.unsure(&group), here, &mut unsure)?;
                rest.put(next_round(round, false, true), unsure);
                if here.is_empty() {
                    continue;
                }
            }
            let mut ty = Ty::begin(context, &root, setup)?;
            // Later everything that is left is asked about by its place.
            if order == Order::Shared {
                if list {
                    search.list(&mut ty, &names, &inside, &all)?;
                }
                search.drop_texts(&mut ty, &mut here)?;
            }
            search.ask(ty, &environments, &group, (round, step), here, &mut rest)?;
        }
    }
    search.finish(rest.open, &mentions.files)
}

struct Search<'q> {
    files: &'q Files<'q>,
    asked: &'q Asked,
    uses: BTreeSet<Spot>,
    /// Those in files that are no Python.
    entries: Vec<Use>,
    /// Those in texts that are the path of something, and what is open there.
    paths: (BTreeSet<Spot>, Vec<Left>),
    open: Vec<Open>,
    classes: Classes,
    /// Attributes that a method sets, and why nobody knows whether its class has them from another one.
    unclear: BTreeMap<Spot, String>,
    /// The places that mean exactly the member that they lead to, and none that overrides it.
    exact: HashSet<Spot>,
    /// The files that declare one of the names or import it.
    modules: Vec<ProjectPath>,
}

/// A place that nobody has explained yet.
struct Left {
    mention: Mention,
    why: Why,
    message: String,
}

/// The places that are still open.
#[derive(Default)]
struct Rest {
    /// In these rounds a `ty` can know more about them.
    rounds: [Vec<Left>; ROUNDS.len()],
    /// Nobody does.
    open: Vec<Left>,
}

impl Rest {
    fn put(&mut self, round: Option<usize>, left: impl IntoIterator<Item = Left>) {
        let all = round.map_or(&mut self.open, |round| &mut self.rounds[round]);
        all.extend(left);
    }

    /// The places to ask about in this round, and their files.
    fn again(&mut self, round: usize) -> (Vec<ProjectPath>, Vec<Mention>) {
        let left = mem::take(&mut self.rounds[round]).into_iter();
        let all: Vec<_> = left.map(|left| left.mention).collect();
        let paths = all.iter().map(|mention| mention.spot.path.clone());
        (paths.collect(), all)
    }
}

impl Left {
    fn new(mention: Mention, why: Why, message: String) -> Self {
        Self {
            mention,
            why,
            message,
        }
    }

    fn text(mention: Mention) -> Self {
        Self::new(mention, Why::Text, "the name is given as text".to_owned())
    }
}

/// The names of a file at some of its tokens.
fn named(
    path: &ProjectPath,
    tokens: &Tokens,
    some: Range<usize>,
    is_meant: impl Fn(&str) -> bool,
) -> Vec<Spot> {
    let is_name =
        |token: &usize| tokens.kind(*token) == Some(Kind::Name) && is_meant(tokens.text(*token));
    let names = some.filter(is_name);
    names
        .map(|token| Spot::new(path, tokens.range(token).start))
        .collect()
}

/// Adds the places that lead to one of these uses, also by way of each other.
fn follow(uses: &mut BTreeSet<Spot>, mut led: Vec<(Spot, Vec<Target>)>) {
    let mut before = 0;
    while uses.len() > before {
        before = uses.len();
        led.retain(|(spot, led)| {
            let mut led = led.iter();
            let is_use =
                led.any(|target| matches!(target, Target::Inside(there) if uses.contains(there)));
            if is_use {
                uses.insert(spot.clone());
            }
            !is_use
        });
    }
}

impl Search<'_> {
    /// The places in these files where one of the names leads to what was asked.
    fn list(
        &mut self,
        ty: &mut Ty,
        names: &BTreeSet<String>,
        inside: &BTreeSet<&ProjectPath>,
        mentions: &[Mention],
    ) -> Result<(), Refusal> {
        let asked = self.asked;
        let mut places = BTreeSet::new();
        for path in inside {
            let tokens = self.files.tokens(path)?;
            // A file that has it by its name can bind the name in more ways than a mention shows. Elsewhere only a
            // mention can lead there. A test gets a fixture by its name alone.
            let is_declaring = asked.declared.iter().any(|spot| spot.path == **path);
            let is_there = |name: &&String| {
                is_declaring
                    || asked.fixture.is_some()
                    || asked.scope == Scope::Module && imports(&tokens, name)
            };
            let there: Vec<_> = names.iter().filter(is_there).collect();
            places.extend(named(path, &tokens, 0..tokens.len(), |name| {
                there.iter().any(|there| *there == name)
            }));
            if asked.kin.below.is_in(path) {
                // The body of a class takes its own members by their bare names.
                let own = (0..tokens.len()).filter(|at| tokens.is(*at, &asked.name));
                let own = own.filter(|at| tokens.before(*at) != "." && tokens.is_in_class(*at));
                places.extend(own.map(|at| Spot::new(path, tokens.range(at).start)));
            }
            if asked.scope == Scope::Local {
                // It has no mentions.
                places.extend(quoted(path, &tokens, &asked.name));
            }
        }
        let mentioned = mentions
            .iter()
            .filter(|mention| inside.contains(&mention.spot.path));
        let leading = mentioned
            .clone()
            .filter(|mention| matches!(mention.look, Look::Name | Look::Type | Look::Quoted));
        places.extend(leading.map(|mention| mention.spot.clone()));
        let places = Vec::from_iter(places);
        let mut found = ty.definitions(&places)?;
        self.count_above(&places, &mut found);
        let mentioned: HashSet<_> = mentioned.map(|mention| &mention.spot).collect();
        let mut led = Vec::new();
        for (spot, found) in places.into_iter().zip(found) {
            match found {
                Ok(found) => led.push((spot, found)),
                // Somebody asks about a mention once more, and says why it is open.
                Err(_) if mentioned.contains(&spot) => {}
                Err(why) => {
                    let tokens = self.files.tokens(&spot.path)?;
                    let at = tokens.source().position(spot.offset);
                    let open = Open::at(spot.path.clone(), at, Why::Undecided, why);
                    self.open.push(open);
                }
            }
        }
        let mut uses = asked.kin.below.places.clone();
        uses.extend(asked.declared.iter().cloned());
        follow(&mut uses, led);
        // Another file can see other modules than this `ty` does.
        uses.retain(|spot| inside.contains(&spot.path));
        // Where a file binds the same name in more than one place (e.g. `from old import X` in one branch and
        // `from new import Y as X` in the other), a place can lead to both; let `explain` check them. It looks at
        // mentions, and what stands in a function for a name of that function is none.
        if asked.scope == Scope::Module {
            let mut bound = HashMap::default();
            let mut deferred = Vec::new();
            for spot in &uses {
                if asked.declared.contains(spot) {
                    continue;
                }
                let tokens = self.files.tokens(&spot.path)?;
                let Some(token) = tokens.at(spot.offset) else {
                    continue;
                };
                let name = tokens.text(token);
                let bound = bound
                    .entry((&spot.path, name.to_owned()))
                    .or_insert_with(|| tokens.bound(name));
                if bound.is_elsewhere(token) {
                    deferred.push(spot.clone());
                }
            }
            for spot in deferred {
                uses.remove(&spot);
            }
        }
        self.drop_names_of_modules(ty, &mut uses)?;
        let first = &asked.declared[0];
        let tokens = self.files.tokens(&first.path)?;
        let is_imported = tokens.imports().iter().any(|import| {
            let mut names = import.names.iter();
            let is_same = |(parts, alias): &(Vec<usize>, Option<usize>)| {
                tokens.is(alias.unwrap_or(parts[0]), &asked.name)
            };
            import.star || names.any(is_same)
        });
        // The same name comes from elsewhere as well, and a place can lead to both.
        let is_mixed = is_imported && !matches!(asked.scope, Scope::Member(_));
        let others = mentions.iter().map(|mention| &mention.spot);
        // Places that nobody has asked about here can hold it as well, and so can `total = total` in the body of a class.
        let is_hidden = |spot: &&Spot| {
            let tokens = self.files.tokens(&spot.path);
            tokens.is_ok_and(|tokens| tokens.is_read_by_class(spot.offset))
        };
        let others = others.filter(|spot| !inside.contains(&spot.path) || is_hidden(spot));
        if is_mixed || self.is_held(uses.iter().chain(others))? {
            let all: Vec<_> = uses.iter().cloned().collect();
            let mut tests = Vec::new();
            for (spot, led) in all.iter().zip(self.definitions(ty, &all)?) {
                let led = led.unwrap_or_default();
                if led.iter().any(|target| self.is_ours(target)) {
                    tests.extend(self.test_from(spot)?);
                    continue;
                }
                // A name between quotes leads nowhere.
                let is_text = led.is_empty() && self.called(spot)?.is_none();
                let is_in_test = |target: &Target| match target {
                    Target::Inside(at) => {
                        tests.iter().rev().any(|test: &Range<_>| test.contains(at))
                    }
                    _ => false,
                };
                if !is_text && !led.iter().any(is_in_test) {
                    uses.remove(spot);
                }
            }
        }
        self.uses.extend(uses);
        Ok(())
    }

    /// The rest of a test, from the parameter that asks for the fixture. All that is done with the fixture there leads to
    /// this parameter, or to what the test makes of it.
    fn test_from(&self, parameter: &Spot) -> Result<Option<Range<Spot>>, Refusal> {
        let tokens = self.files.tokens(&parameter.path)?;
        let Some(token) = tokens.at(parameter.offset) else {
            return Ok(None);
        };
        if self.asked.fixture.is_none() || tokens.role_of(token) != Role::Parameter {
            return Ok(None);
        }
        let last = tokens.inside(token).end - 1;
        let end = Spot::new(&parameter.path, tokens.range(last).end);
        Ok(Some(parameter.clone()..end))
    }

    /// Leaves out the names in the body of a class that mean one of the module, because the class does not have its own
    /// yet.
    fn drop_names_of_modules(&self, ty: &mut Ty, uses: &mut BTreeSet<Spot>) -> Result<(), Refusal> {
        if !self.asked.is_member() {
            return Ok(());
        }
        let below = &self.asked.kin.below.places;
        let own = self.asked.declared.iter().chain(below).cloned();
        let own: Vec<_> = own.map(Target::Inside).collect();
        let mut names = Vec::new();
        for spot in &*uses {
            if is_of_module(self.files, spot, &own)? {
                names.push(spot.clone());
            }
        }
        let mut led = ty.definitions(&names)?;
        let mut ends = names.clone();
        meaning::of_modules(ty, self.files, &mut ends, &mut led)?;
        for (name, end) in names.iter().zip(ends) {
            if *name != end {
                uses.remove(name);
            }
        }
        Ok(())
    }

    /// Asks what the name means at these places, and believes it where the imports lead to what they mean.
    fn ask(
        &mut self,
        mut ty: Ty,
        environments: &Environments,
        group: &Group,
        (round, step): (usize, Step),
        mentions: Vec<Mention>,
        rest: &mut Rest,
    ) -> Result<(), Refusal> {
        let is_last = step == Step::Real || group.modules.installed.is_none();
        let (mut left, mut texts) = self.explain(&mut ty, &mentions, is_last)?;
        if is_last {
            left = self.explain_decorated(&mut ty, left)?;
        }
        self.explain_own(&mut ty, &mentions, &mut left)?;
        let checked = environments.check(group, ty.seen()?);
        if !checked.unsure.is_empty() {
            let mut unsure = Vec::new();
            self.doubt(&checked.unsure, mentions, &mut unsure)?;
            // What was learned about classes can be wrong as well.
            self.classes.forget();
            let spots: HashSet<_> = unsure.iter().map(|left| &left.mention.spot).collect();
            left.retain(|left| !spots.contains(&left.mention.spot));
            texts.retain(|left| !spots.contains(&left.mention.spot));
            for left in unsure {
                let needs_order = checked.again.contains(&left.mention.spot.path);
                rest.put(next_round(round, needs_order, true), [left]);
            }
        }
        let known = (self.asked, &*self.modules);
        alone::resolve_texts(self.files, known, group, &mut texts, &mut self.uses);
        rest.open.extend(texts);
        if is_last {
            alone::resolve_texts(self.files, known, group, &mut left, &mut self.uses);
            let missing = group.missing();
            for left in &mut left {
                if left.why == Why::Untyped
                    && let Some(message) = missing.at(&left.mention.spot)
                {
                    (left.why, left.message) = (Why::Missing, message);
                }
            }
            rest.open.extend(left);
        } else {
            rest.put(next_round(round, false, true), left);
        }
        Ok(())
    }

    /// Asks once more about values of attributes that a class and one above it both set.
    fn explain_own(
        &mut self,
        ty: &mut Ty,
        mentions: &[Mention],
        left: &mut Vec<Left>,
    ) -> Result<(), Refusal> {
        if !self.asked.is_member() {
            return Ok(());
        }
        let named = mentions.iter();
        let named = named.filter(|mention| mention.look == Look::Name);
        let spots: Vec<_> = named.map(|mention| mention.spot.clone()).collect();
        let ask = |ty: &mut Ty, spots: &[Spot]| self.definitions(ty, spots);
        for (number, led) in by_own(ty, self.files, &spots, &self.asked.name, ask)? {
            let spot = &spots[number];
            if self.lost(&led)?.is_some() {
                continue;
            }
            left.retain(|left| left.mention.spot != *spot);
            if led.iter().any(|target| self.is_ours(target)) {
                self.uses.insert(spot.clone());
            } else {
                self.uses.remove(spot);
            }
        }
        Ok(())
    }

    /// Asks once more about the values that `ty` does not know, when a decorator can hide what they are.
    fn explain_decorated(&mut self, ty: &mut Ty, left: Vec<Left>) -> Result<Vec<Left>, Refusal> {
        let left = left.into_iter();
        let (untyped, others): (Vec<_>, Vec<_>) = left.partition(|left| left.why == Why::Untyped);
        let spots = untyped.iter().map(|left| left.mention.spot.clone());
        let spots: Vec<_> = spots.collect();
        if spots.is_empty() {
            return Ok(untyped.into_iter().chain(others).collect());
        }
        let Some(before) = decorators::reveal(ty, self.files, &spots)? else {
            return Ok(untyped.into_iter().chain(others).collect());
        };
        let mentions: Vec<_> = untyped.into_iter().map(|left| left.mention).collect();
        let explained = self.explain(ty, &mentions, true);
        decorators::restore(ty, before)?;
        let (still, texts) = explained?;
        Ok(still.into_iter().chain(texts).chain(others).collect())
    }

    /// Takes out the places where a name can mean something else than `ty` says, and gives back the other mentions.
    fn doubt(
        &mut self,
        unsure: &HashMap<ProjectPath, Unsure>,
        mentions: Vec<Mention>,
        left: &mut Vec<Left>,
    ) -> Result<Vec<Mention>, Refusal> {
        if unsure.is_empty() {
            return Ok(mentions);
        }
        let doubts = Doubts::new(self.files, unsure)?;
        let mut sure = Vec::new();
        for mention in mentions {
            match doubts.at(&mention.spot).cloned() {
                Some((why, message)) => {
                    self.uses.remove(&mention.spot);
                    left.push(Left::new(mention, why, message));
                }
                None => sure.push(mention),
            }
        }
        // A use under a name that an import gives is no mention.
        let uses = self.uses.iter();
        let others = uses.filter_map(|spot| Some((spot.clone(), doubts.at(spot)?.clone())));
        for (spot, (why, message)) in others.collect::<Vec<_>>() {
            self.uses.remove(&spot);
            let token = self.files.tokens(&spot.path)?.at(spot.offset);
            let (token, look) = (token.unwrap_or_default(), Look::Name);
            let mention = Mention { spot, token, look };
            left.push(Left::new(mention, why, message));
        }
        Ok(sure)
    }

    /// Leaves out the texts that are no types. They lead nowhere, but `ty` knows what they are, unlike a type that it does
    /// not find.
    fn drop_texts(&self, ty: &mut Ty, mentions: &mut Vec<Mention>) -> Result<(), Refusal> {
        let is_quoted = |mention: &&Mention| mention.look == Look::Quoted;
        let quoted = mentions.iter().filter(is_quoted);
        let others = quoted.filter(|mention| !self.uses.contains(&mention.spot));
        let others: Vec<_> = others.map(|mention| mention.spot.clone()).collect();
        if others.is_empty() {
            return Ok(());
        }
        let led = ty.definitions(&others)?;
        let known = led.into_iter().zip(ty.types(&others)?);
        let texts = others.iter().zip(known).filter(|(_, (led, types))| {
            led.as_deref() == Ok(&[])
                && matches!(types.as_deref(), Ok([Type::Class(Target::Outside(..))]))
        });
        let texts: HashSet<_> = texts.map(|(spot, _)| spot).collect();
        mentions.retain(|mention| !texts.contains(&mention.spot));
        Ok(())
    }

    /// Can something else hold the function that was asked? Then one of its uses is no call.
    fn is_held<'s>(&self, uses: impl Iterator<Item = &'s Spot>) -> Result<bool, Refusal> {
        if !self.asked.is_function || self.asked.fixture.is_some() {
            return Ok(false);
        }
        for spot in uses {
            let tokens = self.files.tokens(&spot.path)?;
            if let Some(name) = tokens.at(spot.offset)
                && matches!(tokens.role_of(name), Role::Name | Role::Attribute)
                && !tokens.is(name + 1, "(")
                && !tokens.is(tokens.statement(name), "@")
            {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// The name at this place, if it is called there.
    fn called(&self, spot: &Spot) -> Result<Option<usize>, Refusal> {
        let tokens = self.files.tokens(&spot.path)?;
        let name = tokens.at(spot.offset);
        Ok(name.filter(|name| tokens.is(name + 1, "(")))
    }

    /// Where the names at these places lead. When something else can hold the function, a call of it leads to both.
    fn definitions(&self, ty: &mut Ty, spots: &[Spot]) -> Result<Led, Refusal> {
        let mut all = meaning::definitions(ty, self.files, spots)?;
        self.count_above(spots, &mut all);
        let is_held = |led: &[Target]| {
            let inside = led.iter();
            let inside = inside.filter(|target| matches!(target, Target::Inside(_)));
            let ours = inside.clone().filter(|target| self.is_ours(target)).count();
            self.asked.is_function && ours > 0 && ours < inside.count()
        };
        let ask = |ty: &mut Ty, spots: &[Spot]| {
            let mut led = ty.definitions(spots)?;
            self.count_above(spots, &mut led);
            Ok(led)
        };
        meaning::without_calls(ty, self.files, spots, &mut all, is_held, ask)?;
        Ok(all)
    }

    /// Whatever leads to a member that the asked one overrides can end in the asked one, so it leads there. That is not so for
    /// `super().total`, which means exactly the one above.
    fn count_above(&self, spots: &[Spot], all: &mut Led) {
        let above = &self.asked.kin.above.places;
        if above.is_empty() {
            return;
        }
        let others = spots.iter().zip(all);
        // Where the one above is declared it leads to itself.
        let others = others.filter(|(spot, _)| !self.exact.contains(spot) && !above.contains(spot));
        for (_, led) in others {
            for target in led.iter_mut().flatten() {
                if matches!(target, Target::Inside(spot) if above.contains(spot)) {
                    *target = Target::Inside(self.asked.declared[0].clone());
                }
            }
        }
    }

    pub(super) fn is_ours(&self, target: &Target) -> bool {
        matches!(target, Target::Inside(spot) if self.asked.declares(spot) || self.uses.contains(spot))
    }

    /// Finds out what the name means at the places that are no uses yet. Gives back those that are still open, and names
    /// that are given as text, about which no package says more.
    fn explain(
        &mut self,
        ty: &mut Ty,
        mentions: &[Mention],
        is_last: bool,
    ) -> Result<(Vec<Left>, Vec<Left>), Refusal> {
        self.classes.forget_open();
        self.unclear.clear();
        let (mut left, mut named_texts) = (Vec::new(), Vec::new());
        let others = mentions.iter();
        let others = others.filter(|mention| !self.uses.contains(&mention.spot));
        let others = others.cloned();
        let (named, mut texts): (Vec<_>, Vec<_>) = others.partition(|mention| {
            matches!(
                mention.look,
                Look::Name | Look::Type | Look::Quoted | Look::Key | Look::Text
            )
        });
        // On an `as` import alias `ty` returns declarations of every binding with that alias name in the file; query
        // the imported name right before `as` instead so another branch's import is never mixed in.
        let mut spots = Vec::with_capacity(named.len());
        for mention in &named {
            let tokens = self.files.tokens(&mention.spot.path)?;
            let query = if tokens.role_of(mention.token) == Role::Import
                && let Some(target) = tokens.import_alias_target(mention.token)
            {
                Spot::new(&mention.spot.path, tokens.range(target).start)
            } else {
                mention.spot.clone()
            };
            spots.push(query);
        }
        let led = self.definitions(ty, &spots)?;
        self.find_inherited(ty, led.iter().flatten().flatten())?;
        let (mut unknown, mut requests, mut parameters) = (Vec::new(), Vec::new(), Vec::new());
        let (mut mixed, mut live_other) = (Vec::new(), Vec::new());
        // Only classes and functions appear as targets of `textDocument/typeDefinition`; a variable's type is its
        // value's class (e.g. `NoneType` for `winreg = None`), never the variable declaration itself.
        let can_narrow_by_type =
            (self.asked.is_class || self.asked.is_function) && !self.asked.is_member();
        for (mention, led) in named.into_iter().zip(led) {
            match led {
                Err(message) => left.push(Left::new(mention, Why::Undecided, message)),
                Ok(led) if led.is_empty() => unknown.push(mention),
                Ok(led) if led.iter().any(|target| self.is_ours(target)) => {
                    let has_others = led.iter().any(|target| !self.is_ours(target));
                    if has_others && can_narrow_by_type {
                        mixed.push((mention, led));
                    } else {
                        let tokens = self.files.tokens(&mention.spot.path)?;
                        if tokens.role_of(mention.token) == Role::Parameter {
                            parameters.push(mention.spot.clone());
                        }
                        self.uses.insert(mention.spot);
                    }
                }
                Ok(led) => {
                    if is_of_module(self.files, &mention.spot, &led)? {
                        let look = Look::Module;
                        texts.push(Mention { look, ..mention });
                    } else if let Some((why, message)) = self.lost(&led)? {
                        left.push(Left::new(mention, why, message));
                    } else if self.can_be_request(&mention, &led)? {
                        requests.push(mention.spot);
                    } else {
                        live_other.push(mention);
                    }
                }
            }
        }
        let mut unreached_mixed = Vec::new();
        if !mixed.is_empty() {
            let mixed_spots: Vec<_> = mixed.iter().map(|(m, _)| m.spot.clone()).collect();
            for ((mention, led), tdefs) in mixed.into_iter().zip(ty.type_definitions(&mixed_spots)?)
            {
                let tdefs = tdefs.unwrap_or_default();
                if tdefs.iter().any(|target| ty.is_never(target)) {
                    let item = Left::new(mention, Why::Undecided, UNREACHED.to_owned());
                    unreached_mixed.push((item, led));
                } else if self.targets_overlap(&tdefs, &led) {
                    if tdefs.iter().any(|target| self.is_ours(target)) {
                        let tokens = self.files.tokens(&mention.spot.path)?;
                        if tokens.role_of(mention.token) == Role::Parameter {
                            parameters.push(mention.spot.clone());
                        }
                        self.uses.insert(mention.spot);
                    } else {
                        live_other.push(mention);
                    }
                } else {
                    let tokens = self.files.tokens(&mention.spot.path)?;
                    if tokens.role_of(mention.token) == Role::Parameter {
                        parameters.push(mention.spot.clone());
                    }
                    self.uses.insert(mention.spot);
                }
            }
        }
        left.extend(self.in_dead_branches(ty, live_other)?);
        // Nothing but `ty` finds what a test does with its fixture. In another file it can be another fixture.
        let paths: HashSet<_> = parameters.iter().map(|spot| &spot.path).collect();
        let used = self.used(ty, &parameters)?.into_iter();
        self.uses
            .extend(used.filter(|spot| paths.contains(&spot.path)));
        left.extend(self.requests(ty, &requests)?);
        let mut doubts = self.look_around(ty, unknown)?;
        doubts.extend(self.in_texts(ty, texts)?);
        let mut untyped = Vec::new();
        for (doubt, value) in doubts {
            match value {
                None if doubt.why == Why::Text => named_texts.push(doubt),
                Some(_) if is_last => untyped.push((doubt, value)),
                None if is_last && doubt.why == Why::Untyped => untyped.push((doubt, value)),
                _ => left.push(doubt),
            }
        }
        left.extend(self.by_types(ty, untyped)?);
        left.extend(self.in_unreached_mixed(ty, unreached_mixed)?);
        Ok((left, named_texts))
    }

    /// Why it is not known what these targets are: one of them is an import that nobody can follow, and it does
    /// not lead out of the project, or an attribute that its class can have from another one.
    fn lost(&self, led: &[Target]) -> Result<Option<(Why, String)>, Refusal> {
        for target in led {
            if let Target::Inside(spot) = target {
                if let Some(message) = self.unclear.get(spot) {
                    return Ok(Some((Why::Untyped, message.clone())));
                }
                let tokens = self.files.tokens(&spot.path)?;
                if let Some(token) = tokens.at(spot.offset)
                    && !self.files.is_foreign(&tokens, token)?
                    && let Some(message) = nowhere(&tokens, spot.offset)
                {
                    return Ok(Some((Why::Missing, message)));
                }
            }
        }
        Ok(None)
    }

    /// Could this parameter ask pytest for the fixture, although it is nothing but a parameter for `ty`? That goes by
    /// the usual names of tests, and by the usual decorators, and a project can have others.
    fn can_be_request(&self, mention: &Mention, led: &[Target]) -> Result<bool, Refusal> {
        let Mention { spot, token, .. } = mention;
        if self.asked.fixture.is_none() || *led != [Target::Inside(spot.clone())] {
            return Ok(false);
        }
        let tokens = self.files.tokens(&spot.path)?;
        let sees_it = self.can_be_seen(&spot.path)
            && (!self.asked.is_member() || tokens.class_around(*token).is_some());
        let Some(function) = asking(&tokens, *token).filter(|_| sees_it) else {
            return Ok(false);
        };
        Ok(!is_given(&tokens, function, tokens.text(*token)))
    }

    /// Can a test in this file ask for the fixture?
    fn can_be_seen(&self, path: &ProjectPath) -> bool {
        let own = self.asked.declared[..1].iter();
        let mut all = own.chain(&self.asked.kin.below.places);
        all.any(
            |Spot {
                 path: declaring, ..
             }| match declaring.name() {
                "conftest.py" => path.is_within(&declaring.folder()),
                name if name.starts_with("test_") || name.ends_with("_test.py") => {
                    path == declaring
                }
                // It can be a plugin.
                _ => true,
            },
        )
    }

    /// These parameters, and all that is done with them.
    fn used(&self, ty: &mut Ty, parameters: &[Spot]) -> Result<BTreeSet<Spot>, Refusal> {
        let mut places = BTreeSet::new();
        for spot in parameters {
            let tokens = self.files.tokens(&spot.path)?;
            if let Some(parameter) = tokens.at(spot.offset) {
                let function = tokens.inside(parameter);
                let same = |name: &str| tokens.is(parameter, name);
                places.extend(named(&spot.path, &tokens, function, same));
            }
        }
        let places = Vec::from_iter(places);
        let found = ty.definitions(&places)?.into_iter();
        let led = places.into_iter().zip(found.map(Result::unwrap_or_default));
        let mut uses = parameters.iter().cloned().collect();
        follow(&mut uses, led.collect());
        Ok(uses)
    }

    /// If these parameters ask for the fixture, everything is a use that is done with them.
    fn requests(&self, ty: &mut Ty, spots: &[Spot]) -> Result<Vec<Left>, Refusal> {
        let mut left = Vec::new();
        for spot in self.used(ty, spots)? {
            let tokens = self.files.tokens(&spot.path)?;
            let Some(token) = tokens.at(spot.offset) else {
                continue;
            };
            let name = tokens.text(token);
            let message = format!("nobody knows whether `{name}` asks pytest for the fixture here");
            let look = Look::Name;
            let mention = Mention { spot, token, look };
            left.push(Left::new(mention, Why::Undecided, message));
        }
        Ok(left)
    }

    /// `ty` takes the parameter of a test for the fixture with its name, also where the test says what it gets.
    fn drop_given(&mut self) -> Result<(), Refusal> {
        let mut tests = Vec::new();
        for spot in &self.uses {
            let tokens = self.files.tokens(&spot.path)?;
            let token = tokens.at(spot.offset).unwrap_or_default();
            let bracket = tokens.bracket(token);
            if let Some(test) = bracket.and_then(|bracket| tokens.function(bracket))
                && is_given(&tokens, test, tokens.text(token))
            {
                let at = tokens.source().position(tokens.range(test).start);
                let outline = self.files.outline(&spot.path)?;
                let test = outline.all().iter().find(|one| one.place.at == at);
                tests.extend(test.map(|test| (spot.path.clone(), test.start_line..=test.end_line)));
            }
        }
        for (path, lines) in tests {
            let tokens = self.files.tokens(&path)?;
            let line = |spot: &Spot| tokens.source().position(spot.offset).line();
            self.uses
                .retain(|spot| spot.path != path || !lines.contains(&line(spot)));
        }
        Ok(())
    }

    /// Puts it into the answer as open.
    fn name(&mut self, left: Left) -> Result<(), Refusal> {
        let Spot { path, offset } = left.mention.spot;
        let at = self.files.tokens(&path)?.source().position(offset);
        self.open.push(Open::at(path, at, left.why, left.message));
        Ok(())
    }

    /// `ty` has read the files that it `searched` from the disk, and it can have seen another state of them.
    fn finish(mut self, mut left: Vec<Left>, searched: &[ProjectPath]) -> Answer<Vec<Use>> {
        if self.asked.fixture.is_some() {
            self.drop_given()?;
        }
        let (mut paths, open) = mem::take(&mut self.paths);
        let kin = &self.asked.kin;
        paths.extend(kin.below.places.iter().chain(&kin.above.places).cloned());
        let declared = &self.asked.declared;
        if self.asked.is_member() {
            paths.extend(declared.iter().cloned());
        }
        left.retain(|left| !paths.contains(&left.mention.spot));
        self.uses.extend(paths);
        let known: HashSet<_> = left.iter().map(|left| left.mention.spot.clone()).collect();
        let is_known = |spot: &Spot| known.contains(spot) || self.uses.contains(spot);
        left.extend(
            open.into_iter()
                .filter(|left| !is_known(&left.mention.spot)),
        );
        let mut uses = Vec::new();
        for spot in &self.uses {
            let tokens = self.files.tokens(&spot.path)?;
            let kind = if declared.contains(spot) {
                // Leave out the asked place itself and the name in `@fixture(name="...")`.
                if !self.asked.is_member()
                    || spot == &declared[0]
                    || tokens.role(spot.offset) == Role::Text
                {
                    continue;
                }
                UseKind::Declaration
            } else {
                match tokens.at(spot.offset) {
                    Some(token) => kind::kind(&tokens, token, self.asked),
                    None if tokens.piece(spot.offset).is_some() => UseKind::Text,
                    None => UseKind::Use,
                }
            };
            let place = Place {
                path: spot.path.clone(),
                at: tokens.source().position(spot.offset),
            };
            uses.push(Use { place, kind });
        }
        uses.append(&mut self.entries);
        uses.sort();
        for left in left {
            self.name(left)?;
        }
        self.open.extend(self.files.context.changed(searched));
        self.open
            .sort_by(|a, b| (&a.path, a.at).cmp(&(&b.path, b.at)));
        Ok(Found::new(uses, self.open))
    }
}
