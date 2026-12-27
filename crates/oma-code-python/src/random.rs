//! Compare the usual answer with one for which every place goes to ty.
//! Run the ignored tests on a real project. A difference calls for a review.

mod explain;

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use oma_code_core::testing::Project;
use oma_code_core::{
    Answer, Context, Declaration, Language, Location, Open, Place, ProjectPath, Root, Symbol,
};

use crate::influence::KEYWORDS;
use crate::testing::parts;
use crate::tokens::{Kind, Tokens};
use crate::{definition, references};

thread_local! {
    static FULL: Cell<bool> = const { Cell::new(false) };
}

/// Only this test, and only its second question, bypasses the source resolver.
pub fn full_search() -> bool {
    FULL.get()
}

struct Sample {
    root: Root,
    count: usize,
    seed: u64,
}

impl Sample {
    fn read() -> Self {
        let number = |name: &str, default| {
            std::env::var(name).map_or(default, |value| value.parse::<u64>().expect("a number"))
        };
        let path = std::env::var("OMA_COMPARE").expect("the folder of a repository");
        let root = Root::open(Path::new(&path)).unwrap();
        let count = usize::try_from(number("OMA_COMPARE_COUNT", 300)).unwrap();
        let seed = number("OMA_COMPARE_SEED", 1);
        assert!(count > 0);
        Self { root, count, seed }
    }

    fn below(&mut self, n: usize) -> usize {
        self.seed = self
            .seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        usize::try_from(self.seed >> 33).unwrap() % n
    }

    /// Take a sample without replacement, without keeping all names.
    fn pick(
        &mut self,
        context: &Context,
        candidates: fn(&Context, &ProjectPath) -> Vec<Question>,
    ) -> Vec<Question> {
        let (files, open) = parts(context.files().unwrap());
        assert!(open.is_empty(), "{open:?}");
        let (mut choices, mut seen) = (Vec::new(), 0);
        for path in files {
            if Language::of(&path) != Some(Language::Python) || context.is_ignored(&path) {
                continue;
            }
            for question in candidates(context, &path) {
                seen += 1;
                if choices.len() < self.count {
                    choices.push(question);
                } else {
                    let at = self.below(seen);
                    if at < self.count {
                        choices[at] = question;
                    }
                }
            }
        }
        assert_eq!(choices.len(), self.count, "too few candidates");
        choices
    }
}

enum Question {
    References(Symbol),
    Definition(Place),
}

impl Question {
    fn place(&self) -> &Place {
        match self {
            Self::References(symbol) => &symbol.place,
            Self::Definition(place) => place,
        }
    }

    fn ask(&self, context: &Context, full: bool) -> Answer<BTreeSet<Declaration>> {
        FULL.set(full);
        let result = self.answer(context);
        FULL.set(false);
        result
    }

    fn answer(&self, context: &Context) -> Answer<BTreeSet<Declaration>> {
        match self {
            Self::References(symbol) => {
                let found = references::references(context, symbol)?;
                Ok(found.map(|uses| {
                    uses.into_iter()
                        .map(|one| Declaration {
                            path: Location::Project(one.place.path),
                            at: one.place.at,
                        })
                        .collect()
                }))
            }
            Self::Definition(place) => {
                let found = definition::definition(context, std::slice::from_ref(place))?;
                Ok(found.map(|all| all.into_iter().flatten().collect()))
            }
        }
    }
}

fn line(context: &Context, place: &Declaration) -> String {
    let at = place.at;
    let (path, text) = match &place.path {
        Location::Project(path) => (path.to_string(), context.line(path, at)),
        Location::Outside(path) => (path.display().to_string(), context.line_outside(path, at)),
    };
    format!("{path}:{at} {}", text.unwrap_or_default().trim())
}

type ResultSet = (BTreeSet<Declaration>, Vec<Open>);

#[derive(Default)]
struct Counts {
    total: usize,
    differences: usize,
    review: usize,
}

impl Counts {
    fn difference(&mut self, description: &str, reason: Option<&str>) {
        self.differences += 1;
        if reason.is_none() {
            self.review += 1;
        }
        println!(
            "  {description} — {}",
            reason.unwrap_or("review this place")
        );
    }

    /// Count an open place on one side and a confirmed place on the other just once.
    fn report(
        &mut self,
        context: &Context,
        question: &Question,
        usual: &ResultSet,
        full: &ResultSet,
    ) {
        let whole = explain::package(context, question, usual, full)
            .or_else(|| explain::namespace(context, question, usual, full))
            .or_else(|| explain::silent(context, question, usual, full));
        for (side, one, other) in [("usual", usual, full), ("ty", full, usual)] {
            let left_open = |answer: &ResultSet, place: &Declaration| {
                answer.1.iter().any(|item| {
                    item.at == Some(place.at)
                        && matches!(&place.path, Location::Project(path) if *path == item.path)
                })
            };
            for place in one.0.difference(&other.0) {
                if !left_open(one, place) && left_open(other, place) {
                    continue;
                }
                let description = format!("only {side} found {}", line(context, place));
                let sibling = || explain::sibling(context, question, place);
                let reason = whole
                    .clone()
                    .or_else(|| sibling().filter(|_| side == "usual"));
                self.difference(&description, reason.as_deref());
            }
            for open in &one.1 {
                if other
                    .1
                    .iter()
                    .any(|item| item.path == open.path && item.at == open.at)
                {
                    continue;
                }
                let place = open.at.map(|at| Declaration {
                    path: Location::Project(open.path.clone()),
                    at,
                });
                let found = place.as_ref().is_some_and(|at| other.0.contains(at));
                let text = place.map_or_else(|| open.path.to_string(), |at| line(context, &at));
                let status = if found { "confirmed" } else { "absent" };
                let description = format!(
                    "only {side} left open {text} ({:?}, {}), {status} on the other side",
                    open.why, open.message
                );
                let reason = if side == "ty" {
                    explain::reason(context, question, open, found).or_else(|| whole.clone())
                } else {
                    None
                };
                self.difference(&description, reason.as_deref());
            }
        }
    }
}

fn compare(what: &str, candidates: fn(&Context, &ProjectPath) -> Vec<Question>) {
    let mut sample = Sample::read();
    let project = Project::new(&[]);
    let root = sample.root.clone();
    let context = || project.context_in(root.clone());
    println!("{what}: seed {}", sample.seed);
    let questions = sample.pick(&context(), candidates);
    let mut kinds = BTreeMap::new();
    for question in &questions {
        if let Question::References(symbol) = question {
            *kinds.entry(symbol.kind).or_insert(0) += 1;
        }
    }
    if !kinds.is_empty() {
        println!("declarations: {kinds:?}");
    }
    let mut counts = Counts::default();
    for question in questions {
        let ask = |full| {
            let context = context();
            let result = question.ask(&context, full).map(parts);
            context.finish();
            result
        };
        let usual = ask(false);
        let complete = ask(true);
        if let Ok((found, _)) = &complete {
            counts.total += found.len();
        }
        if matches!((&usual, &complete), (Ok(a), Ok(b)) if a == b) {
            continue;
        }
        let context = context();
        let at = question.place();
        let source = context.line(&at.path, at.at).unwrap_or_default();
        println!("{what} at {at} {}", source.trim());
        match (usual, complete) {
            (Ok(a), Ok(b)) => counts.report(&context, &question, &a, &b),
            (a, b) => {
                counts.difference(
                    &format!(
                        "refused: usual {:?}, ty {:?}",
                        a.as_ref().err(),
                        b.as_ref().err()
                    ),
                    None,
                );
                counts.report(
                    &context,
                    &question,
                    &a.unwrap_or_default(),
                    &b.unwrap_or_default(),
                );
            }
        }
    }
    println!(
        "{what}: {} questions, {} places with ty, {} differences, {} to review",
        sample.count, counts.total, counts.differences, counts.review
    );
    assert_eq!(counts.review, 0, "review the places above");
}

#[test]
#[ignore = "needs a repository in OMA_COMPARE"]
fn references_to_random_declarations() {
    compare("references", |context, path| {
        let found = oma_code_syntax::outline(context, path).unwrap();
        parts(found)
            .0
            .into_iter()
            .map(Question::References)
            .collect()
    });
}

#[test]
#[ignore = "needs a repository in OMA_COMPARE"]
fn definitions_of_random_names() {
    compare("definition", |context, path| {
        let tokens = Tokens::new(context.read(path).unwrap());
        (0..tokens.len())
            .filter(|&at| {
                tokens.kind(at) == Some(Kind::Name) && !KEYWORDS.contains(&tokens.text(at))
            })
            .map(|at| {
                Question::Definition(Place {
                    path: path.clone(),
                    at: tokens.source().position(tokens.range(at).start),
                })
            })
            .collect()
    });
}

/// A comparison that took the shortcut on both sides would never find a missed use.
#[test]
fn the_second_question_always_needs_ty() {
    let project = Project::new(&[("cart.py", "class Cart: ...\nitem = Cart()\n")]);
    let context = crate::testing::without_ty(&project);
    let path = crate::testing::path("cart.py");
    let symbols = parts(oma_code_syntax::outline(&context, &path).unwrap()).0;
    let cart = symbols
        .into_iter()
        .find(|symbol| symbol.name == "Cart")
        .unwrap();
    let use_of_cart = Place {
        path,
        at: oma_code_core::Position::new(2, 8).unwrap(),
    };
    for question in [
        Question::References(cart),
        Question::Definition(use_of_cart),
    ] {
        let (found, open) = parts(question.ask(&context, false).unwrap());
        assert_eq!(found.len(), 1);
        assert!(open.is_empty());
        assert_eq!(
            question.ask(&context, true).unwrap_err().reason,
            oma_code_core::Reason::NotInstalled
        );
    }
}

/// A qualified patch target can settle a doubt. If the usual answer
/// loses that same use, the comparison must fail even when it is open.
#[test]
fn an_explanation_works_in_one_direction_only() {
    let project = Project::new(&[
        ("shop.py", "def total(): ...\n"),
        (
            "test_cart.py",
            "from unittest.mock import patch\npatch('shop.total')\n",
        ),
    ]);
    let context = project.context();
    let path = crate::testing::path("shop.py");
    let symbols = parts(oma_code_syntax::outline(&context, &path).unwrap()).0;
    let question = Question::References(symbols.into_iter().next().unwrap());
    let place = crate::testing::at(&project, "test_cart.py", "patch('shop.|total')");
    let open = Open::at(
        place.path.clone(),
        place.at,
        oma_code_core::Why::Text,
        "given as text",
    );
    let found = Declaration {
        path: Location::Project(place.path),
        at: place.at,
    };
    let confirmed = (BTreeSet::from([found]), vec![]);
    let uncertain = (BTreeSet::new(), vec![open]);
    let mut counts = Counts::default();
    counts.report(&context, &question, &confirmed, &uncertain);
    assert_eq!((counts.differences, counts.review), (1, 0));
    counts.report(&context, &question, &uncertain, &confirmed);
    counts.report(&context, &question, &ResultSet::default(), &confirmed);
    assert_eq!((counts.differences, counts.review), (3, 2));
}
