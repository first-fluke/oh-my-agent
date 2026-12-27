use std::path::PathBuf;

use oma_code_core::{
    EngineStatus, Language, MemoryStatus, Place, Reason, Refusal, Span, SymbolKind, UseKind, Why,
};
use serde_json::json;

use super::*;

fn path(text: &str) -> ProjectPath {
    ProjectPath::new(text).unwrap()
}

fn at(line: u32, column: u32) -> Position {
    Position::new(line, column).unwrap()
}

fn place(file: &str, line: u32, column: u32) -> Place {
    Place {
        path: path(file),
        at: at(line, column),
    }
}

fn complete(result: Results) -> String {
    let reply = Reply::Complete {
        result,
        about: About::default(),
    };
    text(None, &reply)
}

fn incomplete(partial: Results, open: Vec<Shown<Open>>, omitted: usize) -> String {
    let reply = Reply::Incomplete {
        partial,
        open,
        omitted,
        about: About::default(),
    };
    text(None, &reply)
}

fn excluded(files: &[&str]) -> About {
    About {
        excluded: files.iter().map(|file| path(file)).collect(),
        ..About::default()
    }
}

fn used(file: &str, line: u32, column: u32, text: &str) -> Shown<Use> {
    Shown {
        item: Use {
            place: place(file, line, column),
            kind: UseKind::Read,
        },
        text: Some(text.into()),
    }
}

fn used_as(kind: UseKind, file: &str, line: u32, column: u32, text: &str) -> Shown<Use> {
    let mut found = used(file, line, column, text);
    found.item.kind = kind;
    found
}

fn hit(line: u32, text: &str, before: &[&str], after: &[&str]) -> Match {
    let lines = |lines: &[&str]| lines.iter().map(|line| (*line).to_owned()).collect();
    Match {
        place: place("src/a.ts", line, 3),
        text: text.to_owned(),
        before: lines(before),
        after: lines(after),
    }
}

fn symbol(name: &str, kind: SymbolKind, lines: (u32, u32), flags: &[Flag]) -> Symbol {
    Symbol {
        name: name.to_owned(),
        own_name: name.to_owned(),
        kind,
        place: place("src/cart.ts", lines.0, 1),
        start_line: lines.0,
        end_line: lines.1,
        flags: flags.iter().copied().collect(),
    }
}

#[test]
fn uses_file_by_file() {
    let uses = vec![
        used_as(
            UseKind::Import,
            "src/a.ts",
            3,
            10,
            "import { Cart } from \"./cart\";",
        ),
        used_as(UseKind::Call, "src/a.ts", 9, 5, "\tnew Cart()"),
        used("src/b.ts", 1, 1, "Cart"),
    ];
    let expected = r#"Complete: 3 uses in 2 files (1 read, 1 call, 1 import).

src/a.ts
3:10 import: import { Cart } from "./cart";
9:5 call: 	new Cart()

src/b.ts
1:1 read: Cart
"#;
    assert_eq!(complete(Results::Uses(uses)), expected);
    assert_eq!(complete(Results::Uses(vec![])), "Complete: no uses.\n");
}

/// Whoever changes a declaration has to change the places of some kinds, and leaves the others as they are.
#[test]
fn every_kind_of_use() {
    let kinds = [
        UseKind::Use,
        UseKind::Mock,
        UseKind::Text,
        UseKind::Import,
        UseKind::Declaration,
        UseKind::Parameter,
        UseKind::Label,
        UseKind::Type,
        UseKind::Call,
        UseKind::Write,
        UseKind::Read,
        UseKind::Read,
    ];
    let uses = (1..).zip(kinds);
    let uses = uses.map(|(line, kind)| used_as(kind, "a.ts", line, 1, "here"));
    let expected = "Complete: 12 uses in 1 file (2 reads, 1 write, 1 call, 1 type, 1 named argument, 1 parameter, \
        1 declaration, 1 import, 1 text, 1 mock, 1 other).

a.ts
1:1 other: here
2:1 mock: here
3:1 text: here
4:1 import: here
5:1 declaration: here
6:1 parameter: here
7:1 named argument: here
8:1 type: here
9:1 call: here
10:1 write: here
11:1 read: here
12:1 read: here
";
    assert_eq!(complete(Results::Uses(uses.collect())), expected);
}

fn open(item: Open, text: &str) -> Shown<Open> {
    let text = item.at.map(|_| text.into());
    Shown { item, text }
}

#[test]
fn what_is_open_comes_last() {
    let untyped = Open::at(
        path("b.py"),
        at(9, 18),
        Why::Untyped,
        "the type of `x` is not known",
    );
    let unread = Open::file(
        path("c.py"),
        Why::Unread,
        "cannot read c.py: Permission denied",
    );
    let one = vec![open(untyped, "    return x.total()")];
    let both = [one.clone(), vec![open(unread, "")]].concat();
    let some = || Results::Uses(vec![used("b.py", 5, 18, "    return order.total()")]);
    let rest = "

b.py
5:18 read:     return order.total()

Open, the type of `x` is not known:
b.py
9:18:     return x.total()
";
    let first = "Complete except for 1 place: 1 use in 1 file (1 read). What could not be decided is at the end and can \
        belong to the answer, too. Nothing else is missing.";
    assert_eq!(incomplete(some(), one.clone(), 0), format!("{first}{rest}"));
    let first = "Complete except for 1 place and 1 file: 1 use in 1 file (1 read), but cannot read c.py: Permission \
        denied. What else could not be decided is at the end and can belong to the answer, too. Nothing else is \
        missing.";
    assert_eq!(
        incomplete(some(), both.clone(), 0),
        format!("{first}{rest}")
    );
    // Then more is missing, and nobody may take it for complete.
    let first = "INCOMPLETE: 1 use in 1 file (1 read), and 7 more that a larger `limit` shows, but cannot read c.py: \
        Permission denied. 1 place could not be decided and can belong to the answer, too: see the end.";
    assert_eq!(incomplete(some(), both, 7), format!("{first}{rest}"));

    // With nothing else to say, these places are all there is to look at.
    let none = incomplete(Results::Uses(vec![]), one, 0);
    let expected = "INCOMPLETE: no uses. 1 place could not be decided and can belong to the answer. Look at it:

Open, the type of `x` is not known:
b.py
9:18:     return x.total()
";
    assert_eq!(none, expected);

    let cut = Results::Files(vec![path("a.ts"), path("b.ts")]);
    let expected = "INCOMPLETE: 2 files, and 40 more that a larger `limit` shows.\n\na.ts\nb.ts\n";
    assert_eq!(incomplete(cut, vec![], 40), expected);
}

/// Whoever asks about two folders has the answer for one of them, and reads at once that there is no other.
#[test]
fn a_file_that_is_not_there() {
    let missing = |names: &[&str]| {
        let missing = names.iter().map(|name| {
            let message = format!("there is no {name}");
            open(Open::file(path(name), Why::Unread, message), "")
        });
        missing.collect::<Vec<_>>()
    };
    let some = || Results::Matches(vec![hit(4, "  total", &[], &[])]);
    let place = "\n\nsrc/a.ts\n4:3:   total\n";
    let first = "Complete except for 1 file: 1 matching line in 1 file, but there is no lib. Nothing else is missing.";
    assert_eq!(
        incomplete(some(), missing(&["lib"]), 0),
        format!("{first}{place}")
    );
    let first = "INCOMPLETE: 1 matching line in 1 file, and 2 more that a larger `limit` shows, but there is no lib.";
    assert_eq!(
        incomplete(some(), missing(&["lib"]), 2),
        format!("{first}{place}")
    );
    let nothing = incomplete(Results::Matches(vec![]), missing(&["lib", "web"]), 0);
    let first = "INCOMPLETE: no matching lines, but there is no lib, and there is no web.\n";
    assert_eq!(nothing, first);
    // More of them would hide what comes behind.
    let many = incomplete(some(), missing(&["b", "c", "d", "e"]), 0);
    assert!(
        many.starts_with("Complete except for 4 files: 1 matching line in 1 file. What could not"),
        "{many}"
    );
    let end = "\n\nOpen:\nthere is no b\nthere is no c\nthere is no d\nthere is no e\n";
    assert!(many.ends_with(end), "{many}");
}

/// A name that a file does not declare stands in no line, and all the same it is not the file that is missing.
#[test]
fn a_name_that_is_not_there() {
    let body = Body {
        symbol: symbol("tax", SymbolKind::Variable, (1, 1), &[]),
        text: "const tax = 19;".to_owned(),
    };
    let message = "src/cart.ts declares no `gone`";
    let gone = Open::file(path("src/cart.ts"), Why::NoName, message);
    let said = incomplete(Results::Bodies(vec![body]), vec![open(gone, "")], 0);
    let first = "Complete except for 1 place: 1 declaration in 1 file, but src/cart.ts declares no `gone`. Nothing else \
        is missing.";
    assert_eq!(said.lines().next(), Some(first));
}

/// What the uses are of comes before the places that nobody could decide.
#[test]
fn what_an_answer_is_about() {
    let about = About {
        note: Some("These are the uses of both".to_owned()),
        ..About::default()
    };
    let uses = || Results::Uses(vec![used("a.ts", 3, 10, "const { total } = cart;")]);
    let complete = Reply::Complete {
        result: uses(),
        about: about.clone(),
    };
    let places = "\na.ts\n3:10 read: const { total } = cart;\n";
    let first = "Complete: 1 use in 1 file (1 read). These are the uses of both.\n";
    assert_eq!(text(None, &complete), format!("{first}{places}"));

    let untyped = Open::at(path("b.ts"), at(1, 1), Why::Untyped, "no type");
    let incomplete = Reply::Incomplete {
        partial: uses(),
        open: vec![open(untyped, "total")],
        omitted: 0,
        about,
    };
    let first = "Complete except for 1 place: 1 use in 1 file (1 read). These are the uses of both. What could not be \
        decided is at the end and can belong to the answer, too. Nothing else is missing.";
    assert_eq!(text(None, &incomplete).lines().next(), Some(first));
}

/// Of many places there is one line for each file. A few come with their line of code.
#[test]
fn a_reason_stands_once() {
    let here = |file: &str, line: u32, message: &str| {
        let item = Open::at(path(file), at(line, 7), Why::Untyped, message);
        open(item, &format!("line {line}"))
    };
    let whole = Open::file(path("b.ts"), Why::Missing, "no packages");
    let mut some = vec![
        here("a.ts", 1, "no type"),
        here("a.ts", 2, "no type"),
        open(whole, ""),
        here("b.ts", 1, "no type"),
        here("b.ts", 2, "no module"),
        here("b.ts", 3, "no type"),
        here("a.ts", 9, "no packages"),
        here("c.ts", 4, "no type"),
    ];
    let ask = |open: &[Shown<Open>]| incomplete(Results::Uses(vec![]), open.to_vec(), 0);
    let expected =
        "INCOMPLETE: no uses. 7 places and 1 file could not be decided and can belong to the answer. Look at them:

Open, no type:
a.ts
1:7: line 1
2:7: line 2

b.ts
1:7: line 1
3:7: line 3

c.ts
4:7: line 4

Open, no packages:
b.ts

a.ts
9:7: line 9

Open, no module:
b.ts
2:7: line 2
";
    assert_eq!(ask(&some), expected);

    // The second name in a line says nothing new.
    let more = (5..=FEW_OPEN as u32).flat_map(|line| vec![here("c.ts", line, "no type"); 2]);
    some.extend(more);
    let lines: String = (5..=FEW_OPEN).map(|line| format!(", {line}")).collect();
    let expected = format!(
        "INCOMPLETE: no uses. {} places and 1 file could not be decided and can belong to the answer. Look at them:

Open, no type:
a.ts: 1, 2
b.ts: 1, 3
c.ts: 4{lines}

Open, no packages:
b.ts
a.ts: 9

Open, no module:
b.ts: 2
",
        some.len() - 1
    );
    assert_eq!(ask(&some), expected);
}

/// It is one number for the uses and for the places that can be some.
#[test]
fn a_limit_holds_for_both_parts() {
    let ask = |limit: Option<usize>, uses: u32, omitted: usize| {
        let question =
            json!({ "operation": "references", "path": "a.ts", "name": "x", "limit": limit });
        let one = |line| {
            let item = Open::at(path("b.ts"), at(line, 7), Why::Untyped, "no type");
            open(item, "maybe")
        };
        let reply = Reply::Incomplete {
            partial: Results::Uses(
                (1..=uses)
                    .map(|line| used("a.ts", line, 1, "here"))
                    .collect(),
            ),
            open: (1..=50).map(one).collect(),
            omitted,
            about: About::default(),
        };
        text(Some(&serde_json::from_value(question).unwrap()), &reply)
    };
    let some = ask(Some(2), 2, 5);
    let expected = "INCOMPLETE: 2 uses in 1 file (2 reads), and 5 more that a larger `limit` shows. 50 places could \
        not be decided and can belong to the answer, too: see the end.

a.ts
1:1 read: here
2:1 read: here

Open, no type:
b.ts
1:7: maybe
2:7: maybe

… and 48 more that a larger `limit` shows
";
    assert_eq!(some, expected);
    // All uses are here. What is missing are open places.
    assert!(
        ask(Some(7), 7, 0).starts_with("INCOMPLETE: 7 uses in 1 file (7 reads). 50 places could")
    );
    for limit in [None, Some(50), Some(500)] {
        let all = ask(limit, 7, 0);
        assert!(
            all.starts_with("Complete except for 50 places: 7 uses in 1 file (7 reads)."),
            "{all}"
        );
        let lines: Vec<_> = (1..=50).map(|line: u32| line.to_string()).collect();
        let open = format!("\n\nOpen, no type:\nb.ts: {}\n", lines.join(", "));
        assert!(all.ends_with(&open), "{all}");
    }
}

#[test]
fn matches_with_the_lines_around_them() {
    let hits = vec![
        hit(4, "  total", &["b", "c"], &["  total", "f"]),
        hit(5, "  total", &["c", "  total"], &["f", "g"]),
        // It goes over two lines, and the lines in front of it were shown.
        hit(8, "  total\nend", &["f", "g"], &[]),
    ];
    let expected = "Complete: 3 matching lines in 1 file.

src/a.ts
2- b
3- c
4:3:   total
5:3:   total
6- f
7- g
8:3:   total
9: end
";
    assert_eq!(complete(Results::Matches(hits)), expected);
}

#[test]
fn declarations_and_their_text() {
    let cart = symbol(
        "Cart",
        SymbolKind::Class,
        (3, 9),
        &[Flag::Exported, Flag::Heritage],
    );
    let total = symbol("Cart/total", SymbolKind::Method, (6, 6), &[]);
    let expected = "Complete: 2 declarations in 1 file.

src/cart.ts
3-9: exported class Cart
6: method Cart/total
";
    assert_eq!(
        complete(Results::Symbols(vec![cart.clone(), total])),
        expected
    );

    let tax = symbol("tax", SymbolKind::Variable, (11, 11), &[]);
    let bodies = vec![
        Body {
            symbol: cart,
            text: "export class Cart extends Base {\n}".to_owned(),
        },
        Body {
            symbol: tax,
            text: "const tax = 19;".to_owned(),
        },
    ];
    let expected = "Complete: 2 declarations in 1 file.

src/cart.ts
3-9: exported class Cart
export class Cart extends Base {
}

11: variable tax
const tax = 19;
";
    assert_eq!(complete(Results::Bodies(bodies)), expected);

    let found = Shown {
        item: Declaration {
            path: Location::Outside(PathBuf::from("/sdk/core.dart")),
            at: at(7, 5),
        },
        text: None,
    };
    let expected = "Complete: 1 declaration in 1 file.\n\n/sdk/core.dart\n7:5\n";
    assert_eq!(
        complete(Results::Declarations(vec![found.clone()])),
        expected
    );
    let lists = complete(Results::Lists(vec![vec![found], vec![]]));
    assert_eq!(
        lists,
        "Complete: 2 places.\n\nplace 1: 1\n/sdk/core.dart:7:5\nplace 2: 0\n"
    );
}

/// Nothing was found, but not everywhere: this has to be said.
#[test]
fn where_nobody_has_looked() {
    let nothing = |question, result| {
        let reply = Reply::Complete {
            result,
            about: About::default(),
        };
        text(Some(&serde_json::from_value(question).unwrap()), &reply)
    };
    let declarations = |question| nothing(question, Results::Symbols(vec![]));
    assert_eq!(
        declarations(json!({ "operation": "symbols", "name": "total" })),
        "Complete: no declarations. Only files of TypeScript, JavaScript, Python and Dart were looked at; \
         `search` looks into every text file.\n"
    );
    assert_eq!(
        declarations(json!({ "operation": "symbols", "path": "src/cart.ts" })),
        "Complete: no declarations.\n"
    );
    let lines = |question| nothing(question, Results::Matches(vec![]));
    assert_eq!(
        lines(json!({ "operation": "search", "pattern": "total" })),
        "Complete: no matching lines. Files that Git ignores count only with `ignored`, or when `paths` names them.\n"
    );
    assert_eq!(
        lines(json!({ "operation": "search", "pattern": "total", "ignored": true })),
        "Complete: no matching lines.\n"
    );
    let files = json!({ "operation": "files", "globs": ["*.svg"] });
    assert_eq!(
        nothing(files, Results::Files(vec![])),
        "Complete: no files. Files that Git ignores count only with `ignored`, or when `paths` names them.\n"
    );
}

#[test]
fn what_a_compiler_says() {
    let found = |severity, code: Option<&str>, message: &str| Problem {
        found: Diagnostic {
            path: path("a.ts"),
            span: Span {
                from: at(4, 3),
                to: at(4, 9),
            },
            severity,
            code: code.map(str::to_owned),
            message: message.to_owned(),
            doubt: None,
        },
        elsewhere: false,
    };
    let all = vec![
        found(
            Severity::Error,
            Some("2322"),
            "Type 'string' is wrong.\n  Because of that.",
        ),
        found(Severity::Hint, None, &"long ".repeat(300)),
    ];
    let question = |severity: Option<&str>| {
        let question = json!({ "operation": "diagnostics", "paths": ["."], "severity": severity });
        serde_json::from_value::<Question>(question).unwrap()
    };
    let reply = |result| Reply::Complete {
        result: Results::Diagnostics(result),
        about: excluded(&["b.ts", "c.ts"]),
    };
    // Nobody has looked at these, so something else is missing.
    let gone = Open::file(path("d.ts"), Why::Unread, "there is no d.ts");
    let some = Reply::Incomplete {
        partial: Results::Diagnostics(all[..1].to_vec()),
        open: vec![open(gone, "")],
        omitted: 0,
        about: excluded(&["b.ts"]),
    };
    let expected = "Complete except for 1 file: 1 error in 1 file, but there is no d.ts.
The settings of the project exclude these, so nobody looked at them: b.ts
";
    let said = text(Some(&question(None)), &some);
    assert!(said.starts_with(expected), "{said}");
    let said = text(Some(&question(Some("hint"))), &reply(all));
    let expected = "Complete: 2 messages in 1 file.
The settings of the project exclude these, so nobody looked at them: b.ts, c.ts

a.ts
4:3: error 2322: Type 'string' is wrong.
  Because of that.
4:3: hint: long long ";
    assert!(said.starts_with(expected), "{said}");
    assert!(said.ends_with("long …\n") && said.len() < expected.len() + MESSAGE);
    let none = text(Some(&question(None)), &reply(vec![]));
    assert!(none.starts_with("Complete: no errors.\n"), "{none}");
    let none = text(Some(&question(Some("warning"))), &reply(vec![]));
    assert!(none.starts_with("Complete: no messages.\n"), "{none}");
}

/// The first line tells of the files that nobody asked about, and what is wrong there stands behind the others.
#[test]
fn what_a_change_breaks_elsewhere() {
    let problem = |file: &str, elsewhere| Problem {
        found: Diagnostic {
            path: path(file),
            span: Span {
                from: at(4, 3),
                to: at(4, 9),
            },
            severity: Severity::Error,
            code: Some("2322".to_owned()),
            message: "It is wrong.".to_owned(),
            doubt: None,
        },
        elsewhere,
    };
    let (own, other) = (problem("a.ts", false), problem("b.ts", true));
    let ask = |baseline: bool, found: &[&Problem], files, text: Option<&str>, open: Vec<_>| {
        let baseline = baseline.then(|| json!([{ "path": "a.ts", "text": "" }]));
        let question = json!({
            "operation": "diagnostics",
            "paths": ["a.ts"],
            "dependents": true,
            "baseline": baseline.unwrap_or(json!([])),
        });
        let found = found.iter().map(|one| (*one).clone()).collect();
        let result = Results::Diagnostics(found);
        let text = text.map(str::to_owned);
        let about = About {
            elsewhere: Some(Elsewhere { files, text }),
            ..About::default()
        };
        let reply = match open.is_empty() {
            true => Reply::Complete { result, about },
            false => Reply::Incomplete {
                partial: result,
                open,
                omitted: 0,
                about,
            },
        };
        super::text(Some(&serde_json::from_value(question).unwrap()), &reply)
    };
    for (baseline, files, said) in [
        (true, 0, "Nothing has changed for other files."),
        (
            true,
            1,
            "The other file that uses what has changed is fine.",
        ),
        (
            true,
            7,
            "The 7 other files that use what has changed are fine.",
        ),
        (false, 0, "No other file uses something of these."),
        (
            false,
            7,
            "The 7 other files that use something of these are fine.",
        ),
    ] {
        let expected = format!("Complete: no errors. {said}\n");
        assert_eq!(ask(baseline, &[], files, None, vec![]), expected);
    }
    let expected =
        "Complete: 1 error in 1 file, and 1 new error in 1 other file that uses what has changed.

a.ts
4:3: error 2322: It is wrong.

This is broken.
";
    let said = ask(true, &[&own, &other], 7, Some("This is broken."), vec![]);
    assert_eq!(said, expected);
    let said = ask(false, &[&other], 7, Some("This is broken."), vec![]);
    let expected = "Complete: no errors, but 1 error in 1 other file that uses something of these.\n\nThis is broken.\n";
    assert_eq!(said, expected);

    // One of the others was too much for the time, and of one more file nobody knows who uses it.
    let late = Open::file(
        path("c.ts"),
        Why::Late,
        "there was no time left to look at c.ts",
    );
    let unknown = Open::file(
        path("d.py"),
        Why::Undecided,
        "nobody here knows which files use d.py",
    );
    let left = ask(
        true,
        &[],
        7,
        Some("No time for c.ts."),
        vec![open(late, "")],
    );
    let expected = "INCOMPLETE: no errors. Not all files that use what has changed were looked at: see the end.\n\n\
        No time for c.ts.\n";
    assert_eq!(left, expected);
    let first = "INCOMPLETE: no errors, but nobody here knows which files use d.py.";
    let said = ask(true, &[], 0, None, vec![open(unknown, "")]);
    assert!(said.starts_with(first), "{said}");
}

#[test]
fn the_state() {
    let engine = |language, version: Option<&str>, message: Option<&str>| EngineStatus {
        language,
        engine: "tool".to_owned(),
        version: version.map(str::to_owned),
        ready: message.is_none(),
        message: message.map(str::to_owned),
    };
    let status = Status {
        version: "1.2.3".to_owned(),
        project: PathBuf::from("/work/shop"),
        engines: vec![
            engine(Language::TypeScript, Some("7.1.0"), None),
            engine(
                Language::Python,
                None,
                Some("`tool` is not installed at /opt"),
            ),
        ],
        memory: MemoryStatus {
            total_mb: 1500,
            used_mb: 300,
        },
    };
    let expected = "Complete: the state of oma-code.

oma-code 1.2.3
project: /work/shop
TypeScript: tool 7.1.0 is ready
Python: tool is not ready: `tool` is not installed at /opt
memory: all questions together use 300 of 1500 MB
";
    assert_eq!(complete(Results::Status(status)), expected);
}

#[test]
fn no_answer() {
    let places = vec![place("a.ts", 2, 9), place("a.ts", 7, 9)];
    let refusal = Refusal::new(
        Reason::AmbiguousSymbol,
        "a.ts declares several `x`: A/x, B/x",
    );
    let expected =
        "No answer (ambiguousSymbol): a.ts declares several `x`: A/x, B/x\na.ts:2:9\na.ts:7:9\n";
    assert_eq!(text(None, &refusal.with_places(places).into()), expected);
}

/// The numbers in the first line of a text: how many there are, and how many are shown.
fn numbers(text: &str) -> Vec<usize> {
    let first = text.lines().next().unwrap();
    let words = first.split(|c: char| !c.is_ascii_digit());
    words.filter_map(|word| word.parse().ok()).collect()
}

#[test]
fn more_than_fits() {
    let line = "x".repeat(60);
    let hits: Vec<_> = (1..=2000)
        .map(|number| hit(number, &line, &[], &[]))
        .collect();
    let text = complete(Results::Matches(hits));
    let shown = text.lines().filter(|text| text.ends_with(&line)).count();
    assert!(
        text.starts_with("INCOMPLETE: 2000 matching lines in 1 file. Only the first "),
        "{text}"
    );
    assert_eq!(numbers(&text), [2000, 1, shown]);
    assert!((MOST - 100..MOST + 500).contains(&text.len()));

    // The places of all uses are worth more than the lines of some.
    let uses = |count| {
        (1..=count)
            .map(|number| used("a.ts", number, 1, &line))
            .collect()
    };
    let text = complete(Results::Uses(uses(2000)));
    assert!(
        text.starts_with(
            "Complete: 2000 uses in 1 file (2000 reads). These are the places without"
        ),
        "{text}"
    );
    assert_eq!(text.split(", ").count(), 2001);
    assert!(text.ends_with(", 1999:1, 2000:1\n"));
    // All of a kind in a file stand together.
    let mut some: Vec<_> = uses(2000);
    some[1].item.kind = UseKind::Import;
    some[2].item.kind = UseKind::Write;
    let text = complete(Results::Uses(some));
    assert!(text.contains("\n\na.ts: read 1:1, 4:1, 5:1, "), "{text}");
    assert!(
        text.ends_with(", 2000:1; write 3:1; import 2:1\n"),
        "{text}"
    );
    let text = complete(Results::Uses(uses(9000)));
    assert!(
        text.starts_with("INCOMPLETE: 9000 uses in 1 file (9000 reads). Only the first "),
        "{text}"
    );

    // What was found leaves room for what could not be decided.
    let maybe = |number| {
        let file = path(&format!("{number}/{line}.ts"));
        open(Open::at(file, at(7, 1), Why::Untyped, "no type"), "")
    };
    let maybe: Vec<_> = (1..=1000).map(maybe).collect();
    for count in [1, 200, 2000] {
        let text = incomplete(Results::Uses(uses(count)), maybe.clone(), 0);
        let number = |noun| super::count(count as usize, noun);
        let first = format!(
            "INCOMPLETE: {} in 1 file ({}).",
            number(("use", "uses")),
            number(("read", "reads"))
        );
        assert!(text.starts_with(&first), "{text}");
        assert!(text.contains(" 1000 places could not be decided"), "{text}");
        assert_eq!(
            text.contains("the places without their lines"),
            count == 2000,
            "{text}"
        );
        let shown = text.lines().filter(|line| line.ends_with(".ts: 7")).count();
        let more = format!(
            "… and {} more, and that is too much text. In a shell `oma-code ref",
            1000 - shown
        );
        assert!(shown > 150 && text.contains(&more), "{text}");
        assert!(text.len() < MOST + 700, "{}", text.len());
    }

    // That one file has very many of them is no reason to leave it out. The numbers of its lines are what counts.
    let maybe = |number: u32| {
        let at = at(number.div_ceil(2), 1 + number % 2);
        open(Open::at(path("a.js"), at, Why::Untyped, "no type"), "")
    };
    for count in [1, 2000] {
        let maybe = (1..=18_000).map(maybe).collect();
        let text = incomplete(Results::Uses(uses(count)), maybe, 0);
        let (_, places) = text.split_once("\nOpen, no type:\n").unwrap();
        let (places, end) = places.split_once("\n\n… and ").unwrap();
        let lines = places.lines().flat_map(|line| {
            let numbers = line.strip_prefix("a.js: ").unwrap().split(", ");
            numbers.map(|number| number.parse().unwrap())
        });
        let lines: Vec<usize> = lines.collect();
        let shown = lines.len();
        assert!(shown > 1500, "{text}");
        assert_eq!(lines, (1..=shown).collect::<Vec<_>>());
        let more = format!("{} more, and that is too much text.", 18_000 - 2 * shown);
        assert!(end.starts_with(&more), "{end}");
        assert!(text.len() < MOST + 700, "{}", text.len());
    }
}

#[test]
fn long_lines_and_long_texts() {
    let line = format!("{}here{}", "ä".repeat(1000), "ö".repeat(1000));
    let short = around(&line, 1001);
    assert_eq!(short.chars().count(), LINE + 4);
    assert!(short.starts_with("… ä") && short.contains("here") && short.ends_with("ö …"));
    assert!(around(&line, 1).starts_with('ä') && around(&line, 2004).ends_with('ö'));

    let bodies = |numbers: &[usize]| {
        let body = |lines: &usize| Body {
            symbol: symbol(&format!("Big{lines}"), SymbolKind::Class, (1, 5000), &[]),
            text: vec!["  some line"; *lines].join("\n"),
        };
        let text = complete(Results::Bodies(numbers.iter().map(body).collect()));
        assert!(
            text.ends_with("\n  some line\n") && text.len() < MOST,
            "{text}"
        );
        text.lines().next().unwrap().to_owned()
    };
    let cut = "The text of `Big5000` is too long and stops in the middle, the file has the rest.";
    let first = "Only the first is here, because all are too much text. Ask for the others in another call.";
    for (numbers, expected) in [
        (&[5000][..], format!("1 declaration in 1 file. {cut}")),
        (&[1000, 5000], format!("2 declarations in 1 file. {first}")),
        (
            &[5000, 1000],
            format!("2 declarations in 1 file. {first} {cut}"),
        ),
    ] {
        assert_eq!(bodies(numbers), format!("INCOMPLETE: {expected}"));
    }

    let whole = hit(1, &["  row"; 5000].join("\n"), &[], &[]);
    let text = complete(Results::Matches(vec![whole]));
    assert!(
        text.ends_with("\n40:   row\n… and 4960 more lines\n"),
        "{text}"
    );
}
