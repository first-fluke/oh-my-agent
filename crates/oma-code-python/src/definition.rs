//! Where names are declared.

mod alone;

use std::collections::BTreeMap;
use std::mem;
use std::ops::Range;
use std::sync::Arc;

use oma_code_core::{
    Answer, Context, Declaration, Found, Location, Open, Place, Position, ProjectPath, Refusal,
    SourceText, Why,
};
use rustc_hash::FxHashSet as HashSet;

use crate::attributes::by_own;
use crate::decorators;
use crate::environment::{Environments, ROUNDS, next_round};
use crate::files::Files;
use crate::influence::Doubts;
use crate::meaning::{self, Led, some};
use crate::setup::{Setup, Step};
use crate::tokens::{Kind, Role, Tokens};
use crate::ty::{Said, Spot, Target, Ty, Type};
use crate::walk::About;

/// Why a place is open in code that nobody has been able to make reachable.
pub const UNREACHED: &str = "`ty` thinks that the program never comes here";

/// What is known about one place of the question.
#[derive(Debug, Default)]
pub struct State {
    pub targets: Vec<Target>,
    /// Why the name can mean something else as well, or why nobody can tell what it means.
    pub open: Option<(Why, String)>,
    /// The targets themselves can be wrong, because an import on the way can lead elsewhere.
    pub is_unsure: bool,
}

/// Does one of the names at these places mean this module, and none of them what stands first in it?
pub fn means_module(
    context: &Context,
    places: &[Place],
    module: &ProjectPath,
) -> Result<bool, Refusal> {
    let states = states(&Files::new(context), places)?;
    let leads_to = |target| states.iter().any(|state| state.targets.contains(&target));
    let first = context.read(module)?.offset(Position::START);
    let is_first = first.is_some_and(|at| leads_to(Target::Inside(Spot::new(module, at))));
    Ok(leads_to(Target::Module(module.clone())) && !is_first)
}

/// What the names at these places mean.
pub fn states(files: &Files, places: &[Place]) -> Result<Vec<State>, Refusal> {
    let mut states = Vec::with_capacity(places.len());
    let mut asked = Vec::with_capacity(places.len());
    for (number, place) in places.iter().enumerate() {
        let state = match spot(files, place) {
            Ok(spot) => {
                asked.push((number, spot));
                State::default()
            }
            Err(why) => State {
                open: Some(why),
                ..State::default()
            },
        };
        states.push(state);
    }
    let environments = Environments::new(files);
    let mut about = About::default();
    let mut left = Vec::new();
    let spots: Vec<_> = asked.iter().map(|(_, spot)| spot).collect();
    let told = alone::told(files, &environments, &spots)?;
    for ((number, spot), told) in asked.into_iter().zip(told) {
        if !told.targets.is_empty() || told.open.is_some() {
            states[number] = told;
            continue;
        }
        let tokens = files.tokens(&spot.path)?;
        if let Some(token) = tokens.at(spot.offset) {
            about.names.insert(tokens.text(token).to_owned());
            let bracket = tokens.bracket(token);
            about.fixtures |= bracket.is_some_and(|at| tokens.function(at).is_some());
        }
        left.push((number, spot));
    }
    let environments = environments.about(about, HashSet::default());
    let mut rounds = ROUNDS.map(|_| vec![]);
    rounds[0] = left;
    for (round, way) in ROUNDS.into_iter().enumerate() {
        let (step, _) = way;
        let asked = mem::take(&mut rounds[round]);
        let paths: Vec<_> = asked.iter().map(|(_, spot)| spot.path.clone()).collect();
        for group in environments.groups(files, &paths, &ProjectPath::root(), way)? {
            let spots = group.numbers.iter().map(|at| asked[*at].1.clone());
            let spots: Vec<_> = spots.collect();
            let setup = Setup::for_names(&group.modules, step)?;
            let mut ty = Ty::begin(files.context, &ProjectPath::root(), setup)?;
            let mut answers = led(&mut ty, files, spots.clone())?;
            if step == Step::Real || group.modules.installed.is_none() {
                in_decorated(&mut ty, files, &spots, &mut answers)?;
            }
            let ask = |ty: &mut Ty, spots: &[Spot]| led(ty, files, spots.to_vec());
            for (number, led) in by_own(&mut ty, files, &spots, "", ask)? {
                answers[number] = Ok(led);
            }
            let checked = environments.check(&group, ty.seen()?);
            ty.keep(&mut answers);
            drop(ty);
            let doubts = Doubts::new(files, &checked.unsure)?;
            let missing = group.missing();
            for (at, answer) in group.numbers.iter().zip(answers) {
                let (number, spot) = &asked[*at];
                let mut answer = judge(files, spot, answer)?;
                let doubt = doubts.at(spot);
                if let Some(why) = doubt {
                    answer.open = Some(why.clone());
                    answer.is_unsure = true;
                }
                if step == Step::Real
                    && let Some((why @ Why::Untyped, message)) = &mut answer.open
                    && let Some(better) = missing.at(spot)
                {
                    (*why, *message) = (Why::Missing, better);
                }
                let needs_order = doubt.is_some() && checked.again.contains(&spot.path);
                if let Some(next) = next_round(round, needs_order, answer.open.is_some()) {
                    rounds[next].push((*number, spot.clone()));
                }
                let state = &mut states[*number];
                // An import that was found without the packages says more than nothing with them.
                if answer.open.is_none() || !answer.targets.is_empty() || state.targets.is_empty() {
                    *state = answer;
                }
            }
        }
    }
    Ok(states)
}

pub fn definition(context: &Context, places: &[Place]) -> Answer<Vec<Vec<Declaration>>> {
    let asked: Vec<_> = places.iter().map(|place| place.path.clone()).collect();
    declared(&Files::about(context, &asked), places)
}

pub fn declared(files: &Files, places: &[Place]) -> Answer<Vec<Vec<Declaration>>> {
    let context = files.context;
    let states = states(files, places)?;
    let mut open = Vec::new();
    let mut found = Vec::with_capacity(places.len());
    let read = places.iter().map(|place| &place.path);
    let mut read: Vec<_> = read
        .filter(|path| context.read(path).is_ok())
        .cloned()
        .collect();
    for (place, state) in places.iter().zip(states) {
        if let Some((why, message)) = state.open {
            open.push(Open::at(place.path.clone(), place.at, why, message));
        }
        let mut declarations = Vec::with_capacity(state.targets.len());
        for target in state.targets {
            let (path, at) = match target {
                Target::Inside(Spot { path, offset }) => {
                    let at = context.read(&path)?.position(offset);
                    (path, at)
                }
                Target::Module(path) => (path, Position::START),
                Target::Outside(path, at) => {
                    let path = Location::Outside(path);
                    declarations.push(Declaration { path, at });
                    continue;
                }
            };
            read.push(path.clone());
            let path = Location::Project(path);
            declarations.push(Declaration { path, at });
        }
        declarations.sort();
        declarations.dedup();
        found.push(declarations);
    }
    read.sort();
    read.dedup();
    open.extend(context.changed(&read));
    Ok(Found::new(found, open))
}

fn spot(files: &Files, place: &Place) -> Result<Spot, (Why, String)> {
    let tokens = files.tokens(&place.path);
    let tokens = tokens.map_err(|unread| (Why::Unread, unread.message))?;
    let offset = tokens.source().offset(place.at);
    let offset = offset.ok_or_else(|| (Why::NoName, format!("there is no {place}")))?;
    // Wherever in a name the place is, it means the name.
    let name = tokens
        .at(offset)
        .map(|token| (tokens.kind(token), tokens.range(token).start));
    let offset = name.map_or(offset, |(kind, start)| match kind {
        Some(Kind::Name) => start,
        _ => offset,
    });
    Ok(Spot::new(&place.path, offset))
}

/// Where the names at these places lead.
fn led(ty: &mut Ty, files: &Files, mut spots: Vec<Spot>) -> Result<Led, Refusal> {
    let mut answers = meaning::definitions(ty, files, &spots)?;
    meaning::of_modules(ty, files, &mut spots, &mut answers)?;
    ty.sources(&spots, &mut answers)?;
    let ask = |ty: &mut Ty, spots: &[Spot]| {
        let mut answers = ty.definitions(spots)?;
        ty.sources(spots, &mut answers)?;
        Ok(answers)
    };
    let is_unclear = |targets: &[Target]| targets.len() > 1;
    meaning::without_calls(ty, files, &spots, &mut answers, is_unclear, ask)?;
    in_unreached(ty, files, &spots, &mut answers)?;
    Ok(answers)
}

/// Asks once more about members of values that `ty` does not know, when a decorator can hide what they are.
fn in_decorated(
    ty: &mut Ty,
    files: &Files,
    spots: &[Spot],
    answers: &mut Led,
) -> Result<(), Refusal> {
    let mut numbers = Vec::new();
    for (number, (spot, led)) in spots.iter().zip(&*answers).enumerate() {
        let role = files.tokens(&spot.path)?.role(spot.offset);
        if matches!(role, Role::Attribute | Role::Argument) && led.as_deref() == Ok(&[]) {
            numbers.push(number);
        }
    }
    let spots = some(spots, &numbers);
    if !spots.is_empty()
        && let Some(before) = decorators::reveal(ty, files, &spots)?
    {
        let found = led(ty, files, spots);
        decorators::restore(ty, before)?;
        for (number, led) in numbers.into_iter().zip(found?) {
            answers[number] = led;
        }
    }
    Ok(())
}

/// Looks once more for the names that lead nowhere because the program never comes to them.
fn in_unreached(
    ty: &mut Ty,
    files: &Files,
    spots: &[Spot],
    answers: &mut [Said<Vec<Target>>],
) -> Result<(), Refusal> {
    let places = answers.iter().enumerate();
    let places = places.filter(|(_, led)| led.as_ref().is_ok_and(Vec::is_empty));
    let places: Vec<_> = places.map(|(at, _)| (at, spots[at].clone())).collect();
    let typed = places.iter().map(|(_, spot)| typed(files, spot));
    let types = ty.types(&typed.collect::<Result<Vec<_>, _>>()?)?;
    let never = places.into_iter().zip(types).filter(|(_, types)| {
        let types = types.as_deref().unwrap_or_default();
        types.contains(&Type::Never)
    });
    let (places, asked): (Vec<_>, Vec<_>) = never.map(|(place, _)| place).unzip();
    let mut found = unreached(ty, files, &asked)?;
    ty.sources(&asked, &mut found)?;
    for (at, led) in places.into_iter().zip(found) {
        if led.is_ok() {
            answers[at] = led;
        }
    }
    Ok(())
}

/// The place whose type tells whether the program comes to a name.
pub fn typed(files: &Files, spot: &Spot) -> Result<Spot, Refusal> {
    let tokens = files.tokens(&spot.path)?;
    let typed = tokens.at(spot.offset).map(|name| tokens.typed(name));
    let offset = typed.map_or(spot.offset, |name| tokens.range(name).start);
    Ok(Spot::new(&spot.path, offset))
}

/// Where names lead that stand in code to which the program never comes. `ty` gives no type to anything there, and it takes
/// more for that than there is: what stands behind an `assert` that it holds to be false, for example. So it gets these
/// files once more, first without the statements that leave a function early, and then without the conditions around the
/// places that are left.
pub fn unreached(
    ty: &mut Ty,
    files: &Files,
    spots: &[Spot],
) -> Result<Vec<Said<Vec<Target>>>, Refusal> {
    unreached_with(ty, files, spots, false)
}

/// Like [`unreached`], but queries `textDocument/typeDefinition` instead of declarations, for names whose static
/// declarations mix several branches while their type says which branch actually runs.
pub fn unreached_types(
    ty: &mut Ty,
    files: &Files,
    spots: &[Spot],
) -> Result<Vec<Said<Vec<Target>>>, Refusal> {
    unreached_with(ty, files, spots, true)
}

fn unreached_with(
    ty: &mut Ty,
    files: &Files,
    spots: &[Spot],
    by_type: bool,
) -> Result<Vec<Said<Vec<Target>>>, Refusal> {
    let mut all = vec![Err(UNREACHED.to_owned()); spots.len()];
    if spots.is_empty() {
        return Ok(all);
    }
    // What `ty` has got behind the end of a file stays there.
    let mut texts: BTreeMap<ProjectPath, Arc<SourceText>> = BTreeMap::new();
    // Pass 1: remove exits (`return`, `raise`, `assert`, `continue`, `break`, endless loops, NoReturn calls).
    let (mut left, mut places) = (Vec::new(), BTreeMap::<_, Vec<_>>::new());
    for (at, Spot { path, offset }) in spots.iter().enumerate() {
        let tokens = files.tokens(path)?;
        if let Some(place) = tokens.at(*offset) {
            left.push(at);
            places.entry(path.clone()).or_default().push(place);
        }
    }
    for (path, places) in places {
        let tokens = files.tokens(&path)?;
        let saved = match texts.get(&path) {
            Some(text) => text.clone(),
            None => {
                let text = ty.text(&path)?;
                texts.insert(path.clone(), text.clone());
                text
            }
        };
        let text = tokens.without_exits(saved.as_str(), &places);
        ty.write(&path, Arc::new(SourceText::new(text)))?;
    }
    let asked: Vec<_> = left.iter().map(|at| spots[*at].clone()).collect();
    let answers = if by_type {
        ty.type_definitions(&asked)?
    } else {
        ty.definitions(&asked)?
    };
    for (at, led) in left.into_iter().zip(answers) {
        if is_resolved(ty, &led, by_type) {
            all[at] = led;
        }
    }

    // Pass 2: force conditions around remaining places, and neutralize any other dead branches in their files.
    let mut by_path: BTreeMap<ProjectPath, Vec<(usize, usize)>> = BTreeMap::new();
    for (at, Spot { path, offset }) in spots.iter().enumerate() {
        let tokens = files.tokens(path)?;
        if let Some(place) = tokens.at(*offset)
            && all[at].is_err()
            && !tokens.is_told(place)
        {
            by_path.entry(path.clone()).or_default().push((at, place));
        }
    }
    if !by_path.is_empty() {
        // Restore original (pre-Pass-1) texts so `dead_conditions` probes real dead branches.
        let pass2_paths: Vec<ProjectPath> = by_path.keys().cloned().collect();
        for path in &pass2_paths {
            if let Some(saved) = texts.get(path) {
                ty.write(path, saved.clone())?;
            } else {
                texts.insert(path.clone(), ty.text(path)?);
            }
        }
        let dead = dead_conditions(ty, files, &pass2_paths)?;
        for (path, items) in by_path {
            let tokens = files.tokens(&path)?;
            let saved = texts[&path].clone();
            let extra = dead.get(&path).map(Vec::as_slice).unwrap_or_default();
            for group in group_non_conflicting(&tokens, items) {
                let places: Vec<usize> = group.iter().map(|(_, place)| *place).collect();
                let text = tokens.without_conditions(saved.as_str(), &places, extra);
                ty.write(&path, Arc::new(SourceText::new(text)))?;
                let asked: Vec<_> = group.iter().map(|(at, _)| spots[*at].clone()).collect();
                let answers = if by_type {
                    ty.type_definitions(&asked)?
                } else {
                    ty.definitions(&asked)?
                };
                for ((at, _), led) in group.into_iter().zip(answers) {
                    if is_resolved(ty, &led, by_type) {
                        all[at] = led;
                    }
                }
            }
        }
    }
    for (path, saved) in texts {
        ty.write(&path, saved)?;
    }
    Ok(all)
}

fn is_resolved(ty: &Ty, led: &Said<Vec<Target>>, by_type: bool) -> bool {
    led.as_ref().is_ok_and(|led| {
        !led.is_empty() && (!by_type || !led.iter().any(|target| ty.is_never(target)))
    })
}

/// Groups `(index, token)` pairs in one file so no two places in a group force opposite truth values on the same
/// condition.
fn group_non_conflicting(tokens: &Tokens, items: Vec<(usize, usize)>) -> Vec<Vec<(usize, usize)>> {
    type Requirement<'a> = (Vec<&'a str>, bool);
    type Group<'a> = (Vec<Requirement<'a>>, Vec<(usize, usize)>);
    let mut groups: Vec<Group<'_>> = Vec::new();
    for item @ (_, place) in items {
        let (branches, _) = tokens.branch_conditions(place);
        let reqs: Vec<Requirement<'_>> = branches
            .into_iter()
            .filter_map(|(range, truth)| {
                let (key, negated) = tokens.condition_key(range);
                (!key.is_empty()).then_some((key, truth ^ negated))
            })
            .collect();
        let target = groups.iter_mut().find(|(existing, _)| {
            !reqs
                .iter()
                .any(|(key, truth)| existing.iter().any(|(ek, et)| ek == key && *et != *truth))
        });
        match target {
            Some((existing, members)) => {
                for req in reqs {
                    if !existing.contains(&req) {
                        existing.push(req);
                    }
                }
                members.push(item);
            }
            None => groups.push((reqs, vec![item])),
        }
    }
    groups.into_iter().map(|(_, members)| members).collect()
}

/// Finds the condition ranges in each of `paths` that guard a branch `ty` takes for unreachable (or an import-only
/// conditional branch whose reachability `ty` does not report via expression types).
pub fn dead_conditions(
    ty: &mut Ty,
    files: &Files,
    paths: &[ProjectPath],
) -> Result<BTreeMap<ProjectPath, Vec<Range<usize>>>, Refusal> {
    let mut probes = Vec::new();
    for path in paths {
        let tokens = files.tokens(path)?;
        probes.push((path.clone(), tokens.branch_probes()));
    }
    eval_dead_probes(ty, files, probes)
}

/// Like [`dead_conditions`], but only probes branches that can affect the `(scope, name)` targets in each file.
pub fn relevant_dead_conditions(
    ty: &mut Ty,
    files: &Files,
    targets: &BTreeMap<ProjectPath, Vec<(Option<usize>, String)>>,
) -> Result<BTreeMap<ProjectPath, Vec<Range<usize>>>, Refusal> {
    let mut probes = Vec::new();
    for (path, file_targets) in targets {
        let tokens = files.tokens(path)?;
        let list = tokens.relevant_branch_probes(file_targets);
        if !list.is_empty() {
            probes.push((path.clone(), list));
        }
    }
    eval_dead_probes(ty, files, probes)
}

fn eval_dead_probes(
    ty: &mut Ty,
    files: &Files,
    probes: Vec<(ProjectPath, Vec<crate::tokens::BranchProbe>)>,
) -> Result<BTreeMap<ProjectPath, Vec<Range<usize>>>, Refusal> {
    let mut probe_spots = Vec::new();
    let mut probe_meta: Vec<(ProjectPath, Vec<Range<usize>>)> = Vec::new();
    let mut dead: BTreeMap<ProjectPath, Vec<Range<usize>>> = BTreeMap::new();
    for (path, list) in probes {
        let tokens = files.tokens(&path)?;
        for probe in list {
            if let Some(tok) = probe.token {
                probe_spots.push(Spot::new(&path, tokens.range(tok).start));
                probe_meta.push((path.clone(), probe.conditions));
            } else if probe.has_import {
                dead.entry(path.clone())
                    .or_default()
                    .extend(probe.conditions);
            }
        }
    }
    if !probe_spots.is_empty() {
        for ((path, conditions), types) in probe_meta.into_iter().zip(ty.types(&probe_spots)?) {
            if types
                .as_deref()
                .is_ok_and(|types| types.contains(&Type::Never))
            {
                dead.entry(path).or_default().extend(conditions);
            }
        }
    }
    Ok(dead)
}

/// What an answer of `ty` is worth.
fn judge(files: &Files, spot: &Spot, said: Said<Vec<Target>>) -> Result<State, Refusal> {
    let targets = match said {
        Ok(targets) if targets.is_empty() => return nothing(&*files.tokens(&spot.path)?, spot),
        Ok(targets) => targets,
        Err(why) => {
            return Ok(State {
                open: Some((Why::Undecided, why)),
                ..State::default()
            });
        }
    };
    let mut open = None;
    for target in &targets {
        if let Target::Inside(at) = target {
            // `ty` follows imports. When it ends at one, this one leads nowhere.
            let tokens = files.tokens(&at.path)?;
            open = open.or_else(|| Some((Why::Missing, nowhere(&tokens, at.offset)?)));
        }
    }
    Ok(State {
        targets,
        open,
        is_unsure: false,
    })
}

/// `ty` does not know what stands at this place.
fn nothing(tokens: &Tokens, spot: &Spot) -> Result<State, Refusal> {
    if let Some(message) = nowhere(tokens, spot.offset) {
        return Ok(State {
            targets: vec![Target::Inside(spot.clone())],
            open: Some((Why::Missing, message)),
            is_unsure: false,
        });
    }
    Ok(State {
        open: Some(unknown(tokens, spot.offset)),
        ..State::default()
    })
}

/// Why nobody can say what the name at this place means.
pub fn unknown(tokens: &Tokens, offset: usize) -> (Why, String) {
    let name = tokens.at(offset).map_or("", |token| tokens.text(token));
    match tokens.role(offset) {
        Role::Attribute | Role::Argument => {
            let message = format!("nothing says what `{name}` belongs to here");
            (Why::Untyped, message)
        }
        Role::Text | Role::Comment => {
            let message = "`ty` knows no name in this text".to_owned();
            (Why::Undecided, message)
        }
        _ => (Why::Undecided, format!("`ty` does not know `{name}`")),
    }
}

/// What an import that `ty` cannot follow says about the name at this place. Nothing for another place.
pub fn nowhere(tokens: &Tokens, offset: usize) -> Option<String> {
    let token = tokens.at(offset)?;
    let import = tokens.import_at(token)?;
    Some(if import.is_from() {
        let module = tokens.module(import);
        if tokens.is(token, "*") {
            return Some(format!(
                "an import in `{module}`, which gives it, leads nowhere"
            ));
        }
        let name = tokens.text(token);
        format!("`{name}` comes from `{module}`, which is not installed or does not have it")
    } else {
        let names = import.names.iter();
        let mut parts =
            names.filter(|(parts, alias)| parts.contains(&token) || *alias == Some(token));
        let (parts, _) = parts.next()?;
        let parts: Vec<_> = parts.iter().map(|part| tokens.text(*part)).collect();
        format!("`ty` finds no file for the module `{}`", parts.join("."))
    })
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use oma_code_core::testing::{Project, helper, work};
    use oma_code_core::{Limits, Reason, Root, Tools};
    use serde_json::json;

    use super::*;
    use crate::testing::{at, environment, parts, path, shown, site};

    /// Where the marked names are declared, as `path:line:column`, and why some are open.
    fn declared(project: &Project, places: &[(&str, &str)]) -> (Vec<String>, Vec<(u32, Why)>) {
        let places: Vec<_> = places
            .iter()
            .map(|(file, line)| at(project, file, line))
            .collect();
        let (found, open) = parts(definition(&project.context(), &places).unwrap());
        assert_eq!(found.len(), places.len());
        let found = found.iter().map(|declared| shown(declared));
        let open = open.iter().map(|open| (open.at.unwrap().line(), open.why));
        (found.collect(), open.collect())
    }

    fn all_known(project: &Project, places: &[(&str, &str)]) -> Vec<String> {
        let (found, open) = declared(project, places);
        assert_eq!(open, []);
        found
    }

    /// In a sandbox nobody can write into the home folder, where `ty` has its cache when nobody tells it otherwise.
    #[test]
    fn folders_that_cannot_be_written() {
        let Some(temporary) = work() else {
            let own = oma_code_core::own_folder().unwrap();
            let taken = format!("taken/{}", own.file_name().unwrap().display());
            let project = Project::new(&[
                ("shop/a.py", "from abc import ABC\nABC\n"),
                // Nobody can write below a file.
                ("home/.cache", ""),
                ("temporary/file", ""),
                (&taken, ""),
            ]);
            let folder = |name: &str| project.root().path().join(name);
            for temporary in ["temporary", "taken", "temporary/file"] {
                let test = "definition::tests::folders_that_cannot_be_written";
                let mut helper = helper(test, temporary);
                helper.current_dir(folder("shop"));
                helper.env("HOME", folder("home"));
                // An installed Python would have the source of `abc`.
                for name in ["XDG_CACHE_HOME", "PATH", "VIRTUAL_ENV", "CONDA_PREFIX"] {
                    helper.env_remove(name);
                }
                helper.env("LOCALAPPDATA", folder("home/.cache"));
                for name in ["TMPDIR", "TMP", "TEMP"] {
                    helper.env(name, folder(temporary));
                }
                let done = helper.output().unwrap();
                assert!(done.status.success(), "{done:?}");
            }
            return;
        };
        let root = Root::open(Path::new(".")).unwrap();
        let context = Context::new(root, Tools::in_folder(""), Limits::default());
        let place = Place {
            path: path("a.py"),
            at: Position::new(2, 1).unwrap(),
        };
        let found = definition(&context, &[place]);
        if temporary.ends_with("file") {
            let refusal = found.unwrap_err();
            assert_eq!(refusal.reason, Reason::EngineFailed);
            assert!(refusal.message.starts_with("cannot write into "));
            return;
        }
        let (found, open) = parts(found.unwrap());
        if temporary == "taken" {
            // Somebody else has the folder for the files that stay.
            assert_eq!(found, [[]]);
            assert_eq!(open[0].why, Why::Undecided);
            assert!(open[0].message.starts_with("cannot write into "));
            return;
        }
        assert_eq!(open, []);
        let [Declaration { path, at }] = &found[0][..] else {
            panic!("there is one: {found:?}");
        };
        let Location::Outside(file) = path else {
            panic!("it is in the standard library: {path:?}");
        };
        // It is still there after the answer.
        let text = context.read_outside(file).unwrap();
        assert!(text.line(at.line()).unwrap().starts_with("class ABC"));
        let temporary = std::env::temp_dir().canonicalize().unwrap();
        assert!(file.canonicalize().unwrap().starts_with(temporary));
    }

    /// Another import has loaded the module, and so the package has it.
    #[test]
    fn a_module_by_its_whole_name() {
        let project = Project::new(&[
            ("shop/__init__.py", ""),
            ("shop/cart.py", "class Cart: ...\n"),
            (
                "main.py",
                "import shop\nfrom shop import cart\n\nshop.cart.Cart()\n",
            ),
        ]);
        let found = all_known(&project, &[("main.py", "shop.cart.|Cart()")]);
        assert_eq!(found, ["shop/cart.py:1:7"]);
    }

    /// Both have the same place.
    #[test]
    fn a_module_and_what_stands_first_in_it() {
        let project = Project::new(&[
            ("cart.py", "total = 1\n"),
            (
                "main.py",
                "import cart\nimport cart as c, os\nfrom cart import total\n\nprint(cart.total, c, total)\n",
            ),
        ]);
        let places = [
            ("import |cart\n", true),
            ("cart as |c, os", true),
            ("cart as c, |os", false),
            ("from |cart", true),
            ("import |total", false),
            ("(|cart.total", true),
            ("(cart.|total", false),
            ("total, |c,", true),
            ("c, |total)", false),
        ];
        let means = |project: &Project, places: &[Place], module| {
            means_module(&project.context(), places, &path(module))
        };
        for (line, is_module) in places {
            let places = [at(&project, "main.py", line)];
            assert_eq!(means(&project, &places, "cart.py"), Ok(is_module), "{line}");
            let (found, _) = parts(definition(&project.context(), &places).unwrap());
            let found = shown(&found[0]);
            assert_eq!(found == "cart.py:1:1", !line.contains("|os"), "{found}");
        }
        // Both names are meant here, and one of them is what stands first.
        for (text, is_module) in [("total = 1\n", false), ("other = 1\ntotal = 2\n", true)] {
            let main = "from total import total\n";
            let project = Project::new(&[("total.py", text), ("main.py", main)]);
            let places = ["from |total", "import |total"].map(|line| at(&project, "main.py", line));
            assert_eq!(
                means(&project, &places, "total.py"),
                Ok(is_module),
                "{text}"
            );
        }
    }

    /// From a call `ty` also leads to the function that is called in the end.
    #[test]
    fn a_call_of_something_that_holds_a_function() {
        let shop = "import functools\ndef plain(f):\n    def inner(*args): return f(*args)\n    return inner\n\
                    class Kept:\n    def __init__(self, f): ...\n    def __call__(self): ...\n\
                    @plain\ndef price(): ...\n@functools.cache\ndef size(): ...\n@Kept\ndef weight(): ...\n\
                    held = price\n";
        let project = Project::new(&[
            ("shop.py", shop),
            (
                "main.py",
                "import shop\nfrom shop import held, price, size, weight\nprice(1, b=2)\nsize()\nweight()\n\
                 held()\nshop.price().real\n",
            ),
        ]);
        let places = [
            ("main.py", "|price(1"),
            ("main.py", "|size()"),
            ("main.py", "|weight()"),
            ("main.py", "|held()"),
            ("main.py", "shop.|price()"),
        ];
        let price = "shop.py:9:5";
        assert_eq!(
            all_known(&project, &places),
            [price, "shop.py:11:5", "shop.py:13:5", "shop.py:14:1", price]
        );
    }

    /// `ty` says nothing about these names, although it knows everything around them.
    #[test]
    fn names_that_lead_nowhere() {
        let project = Project::new(&[
            ("shop/__init__.py", ""),
            (
                "shop/cart.py",
                "class Base:\n    size = 1\n    @property\n    def total(self): ...\n",
            ),
            (
                "main.py",
                "import shop.cart\nclass Cart(shop.cart.Base):\n    size = 2\n    @property\n    \
                 def total(self): return super().total, super(Cart, self).size\n\
                 def check(one: Cart):\n    assert not one\n    one.size\n\
                 import xml.etree.ElementTree\nxml.etree.ElementTree.parse\n",
            ),
        ]);
        let places = [
            ("main.py", "(shop.|cart.Base"),
            ("main.py", "super().|total"),
            ("main.py", "self).|size"),
            ("main.py", "one.|size"),
            ("main.py", "xml.|etree.ElementTree.parse"),
        ];
        let found = all_known(&project, &places);
        let expected = [
            "shop/cart.py:1:1",
            "shop/cart.py:4:9",
            "shop/cart.py:2:5",
            "main.py:3:5",
        ];
        assert_eq!(found[..4], expected);
        assert!(found[4].starts_with("~__init__.py"), "{found:?}");
    }

    /// `ty` knows nothing of these values, because the functions do not say what they give.
    #[test]
    fn members_of_values_behind_decorators() {
        let project = Project::new(&[
            (
                "shop.py",
                "from contextlib import contextmanager\nfrom functools import cached_property\n\nclass Cart:\n    total = 1\n\n\
                 class Shop:\n    @cached_property\n    def cart(self):\n        return Cart()\n\n    @contextmanager\n    \
                 def held(self):\n        yield self.cart\n",
            ),
            (
                "main.py",
                "from shop import Shop\n\nShop().cart.total\nwith Shop().held() as one: one.total\n",
            ),
        ]);
        let places = [
            ("main.py", "Shop().cart.|total"),
            ("main.py", "one: one.|total"),
            ("main.py", "Shop().|held()"),
            ("main.py", "with |Shop()"),
        ];
        assert_eq!(
            all_known(&project, &places),
            ["shop.py:5:5", "shop.py:5:5", "shop.py:13:9", "shop.py:7:7"]
        );
    }

    /// A spot inside a decorator argument is not erased when decorators are revealed, and incomplete `class` / `with`
    /// statements do not panic.
    #[test]
    fn incomplete_syntax_and_spots_inside_decorators() {
        let project = Project::new(&[
            (
                "shop.py",
                "from contextlib import contextmanager\nfrom functools import cached_property, lru_cache\n\n\
                 class Cart:\n    total = 1\n\n\
                 class Shop:\n    @cached_property\n    def cart(self):\n        return Cart()\n\n    @contextmanager\n    \
                 def held(self):\n        yield self.cart\n\n\
                 @lru_cache(\n    maxsize=Shop().cart.total,\n)\ndef made():\n    return Cart()\n",
            ),
            (
                "broken.py",
                "from shop import Shop\n\nclass Base:\n    total = 1\n\n\
                 class Cart(Base)\n    def run(self):\n        return super().total\n\n\
                 with other(\"한글\")\nwith Shop().held() as cart:\n    cart.total\n",
            ),
        ]);
        let found = all_known(&project, &[("shop.py", "Shop().cart.|total")]);
        assert_eq!(found, ["shop.py:5:5"]);
        let _ = declared(
            &project,
            &[
                ("broken.py", "super().|total"),
                ("broken.py", "cart.|total"),
            ],
        );
    }

    /// `ty` ends at the import in the package that has loaded the module.
    #[test]
    fn a_module_from_which_its_package_takes_something() {
        let project = Project::new(&[
            (
                "shop/__init__.py",
                "from .cart import Cart\nfrom ._core.runner import run\nfrom .gone import lost\n",
            ),
            ("shop/cart.py", "class Cart: ...\n"),
            ("shop/_core/__init__.py", ""),
            ("shop/_core/runner.py", "def run(): ...\n"),
            (
                "shop/tests/test_a.py",
                "from .. import _core\nfrom shop import cart, gone\nimport shop\n\
                 cart.Cart, shop.cart, _core.runner.run\n",
            ),
        ]);
        let file = "shop/tests/test_a.py";
        let places = [
            "import |cart",
            "|cart.Cart",
            "shop.|cart",
            "import |_core",
            "|_core.runner",
            "_core.runner.|run",
        ];
        let found = all_known(&project, &places.map(|place| (file, place)));
        assert_eq!(found[..3], ["shop/cart.py:1:1"; 3]);
        assert_eq!(found[3..5], ["shop/_core/__init__.py:1:1"; 2]);
        assert_eq!(found[5], "shop/_core/runner.py:1:5");
        let (_, open) = declared(&project, &[(file, "cart, |gone")]);
        assert_eq!(open, [(2, Why::Missing)]);
    }

    #[test]
    fn imports_on_the_way_are_followed() {
        let project = Project::new(&[
            ("shop/__init__.py", "from .engine import ignite as start\n"),
            ("shop/engine.py", "level = 0\ndef ignite(): ...\n"),
            (
                "app.py",
                "from shop import start as go\nimport shop.engine as e\n\
                 go(); e.ignite(); e.level\nlen('x')\n",
            ),
        ]);
        let found = all_known(
            &project,
            &[
                ("app.py", "|go();"),
                ("app.py", "e.|ignite()"),
                ("app.py", "import |start"),
                ("app.py", "start as |go"),
                ("app.py", "shop.|engine"),
                ("app.py", "e.|level"),
                ("shop/engine.py", "def |ignite"),
                ("app.py", "|len("),
            ],
        );
        let ignite = "shop/engine.py:2:5";
        assert_eq!(found[..4], [ignite; 4]);
        assert_eq!(
            found[4..7],
            ["shop/engine.py:1:1", "shop/engine.py:1:1", ignite]
        );
        assert!(found[7].starts_with("~builtins.pyi:"), "{}", found[7]);
    }

    /// `ty` gives the import and the other binding. The import leads into a package, so this is not the
    /// whole answer before the packages were asked, and never without them.
    #[test]
    fn an_import_beside_another_binding() {
        let use_ = "try:\n    import metrics\nexcept ImportError:\n    metrics = None\nmetrics\n";
        let project = Project::new(&[("app.py", use_)]);
        let place = [("app.py", "None\n|metrics")];
        let (found, open) = declared(&project, &place);
        assert_eq!(found, ["app.py:2:12 app.py:4:5"]);
        assert_eq!(open, [(5, Why::Missing)]);
        environment(&project, ".venv", "metrics.py", "gauge = 1\n");
        let found = all_known(&project, &place);
        assert_eq!(found, ["app.py:4:5 ~metrics.py:1:1"]);
    }

    /// The tests have a folder with the name of the package, and `ty` looks there when nothing is behind a name.
    #[test]
    fn a_name_that_a_package_has_from_another_one() {
        let project = Project::new(&[
            ("pyproject.toml", "[project]\n"),
            ("src/shop/__init__.py", "from webpay import client\n"),
            ("tests/shop/client.py", "def connect(): ...\n"),
            (
                "tests/shop/test_a.py",
                "from shop import client\nclient.connect()\n",
            ),
        ]);
        let test = "tests/shop/test_a.py";
        let places = [(test, "import |client"), (test, "|client.connect")];
        let (_, open) = declared(&project, &places);
        assert_eq!(open, [(1, Why::Undecided), (2, Why::Undecided)]);
        environment(&project, ".venv", "webpay/client.py", "\nlevel = 1\n");
        let found = all_known(&project, &places);
        assert_eq!(found, ["~client.py:1:1"; 2]);
    }

    /// `ty` leads to the name of the class from everywhere in its body, also where the class does not have it yet.
    #[test]
    fn a_name_that_a_class_takes_from_its_module() {
        let text = "from shop import total\n\nclass Held:\n    total = staticmethod(total)\n    \
                    other = total\n    list = list\n    def late(self) -> Cart: ...\n    class Cart: ...\n";
        let project = Project::new(&[("shop.py", "def total(): ...\n"), ("app.py", text)]);
        let places = [
            ("app.py", "(|total)"),
            ("app.py", "|total ="),
            ("app.py", "other = |total"),
            ("app.py", "-> |Cart"),
            ("app.py", "= |list"),
        ];
        let found = all_known(&project, &places);
        let known = ["shop.py:1:5", "app.py:4:5", "app.py:4:5", "app.py:8:11"];
        assert_eq!(found[..4], known);
        assert!(found[4].starts_with("~builtins.pyi"), "{found:?}");
    }

    /// Both are asked about behind the text of the file: what a module has that another file imports, and what a class takes
    /// from its module.
    #[test]
    fn a_class_that_holds_something_of_a_module() {
        let text = "import shop\n\ndef total(): ...\n\nclass Held:\n    cart = shop.cart.Cart(total)\n    \
                    load = shop.cart.loads\n    total = total\n";
        let project = Project::new(&[
            ("shop/__init__.py", ""),
            (
                "shop/cart.py",
                "from json import loads\n\nclass Cart: ...\n",
            ),
            ("app.py", text),
        ]);
        let places = [
            ("app.py", "cart.|Cart"),
            ("app.py", "(|total)"),
            ("app.py", "= |total"),
            ("app.py", "cart.|loads"),
        ];
        let found = all_known(&project, &places);
        assert_eq!(found[..3], ["shop/cart.py:3:7", "app.py:3:5", "app.py:3:5"]);
        assert!(found[3].starts_with("~__init__.py"), "{found:?}");
    }

    #[test]
    fn a_hidden_package() {
        let project = Project::new(&[(
            "app.py",
            "from metrics import Gauge, gone\nGauge().total\ngone\nfrom . import nothing\n",
        )]);
        environment(
            &project,
            ".venv",
            "metrics/__init__.py",
            "class Gauge:\n    total = 1\n",
        );
        let places = [
            ("app.py", "|Gauge()"),
            ("app.py", ".|total"),
            ("app.py", "\n|gone"),
            ("app.py", "import |nothing"),
            ("app.py", "|metrics"),
        ];
        let (found, open) = declared(&project, &places);
        assert_eq!(found[0], "~__init__.py:1:7");
        assert_eq!(found[1], "~__init__.py:2:5");
        assert_eq!(
            found[2..],
            ["app.py:1:28", "app.py:4:15", "~__init__.py:1:1"]
        );
        assert_eq!(open, [(3, Why::Missing), (4, Why::Missing)]);
        assert!(!site(".venv").is_empty());
    }

    /// The project is installed as a link that only Python can read, and its modules lie in the root. There `ty` has to
    /// find what lies beside a test, also when it sees the packages.
    #[test]
    fn a_root_that_is_installed() {
        let project = Project::new(&[
            ("pyproject.toml", "[project]\nname = 'shop'\n"),
            ("shop/__init__.py", ""),
            (
                "tests/data.py",
                "from metrics import Gauge\ndef make() -> Gauge: ...\n",
            ),
            (
                "tests/test_a.py",
                "import shop\nfrom data import make\nmake().total\n",
            ),
        ]);
        let gauge = "class Gauge:\n    total = 1\n";
        environment(&project, ".venv", "metrics/__init__.py", gauge);
        let shop = project.root().path().join("shop").display().to_string();
        let hook = format!("MAPPING = {{'shop': {shop:?}}}\n");
        environment(&project, ".venv", "__editable___shop_finder.py", &hook);
        let places = [
            ("tests/test_a.py", "make().|total"),
            ("tests/test_a.py", "import |shop"),
        ];
        let found = all_known(&project, &places);
        assert_eq!(found, ["~__init__.py:2:5", "shop/__init__.py:1:1"]);
    }

    /// In its strict mode setuptools installs a folder with links to the files of a package. Who gets there means the
    /// file behind the link.
    #[test]
    fn a_package_that_is_a_folder_of_links() {
        let project = Project::new(&[
            (
                "pyproject.toml",
                "[tool.setuptools]\npackage-dir = {shop = 'source'}\n",
            ),
            ("source/cart.py", "def total(): ...\n"),
            ("build/__editable__.shop-1.0/shop/__init__.py", ""),
            ("app.py", "from shop.cart import total\n"),
        ]);
        let root = project.root().path();
        let links = root.join("build/__editable__.shop-1.0");
        let link = links.join("shop/cart.py");
        environment(&project, ".venv", "shop.pth", &links.display().to_string());
        // Where Windows allows no links the file has two names.
        std::fs::hard_link(root.join("source/cart.py"), &link).unwrap();
        let places = [("app.py", "|total")];
        assert_eq!(all_known(&project, &places), ["source/cart.py:1:5"]);
        #[cfg(unix)]
        {
            std::fs::remove_file(&link).unwrap();
            std::os::unix::fs::symlink(root.join("source/cart.py"), link).unwrap();
            assert_eq!(all_known(&project, &places), ["source/cart.py:1:5"]);
        }
    }

    /// Without a link the environment has a copy of a package. Who gets there means the file that was copied.
    #[test]
    fn a_package_that_is_copied() {
        let cart = "def total(): ...\n";
        let project = Project::new(&[
            ("source/__init__.py", ""),
            ("source/cart.py", cart),
            ("source/till.py", "def ring(): ...\n"),
            // setuptools leaves one more copy.
            ("build/lib/shop/cart.py", cart),
            ("code/io/__init__.py", ""),
            ("code/io/disk.py", "def read(): ...\n"),
            ("code/disk.py", "def read(): ...\n"),
            (
                "app.py",
                "from shop.cart import total\nfrom shop.io.disk import read\n\
                 from shop.till import ring\nimport shop.io\n",
            ),
        ]);
        let from = oma_code_core::uri::from_path(project.root().path());
        for (file, text) in [
            ("shop/__init__.py", ""),
            ("shop/cart.py", cart),
            ("shop/till.py", "def ring(): pass\n"),
            ("shop/io/__init__.py", ""),
            ("shop/io/disk.py", "def read(): ...\n"),
            (
                "shop-1.0.dist-info/direct_url.json",
                &format!("{{ \"url\": \"{from}\" }}"),
            ),
            ("shop-1.0.dist-info/RECORD", "shop/cart.py,,\n"),
        ] {
            environment(&project, ".venv", file, text);
        }
        let places = [
            ("app.py", "|total"),
            // Two have this text, and the folder of one is called as that of the copy.
            ("app.py", "|read"),
            ("app.py", "shop.|io\n"),
            // Somebody has changed it since.
            ("app.py", "|ring"),
        ];
        let (found, open) = declared(&project, &places);
        let expected = [
            "source/cart.py:1:5",
            "code/io/disk.py:1:5",
            "code/io/__init__.py:1:1",
        ];
        assert_eq!(found[..3], expected);
        assert_eq!(open, [(3, Why::Missing)]);
    }

    /// `ty` gives no type to code that the program never comes to. Where nothing but the condition says what a value is,
    /// nobody knows it.
    #[test]
    fn code_that_the_program_never_comes_to() {
        let text = "import sys\nfrom shop import Cart\n\ndef run(cart: Cart):\n    \
                    if sys.version_info < (3, 8):\n        return cart.total\n    \
                    if not isinstance(cart, Cart):\n        Cart().total\n        cart.close()\n    \
                    sys.exit(1)\n    cart.add(count=1)\n    cart.gone\n    len('x')\n    'x'.upper()\n";
        let shop =
            "class Cart:\n    total = 0\n    def close(self): ...\n    def add(self, count): ...\n";
        let project = Project::new(&[("shop.py", shop), ("app.py", text)]);
        let places = [
            ("app.py", "return cart.|total"),
            ("app.py", "Cart().|total"),
            ("app.py", ".|add"),
            ("app.py", "|count"),
            ("app.py", ".|upper"),
            ("app.py", ".|close"),
            ("app.py", ".|gone"),
        ];
        let (found, open) = declared(&project, &places);
        let known = ["shop.py:2:5", "shop.py:2:5", "shop.py:4:9", "shop.py:4:19"];
        assert_eq!(found[..4], known);
        assert!(found[4].starts_with("~builtins.pyi:"), "{found:?}");
        assert_eq!(open, [(9, Why::Untyped), (12, Why::Untyped)]);
    }

    /// A value that comes from a dead branch keeps that branch's type in a use under the same condition.
    #[test]
    fn a_value_from_a_decided_branch() {
        let text = "import sys\nPY2 = sys.version_info[0] == 2\n\
                    class Old:\n    def close(self): ...\n\
                    class New:\n    def close(self): ...\n\
                    tool = Old() if PY2 else New()\n\
                    if PY2:\n    tool.close()\n";
        let project = Project::new(&[("app.py", text)]);
        assert_eq!(
            all_known(&project, &[("app.py", "tool.|close()")]),
            ["app.py:4:9"]
        );
    }

    /// Such code uses a module by a name that only an import behind the end of the file gives.
    #[test]
    fn unreached_code_in_a_text_with_more_at_its_end() {
        let text = "import shop\n\ndef run():\n    exit()\n    shop.cart.Cart().total\n\n\
                    if False:\n    shop.cart.Cart().close\n";
        let cart = "class Cart:\n    total = 0\n    close = 1\n";
        let project = Project::new(&[
            ("shop/__init__.py", ""),
            ("shop/cart.py", cart),
            ("app.py", text),
        ]);
        let context = project.context();
        let setup = Setup {
            options: json!({}),
            environment: None,
            installed: None,
            is_brief: false,
            may_guess: false,
            temporary: vec![],
        };
        let mut ty = Ty::begin(&context, &ProjectPath::root(), setup).unwrap();
        let app = path("app.py");
        let more = format!("{text}\ndef __(): import shop.cart\n");
        ty.write(&app, Arc::new(SourceText::new(more))).unwrap();
        let places = ["total", "close"];
        let spots = places.map(|name| Spot::new(&app, text.find(name).unwrap()));
        let found = unreached(&mut ty, &Files::new(&context), &spots).unwrap();
        let declared = places.map(|name| {
            let spot = Spot::new(&path("shop/cart.py"), cart.find(name).unwrap());
            Ok(vec![Target::Inside(spot)])
        });
        assert_eq!(found, declared);
    }

    /// Nobody knows where Python lies, and `ty` finds another `json` when it looks for the source.
    #[test]
    fn a_module_with_a_name_from_python() {
        let project = Project::new(&[
            ("shop/pyproject.toml", "[project]\nname = 'shop'\n"),
            ("shop/src/json.py", "def loads(): ...\n"),
            ("shop/src/basket.py", "from .json import loads\nloads()\n"),
            ("app.py", "import json\njson.loads('1')\n"),
        ]);
        let places = [
            ("app.py", "|json\n"),
            ("app.py", "json.|loads"),
            ("shop/src/basket.py", "|loads()"),
        ];
        let found = all_known(&project, &places);
        assert_eq!(found[0], "~__init__.pyi:1:1");
        assert!(found[1].starts_with("~__init__.pyi:"), "{}", found[1]);
        assert_eq!(found[2], "shop/src/json.py:1:5");
    }

    /// The other package has modules with the same names, and `ty` takes the source of one for that of the stub.
    #[test]
    fn stubs_and_their_sources() {
        let use_ = "import native, pure\nnative.make()\npure.make()\n";
        let project = Project::new(&[
            ("lib-a/pyproject.toml", "[project]\n"),
            ("lib-a/src/native.pyi", "def make(): ...\n"),
            ("lib-a/src/pure.pyi", "def make(): ...\n"),
            ("lib-a/src/pure.py", "one = 1\ndef make(): ...\n"),
            ("lib-a/src/main.py", use_),
            ("lib-b/pyproject.toml", "[project]\n"),
            ("lib-b/src/native.py", "two = 2\ndef make(): ...\n"),
            ("lib-b/src/pure.py", "def make(): ...\n"),
        ]);
        let places = [
            ("lib-a/src/main.py", "native.|make"),
            ("lib-a/src/main.py", "pure.m|ake"),
        ];
        let (found, open) = declared(&project, &places);
        assert_eq!(found, ["", "lib-a/src/pure.py:2:5"]);
        assert_eq!(open, [(2, Why::Undecided)]);
    }

    /// The module has the name, but from an import that nobody can follow.
    #[test]
    fn a_star_that_leads_nowhere() {
        let project = Project::new(&[
            ("shop.py", "from gone import make\ndef sell(): ...\n"),
            ("app.py", "from shop import *\nmake()\nsell()\n"),
        ]);
        let places = [("app.py", "|make()"), ("app.py", "|sell()")];
        let (found, open) = declared(&project, &places);
        assert_eq!(found, ["app.py:1:18", "shop.py:2:5"]);
        assert_eq!(open, [(2, Why::Missing)]);
    }

    /// `ty` passes over it, and takes what the file or Python has under this name. A folder with its name says nothing.
    #[test]
    fn a_star_import_from_a_missing_package() {
        let text = "def make(): ...\nfrom gone import *\nmake()\nopen()\ndef own(): ...\nown()\n";
        let places = [
            ("a.py", "\n|make()"),
            ("a.py", "|open()"),
            ("a.py", "\n|own()"),
        ];
        for other in ["other/notes.md", "gone/notes.md"] {
            let project = Project::new(&[("a.py", text), (other, "")]);
            let (found, open) = declared(&project, &places);
            assert_eq!(found[2], "a.py:5:5");
            assert_eq!(open, [(3, Why::Missing), (4, Why::Missing)]);
            environment(&project, ".venv", "gone.py", "def make(): ...\n");
            let (found, open) = declared(&project, &places);
            assert!(found[0].ends_with("gone.py:1:5"), "{found:?}");
            assert_eq!(open, []);
        }
    }

    #[test]
    fn a_namespace_package() {
        let project = Project::new(&[
            ("shop/parts/wheel.py", "class Wheel: ...\n"),
            (
                "other/tool.py",
                "import shop.parts.wheel\nshop.parts.wheel.Wheel\n",
            ),
        ]);
        let found = all_known(
            &project,
            &[
                ("other/tool.py", "|Wheel"),
                ("other/tool.py", "parts.|wheel\n"),
            ],
        );
        assert_eq!(
            found,
            ["shop/parts/wheel.py:1:7", "shop/parts/wheel.py:1:1"]
        );
        // No file stands for a folder.
        let places = [
            "import |shop",
            "import shop.|parts",
            "\n|shop.parts",
            "\nshop.|parts",
        ];
        let places = places.map(|line| ("other/tool.py", line));
        let (found, open) = declared(&project, &places);
        assert_eq!(found, ["", "", "", ""]);
        assert_eq!(open, [1, 1, 2, 2].map(|line| (line, Why::Missing)));
    }

    /// Each of these is open for a reason of its own, and the good one between them is not spoiled.
    #[test]
    fn places_that_nobody_can_decide() {
        let text = "def f(cart, *, total): ...\ndef g(cart):\n    cart.total\n    f(cart, total=1)\n    \
                    cart(total=1)\n    'total'\n    # total\n    missing\n";
        let project = Project::new(&[("a.py", text)]);
        let places = [
            ("a.py", "cart.|total"),
            ("a.py", ", |total=1"),
            ("a.py", "cart(|total"),
            ("a.py", "'|total"),
            ("a.py", "# |total"),
            ("a.py", "|missing"),
        ];
        let (found, open) = declared(&project, &places);
        assert_eq!(found, ["", "a.py:1:16", "", "", "", ""]);
        let expected = [
            (3, Why::Untyped),
            (5, Why::Untyped),
            (6, Why::Undecided),
            (7, Why::Undecided),
            (8, Why::Undecided),
        ];
        assert_eq!(open, expected);
        let mut place = at(&project, "a.py", "|missing");
        place.path = path("b.py");
        let (_, open) = parts(definition(&project.context(), &[place]).unwrap());
        assert_eq!(open[0].why, Why::Unread);
    }

    #[test]
    fn what_a_function_without_annotations_returns() {
        let text = "class Cart:\n    total = 1\ndef make(size: int, more):\n    cart = Cart()\n    \
                    def add(): ...\n    return cart\nclass Shop:\n    def open(self): return make(1, 2)\n\
                    Shop().open().total\n";
        let project = Project::new(&[("a.py", text)]);
        assert_eq!(all_known(&project, &[("a.py", "().|total")]), ["a.py:2:5"]);
    }

    /// Two apps of one repository, each with packages of its own.
    #[test]
    fn several_environments() {
        let app = "from metrics import total\ntotal\n";
        let project = Project::new(&[("one/app.py", app), ("two/app.py", app)]);
        environment(&project, "one/.venv", "metrics.py", "total = 1\n");
        environment(&project, "two/.venv", "metrics.py", "\ntotal = 1\n");
        let places = [("one/app.py", "\n|total"), ("two/app.py", "\n|total")];
        let found = all_known(&project, &places);
        assert_eq!(found, ["~metrics.py:1:1", "~metrics.py:2:1"]);
    }

    /// Each package has a folder with tests, and these have the same names. `ty` takes the first one for all.
    #[test]
    fn equal_modules() {
        let use_ = "from tests.utils import make\nfrom .utils import make as same\nmake, same\n";
        let project = Project::new(&[
            ("tests/__init__.py", ""),
            ("tests/utils.py", "def make(): ...\n"),
            ("tests/a.py", use_),
            ("my-lib/pyproject.toml", "[project]\nname = 'my-lib'\n"),
            ("my-lib/tests/__init__.py", ""),
            ("my-lib/tests/utils.py", "\ndef make(): ...\n"),
            ("my-lib/tests/a.py", use_),
            // These get it from another module.
            ("my-lib/tests/b.py", "from .a import make as other\nother\n"),
            ("my-lib/tests/c.py", "from tests import a\na.same\n"),
        ]);
        let places = [
            ("tests/a.py", "|make, same"),
            ("tests/a.py", "make, |same"),
            ("my-lib/tests/a.py", "|make, same"),
            ("my-lib/tests/a.py", "make, |same"),
            ("my-lib/tests/b.py", "\n|other"),
            ("my-lib/tests/c.py", "a.|same"),
        ];
        let (root, own) = ("tests/utils.py:1:5", "my-lib/tests/utils.py:2:5");
        assert_eq!(
            all_known(&project, &places),
            [root, root, own, own, own, own]
        );
    }

    /// The project says where `ty` has to look first, and nothing comes before that.
    #[test]
    fn a_folder_that_the_project_names() {
        let project = Project::new(&[
            ("ty.toml", "[environment]\nextra-paths = ['lib']\n"),
            ("lib/utils.py", "def make(): ...\n"),
            ("tools/utils.py", "\ndef make(): ...\n"),
            ("tools/a.py", "from utils import make\nmake()\n"),
        ]);
        let (found, open) = declared(&project, &[("tools/a.py", "|make()")]);
        assert_eq!(found, ["lib/utils.py:1:5"]);
        assert_eq!(open, [(2, Why::Undecided)]);
    }

    /// Nobody can tell which of two services a script means. What is found is shown all the same.
    #[test]
    fn a_module_of_two_services() {
        let project = Project::new(&[
            ("a/pyproject.toml", "[project]\nname = 'a'\n"),
            ("a/src/config.py", "def load(): ...\n"),
            ("b/pyproject.toml", "[project]\nname = 'b'\n"),
            ("b/src/config.py", "\ndef load(): ...\n"),
            ("b/src/main.py", "from config import load\n"),
            (
                "start.py",
                "from config import load\nimport os\nload, os.path\n",
            ),
            // Its name is there as soon as somebody has imported it.
            ("a/src/plain/near.py", ""),
            ("a/src/plain/far.py", "def load(): ...\n"),
            ("b/src/plain/far.py", "\ndef load(): ...\n"),
            ("b/src/whole.py", "import plain.near\nplain.far.load\n"),
            ("whole.py", "import plain.near\nplain.far.load\n"),
        ]);
        let main = ("b/src/main.py", "import |load");
        assert_eq!(all_known(&project, &[main]), ["b/src/config.py:2:5"]);
        let places = [
            ("start.py", "import |load"),
            ("start.py", "|load, os"),
            ("start.py", "|os.path"),
        ];
        let (found, open) = declared(&project, &places);
        let first = "a/src/config.py:1:5";
        assert_eq!(found[..2], [first, first]);
        assert_eq!(open, [(1, Why::Undecided), (3, Why::Undecided)]);
        let whole = ("b/src/whole.py", "far.|load");
        assert_eq!(all_known(&project, &[whole]), ["b/src/plain/far.py:2:5"]);
        let (found, open) = declared(&project, &[("whole.py", "far.|load")]);
        assert_eq!(found, ["a/src/plain/far.py:1:5"]);
        assert_eq!(open, [(2, Why::Undecided)]);
    }

    /// Without the text about the folder nobody finds the one, and the other one is wrong.
    #[test]
    fn a_folder_that_a_file_puts_in_front() {
        let project = Project::new(&[
            ("cart.py", "def load(): ...\n"),
            ("app/cart.py", "\ndef load(): ...\n"),
            ("app/only.py", "def make(): ...\n"),
            (
                "a.py",
                "import sys\nsys.path.insert(0, 'app')\nfrom cart import load\nfrom only import make\n",
            ),
            (
                "b.py",
                "import sys\nsys.path.insert(0, far)\nfrom cart import load\n",
            ),
        ]);
        let places = [("a.py", "import |load"), ("a.py", "import |make")];
        let found = all_known(&project, &places);
        assert_eq!(found, ["app/cart.py:2:5", "app/only.py:1:5"]);
        let places = [at(&project, "b.py", "import |load")];
        let (found, open) = parts(definition(&project.context(), &places).unwrap());
        assert_eq!(shown(&found[0]), "cart.py:1:5");
        assert_eq!(open[0].message, "`cart` can be cart.py or app/cart.py here");
    }

    /// Only `ty` knows through which modules it gets to a type. One of them imports what two services have.
    #[test]
    fn a_module_behind_a_type() {
        let use_ = "from helpers import cart\ncart.size\n";
        let project = Project::new(&[
            ("a/pyproject.toml", "[project]\nname = 'a'\n"),
            ("a/src/config.py", "class Cart:\n    size = 1\n"),
            ("b/pyproject.toml", "[project]\nname = 'b'\n"),
            ("b/src/config.py", "\nclass Cart:\n    size = 1\n"),
            (
                "b/src/helpers.py",
                "from config import Cart\ncart = Cart()\n",
            ),
            ("b/src/main.py", use_),
            ("start.py", use_),
        ]);
        let found = all_known(&project, &[("b/src/main.py", "cart.|size")]);
        assert_eq!(found, ["b/src/config.py:3:5"]);
        // Nothing says that this one belongs to the second service.
        let (_, open) = declared(&project, &[("start.py", "cart.|size")]);
        assert_eq!(open, [(2, Why::Undecided)]);
    }

    /// What is in doubt in one file is so where others import it. The rest of them is sure.
    #[test]
    fn a_module_that_another_file_cannot_tell() {
        let project = Project::new(&[
            ("a/pyproject.toml", "[project]\nname = 'a'\n"),
            ("a/src/config.py", "def load(): ...\n"),
            ("b/pyproject.toml", "[project]\nname = 'b'\n"),
            ("b/src/config.py", "\ndef load(): ...\n"),
            ("start.py", "from config import load\n"),
            (
                "main.py",
                "\"\"\"As in:\n\nfrom start import run\n\"\"\"\nrun = [1]\nfrom start import load\nrun\nload()\n",
            ),
        ]);
        let places = [("main.py", "|run\nload"), ("main.py", "|load()")];
        let (found, open) = declared(&project, &places);
        assert_eq!(found, ["main.py:5:1", "a/src/config.py:1:5"]);
        assert_eq!(open, [(8, Why::Undecided)]);
    }

    /// The package that a module wants to import is installed, and has the name of the one that it lies in.
    #[test]
    fn the_name_of_an_installed_package() {
        let project = Project::new(&[
            ("pyproject.toml", "[project]\nname = 'lib'\n"),
            ("src/far/grpc/__init__.py", "connect = 1\n"),
            (
                "src/far/grpc/a.py",
                "from grpc import connect\nimport grpc\n",
            ),
        ]);
        environment(&project, ".venv", "grpc/__init__.py", "\nconnect = 1\n");
        let places = [
            ("src/far/grpc/a.py", "import |connect"),
            ("src/far/grpc/a.py", "import |grpc"),
        ];
        let found = all_known(&project, &places);
        assert_eq!(found, ["~__init__.py:2:1", "~__init__.py:1:1"]);
    }

    /// `ty` takes the first parameter of every method for the object, and would lead into `patch`.
    #[test]
    fn a_static_method() {
        let text = "class Config:\n    total = 0\nclass Base:\n    def __init__(self):\n        self.total = 1\n\
                    class App(Base):\n    @staticmethod\n    def patch(config: Config):\n        config.total = 2\n    \
                    def show(this):\n        this.size = 3\nBase().total, App().size\nApp().total\n";
        let project = Project::new(&[("a.py", text)]);
        let places = [
            ("a.py", "config.|total"),
            ("a.py", "Base().|total"),
            ("a.py", "App().|size"),
            ("a.py", "App().|total"),
        ];
        let (found, open) = declared(&project, &places);
        assert_eq!(found, ["a.py:2:5", "a.py:5:14", "a.py:11:14", ""]);
        assert_eq!(open, [(13, Why::Untyped)]);
    }

    #[test]
    fn several_declarations() {
        let text = "from typing import overload\n@overload\ndef f(a: int): ...\n@overload\n\
                    def f(a: str): ...\ndef f(a): ...\nf(1)\nif f: x = 1\nelse: x = 2\nx\n\
                    import sys\nclass A:\n  if sys.platform == 'win32':\n    y = 1\n  else:\n    y = 2\nA.y\n";
        let project = Project::new(&[("a.py", text)]);
        let found = all_known(
            &project,
            &[("a.py", "|f(1)"), ("a.py", "2\n|x\n"), ("a.py", "A.|y")],
        );
        assert_eq!(
            found,
            [
                "a.py:3:5 a.py:5:5 a.py:6:5",
                "a.py:8:7 a.py:9:7",
                "a.py:14:5 a.py:16:5"
            ]
        );
    }
}
