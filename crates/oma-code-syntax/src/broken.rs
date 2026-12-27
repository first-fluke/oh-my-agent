//! Takes one sign or one word away from a file that is understood. Then every declaration has to be found where it was, or a
//! line that was not understood has to be open. An answer with too few places and without a word about it is wrong.
//!
//! The texts here are tried without each of these signs and words. For files of a repository a dice takes some of them:
//!
//! ```sh
//! OMA_CORPUS=<list with a file in each line> cargo test -p oma-code-syntax broken -- --ignored --nocapture
//! ```
//!
//! `OMA_SEED` says which ones, and `OMA_TIMES` how many in each file.

use std::collections::BTreeSet;
use std::ops::Range;

use oma_code_core::testing::dice;
use oma_code_core::{Found, Position, ProjectPath, SourceText};

use crate::outline::Outline;

const SIGNS: &str = "{}()[];,:=<>\"'`";

const WORDS: [&str; 27] = [
    "as",
    "async",
    "case",
    "class",
    "const",
    "def",
    "else",
    "export",
    "extends",
    "final",
    "for",
    "from",
    "function",
    "if",
    "import",
    "in",
    "interface",
    "lambda",
    "let",
    "match",
    "new",
    "return",
    "static",
    "try",
    "type",
    "void",
    "with",
];

/// Where one of the signs and words stands.
fn spots(text: &str) -> Vec<Range<usize>> {
    let is_part =
        |sign: Option<char>| sign.is_some_and(|sign| sign.is_alphanumeric() || sign == '_');
    let mut spots = Vec::new();
    for (at, sign) in text.char_indices() {
        let (before, here) = text.split_at(at);
        if SIGNS.contains(sign) {
            spots.push(at..at + 1);
        } else if !is_part(before.chars().next_back()) {
            let words = WORDS.iter().filter_map(|word| {
                let behind = here.strip_prefix(word)?;
                (!is_part(behind.chars().next())).then_some(at..at + word.len())
            });
            spots.extend(words);
        }
    }
    spots
}

/// What is lost when this is taken away, and how many answers there are then with something open. Nothing when the rest is
/// understood as well.
fn lost(path: &ProjectPath, text: &str, spot: Range<usize>) -> Option<(Vec<String>, usize)> {
    let mut rest = text.as_bytes().to_vec();
    rest[spot.clone()].fill(b' ');
    let (text, rest) = (SourceText::new(text), String::from_utf8(rest).unwrap());
    let rest = SourceText::new(&*rest);
    let whole = Outline::read(path, &text).unwrap();
    let broken = Outline::read(path, &rest).unwrap();
    if !whole.open().is_empty() || broken.open().is_empty() {
        return None;
    }
    let places = |outline: &Outline, text: &SourceText, name: &str| -> (BTreeSet<Position>, bool) {
        let (found, is_open) = match outline.placed(text, name) {
            Found::Complete(all) => (all.items().to_vec(), false),
            Found::Incomplete(some) => (some.items().to_vec(), true),
        };
        (
            found.iter().map(|symbol| symbol.place.at).collect(),
            is_open,
        )
    };
    let names = whole.all().iter().flat_map(|symbol| {
        let own = symbol.name.rsplit('/').next();
        [Some(&*symbol.name), own].into_iter().flatten()
    });
    let names: BTreeSet<&str> = names.collect();
    let (mut lost, mut open) = (Vec::new(), 0);
    for name in names {
        let (found, is_open) = places(&broken, &rest, name);
        open += usize::from(is_open);
        let (all, _) = places(&whole, &text, name);
        if !is_open && !all.is_subset(&found) {
            let (sign, at) = (&text.as_str()[spot.clone()], text.position(spot.start));
            lost.push(format!("{path}: `{name}` without {sign:?} at {at}"));
        }
    }
    Some((lost, open))
}

#[test]
fn a_declaration_behind_a_sign_that_is_missing() {
    for (path, text) in [
        ("a.ts", include_str!("broken/typescript.txt")),
        ("a.js", include_str!("broken/flow.txt")),
        ("a.dart", include_str!("broken/dart.txt")),
        ("a.py", include_str!("broken/python.txt")),
    ] {
        let path = ProjectPath::new(path).unwrap();
        let all = spots(text).into_iter();
        let all: Vec<_> = all.filter_map(|spot| lost(&path, text, spot)).collect();
        let lost: Vec<_> = all.iter().flat_map(|(lost, _)| lost).collect();
        assert!(lost.is_empty(), "{lost:#?}");
        // Without them this would say nothing.
        let open: usize = all.iter().map(|(_, open)| open).sum();
        assert!(all.len() > 50 && open > 50, "{path}: {} {open}", all.len());
    }
}

#[test]
#[ignore = "needs a list of files in OMA_CORPUS"]
fn declarations_behind_what_is_missing_in_other_files() {
    let number = |name, usual| {
        std::env::var(name).map_or(usual, |number: String| number.parse::<usize>().unwrap())
    };
    let list = std::fs::read_to_string(std::env::var("OMA_CORPUS").unwrap()).unwrap();
    let mut dice = dice(u32::try_from(number("OMA_SEED", 7)).unwrap());
    let (mut count, mut all, mut open) = (0, Vec::new(), 0);
    for file in list.lines() {
        let text = std::fs::read_to_string(file).unwrap_or_default();
        let spots = spots(&text);
        // The largest files take most of the time and have nothing that the others lack.
        if text.len() > 40_000 || spots.is_empty() {
            continue;
        }
        let path = ProjectPath::new(file.rsplit('/').next().unwrap()).unwrap();
        for _ in 0..number("OMA_TIMES", 6) {
            if let Some(found) = lost(&path, &text, spots[dice(spots.len())].clone()) {
                count += 1;
                open += found.1;
                all.extend(found.0.into_iter().map(|lost| format!("{file}: {lost}")));
            }
        }
    }
    println!("{count} broken files, {open} answers with something open");
    assert!(all.is_empty(), "{all:#?}");
}
