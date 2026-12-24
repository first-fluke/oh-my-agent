//! Answers about random declarations of a real repository, compared with the complete compiler. By hand, see
//! `.github/workflows/code-tool-compare.yml`.

use std::fmt::Write;
use std::path::Path;

use oma_code_core::testing::Project;
use oma_code_core::{Language, Place, Root};

use crate::complete::Complete;
use crate::disk::Disk;
use crate::parts;
use crate::traps::{ask, is_named};

/// `OMA_COMPARE` is the folder of the repository.
#[test]
#[ignore = "needs a repository in OMA_COMPARE"]
fn references_to_random_declarations() {
    let variable = |name: &str| std::env::var(name).ok();
    let number = |name: &str, usual: u64| {
        let text = variable(name);
        text.map_or(usual, |text| text.parse().expect("a number"))
    };
    let root = variable("OMA_COMPARE").expect("the folder of a repository");
    let root = Root::open(Path::new(&root)).unwrap();
    let mut state = number("OMA_COMPARE_SEED", 1);
    let count = usize::try_from(number("OMA_COMPARE_COUNT", 100)).unwrap();
    let mut random = |limit: usize| {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        usize::try_from(state >> 33).unwrap() % limit
    };

    let project = Project::new(&[]);
    let context = project.context_in(root.clone());
    let (files, _) = parts(context.files().unwrap());
    let files = files.iter().filter(|path| !context.is_ignored(path));
    let files = files.filter(|path| Language::of(path) == Some(Language::TypeScript));
    let files: Vec<_> = files.collect();
    let mut asked = Vec::new();
    while asked.len() < count {
        let found = oma_code_syntax::outline(&context, files[random(files.len())]);
        let mut symbols = found.map_or(Vec::new(), |found| parts(found).0);
        if symbols.is_empty() {
            continue;
        }
        let symbol = symbols.swap_remove(random(symbols.len()));
        let context = project.context_in(root.clone());
        let answer = ask(&context, &symbol);
        context.finish();
        asked.push((symbol, answer));
    }

    // Only now, because it needs more memory than all questions together may have.
    let disk = Disk::new(&context);
    let complete = Complete::load(&context, &disk);
    asked.retain(|(symbol, _)| complete.has(&symbol.place.path));
    let places: Vec<_> = asked.iter().map(|(symbol, _)| &symbol.place).collect();
    let truth = complete.uses(&places);
    let (mut all, mut named, mut wrong) = (0, 0, String::new());
    for ((symbol, answer), truth) in asked.iter().zip(truth) {
        let name = format!("{} at {}", symbol.name, symbol.place);
        let (have, open) = match answer {
            Ok(answer) => answer,
            Err(refusal) => {
                writeln!(wrong, "{name}: {}", refusal.message).unwrap();
                continue;
            }
        };
        let is_open = |place: &&Place| is_named(open, &(place.path.clone(), place.at.line()));
        let lost = truth.uses.difference(have);
        let (open, lost): (Vec<_>, Vec<_>) = lost.partition(is_open);
        all += truth.uses.len();
        named += open.len();
        let more = have.difference(&truth.uses);
        let more = more.filter(|place| {
            let is_known = truth.related.contains(place) || complete.leads(place, &symbol.place);
            !is_known && complete.has(&place.path) && complete.sees_all(&place.path)
        });
        let lost = lost.into_iter().map(|place| ("not a word about", place));
        for (what, place) in lost.chain(more.map(|place| ("the judge does not have", place))) {
            let text = context.line(&place.path, place.at).unwrap_or_default();
            writeln!(wrong, "{name}: {what} {place} {}", text.trim()).unwrap();
        }
    }
    let count = asked.len();
    let summary = format!("{count} declarations, {all} uses, {named} of them open");
    println!("{summary}");
    assert!(wrong.is_empty(), "{summary}\n{wrong}");
}
