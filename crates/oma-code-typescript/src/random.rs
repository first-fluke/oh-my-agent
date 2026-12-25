//! Answers about random declarations of a real repository, compared with the complete compiler. By hand, see
//! `.github/workflows/code-tool-compare.yml`, which also asks for random names, see `walk/tests.rs`.

use std::fmt::Write;
use std::path::Path;

use oma_code_core::testing::Project;
use oma_code_core::{
    Context, Flag, Language, Limits, Place, ProjectPath, Reason, Root, Symbol, trace,
};

use crate::complete::Complete;
use crate::config::Configs;
use crate::cost::{self, Tries, USUAL};
use crate::disk::Disk;
use crate::graph::{Graph, scan};
use crate::own::Own;
use crate::parts;
use crate::traps::{ask, is_named};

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
            Ok(answer) => answer,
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
            let is_known = truth.related.contains(place) || complete.leads(place, &symbol.place);
            !is_known && complete.has(&place.path)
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
    let differences = differences.join("\n");
    assert!(
        wrong.is_empty() && differences.is_empty(),
        "{summary}\n{wrong}{differences}"
    );
}

/// The declarations about which `references_to_random_declarations` asks. `OMA_COMPARE_IN`: only those in this
/// folder. `OMA_COMPARE_TOLD`: only what stands inside of `declare`.
fn drawn(context: &Context, sample: &mut Sample) -> Vec<Symbol> {
    let count = sample.count;
    let (files, _) = parts(context.files().unwrap());
    let files = files.iter().filter(|path| !context.is_ignored(path));
    let files = files.filter(|path| Language::of(path) == Some(Language::TypeScript));
    let within = std::env::var("OMA_COMPARE_IN").unwrap_or_default();
    let files = files.filter(|path| path.as_str().starts_with(&within));
    let files: Vec<_> = files.collect();
    let symbols = |file: &ProjectPath| {
        let found = oma_code_syntax::outline(context, file);
        found.map_or(Vec::new(), |found| parts(found).0)
    };
    let mut asked = Vec::new();
    if std::env::var_os("OMA_COMPARE_TOLD").is_some() {
        for file in files {
            let symbols = symbols(file);
            let outer = symbols
                .iter()
                .filter(|one| one.flags.contains(&Flag::Ambient));
            let outer: Vec<_> = outer.map(|one| (one.start_line, one.end_line)).collect();
            let is_inside = |one: &Symbol| {
                let mut outer = outer.iter();
                outer.any(|(begin, end)| *begin <= one.start_line && one.end_line <= *end)
            };
            asked.extend(symbols.into_iter().filter(is_inside));
        }
        while asked.len() > count {
            asked.swap_remove(sample.below(asked.len()));
        }
        return asked;
    }
    while asked.len() < count {
        let mut symbols = symbols(files[sample.below(files.len())]);
        if !symbols.is_empty() {
            asked.push(symbols.swap_remove(sample.below(symbols.len())));
        }
    }
    asked
}

/// Those that begin at these places, each a line with the path, the line and the column.
fn listed(context: &Context, places: &str) -> Vec<Symbol> {
    let mut asked = Vec::new();
    for wanted in places.lines() {
        let (path, _) = wanted.split_once(':').expect("a place");
        let found = oma_code_syntax::outline(context, &ProjectPath::new(path).unwrap());
        let symbols = found.map_or(Vec::new(), |found| parts(found).0);
        let mut symbols = symbols.into_iter();
        match symbols.find(|one| one.place.to_string() == wanted) {
            Some(symbol) => asked.push(symbol),
            None => println!("NOTHING at {wanted}"),
        }
    }
    asked
}

/// What questions need, and what they would need with other limits. `OMA_COMPARE_AT` is a file with the places of the
/// declarations; without it they are drawn, and each is asked about only once.
#[test]
#[ignore = "needs a repository in OMA_COMPARE"]
fn costs_of_random_declarations() {
    let mut sample = Sample::read();
    let root = sample.root.clone();
    let project = Project::new(&[]);
    let context = project.context_in(root.clone());
    let places = std::env::var("OMA_COMPARE_AT").ok();
    let symbols = match &places {
        Some(file) => listed(&context, &std::fs::read_to_string(file).unwrap()),
        None => drawn(&context, &mut sample),
    };
    let eager = Tries {
        growth: 50,
        most_mb: Some(850),
        ..USUAL
    };
    let traced = Tries {
        growth: 20,
        is_traced: true,
        ..USUAL
    };
    let apart = Tries {
        is_apart: true,
        ..USUAL
    };
    let first = Tries {
        is_first: true,
        ..USUAL
    };
    let farther = Tries {
        farther: 10,
        ..USUAL
    };
    let mut ways = vec![("usual", 1000, USUAL)];
    if places.is_some() {
        ways.extend([
            ("far", 4000, USUAL),
            ("traced", 8000, traced),
            ("apart", 1000, apart),
            ("first", 1000, first),
            ("eager", 1000, eager),
            ("farther", 1000, farther),
            ("more", 1500, USUAL),
            ("more", 2000, USUAL),
            ("more", 3000, USUAL),
        ]);
    }
    for (number, symbol) in symbols.iter().enumerate() {
        println!("QUESTION {number} {} at {}", symbol.name, symbol.place);
        let mut whole = None;
        let mut is_enough = false;
        for (way, memory_mb, tries) in &ways {
            if *way == "more" && is_enough {
                continue;
            }
            let time = std::time::Duration::from_secs(if places.is_some() { 300 } else { 60 });
            let memory_mb = *memory_mb;
            let context = project.context_of(root.clone(), Limits { memory_mb, time });
            cost::set(Some(*tries));
            trace::reset();
            println!(" WAY {way} {memory_mb}");
            let begin = std::time::Instant::now();
            let answer = ask(&context, symbol);
            let took = begin.elapsed().as_millis();
            context.finish();
            cost::set(None);
            let said = match &answer {
                Ok((uses, open)) => {
                    let is_same = whole.get_or_insert_with(|| uses.clone()) == uses;
                    let same = if is_same { "the same" } else { "OTHERS" };
                    format!("{} uses, {} open, {same}", uses.len(), open.len())
                }
                Err(refusal) => format!("REFUSED {:?} {}", refusal.reason, refusal.message),
            };
            is_enough |= *way == "more" && answer.is_ok();
            let trace::Values {
                highest,
                most_alive,
                collections,
                ..
            } = trace::values();
            println!(
                " ASKED {way} {memory_mb} | {} at {} | {said} | highest {highest} MB, alive {most_alive} MB, {collections} collections | {took} ms",
                symbol.name, symbol.place
            );
        }
    }
}
