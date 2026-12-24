//! Asks what every name means.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::PathBuf;
use std::time::{Duration, Instant};

use oma_code_core::{Context, Declaration, Engine, Found, Location, Open, Place, ProjectPath};
use oma_code_dart::Dart;
use oma_code_dart::syntax::arena::Arena;

use crate::index::{Declared, File, Id, all_of, declared_in, line, one_sdk, wanted_at};

pub fn compare(context: &Context, files: &[File]) -> Vec<String> {
    let known: RefCell<HashMap<PathBuf, Declared>> = RefCell::default();
    let ids = |declaration: &Declaration| -> Vec<Id> {
        let (path, text) = match &declaration.path {
            Location::Project(path) => (context.root().absolute(path), context.read(path).ok()),
            Location::Outside(path) => (path.clone(), context.read_outside(path).ok()),
        };
        let text = text.expect("the text of a declaration");
        let mut known = known.borrow_mut();
        let declared = known
            .entry(path.clone())
            .or_insert_with(|| declared_in(&one_sdk(&path.to_string_lossy()), text.as_str()));
        let at = text.offset(declaration.at).expect("a place") as u32;
        let declared = declared.get(&at).into_iter().flatten();
        declared.map(|(id, _)| id.clone()).collect()
    };
    let mut tally: BTreeMap<&str, usize> = BTreeMap::new();
    let mut reasons: BTreeMap<String, (usize, String)> = BTreeMap::new();
    let mut differences = Vec::new();
    let mut slowest = (Duration::ZERO, String::new());
    for files in files.chunks(16) {
        let mut places = Vec::new();
        let mut wanted = Vec::new();
        for file in files {
            let arena = Arena::default();
            let tree = all_of(&arena, file.text.as_str());
            let mut seen = BTreeSet::new();
            for &name in tree.hits {
                if seen.insert(name.start) {
                    places.push(Place {
                        path: file.path.clone(),
                        at: file.text.position(name.start as usize),
                    });
                    wanted.push((wanted_at(file, name), file.has_errors));
                }
            }
        }
        let started = Instant::now();
        let answer = Dart.definition(context, &places);
        let took = started.elapsed();
        if took > slowest.0 {
            slowest = (took, files[0].path.to_string());
        }
        let (lists, open): (Vec<Vec<Declaration>>, Vec<Open>) = match answer {
            Ok(Found::Complete(all)) => (all.into_items(), Vec::new()),
            Ok(Found::Incomplete(some)) => {
                let open = some.open().to_vec();
                (some.into_items(), open)
            }
            Err(refusal) => {
                differences.push(format!("no answer: {refusal}"));
                continue;
            }
        };
        let open: HashMap<(&ProjectPath, _), &Open> = open
            .iter()
            .filter_map(|one| Some(((&one.path, one.at?), one)))
            .collect();
        for ((place, (wanted, has_errors)), list) in places.iter().zip(&wanted).zip(&lists) {
            let is_here = |one: &Declaration| matches!(&one.path, Location::Project(path) if *path == place.path);
            let is_own = |one: &Declaration| one.at == place.at && is_here(one);
            // `new` in `new _();`
            let is_beside = |one: &Declaration| one.at.line() == place.at.line() && is_here(one);
            let mine: BTreeSet<Id> = list
                .iter()
                .filter(|one| !is_own(one))
                .flat_map(&ids)
                .collect();
            let show = |ids: &BTreeSet<Id>| {
                let ids: Vec<String> = ids.iter().map(Id::to_string).collect();
                ids.join(" & ")
            };
            let is_implied = !wanted.is_empty() && wanted.iter().all(|id| id.member == ".new");
            let result = if is_implied && list.iter().any(is_beside) {
                "right: a class whose constructor calls one above"
            } else if let Some(open) = open.get(&(&place.path, place.at)) {
                let reason = format!("{:?}: {}", open.why, open.message);
                let nothing = if wanted.is_empty() {
                    "nothing there, "
                } else {
                    ""
                };
                let count = reasons.entry(format!("{nothing}{reason}")).or_default();
                count.0 += 1;
                count.1 = format!("{place}: {}", line(context, place));
                if wanted.is_empty() {
                    "open, and the index has nothing there"
                } else {
                    "open"
                }
            } else if wanted.is_empty() && mine.is_empty() {
                "right: its own name, or something in a function"
            } else if wanted.is_empty() && mine.iter().all(|id| id.member == "call") {
                "right: a label where an object is called, which the index leaves out"
            } else if wanted.is_empty() && *has_errors {
                "found in a file with errors, where the index has nothing"
            } else if wanted
                .iter()
                .any(|id| mine.contains(id) || is_same(id, &mine))
            {
                "right"
            } else {
                differences.push(format!(
                    "{place} is {} and not {}: {}",
                    if list.is_empty() {
                        "nothing".to_owned()
                    } else if mine.is_empty() {
                        "local".to_owned()
                    } else {
                        show(&mine)
                    },
                    if wanted.is_empty() {
                        "that".to_owned()
                    } else {
                        show(wanted)
                    },
                    line(context, place)
                ));
                "WRONG"
            };
            *tally.entry(result).or_default() += 1;
        }
    }
    let all: usize = tally.values().sum();
    println!(
        "{all} names; the slowest answer took {:.0} ms ({})",
        slowest.0.as_secs_f64() * 1000.0,
        slowest.1
    );
    for (result, count) in tally {
        println!("{count:8} {result}");
    }
    let mut reasons: Vec<_> = reasons.into_iter().collect();
    reasons.sort_by_key(|(reason, (count, _))| {
        (reason.starts_with("nothing"), std::cmp::Reverse(*count))
    });
    for (reason, (count, example)) in reasons.iter().take(60) {
        println!("{count:8} open: {reason}\n            {example}");
    }
    differences
}

/// Every object has these, and the index gives those of `T?` to `Object`.
fn is_same(wanted: &Id, mine: &BTreeSet<Id>) -> bool {
    wanted.top == "Object"
        && matches!(
            wanted.member.as_str(),
            "hashCode" | "toString" | "runtimeType"
        )
        && !mine.is_empty()
}
