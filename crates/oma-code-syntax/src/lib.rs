//! What a parser alone can tell about a file: its declarations and their text. No program is started.
//!
//! TypeScript and JavaScript, Python and Dart have a parser here. A declaration is a function, a class or
//! another type, a member of one, or a variable. Also what lies inside of functions is known, but
//! parameters, imports, the names of loops and the keys of objects are not.
//!
//! A parser that meets something it does not understand goes on behind it, and what it reads there can
//! be wrong: a method may look like a call in the body of the method in front of it. So the answer about
//! a file that was not understood completely is never complete. It names each such place.

mod collect;
mod dart;
mod outline;
mod parse;
mod python;
#[cfg(test)]
mod testing;
mod typescript;

use oma_code_core::{Answer, Body, Context, Found, Language, ProjectPath, Symbol, Word};

pub use outline::Outline;

/// All declarations of a file, in the order of the text. What lies inside of functions is left out.
///
/// # Errors
/// The file cannot be read, or no parser is there for files of this kind.
pub fn outline(context: &Context, path: &ProjectPath) -> Answer<Vec<Symbol>> {
    Ok(Outline::of(context, path)?.symbols())
}

/// The declarations called `name`, like `total` or `Cart/total`: in one file, or in the whole project.
/// `total` is every one with this name. What lies inside of functions counts when it is called with its
/// function, or when nothing else has the name.
///
/// # Errors
/// The file cannot be read, or no parser is there for files of this kind; or the question is over.
pub fn find(context: &Context, name: &str, within: Option<&ProjectPath>) -> Answer<Vec<Symbol>> {
    let found = match within {
        Some(path) => Outline::of(context, path)?.named(name),
        None => find_everywhere(context, name)?,
    };
    Ok(found.map(|mut symbols| {
        outline::prefer_others_to_locals(name, &mut symbols);
        symbols
    }))
}

fn find_everywhere(context: &Context, name: &str) -> Answer<Vec<Symbol>> {
    // One word is enough to find the files. `operator ==` can be written with more blanks in it.
    let own = name.rsplit('/').next().unwrap_or(name);
    let in_word = |c: char| c.is_alphanumeric() || c == '_' || c == '$';
    let word = own.split(|c| !in_word(c)).find(|word| !word.is_empty());
    let mut all = Found::new(Vec::new(), Vec::new());
    for language in Language::ALL {
        let word = word.map(|word| Word::new(word, language));
        let files = context.scan(language, |path, text| {
            let can_have = word.as_ref().is_none_or(|word| word.is_in(text.as_str()));
            let outline = can_have.then(|| Outline::read(path, text))?;
            Some(outline.ok()?.named(name))
        })?;
        let found = files.and_then(|files| {
            let nothing = Found::new(Vec::new(), Vec::new());
            files
                .into_iter()
                .map(|(_, found)| found)
                .try_fold(nothing, join)
        })?;
        all = join(all, found)?;
    }
    Ok(all.map(|mut symbols| {
        symbols.sort_by(|one, other| one.place.cmp(&other.place));
        symbols
    }))
}

fn join(one: Found<Vec<Symbol>>, other: Found<Vec<Symbol>>) -> Answer<Vec<Symbol>> {
    one.and_then(|mut symbols| {
        Ok(other.map(|more| {
            symbols.extend(more);
            symbols
        }))
    })
}

/// The declarations called `name` in a file with their text; `line` decides between several.
///
/// # Errors
/// The file cannot be read, declares no such name, or no parser is there for files of this kind.
pub fn body(
    context: &Context,
    path: &ProjectPath,
    name: &str,
    line: Option<u32>,
) -> Answer<Vec<Body>> {
    let text = context.read(path)?;
    Outline::read(path, &text)?.bodies(&text, name, line)
}

#[cfg(test)]
mod tests {
    use oma_code_core::testing::Project;
    use oma_code_core::{Reason, Why};

    use super::*;

    fn path(text: &str) -> ProjectPath {
        ProjectPath::new(text).unwrap()
    }

    fn project() -> Project {
        Project::new(&[
            ("b/shop.py", "class Cart:\n    def total(self): ...\n"),
            ("a.ts", "function run() { const total = 1; }"),
            ("c.dart", "void run() {}\nint total = 1;"),
            ("d.ts", "const subtotal = 1; run(total);"),
            (
                "e.dart",
                "class Cart { bool operator  ==(Object a) => true; }",
            ),
            ("notes.md", "function total() {}"),
        ])
    }

    /// `b/shop.py:2 Cart/total`
    fn places(symbols: &[Symbol]) -> Vec<String> {
        let place = |symbol: &Symbol| {
            let place = &symbol.place;
            format!("{}:{} {}", place.path, place.at.line(), symbol.name)
        };
        symbols.iter().map(place).collect()
    }

    fn everywhere(project: &Project, name: &str) -> Vec<String> {
        match find(&project.context(), name, None).unwrap() {
            Found::Complete(all) => places(all.items()),
            Found::Incomplete(some) => panic!("{:?}", some.open()),
        }
    }

    #[test]
    fn a_name_in_the_whole_project() {
        let project = project();
        let total = ["b/shop.py:2 Cart/total", "c.dart:2 total"];
        assert_eq!(everywhere(&project, "total"), total);
        assert_eq!(everywhere(&project, "Cart/total"), total[..1]);
        assert_eq!(everywhere(&project, "run/total"), ["a.ts:1 run/total"]);
        assert_eq!(everywhere(&project, "nothing"), [""; 0]);
        assert_eq!(everywhere(&project, "--"), [""; 0]);
        assert_eq!(
            everywhere(&project, "Cart/operator =="),
            ["e.dart:1 Cart/operator =="]
        );
    }

    #[test]
    fn a_name_that_only_functions_have() {
        let project = Project::new(&[
            ("a.ts", "function run() { const sum = 1; }"),
            ("b.ts", "each(() => { let sum; });"),
        ]);
        assert_eq!(
            everywhere(&project, "sum"),
            ["a.ts:1 run/sum", "b.ts:1 sum"]
        );
    }

    /// A file without the name does not matter, whatever is wrong with it.
    #[test]
    fn a_file_that_is_not_understood_is_open() {
        let project = Project::new(&[
            ("a.ts", "class A { b() { if (x { } total() {} }"),
            ("b.ts", "let total = 1;"),
            ("c.ts", "let = ;"),
        ]);
        let Found::Incomplete(some) = find(&project.context(), "total", None).unwrap() else {
            panic!("it is not complete");
        };
        assert_eq!(places(some.items()), ["b.ts:1 total"]);
        let open: Vec<_> = some
            .open()
            .iter()
            .map(|it| (it.path.as_str(), it.why))
            .collect();
        assert_eq!(open, [("a.ts", Why::Syntax)]);
    }

    #[test]
    fn one_file() {
        let project = project();
        let context = project.context();
        let Found::Complete(all) = find(&context, "total", Some(&path("a.ts"))).unwrap() else {
            panic!("it is complete");
        };
        assert_eq!(places(all.items()), ["a.ts:1 run/total"]);
        let Found::Complete(all) = outline(&context, &path("c.dart")).unwrap() else {
            panic!("it is complete");
        };
        assert_eq!(places(all.items()), ["c.dart:1 run", "c.dart:2 total"]);
        let Found::Complete(all) = body(&context, &path("c.dart"), "total", None).unwrap() else {
            panic!("it is complete");
        };
        assert_eq!(all.items()[0].text, "int total = 1;");
    }

    #[test]
    fn refusals() {
        let project = project();
        let context = project.context();
        let reason = |file: &str| {
            let (all, one) = (
                outline(&context, &path(file)).unwrap_err().reason,
                find(&context, "total", Some(&path(file)))
                    .unwrap_err()
                    .reason,
            );
            assert_eq!(all, one);
            all
        };
        assert_eq!(reason("notes.md"), Reason::Unsupported);
        assert_eq!(reason("missing.py"), Reason::NoSuchFile);
        let refusal = body(&context, &path("a.ts"), "nothing", None).unwrap_err();
        assert_eq!(refusal.reason, Reason::NoSymbol);
    }
}
