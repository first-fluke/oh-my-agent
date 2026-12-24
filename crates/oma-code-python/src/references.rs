//! Where something is used.
//!
//! `ty` lists the uses that it can connect with the declaration. Everything else with the name is looked at one by one:
//! where does it lead? To the declaration after all, to something else, or nowhere. What leads nowhere is asked
//! again with the installed packages, and named as open when these do not help.

mod classes;
mod doubt;
#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};

use oma_code_core::{
    Answer, Context, Found, Open, Place, ProjectPath, Refusal, Symbol, Use, UseKind, Why,
};

use self::classes::Classes;
use crate::definition::nowhere;
use crate::environment::{Environments, Modules};
use crate::files::Files;
use crate::fixtures::{fixture_name, is_given};
use crate::mentions::{Asked, Look, Mention, Mentions, Scope};
use crate::setup::{Setup, Step};
use crate::tokens::Role;
use crate::ty::{Spot, Target, Ty};

pub fn references(context: &Context, symbol: &Symbol) -> Answer<Vec<Use>> {
    // It gets up while the files are searched.
    let mut ready = Some(Ty::start(context, None)?);
    let files = Files::new(context);
    let asked = Asked::new(&files, symbol)?;
    let mentions = Mentions::find(&files, &asked)?;
    let environments = Environments::new(&files);
    let setup = |modules: &Modules, step| {
        let mut setup = Setup::for_names(modules, step)?;
        if asked.fixture.is_some() {
            setup.know_fixtures()?;
        }
        Ok::<_, Refusal>(setup)
    };
    let mut search = Search {
        files: &files,
        asked: &asked,
        uses: BTreeSet::new(),
        open: mentions.open,
        classes: Classes::default(),
        unclear: BTreeMap::new(),
    };
    let (mut left, mut still) = (Vec::new(), Vec::new());
    for (modules, numbers) in environments.groups(&mentions.files, Step::Hidden)? {
        let inside: BTreeSet<_> = numbers.iter().map(|at| &mentions.files[*at]).collect();
        let mut setup = setup(&modules, Step::Hidden)?;
        let declaring = asked.declared.iter().map(|spot| &spot.path);
        setup.search_in(inside.iter().copied().chain(declaring));
        let mut ty = match ready.take() {
            Some(ty) => ty,
            None => Ty::start(context, None)?,
        };
        ty.begin(&ProjectPath::root(), setup)?;
        search.list(&mut ty, &mentions.renamed, &inside)?;
        let here = mentions.all.iter();
        let here = here.filter(|mention| inside.contains(&mention.spot.path));
        let is_last = modules.installed.is_none();
        let rest = search.explain(&mut ty, here.cloned().collect(), is_last)?;
        if is_last { &mut still } else { &mut left }.extend(rest);
    }
    let paths = left.iter().map(|left| left.mention.spot.path.clone());
    let paths: Vec<_> = paths.collect();
    for (modules, numbers) in environments.groups(&paths, Step::Real)? {
        let mentions = numbers.iter().map(|at| left[*at].mention.clone()).collect();
        let setup = setup(&modules, Step::Real)?;
        let mut ty = Ty::start(context, setup.environment.as_deref())?;
        ty.begin(&ProjectPath::root(), setup)?;
        still.extend(search.explain(&mut ty, mentions, true)?);
    }
    search.finish(still, &mentions.files)
}

struct Search<'q> {
    files: &'q Files<'q>,
    asked: &'q Asked,
    uses: BTreeSet<Spot>,
    open: Vec<Open>,
    classes: Classes,
    /// Attributes that a method sets, and why nobody knows whether its class has them from another one.
    unclear: BTreeMap<Spot, String>,
}

/// A place that nobody has explained yet.
struct Left {
    mention: Mention,
    why: Why,
    message: String,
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

impl Search<'_> {
    /// What `ty` lists in these files, also for the names that imports give.
    fn list(
        &mut self,
        ty: &mut Ty,
        renamed: &[Spot],
        inside: &BTreeSet<&ProjectPath>,
    ) -> Result<(), Refusal> {
        let asked = self.asked;
        let led = ty.definitions(renamed)?;
        let led = renamed.iter().zip(led).filter(|(_, led)| {
            let led = led.as_deref().unwrap_or_default();
            led.iter().any(|target| self.is_ours(target))
        });
        let mut ask: Vec<_> = led.map(|(spot, _)| spot.clone()).collect();
        // One of the declarations in a file stands for the others, as far as `ty` takes them together.
        let mut paths = BTreeSet::new();
        let declared = asked.declared.iter();
        ask.extend(declared.filter(|spot| paths.insert(&spot.path)).cloned());
        let mut uses = BTreeSet::new();
        let mut done = BTreeSet::new();
        while !ask.is_empty() {
            let found = ty.references(&ask)?;
            for (spot, found) in ask.iter().zip(found) {
                match found {
                    Ok(found) => uses.extend(found.into_iter().filter_map(|target| match target {
                        Target::Inside(spot) => Some(spot),
                        Target::Module(_) | Target::Outside(..) => None,
                    })),
                    Err(why) => {
                        let tokens = self.files.tokens(&spot.path)?;
                        let at = tokens.source().position(spot.offset);
                        let open = Open::at(spot.path.clone(), at, Why::Undecided, why);
                        self.open.push(open);
                    }
                }
            }
            done.extend(ask);
            let others = asked.declared.iter();
            ask = others
                .filter(|spot| !uses.contains(*spot) && !done.contains(*spot))
                .cloned()
                .collect();
        }
        // Another file can see other modules than this `ty` does.
        uses.retain(|spot| inside.contains(&spot.path));
        let first = &asked.declared[0];
        let tokens = self.files.tokens(&first.path)?;
        let is_imported = tokens.imports().iter().any(|import| {
            let mut names = import.names.iter();
            let is_same = |(parts, alias): &(Vec<usize>, Option<usize>)| {
                tokens.is(alias.unwrap_or(parts[0]), &asked.name)
            };
            import.star || names.any(is_same)
        });
        if is_imported && !matches!(asked.scope, Scope::Member(_)) {
            // The same name comes from elsewhere as well, and `ty` has listed the uses of both.
            let all: Vec<_> = uses.into_iter().collect();
            let led = ty.definitions(&all)?;
            let ours = all.into_iter().zip(led).filter(|(_, led)| {
                let led = led.as_deref().unwrap_or_default();
                led.is_empty() || led.iter().any(|target| self.is_ours(target))
            });
            uses = ours.map(|(spot, _)| spot).collect();
        }
        self.uses.extend(uses);
        Ok(())
    }

    fn is_ours(&self, target: &Target) -> bool {
        matches!(target, Target::Inside(spot) if self.asked.declared.contains(spot) || self.uses.contains(spot))
    }

    /// Asks what the name means at the places that are not listed. Gives back those that are still open.
    fn explain(
        &mut self,
        ty: &mut Ty,
        mentions: Vec<Mention>,
        is_last: bool,
    ) -> Result<Vec<Left>, Refusal> {
        self.classes.forget_open();
        self.unclear.clear();
        let mut left = Vec::new();
        let others = mentions.into_iter();
        let others = others.filter(|mention| !self.uses.contains(&mention.spot));
        let (named, texts): (Vec<_>, Vec<_>) = others.partition(|mention| {
            matches!(
                mention.look,
                Look::Name | Look::Type | Look::Key | Look::Text
            )
        });
        let spots: Vec<_> = named.iter().map(|mention| mention.spot.clone()).collect();
        let led = ty.definitions(&spots)?;
        self.find_inherited(ty, led.iter().flatten().flatten())?;
        let (mut unknown, mut requests) = (Vec::new(), Vec::new());
        for (mention, led) in named.into_iter().zip(led) {
            match led {
                Err(message) => left.push(Left::new(mention, Why::Undecided, message)),
                Ok(led) if led.is_empty() => unknown.push(mention),
                Ok(led) if led.iter().any(|target| self.is_ours(target)) => {
                    self.uses.insert(mention.spot);
                }
                Ok(led) => {
                    if let Some((why, message)) = self.lost(&led)? {
                        left.push(Left::new(mention, why, message));
                    } else if self.can_be_request(&mention, &led)? {
                        requests.push(mention.spot);
                    }
                }
            }
        }
        left.extend(self.requests(ty, &requests)?);
        let mut doubts = self.look_around(ty, unknown)?;
        doubts.extend(self.in_texts(ty, texts)?);
        let mut untyped = Vec::new();
        for (doubt, value) in doubts {
            match value {
                Some(value) if is_last => untyped.push((doubt, value)),
                // The packages do not say more about it.
                None if doubt.why == Why::Text => self.name(doubt)?,
                _ => left.push(doubt),
            }
        }
        left.extend(self.by_types(ty, untyped)?);
        Ok(left)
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
        let bracket = tokens.bracket(*token);
        let Some(function) = bracket.and_then(|bracket| tokens.function(bracket)) else {
            return Ok(false);
        };
        let is_test = tokens.text(function).starts_with("test");
        let can_ask = is_test || fixture_name(&tokens, function).is_some();
        Ok(sees_it && can_ask && !is_given(&tokens, function, tokens.text(*token)))
    }

    /// Can a test in this file ask for the fixture?
    fn can_be_seen(&self, path: &ProjectPath) -> bool {
        let declaring = &self.asked.declared[0].path;
        match declaring.name() {
            "conftest.py" => path.is_within(&declaring.folder()),
            name if name.starts_with("test_") || name.ends_with("_test.py") => path == declaring,
            // It can be a plugin.
            _ => true,
        }
    }

    /// If these parameters ask for the fixture, everything is a use that is done with them.
    fn requests(&self, ty: &mut Ty, spots: &[Spot]) -> Result<Vec<Left>, Refusal> {
        let found = ty.references(spots)?.into_iter();
        let found = found.flat_map(Result::unwrap_or_default);
        let mut all: BTreeSet<_> = spots.iter().cloned().collect();
        all.extend(found.filter_map(|target| match target {
            Target::Inside(spot) => Some(spot),
            Target::Module(_) | Target::Outside(..) => None,
        }));
        let mut left = Vec::new();
        for spot in all {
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
    fn finish(mut self, left: Vec<Left>, searched: &[ProjectPath]) -> Answer<Vec<Use>> {
        if self.asked.fixture.is_some() {
            self.drop_given()?;
        }
        let mut uses = Vec::new();
        for spot in &self.uses {
            if self.asked.declared.contains(spot) {
                continue;
            }
            let tokens = self.files.tokens(&spot.path)?;
            let token = tokens.at(spot.offset);
            let kind = match token.map(|token| tokens.role_of(token)) {
                Some(Role::Import) => UseKind::Import,
                Some(Role::Argument) => UseKind::Label,
                _ if token.is_some_and(|token| tokens.is(tokens.statement(token), "__all__")) => {
                    UseKind::Import
                }
                _ => UseKind::Use,
            };
            let place = Place {
                path: spot.path.clone(),
                at: tokens.source().position(spot.offset),
            };
            uses.push(Use { place, kind });
        }
        for left in left {
            self.name(left)?;
        }
        self.open.extend(self.files.context.changed(searched));
        self.open
            .sort_by(|a, b| (&a.path, a.at).cmp(&(&b.path, b.at)));
        Ok(Found::new(uses, self.open))
    }
}
