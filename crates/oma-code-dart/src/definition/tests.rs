use oma_code_core::{Location, Place, ProjectPath, Reason, Why};

use super::definition;
use crate::testing::{Sources, parts};

/// Asks about several places at once. `|` stands in front of the place in the text around it.
fn ask(sources: &Sources, places: &[(&str, &str)]) -> (Vec<Vec<String>>, Vec<(Why, String)>) {
    let place = |(path, around): &(&str, &str)| {
        let (before, behind) = around.split_once('|').expect("a mark");
        let start = sources.text(path).find(&format!("{before}{behind}"));
        sources.place(path, start.expect("the text of the test") + before.len())
    };
    let places: Vec<Place> = places.iter().map(place).collect();
    let sdk = sources.absolute("sdk");
    let (found, open) = parts(definition(&sources.context(), &places, Some(&sdk)));
    let top = sources.absolute("");
    let found = found.iter().map(|all| {
        let all = all.iter().map(|one| match &one.path {
            Location::Project(path) => format!("{path}:{}", one.at),
            Location::Outside(path) => {
                let path = path.to_string_lossy().replace('\\', "/");
                format!("{}:{}", path.replace(&top, "…"), one.at)
            }
        });
        all.collect()
    });
    let reasons = open.iter().map(|one| {
        assert!(places.iter().any(|place| Some(place.at) == one.at));
        (one.why, one.message.clone())
    });
    (found.collect(), reasons.collect())
}

#[test]
fn several_places_in_one_question() {
    let sources = [
        (
            "lib/a.dart",
            "import 'b.dart';\nint one = two;\nvoid f(dynamic any) { any.gone; one; }",
        ),
        ("lib/b.dart", "import 'a.dart';\nint two = one;"),
    ];
    let places = [
        ("lib/b.dart", "= |one"),
        ("lib/a.dart", "any.|gone"),
        ("lib/a.dart", "= |two"),
        // Anywhere in the name, and twice the same.
        ("lib/a.dart", "; o|ne;"),
        ("lib/a.dart", "; o|ne;"),
        ("lib/a.dart", "int |one"),
    ];
    let (found, open) = ask(&Sources::new(&sources), &places);
    let one = ["lib/a.dart:2:5"].as_slice();
    // What is open spoils nothing else.
    assert_eq!(found, [one, &[], &["lib/b.dart:2:5"], one, one, one]);
    let reason = "gone stands on a value of type dynamic".to_owned();
    assert_eq!(open, [(Why::Untyped, reason)]);
}

#[test]
fn names_in_texts() {
    let text = r"
int a = 1, b = 2, a$b = 3;
// a
final all = ['$a$b ${a$b}', '\$a', r'$a', a$b, #a];
";
    let sources = [("lib/a.dart", text)];
    let at = |around| ("lib/a.dart", around);
    let places = [
        at("'$|a$b"),
        at("$a$|b"),
        at("{a|$b"),
        at(", |a$b, #"),
        at("// |a"),
        at("\\$|a"),
        at("r'$|a"),
        at("#|a"),
        at("|= ["),
    ];
    let (found, open) = ask(&Sources::new(&sources), &places);
    let (a, b, both) = ("lib/a.dart:2:5", "lib/a.dart:2:12", "lib/a.dart:2:19");
    let known: [&[&str]; 4] = [&[a], &[b], &[both], &[both]];
    assert_eq!(found[..4], known);
    assert!(found[4..].iter().all(Vec::is_empty));
    let in_text = |name: &str| (Why::Text, format!("{name} stands in a comment or a text"));
    let expected = [
        in_text("a"),
        in_text("$a"),
        in_text("$a"),
        (Why::Undecided, "nothing declares a".to_owned()),
        (Why::NoName, "no name stands here".to_owned()),
    ];
    assert_eq!(open, expected);
}

#[test]
fn declarations_outside_of_the_project() {
    let config = r#"{"packages": [{"name": "far", "rootUri": "../../far"}]}"#;
    let sources = [
        (".dart_tool/package_config.json", config),
        ("../far/lib/far.dart", "class Far {\n  int size = 1;\n}"),
        (
            "lib/a.dart",
            "import 'package:far/far.dart';\nfinal a = Far().size.isEven;",
        ),
    ];
    let at = |around| ("lib/a.dart", around);
    let places = [at("|Far()"), at(").|size"), at(".|isEven")];
    let (found, open) = ask(&Sources::new(&sources), &places);
    assert_eq!(found[0], ["…/far/lib/far.dart:1:7"]);
    assert_eq!(found[1], ["…/far/lib/far.dart:2:7"]);
    assert!(found[2][0].starts_with("…/sdk/lib/core/core.dart:"));
    assert_eq!(open, []);
}

#[test]
fn names_with_several_declarations() {
    let text = "class A { int get x => 1; set x(int v) {} A({this.y}); int? y; }
class B extends A { B({super.y}); }
void f(A a) { a.x++; a.x = 1; B(y: 1); }";
    let sources = [("lib/a.dart", text)];
    let at = |around| ("lib/a.dart", around);
    let places = [
        at("a.|x++"),
        at("a.|x = 1"),
        at("this.|y"),
        at("super.|y"),
        at("(|y: 1)"),
    ];
    let (found, open) = ask(&Sources::new(&sources), &places);
    let (get, set, field) = ("lib/a.dart:1:19", "lib/a.dart:1:31", "lib/a.dart:1:61");
    // Both halves of a property belong together. A label leads to its parameter, and that leads on to the one above.
    let expected: [&[&str]; 5] = [
        &[get, set],
        &[get, set],
        &[field],
        &["lib/a.dart:1:51"],
        &["lib/a.dart:2:30"],
    ];
    assert_eq!(found, expected);
    assert_eq!(open, []);
}

#[test]
fn a_text_that_is_not_understood() {
    let sources = [(
        "lib/a.dart",
        "class A {}\nA one = A();\nclass B { f() { ( } }\nvoid g() { = one; }",
    )];
    let at = |around| ("lib/a.dart", around);
    let (found, open) = ask(&Sources::new(&sources), &[at("|A one"), at("= |one")]);
    assert_eq!(found, [vec!["lib/a.dart:1:7"], vec![]]);
    let reason = "the text here is not understood".to_owned();
    assert_eq!(open, [(Why::Syntax, reason)]);
}

#[test]
fn a_file_that_is_not_there() {
    let files = [("lib/a.dart", "int a = 1;")];
    let sources = Sources::new(&files);
    let mut place = sources.place("lib/a.dart", 4);
    place.path = ProjectPath::new("lib/gone.dart").expect("a path");
    let refusal = definition(&sources.context(), &[place], None).expect_err("no answer");
    assert_eq!(refusal.reason, Reason::NoSuchFile);
}
