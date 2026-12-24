//! Asks for the references of every declaration.
//!
//! What overrides a member and what that overrides belongs to it, as in `kin.rs`. The analyzer says what stands above a
//! class; everything else here is written once more and not taken from the crate.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::Path;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use oma_code_core::{
    Context, Engine, Found, Open, Place, ProjectPath, Reason, Symbol, SymbolKind, parallel,
};
use oma_code_dart::Dart;
use oma_code_dart::syntax::arena::Arena;
use oma_code_dart::syntax::ast::{ClassKind, Flags, Kind, N};
use oma_code_dart::syntax::parser;

use crate::index::{Above, ClassId, File, Id, Index, all_of, declared_in, line, wanted_at};

/// A place in the repository: the number of the file, and the offset.
type Spot = (usize, u32);

/// What a file says about its names.
struct Names {
    /// What each name means.
    used: Vec<(u32, BTreeSet<Id>)>,
    /// What each name declares, and whether a class below can override it.
    declared: Vec<(u32, Vec<(Id, bool)>)>,
    /// `this.x` and `super.x` in parameters, and which of these count by their position: such a name is free.
    leading: Vec<u32>,
    by_position: Vec<u32>,
    /// Names that mean exactly the member they lead to, and never one that overrides it.
    exact: Vec<u32>,
    labels: Vec<u32>,
}

fn names(file: &File) -> Names {
    let arena = Arena::default();
    let tree = all_of(&arena, file.text.as_str());
    let mut names = Names {
        used: Vec::new(),
        declared: Vec::new(),
        leading: Vec::new(),
        by_position: Vec::new(),
        exact: Vec::new(),
        labels: Vec::new(),
    };
    let mut seen = HashSet::new();
    for &name in tree.hits {
        if !seen.insert(name.start) {
            continue;
        }
        names.used.push((name.start, wanted_at(file, name)));
        let Some(parent) = name.parent() else {
            continue;
        };
        match parent.kind {
            Kind::Parameter(_) if parent.has(Flags::THIS | Flags::SUPER) => {
                names.leading.push(name.start);
                if parent.has(Flags::SUPER) && !parent.has(Flags::NAMED) {
                    names.by_position.push(name.start);
                }
            }
            Kind::Argument { name: label, .. } if label == name => names.labels.push(name.start),
            _ => {}
        }
        if is_exact(name) {
            names.exact.push(name.start);
        }
    }
    let declared = declared_in(&file.name, file.text.as_str());
    names.declared.extend(declared);
    names.declared.sort_unstable();
    names
}

/// Is it behind `super`, or where a constructor sets a field? In a mixin `super` is what the class with the mixin has above
/// it, and that can override what the mixin sees.
fn is_exact(name: N) -> bool {
    let is_super = |node: N| matches!(node.kind, Kind::Member { target, .. } if matches!(target.kind, Kind::Super));
    let parent = name.parent().expect("something around a name");
    let is_there = match (parent.kind, parent.parent().map(|call| call.kind)) {
        (Kind::Parameter(_), _) => return parent.has(Flags::THIS | Flags::SUPER),
        (Kind::FieldInitializer { name: field, .. }, _) => return field == name,
        (Kind::Argument { name: label, .. }, Some(Kind::Call { callee, .. })) => {
            label == name && is_super(callee)
        }
        _ => is_super(parent),
    };
    let mut around = name.ancestors();
    let class = around.find_map(|node| match node.kind {
        Kind::Class(class) => Some(class.kind),
        _ => None,
    });
    is_there && class != Some(ClassKind::Mixin)
}

struct Truth<'t> {
    context: &'t Context,
    files: &'t [File],
    /// Which names mean a declaration.
    uses: HashMap<Id, Vec<Spot>>,
    /// Where it is declared, and whether a class below can override it.
    declared: HashMap<Id, Vec<(Spot, bool)>>,
    /// The parameters that lead to a field or to another parameter.
    led: HashMap<Id, Vec<Id>>,
    /// Names of which the index says nothing.
    nameless: HashSet<Spot>,
    by_position: HashSet<Spot>,
    exact: HashSet<Spot>,
    labels: HashSet<Spot>,
    /// What stands above each class, and what below, for each project.
    above: &'t [Above],
    below: Vec<Above>,
    libraries: HashMap<&'t str, &'t str>,
    /// Where files outside of the repository lie, and what a class below can override of what they declare.
    places: &'t HashMap<String, String>,
    outside: Mutex<HashMap<String, HashSet<Id>>>,
    /// The names of the files between which conditions choose.
    chosen: HashSet<String>,
}

struct Question {
    at: Spot,
    name: String,
    ids: Vec<Id>,
}

/// What an answer has to have, and what it can have.
#[derive(Default)]
struct Expected {
    must: BTreeSet<Spot>,
    may: HashSet<Spot>,
    /// All declarations that belong to it.
    ids: HashSet<Id>,
}

impl<'t> Truth<'t> {
    fn new(context: &'t Context, index: &'t Index) -> (Self, Vec<Question>) {
        let files = &index.files;
        let below = index.projects.iter().map(|above| {
            let mut below = Above::new();
            for (class, above) in above {
                for one in above {
                    below.entry(one.clone()).or_default().push(class.clone());
                }
            }
            below
        });
        let mut truth = Truth {
            context,
            files,
            uses: HashMap::new(),
            declared: HashMap::new(),
            led: HashMap::new(),
            nameless: HashSet::new(),
            by_position: HashSet::new(),
            exact: HashSet::new(),
            labels: HashSet::new(),
            above: &index.projects,
            below: below.collect(),
            libraries: HashMap::new(),
            places: &index.places,
            outside: Mutex::default(),
            chosen: files.iter().flat_map(chosen).collect(),
        };
        let mut questions = Vec::new();
        for (number, names) in parallel(files, |_, file| names(file))
            .into_iter()
            .enumerate()
        {
            let file = &files[number];
            truth.libraries.insert(&file.name, &file.library);
            let spots = |all: Vec<u32>| all.into_iter().map(move |at| (number, at));
            truth.by_position.extend(spots(names.by_position));
            truth.exact.extend(spots(names.exact));
            truth.labels.extend(spots(names.labels));
            let used: HashMap<u32, &BTreeSet<Id>> =
                names.used.iter().map(|(at, ids)| (*at, ids)).collect();
            for (at, declared) in names.declared {
                let mut ids: Vec<Id> = declared.iter().map(|(id, _)| id.clone()).collect();
                let is_field = |id: &&Id| id.parameter.is_empty() && !id.member.starts_with('.');
                if let Some(field) = ids.iter().find(is_field).filter(|id| !id.member.is_empty()) {
                    // In a primary constructor a parameter can be a field, too.
                    let params = ids.iter().filter(|id| !id.parameter.is_empty());
                    let led = truth.led.entry(field.clone()).or_default();
                    led.extend(params.cloned());
                }
                if names.leading.contains(&at) {
                    let targets = used.get(&at).into_iter().flat_map(|ids| ids.iter());
                    for target in targets.clone() {
                        let led = truth.led.entry(target.clone()).or_default();
                        led.extend(ids.iter().cloned());
                    }
                    // `this.x` names the field.
                    let field = targets.filter(|id| id.parameter.is_empty());
                    let field: Vec<Id> = field.cloned().collect();
                    if !field.is_empty() {
                        ids = field;
                    }
                }
                for (id, can_be) in declared {
                    let spots = truth.declared.entry(id).or_default();
                    spots.push(((number, at), can_be));
                }
                if ids
                    .iter()
                    .any(|id| id.member.is_empty() && id.parameter.is_empty())
                {
                    // A class also stands for what it has without declaring it.
                    ids.retain(|id| id.member.is_empty() && id.parameter.is_empty());
                }
                let name = word(&file.text.as_str()[at as usize..]);
                let is_unnamed = ids
                    .iter()
                    .any(|id| id.member == ".new" && id.parameter.is_empty());
                if !is_unnamed && !name.is_empty() {
                    questions.push(Question {
                        at: (number, at),
                        name: name.to_owned(),
                        ids,
                    });
                }
            }
            for (at, ids) in names.used {
                if ids.is_empty() {
                    truth.nameless.insert((number, at));
                }
                for id in ids {
                    truth.uses.entry(id).or_default().push((number, at));
                }
            }
        }
        (truth, questions)
    }

    /// The same member of other classes.
    fn related(&self, id: &Id, classes: Option<&Vec<ClassId>>) -> Vec<Id> {
        let can_be = |id: &Id| {
            let mut declared = self.declared.get(id).into_iter().flatten();
            declared.any(|(_, can_be)| *can_be)
        };
        if !can_be(id) {
            return Vec::new();
        }
        let related = classes.into_iter().flatten().map(|(file, top)| Id {
            file: file.clone(),
            top: top.clone(),
            ..id.clone()
        });
        let library = |id: &Id| self.libraries.get(id.file.as_str());
        related
            .filter(|other| {
                let is_seen = !id.member.starts_with('_') || library(id) == library(other);
                is_seen && (can_be(other) || library(other).is_none() && self.can_be_outside(other))
            })
            .collect()
    }

    /// Can a class below override this declaration of a package or of the SDK?
    fn can_be_outside(&self, id: &Id) -> bool {
        let mut outside = self.outside.lock().expect("no panic");
        let known = outside.entry(id.file.clone()).or_insert_with(|| {
            let place = &self.places[&id.file];
            let text = self.context.read_outside(Path::new(place));
            let text = text.expect("a file of a package");
            let declared = declared_in(&id.file, text.as_str()).into_values().flatten();
            declared
                .filter_map(|(id, can_be)| can_be.then_some(id))
                .collect()
        });
        known.contains(id)
    }

    /// With all parameters that lead there.
    fn with_led(&self, mut ids: Vec<Id>) -> Vec<Id> {
        let mut at = 0;
        while at < ids.len() {
            for led in self.led.get(&ids[at]).into_iter().flatten() {
                if !ids.contains(led) {
                    ids.push(led.clone());
                }
            }
            at += 1;
        }
        ids
    }

    fn expected(&self, question: &Question) -> Expected {
        let mut expected = Expected::default();
        let home = self.files[question.at.0].project;
        for project in 0..self.above.len() {
            let is_here = |spot: &Spot| self.files[spot.0].project == project;
            let uses = |id: &Id| {
                let uses = self.uses.get(id).into_iter().flatten();
                uses.copied().filter(is_here)
            };
            let below = |id: &Id| {
                let class = (id.file.clone(), id.top.clone());
                self.related(id, self.below[project].get(&class))
            };
            let above = |id: &Id| {
                let class = (id.file.clone(), id.top.clone());
                // A project that does not see the class can still use what is above it.
                let seen = self.above[project].get(&class);
                self.related(id, seen.or_else(|| self.above[home].get(&class)))
            };
            let ids = question.ids.iter();
            let same = ids.clone().cloned().chain(ids.clone().flat_map(below));
            let same = self.with_led(same.collect());
            // Not with the parameters that lead there: who calls a constructor says which class it is.
            let above: Vec<Id> = ids.flat_map(above).collect();
            expected.must.extend(same.iter().flat_map(uses));
            let above_uses = above.iter().flat_map(uses);
            let can_end_here = above_uses.filter(|spot| !self.exact.contains(spot));
            expected.must.extend(can_end_here);
            for id in same.iter().chain(&above) {
                let declared = self.declared.get(id).into_iter().flatten();
                expected.may.extend(declared.map(|(spot, _)| *spot));
            }
            expected.ids.extend(same.into_iter().chain(above));
        }
        expected
    }

    /// The index only numbers extensions without a name, and these numbers count over all files of a library.
    fn is_ambiguous(&self, question: &Question) -> bool {
        question.ids.iter().any(|id| {
            let declared = self.declared.get(id).map_or(0, Vec::len);
            id.top == "extension-" && declared > 1
        })
    }

    /// What belongs to the declarations with the same names in the other files between which a condition chooses. The
    /// index knows only the usual one of them.
    fn twins(&self, question: &Question, expected: &Expected) -> Expected {
        let names = |id: &Id| [&id.top, &id.member, &id.parameter].map(String::clone);
        let is_chosen = |id: &&Id| {
            let name = id.file.rsplit('/').next().unwrap_or_default();
            self.chosen.contains(name)
        };
        let known: HashSet<_> = expected.ids.iter().filter(is_chosen).map(names).collect();
        if known.is_empty() {
            return Expected::default();
        }
        let twins = self.declared.keys().filter(is_chosen);
        let twins = twins.filter(|id| known.contains(&names(id)) && !expected.ids.contains(*id));
        self.expected(&Question {
            at: question.at,
            name: question.name.clone(),
            ids: twins.cloned().collect(),
        })
    }

    fn place(&self, (file, at): Spot) -> Place {
        let file = &self.files[file];
        Place {
            path: file.path.clone(),
            at: file.text.position(at as usize),
        }
    }
}

/// The names of the files between which conditions in this file choose.
fn chosen(file: &File) -> Vec<String> {
    let arena = Arena::default();
    let header = parser::header(&arena, 0, file.text.as_str());
    let directives = header.directives.iter().filter_map(|node| match node.kind {
        Kind::Directive(one) if !one.others.is_empty() => Some(one),
        _ => None,
    });
    let uris = directives.flat_map(|one| {
        let others = one.others.iter().map(|(_, uri)| *uri);
        others.chain([one.uri])
    });
    uris.filter_map(|uri| Some(uri.rsplit('/').next()?.to_owned()))
        .collect()
}

fn word(text: &str) -> &str {
    let end = text.find(|c: char| !c.is_ascii_alphanumeric() && c != '_' && c != '$');
    let word = &text[..end.unwrap_or(text.len())];
    // Not `operator`, and no sign.
    if word.starts_with(|c: char| c.is_ascii_digit()) {
        return "";
    }
    word
}

/// What came out of a question.
#[derive(Default)]
struct Result {
    took: Duration,
    is_refused: bool,
    uses: usize,
    /// Of what is open: uses, others, and names of which the index says nothing.
    open: [usize; 3],
    /// Why something is open.
    reasons: Vec<(String, Spot)>,
    differences: Vec<String>,
    unsure: BTreeMap<&'static str, (usize, String)>,
}

impl Result {
    /// The index says something else for a known reason.
    fn doubt(&mut self, what: &'static str, example: String) {
        self.unsure.entry(what).or_insert((0, example)).0 += 1;
    }
}

pub fn compare(context: &Context, index: &Index, one_of: usize) -> Vec<String> {
    let files = &index.files;
    let (truth, questions) = Truth::new(context, index);
    let questions: Vec<Question> = questions.into_iter().step_by(one_of).collect();
    let numbers: HashMap<&ProjectPath, usize> = files
        .iter()
        .enumerate()
        .map(|(number, file)| (&file.path, number))
        .collect();
    let results = parallel(&questions, |_, question| {
        ask(context, &truth, &numbers, question)
    });
    let mut took: Vec<(Duration, usize)> = results
        .iter()
        .enumerate()
        .map(|(number, result)| (result.took, number))
        .collect();
    took.sort_unstable();
    let show = |share: usize| {
        let at = (took.len() * share / 100).min(took.len().saturating_sub(1));
        let (took, number) = took[at];
        let question = &questions[number];
        let (millis, place) = (took.as_secs_f64() * 1000.0, truth.place(question.at));
        println!(
            "{share:4} % within {millis:6.0} ms: {} at {place}",
            question.name
        );
    };
    [50, 95, 99, 100].into_iter().for_each(show);
    let (mut right, mut with_open, mut refused, mut uses) = (0, 0, 0, 0);
    let mut open = [0; 3];
    let mut reasons: BTreeMap<String, (usize, Spot)> = BTreeMap::new();
    let mut unsure: BTreeMap<&str, (usize, String)> = BTreeMap::new();
    let mut differences = Vec::new();
    for result in results {
        refused += usize::from(result.is_refused);
        if !result.is_refused && result.differences.is_empty() {
            if result.open == [0; 3] {
                right += 1;
            } else {
                with_open += 1;
            }
        }
        uses += result.uses;
        for (sum, count) in open.iter_mut().zip(result.open) {
            *sum += count;
        }
        for (reason, spot) in result.reasons {
            reasons.entry(reason).or_insert((0, spot)).0 += 1;
        }
        for (what, (count, example)) in result.unsure {
            unsure.entry(what).or_insert((0, example)).0 += count;
        }
        differences.extend(result.differences);
    }
    println!(
        "{} questions: {right} complete and right, {with_open} right with open places, {refused} refused",
        questions.len()
    );
    println!(
        "{uses} uses found; open: {} uses, {} others, {} of which the index says nothing",
        open[0], open[1], open[2]
    );
    for (what, (count, example)) in unsure {
        println!("{count:8} {what}\n            {example}");
    }
    let mut reasons: Vec<_> = reasons.into_iter().collect();
    reasons.sort_by_key(|(_, (count, _))| std::cmp::Reverse(*count));
    for (reason, (count, spot)) in reasons.iter().take(60) {
        let place = truth.place(*spot);
        println!(
            "{count:8} open: {reason}\n            {place}: {}",
            line(context, &place)
        );
    }
    differences
}

fn ask(
    context: &Context,
    truth: &Truth,
    numbers: &HashMap<&ProjectPath, usize>,
    question: &Question,
) -> Result {
    let place = truth.place(question.at);
    let symbol = Symbol {
        name: question.name.clone(),
        own_name: question.name.clone(),
        kind: SymbolKind::Variable,
        start_line: place.at.line(),
        end_line: place.at.line(),
        place: place.clone(),
        flags: BTreeSet::new(),
    };
    let started = Instant::now();
    let answer = Dart.references(context, &symbol);
    let mut result = Result {
        took: started.elapsed(),
        ..Result::default()
    };
    let asked = format!("{} at {place}", question.name);
    let (found, open) = match answer {
        Ok(Found::Complete(all)) => (all.into_items(), Vec::new()),
        Ok(Found::Incomplete(some)) => {
            let open = some.open().to_vec();
            (some.into_items(), open)
        }
        Err(refusal) => {
            if refusal.reason == Reason::Unsupported {
                result.is_refused = true;
            } else {
                result.differences.push(format!("{asked}: {refusal}"));
            }
            return result;
        }
    };
    result.uses = found.len();
    let spot = |place: &Place| -> Option<Spot> {
        let number = *numbers.get(&place.path)?;
        let at = truth.files[number].text.offset(place.at)?;
        Some((number, at as u32))
    };
    let found: BTreeSet<Spot> = found.iter().filter_map(|one| spot(&one.place)).collect();
    let expected = truth.expected(question);
    let mut left_open: HashSet<Spot> = HashSet::new();
    let mut unread: HashSet<usize> = HashSet::new();
    for Open {
        path,
        at,
        why,
        message,
        ..
    } in open
    {
        let Some(at) = at else {
            unread.extend(numbers.get(&path));
            continue;
        };
        let Some(spot) = spot(&Place { path, at }) else {
            continue;
        };
        left_open.insert(spot);
        let sort = if expected.must.contains(&spot) {
            0
        } else if truth.nameless.contains(&spot) {
            2
        } else {
            1
        };
        result.open[sort] += 1;
        let is = ["a use", "another one", "nothing in the index"][sort];
        let reason = message.replace(&question.name, "…");
        result
            .reasons
            .push((format!("{is}, {why:?}: {reason}"), spot));
    }
    let show = |spot: Spot| {
        let place = truth.place(spot);
        format!("{place}: {}", line(context, &place))
    };
    let is_hidden = question.name.starts_with('_');
    let has_name = |spot: &Spot| {
        let there = word(&truth.files[spot.0].text.as_str()[spot.1 as usize..]);
        // The label of `this._x` is `x`.
        let is_label = question.name.strip_prefix('_') == Some(there);
        let is_free = is_hidden && truth.by_position.contains(spot);
        (there == question.name || is_label) && !is_free
    };
    for &spot in expected.must.difference(&found) {
        if left_open.contains(&spot) || unread.contains(&spot.0) || !has_name(&spot) {
            continue;
        }
        let difference = format!("lost {asked} in {}", show(spot));
        if truth.is_ambiguous(question) {
            let what = "not found, and can belong to another extension without a name";
            result.doubt(what, difference);
        } else if matches!(
            question.name.as_str(),
            "hashCode" | "toString" | "runtimeType"
        ) {
            // The index gives those of `T?` to `Object`.
            result.doubt("not found, and has every object", difference);
        } else {
            result.differences.push(difference);
        }
    }
    let mut twins = None;
    for &spot in found.difference(&expected.must) {
        if expected.may.contains(&spot) {
            continue;
        }
        let twins = twins.get_or_insert_with(|| truth.twins(question, &expected));
        let is_nameless = truth.nameless.contains(&spot);
        let before = &truth.files[spot.0].text.as_str()[..spot.1 as usize];
        let difference = format!("more {asked} in {}", show(spot));
        if is_nameless && truth.labels.contains(&spot) {
            result.doubt("found, and the index leaves this label out", difference);
        } else if is_nameless && truth.files[spot.0].has_errors {
            let what = "found in a file with errors, where the index has nothing";
            result.doubt(what, difference);
        } else if before.ends_with(['\'', '"']) {
            result.doubt("found in a text, which the index does not read", difference);
        } else if twins.must.contains(&spot) || twins.may.contains(&spot) {
            result.doubt(
                "found by a condition, which the index leaves out",
                difference,
            );
        } else {
            result.differences.push(difference);
        }
    }
    result
}
