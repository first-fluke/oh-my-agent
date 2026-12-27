//! Answers about random declarations of a real repository, compared with the complete compiler. By hand, see
//! `.github/workflows/code-tool-compare.yml`, which also asks for random names, see `walk/tests.rs`.

use std::fmt::Write;
use std::path::Path;

use oma_code_core::testing::Project;
use oma_code_core::{Language, Place, Reason, Root};

use crate::complete::Complete;
use crate::config::Configs;
use crate::disk::Disk;
use crate::graph::{Graph, scan};
use crate::own::Own;
use crate::parts;
use crate::traps::{Said, ask, is_named};

/// Random numbers, the same ones each time. It begins with any number.
pub struct Random(pub u64);

impl Random {
    /// The next one, smaller than `limit`.
    pub fn below(&mut self, limit: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        usize::try_from(self.0 >> 33).unwrap() % limit
    }
}

/// A random part of a real repository.
pub struct Sample {
    pub root: Root,
    pub count: usize,
    random: Random,
}

impl Sample {
    /// `OMA_COMPARE` is the folder of the repository.
    pub fn read() -> Self {
        let variable = |name: &str| std::env::var(name).ok();
        let number = |name: &str, usual: u64| {
            let text = variable(name);
            text.map_or(usual, |text| text.parse().expect("a number"))
        };
        let root = variable("OMA_COMPARE").expect("the folder of a repository");
        Self {
            root: Root::open(Path::new(&root)).unwrap(),
            count: usize::try_from(number("OMA_COMPARE_COUNT", 100)).unwrap(),
            random: Random(number("OMA_COMPARE_SEED", 1)),
        }
    }

    /// The next random number, smaller than `limit`.
    pub fn below(&mut self, limit: usize) -> usize {
        self.random.below(limit)
    }
}

#[test]
#[ignore = "needs a repository in OMA_COMPARE"]
fn references_to_random_declarations() {
    let mut sample = Sample::read();
    let (root, count) = (sample.root.clone(), sample.count);
    let project = Project::new(&[]);
    let context = project.context_in(root.clone());
    let (files, _) = parts(context.files().unwrap());
    let files = files.iter().filter(|path| !context.is_ignored(path));
    let files = files.filter(|path| Language::of(path) == Some(Language::TypeScript));
    let files: Vec<_> = files.collect();
    let mut asked = Vec::new();
    while asked.len() < count {
        let found = oma_code_syntax::outline(&context, files[sample.below(files.len())]);
        let mut symbols = found.map_or(Vec::new(), |found| parts(found).0);
        if symbols.is_empty() {
            continue;
        }
        let symbol = symbols.swap_remove(sample.below(symbols.len()));
        let context = project.context_in(root.clone());
        let answer = ask(&context, &symbol);
        context.finish();
        asked.push((symbol, answer));
    }

    // Only now, because it needs more memory than all questions together may have. The time of the first one is over.
    let context = project.context_in(root);
    let disk = Disk::new(&context);
    let own = Own::new(&disk);
    let configs = Configs::new(&disk, &own, true);
    let scanned = scan(&context, None).unwrap();
    let graph = Graph::new(&context, &disk, &own, &configs, scanned);
    let complete = Complete::with_sources(&context, &disk, &own, &configs, &graph);
    let differences = complete.differences(&configs, &graph);
    asked.retain(|(symbol, _)| complete.has(&symbol.place.path));
    let places: Vec<_> = asked.iter().map(|(symbol, _)| &symbol.place).collect();
    let truth = complete.uses(&places);
    let (mut all, mut named, mut wrong) = (0, 0, String::new());
    for ((symbol, answer), truth) in asked.iter().zip(truth) {
        let name = format!("{} at {}", symbol.name, symbol.place);
        let (have, open) = match answer {
            Ok(Said { uses, open, .. }) => (uses, open),
            // Nobody can ask for `[names.total]` or `declare module "*.svg"`.
            Err(refusal) if refusal.reason == Reason::Unsupported => continue,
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
            let declared = &symbol.place;
            let is_known = truth.related.contains(place)
                || complete.leads(place, declared)
                || complete.leads_to_a_copy(place, declared);
            !is_known && complete.has(&place.path)
        });
        let lost = lost.into_iter().map(|place| ("not a word about", place));
        let more = more.map(|place| ("the judge does not have", place));
        let beside = have.intersection(&truth.beside);
        let beside = beside.map(|place| ("only overrides the same one", place));
        for (what, place) in lost.chain(more).chain(beside) {
            let text = context.line(&place.path, place.at).unwrap_or_default();
            writeln!(wrong, "{name}: {what} {place} {}", text.trim()).unwrap();
        }
    }
    let count = asked.len();
    let summary = format!("{count} declarations, {all} uses, {named} of them open");
    println!("{summary}");
    let differences = differences.join("\n");
    assert!(
        wrong.is_empty() && differences.is_empty(),
        "{summary}\n{wrong}{differences}"
    );
}
