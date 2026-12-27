//! The JSON form of questions and answers. Other parts of OMA rely on it and read the same examples:
//! each file in `tests/json` has a question and the reply to it.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use oma_code_core::testing::Project;
use oma_code_core::{
    About, Body, Declaration, Diagnostic, Elsewhere, EngineStatus, Flag, Found, Language, Location,
    Match, MemoryStatus, Open, Place, Position, Problem, ProjectPath, Question, Reason, Refusal,
    Reply, Severity, Shown, Span, Status, Symbol, SymbolKind, Use, UseKind, Why,
};
use serde::Serialize;
use serde_json::Value;

const CART: &str = r#"import type { Item } from "./item";

export class Cart {
  items: Item[] = [];

  total(): number {
    return this.items.reduce((sum, item) => sum + item.price, 0);
  }
}
"#;

const CHECKOUT: &str = r#"import { Cart } from "./cart";

export function pay(cart: Cart): number {
  return cart.total();
}
"#;

const REPORT: &str = "from shop.order import Order\n\n\ndef one(order: Order):\n    return order.total()\n\n\ndef any(order):\n    return order.total()\n";

fn project() -> Project {
    Project::new(&[
        ("src/cart.ts", CART),
        ("src/checkout.ts", CHECKOUT),
        ("shop/report.py", REPORT),
    ])
}

fn folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/json")
}

/// The question can be read, and the reply is written exactly like this.
fn check<T: Serialize>(name: &str, reply: &Reply<T>) {
    let text = std::fs::read_to_string(folder().join(format!("{name}.json"))).unwrap();
    let mut example: Value = serde_json::from_str(&text).unwrap();
    let question = example["question"].take();
    if let Err(error) = serde_json::from_value::<Question>(question) {
        panic!("{name}: {error}");
    }
    assert_eq!(
        serde_json::to_value(reply).unwrap(),
        example["reply"],
        "{name}"
    );
}

fn complete<T>(result: T) -> Reply<T> {
    Reply::new(&project().context(), Ok(Found::new(result, vec![])))
}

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

fn shown<T>(item: T, text: &str) -> Shown<T> {
    Shown {
        item,
        text: Some(text.into()),
    }
}

fn symbol(name: &str, kind: SymbolKind, place: Place, lines: (u32, u32), flags: &[Flag]) -> Symbol {
    Symbol {
        name: name.to_owned(),
        own_name: name.rsplit('/').next().unwrap().to_owned(),
        kind,
        place,
        start_line: lines.0,
        end_line: lines.1,
        flags: flags.iter().copied().collect::<BTreeSet<_>>(),
    }
}

/// A place that belongs to the answer or not: nobody can tell.
fn untyped() -> Open {
    let message = "the type of `order` is not known";
    Open::at(path("shop/report.py"), at(9, 18), Why::Untyped, message)
}

fn total() -> Symbol {
    let place = place("src/cart.ts", 6, 3);
    symbol("Cart/total", SymbolKind::Method, place, (6, 8), &[])
}

#[test]
fn what_is_in_the_files() {
    let lines = |before: &str, after: &str| (vec![before.to_owned()], vec![after.to_owned()]);
    let found = |file: &str, at: (u32, u32), text: &str, (before, after)| Match {
        place: place(file, at.0, at.1),
        text: text.to_owned(),
        before,
        after,
    };
    let reduce = "    return this.items.reduce((sum, item) => sum + item.price, 0);";
    check(
        "search",
        &complete(vec![
            found(
                "src/cart.ts",
                (6, 3),
                "  total(): number {",
                lines("", reduce),
            ),
            found(
                "src/checkout.ts",
                (4, 15),
                "  return cart.total();",
                lines("export function pay(cart: Cart): number {", "}"),
            ),
        ]),
    );
    let files = Found::new(vec![path("src/cart.ts"), path("src/checkout.ts")], vec![]);
    check("files", &Reply::new(&project().context(), Ok(files.cut(1))));

    // One of the paths in the question does not exist.
    let pay = Match {
        place: place("src/checkout.ts", 3, 17),
        text: "export function pay(cart: Cart): number {".to_owned(),
        before: vec![],
        after: vec![],
    };
    let missing = Open::file(path("lib"), Why::Unread, "there is no lib");
    let some = Found::new(vec![pay], vec![missing]);
    check(
        "search-missing",
        &Reply::new(&project().context(), Ok(some)),
    );
}

#[test]
fn symbols_and_their_text() {
    let cart = place("src/cart.ts", 3, 14);
    let items = place("src/cart.ts", 4, 3);
    check(
        "symbols",
        &complete(vec![
            symbol("Cart", SymbolKind::Class, cart, (3, 9), &[Flag::Exported]),
            symbol("Cart/items", SymbolKind::Field, items, (4, 4), &[]),
            total(),
        ]),
    );
    let text = CART.lines().collect::<Vec<_>>()[5..8].join("\n");
    let total = Body {
        symbol: total(),
        text,
    };
    check("body", &complete(vec![total.clone()]));

    // Of two names the file declares one.
    let message =
        "src/cart.ts declares no `Cart/price`; parameters, imports and names of loops do not count";
    let price = Open::file(path("src/cart.ts"), Why::NoName, message);
    let some = Found::new(vec![total], vec![price]);
    check("body-several", &Reply::new(&project().context(), Ok(some)));
}

#[test]
fn where_a_name_leads() {
    let inside = Declaration {
        path: Location::Project(path("src/cart.ts")),
        at: at(6, 3),
    };
    check(
        "definition",
        &complete(vec![shown(inside, "  total(): number {")]),
    );
    let outside = Declaration {
        path: Location::Outside(PathBuf::from("/opt/oma/tsrs/lib.es5.d.ts")),
        at: at(1428, 5),
    };
    let line = "    reduce(callbackfn: (previousValue: T, currentValue: T) => T): T;";
    check("definition-outside", &complete(vec![shown(outside, line)]));
}

#[test]
fn where_several_names_lead() {
    let method = Declaration {
        path: Location::Project(path("src/cart.ts")),
        at: at(6, 3),
    };
    // A list for each place, in the order of the question. The second place could not be decided.
    let lists = vec![vec![shown(method, "  total(): number {")], vec![]];
    let found = Found::new(lists, vec![untyped()]);
    let reply = Reply::new(&project().context(), Ok(found));
    check("definitions", &reply);
}

#[test]
fn uses_of_a_symbol() {
    let found = |file: &str, line, column, kind| Use {
        place: place(file, line, column),
        kind,
    };
    let import = found("src/checkout.ts", 1, 10, UseKind::Import);
    let parameter = found("src/checkout.ts", 3, 27, UseKind::Type);
    check(
        "references",
        &complete(vec![
            shown(import, r#"import { Cart } from "./cart";"#),
            shown(parameter, "export function pay(cart: Cart): number {"),
        ]),
    );

    // These only name the symbol.
    let text = found("src/checkout.ts", 6, 25, UseKind::Text);
    let mock = found("src/checkout.test.ts", 2, 35, UseKind::Mock);
    check(
        "references-texts",
        &complete(vec![
            shown(text, "type Sum = Pick<Cart, \"total\">;"),
            shown(mock, "vi.mock(\"./checkout\", () => ({ pay: () => 1 }));"),
        ]),
    );

    // `{ total }` takes the property and makes a variable, so the answer has the uses of both.
    let taken = found("src/checkout.ts", 4, 11, UseKind::Read);
    let paid = found("src/checkout.ts", 5, 10, UseKind::Call);
    let note = "`total` stands for several things at once, and these are the uses of all: \
                total (src/checkout.ts:4:11), Cart/total (src/cart.ts:6:3)";
    let both = complete(vec![
        shown(taken, "  const { total } = cart;"),
        shown(paid, "  return total();"),
    ]);
    let about = About {
        note: Some(note.to_owned()),
        ..About::default()
    };
    check("references-several", &both.with(about));

    let line = "    return order.total()";
    let sure = found("shop/report.py", 5, 18, UseKind::Call);
    let unread = Open::file(
        path("shop/broken.py"),
        Why::Unread,
        "cannot read shop/broken.py: Permission denied",
    );
    let some = Found::new(vec![shown(sure, line)], vec![untyped(), unread]);
    check(
        "references-incomplete",
        &Reply::new(&project().context(), Ok(some)),
    );

    let refusal = Refusal::new(
        Reason::AmbiguousSymbol,
        "shop/order.py declares `total` 2 times: Order/total, Refund/total",
    );
    let places = vec![place("shop/order.py", 2, 9), place("shop/order.py", 7, 9)];
    check(
        "references-refused",
        &Reply::<()>::from(refusal.with_places(places)),
    );
}

#[test]
fn what_a_compiler_says() {
    check(
        "diagnostics",
        &complete(vec![Diagnostic {
            path: path("src/checkout.ts"),
            span: Span {
                from: at(4, 3),
                to: at(4, 9),
            },
            severity: Severity::Error,
            code: Some("2322".to_owned()),
            message: "Type 'string' is not assignable to type 'number'.".to_owned(),
            doubt: None,
        }]),
    );
}

/// A change has broken a file that nobody asked about, and for another one there was no time.
#[test]
fn what_breaks_elsewhere() {
    let problem = |file: &str, places: [(u32, u32); 2], severity, code: &str, message: &str| {
        let [from, to] = places.map(|(line, column)| at(line, column));
        Problem {
            found: Diagnostic {
                path: path(file),
                span: Span { from, to },
                severity,
                code: Some(code.to_owned()),
                message: message.to_owned(),
                doubt: None,
            },
            elsewhere: file == "src/checkout.ts",
        }
    };
    let found = vec![
        problem(
            "src/cart.ts",
            [(5, 9), (5, 14)],
            Severity::Warning,
            "6133",
            "'price' is declared but its value is never read.",
        ),
        problem(
            "src/checkout.ts",
            [(4, 3), (4, 9)],
            Severity::Error,
            "2322",
            "Type 'string' is not assignable to type 'number'.",
        ),
    ];
    let late = path("test/cart.test.ts");
    let message = format!("there was no time left to look at {late}");
    let late = Open::file(late, Why::Late, message);
    let text = "This change also breaks 1 other file that uses what has changed: 1 new error:\n\
                error 2322: Type 'string' is not assignable to type 'number'.\n  \
                src/checkout.ts:4\n\
                There was no time left to look at 1 of the 2 files that use what has changed: test/cart.test.ts.";
    let about = About {
        elsewhere: Some(Elsewhere {
            files: 2,
            text: Some(text.to_owned()),
        }),
        ..About::default()
    };
    let reply = Reply::new(&project().context(), Ok(Found::new(found, vec![late])));
    check("diagnostics-elsewhere", &reply.with(about));
}

/// A package in Dart: its settings are checked like its sources, and a file that they leave out is named.
#[test]
fn what_a_compiler_does_not_look_at() {
    let missing = Diagnostic {
        path: path("analysis_options.yaml"),
        span: Span {
            from: at(1, 10),
            to: at(1, 40),
        },
        severity: Severity::Warning,
        code: Some("include_file_not_found".to_owned()),
        message: "The include file 'package:lints/recommended.yaml' can't be found.".to_owned(),
        doubt: None,
    };
    let about = About {
        excluded: vec![path("lib/api.g.dart")],
        ..About::default()
    };
    let reply = complete(vec![missing]).with(about);
    check("diagnostics-excluded", &reply);
}

#[test]
fn what_is_installed() {
    check(
        "status",
        &complete(Status {
            version: "0.0.0".to_owned(),
            project: PathBuf::from("/work/shop"),
            engines: vec![
                EngineStatus {
                    language: Language::TypeScript,
                    engine: "tsrs".to_owned(),
                    version: Some("7.1.0".to_owned()),
                    ready: true,
                    message: None,
                },
                EngineStatus {
                    language: Language::Dart,
                    engine: "dart".to_owned(),
                    version: None,
                    ready: false,
                    message: Some(
                        "OMA_CODE_DART is /opt/dart, and that is no `dart` of a Dart SDK"
                            .to_owned(),
                    ),
                },
            ],
            memory: MemoryStatus {
                total_mb: 1500,
                used_mb: 300,
            },
        }),
    );
}
