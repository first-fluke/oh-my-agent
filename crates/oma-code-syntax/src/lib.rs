//! What a parser alone can tell about a file: its declarations and their text. No program is started.
//!
//! TypeScript and JavaScript, Python and Dart have a parser here. A declaration is a function, a class or
//! another type, a member of one, or a variable. Also what lies inside of functions is known, but
//! parameters, imports, the names of loops and the keys of objects are not.
//!
//! A parser that meets something it does not understand goes on behind it, and what it reads there can
//! be wrong: a method may look like a call in the body of the method in front of it. So the answer about
//! a file that was not understood completely is never complete. It names each such place. A question that needs only the
//! places of a name gets those that can hide one.

#[cfg(test)]
mod broken;
mod collect;
mod dart;
mod flow;
mod neutral;
mod outline;
mod parse;
mod python;
mod stack;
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

/// The declarations with one of these names, like `total` or `Cart/total`: in one file, or in the whole project.
/// `total` is every one with this name. What lies inside of functions counts when it is called with its
/// function, or when nothing else has the name.
///
/// # Errors
/// The file cannot be read, or no parser is there for files of this kind; or the question is over.
pub fn find(
    context: &Context,
    names: &[impl AsRef<str> + Sync],
    within: Option<&ProjectPath>,
) -> Answer<Vec<Symbol>> {
    let found = match within {
        Some(path) => Outline::of(context, path)?.named(names),
        None => find_everywhere(context, names)?,
    };
    Ok(found.map(|mut symbols| {
        outline::prefer_others_to_locals(names, &mut symbols);
        symbols
    }))
}

/// The same in one file, for a question that needs only the places of the names. What was not understood in the file is open
/// only when it can hide another declaration with this name.
///
/// # Errors
/// The file cannot be read, or no parser is there for files of this kind.
pub fn find_places(context: &Context, name: &str, path: &ProjectPath) -> Answer<Vec<Symbol>> {
    let text = context.read(path)?;
    Ok(Outline::of(context, path)?.placed(&text, name))
}

fn find_everywhere(context: &Context, names: &[impl AsRef<str> + Sync]) -> Answer<Vec<Symbol>> {
    // One word of each name is enough to find the files. `operator ==` can be written with more blanks in it.
    let in_word = |c: char| c.is_alphanumeric() || c == '_' || c == '$';
    let words = names.iter().map(|name| {
        let own = name.as_ref().rsplit('/').next().unwrap_or_default();
        own.split(|c| !in_word(c)).find(|word| !word.is_empty())
    });
    let words: Vec<_> = words.collect();
    let mut all = Found::new(Vec::new(), Vec::new());
    for language in Language::ALL {
        let words = words.iter().map(|word| Some(Word::new((*word)?, language)));
        let words: Vec<_> = words.collect();
        let files = context.scan(language, |path, text| {
            let is_in = |word: &Option<Word<'_>>| {
                let word = word.as_ref();
                word.is_none_or(|word| word.is_in(text.as_str()))
            };
            let can_have = words.iter().any(is_in);
            let outline = can_have.then(|| Outline::read(path, text))?;
            Some(outline.ok()?.named(names))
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

/// The declarations with these names in a file with their text, in the order of the names; `line` decides between
/// several that have the same. A name that the file does not declare is open.
///
/// # Errors
/// The file cannot be read, declares none of the names, or no parser is there for files of this kind.
pub fn bodies(
    context: &Context,
    path: &ProjectPath,
    names: &[impl AsRef<str>],
    line: Option<u32>,
) -> Answer<Vec<Body>> {
    let text = context.read(path)?;
    Outline::read(path, &text)?.bodies(&text, names, line)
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
            ("e.vue", "<script>const total = 1;</script>"),
            ("e.svelte", "<script>const total = 1;</script>"),
            ("e.astro", "---\nconst total = 1;\n---\n"),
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
        all_of(project, &[name])
    }

    fn all_of(project: &Project, names: &[&str]) -> Vec<String> {
        match find(&project.context(), names, None).unwrap() {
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

    /// Each name means what it means alone, and what two of them mean is there once.
    #[test]
    fn several_names_in_the_whole_project() {
        let project = project();
        let total = ["b/shop.py:2 Cart/total", "c.dart:2 total"];
        assert_eq!(all_of(&project, &["total", "Cart/total", "gone"]), total);
        assert_eq!(
            all_of(&project, &["Cart/operator ==", "run", "Cart/total"]),
            [
                "a.ts:1 run",
                "b/shop.py:2 Cart/total",
                "c.dart:1 run",
                "e.dart:1 Cart/operator =="
            ]
        );
        // The one inside of the function is asked for with its function.
        assert_eq!(
            all_of(&project, &["total", "run/total"]),
            ["a.ts:1 run/total", total[0], total[1]]
        );
        let local = Project::new(&[
            ("a.ts", "function run() { const sum = 1, tax = 2; }"),
            ("b.ts", "const tax = 3;"),
        ]);
        assert_eq!(
            all_of(&local, &["sum", "tax"]),
            ["a.ts:1 run/sum", "b.ts:1 tax"]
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
        let Found::Incomplete(some) = find(&project.context(), &["total"], None).unwrap() else {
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
    fn what_hides_no_declaration_is_not_open() {
        let lines = |lines: &[&str]| lines.join("\n");
        let gap = "(1 + );";
        let project = Project::new(&[
            (
                "a.ts",
                &lines(&["pay();", "function pay() {}", gap, "function tax() {}"]),
            ),
            ("b.ts", &lines(&["function pay() {}", gap, "pay();"])),
            (
                "c.ts",
                &lines(&[gap, "class Cart {", "  =a: number;", "  total() {}", "}"]),
            ),
            (
                "d.ts",
                &lines(&[
                    "class Cart { total() {} }",
                    gap,
                    "class Shop { total() {} }",
                ]),
            ),
            (
                "e.ts",
                &lines(&["function run() { const sum = 1; }", gap, "const sum = 2;"]),
            ),
            (
                "f.ts",
                &lines(&["class Cart { [ 'a-b' ]() {}; 'c-d'() {} }", gap]),
            ),
            (
                "g.dart",
                &lines(&[
                    "class Cart { bool operator  ==(Object a) => true; }",
                    "int = ;",
                ]),
            ),
            (
                "h.ts",
                &lines(&[
                    "class Shop { sum() {} }",
                    "sum(",
                    "  one: number,",
                    "): void {}",
                ]),
            ),
            (
                "i.ts",
                &lines(&[
                    "class Shop { sum = 1 }",
                    "class Cart {",
                    "  run() { if (this) {}",
                    "  sum = 1;",
                    "  total() {}",
                    "}",
                ]),
            ),
            (
                "j.ts",
                &lines(&["class Cart {", "  +a: number;", "  total() {}", "}"]),
            ),
            (
                "k.py",
                &lines(&[
                    "def run():",
                    "    def total(): pass",
                    "tax():",
                    "    def total(): pass",
                    "def pay(): pass",
                ]),
            ),
        ]);
        let context = project.context();
        for (file, name, lines) in [
            // It stands only in front of the line that nobody understands.
            ("a.ts", "pay", &[][..]),
            ("a.ts", "tax", &[]),
            // Nobody knows what it is behind that line.
            ("b.ts", "pay", &[2]),
            // The sign in line 3 can hide the end of the class.
            ("c.ts", "Cart/total", &[3]),
            ("c.ts", "total", &[]),
            ("c.ts", "Cart", &[]),
            ("d.ts", "Cart/total", &[2]),
            ("d.ts", "Shop/total", &[]),
            // The end of a function can be lost there, and then both lie in one.
            ("e.ts", "sum", &[2]),
            ("e.ts", "run/sum", &[2]),
            // These can be written in other ways.
            ("f.ts", "c-d", &[2]),
            ("g.dart", "operator ==", &[2]),
            // This looks like a call up to the first type.
            ("h.ts", "sum", &[3]),
            ("h.ts", "Shop", &[]),
            // Without the bracket that is missing in line 3 the member of `Cart` in line 4 is a statement.
            ("i.ts", "sum", &[5]),
            ("i.ts", "Shop", &[5]),
            // A statement can begin with the sign in line 2, so the class ends there.
            ("j.ts", "Cart", &[2, 3]),
            ("j.ts", "Cart/total", &[2, 3]),
            // Without its `def` a function looks like a call, and what lies in it like something outside.
            ("k.py", "total", &[3]),
            ("k.py", "run/total", &[3]),
            ("k.py", "pay", &[]),
            // Nobody has found it, so it can be anywhere.
            ("a.ts", "gone", &[3]),
        ] {
            let found = find_places(&context, name, &path(file)).unwrap();
            let open: Vec<_> = match &found {
                Found::Complete(_) => Vec::new(),
                Found::Incomplete(some) => some.open().iter().map(|one| one.at).collect(),
            };
            let open: Vec<_> = open.into_iter().map(|at| at.unwrap().line()).collect();
            assert_eq!(open, lines, "{name} in {file}");
        }
        // Who wants to see the declaration itself has to know that its end can be wrong.
        let whole = find(&context, &["pay"], Some(&path("a.ts"))).unwrap();
        assert!(matches!(whole, Found::Incomplete(_)));
    }

    #[test]
    fn one_file() {
        let project = project();
        let context = project.context();
        let Found::Complete(all) = find(&context, &["total"], Some(&path("a.ts"))).unwrap() else {
            panic!("it is complete");
        };
        assert_eq!(places(all.items()), ["a.ts:1 run/total"]);
        let Found::Complete(all) = outline(&context, &path("c.dart")).unwrap() else {
            panic!("it is complete");
        };
        assert_eq!(places(all.items()), ["c.dart:1 run", "c.dart:2 total"]);
        let Found::Complete(all) = bodies(&context, &path("c.dart"), &["total"], None).unwrap()
        else {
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
                find(&context, &["total"], Some(&path(file)))
                    .unwrap_err()
                    .reason,
            );
            assert_eq!(all, one);
            all
        };
        // Nobody outlines the scripts inside of the others.
        for file in ["notes.md", "e.vue", "e.svelte", "e.astro"] {
            assert_eq!(reason(file), Reason::Unsupported, "{file}");
        }
        assert_eq!(reason("missing.py"), Reason::NoSuchFile);
        let refusal = bodies(&context, &path("a.ts"), &["nothing"], None).unwrap_err();
        assert_eq!(refusal.reason, Reason::NoSymbol);
    }
}
