use oma_code_core::{Answer, Context, Declaration, Location, Place, ProjectPath, Reason, Why};

use super::{definition, meanings};
use crate::testing::{Sources, parts};

type Said = (Vec<Vec<String>>, Vec<(Why, String)>);
type Declared = Answer<Vec<Vec<Declaration>>>;

/// Asks about several places at once. `|` stands in front of the place in the text around it.
fn ask(sources: &Sources, places: &[(&str, &str)]) -> Said {
    ask_for(definition, sources, places)
}

fn ask_for(
    what: fn(&Context, &[Place], Option<&str>) -> Declared,
    sources: &Sources,
    places: &[(&str, &str)],
) -> Said {
    let place = |(path, around): &(&str, &str)| {
        let (before, behind) = around.split_once('|').expect("a mark");
        let start = sources.text(path).find(&format!("{before}{behind}"));
        sources.place(path, start.expect("the text of the test") + before.len())
    };
    let places: Vec<Place> = places.iter().map(place).collect();
    let sdk = sources.absolute("sdk");
    let (found, open) = parts(what(&sources.context(), &places, Some(&sdk)));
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
    // Also when nothing else is asked.
    let (found, open) = ask(&Sources::new(&sources), &[at("|= [")]);
    assert_eq!(found, [[""; 0]]);
    assert_eq!(open, expected[4..]);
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
fn names_behind_a_test_of_this() {
    let text = "
int top = 0;
class Shape {
  int get area => 0;
  Shape get next => this;
  void f() { if (this is Circle) [area, side, top, this.area, next.area]; }
}
class Circle extends Shape {
  int get area => 1;
  int side = 2, top = 3;
}
extension on Shape {
  int get side => 4;
  void g() { if (this is Circle) { side; this.side; } }
}";
    // Where each name leads, for a package that is written for Dart 3.14 and for one that is for 3.15.
    let places = [
        ("[|area", "4:11", "9:11"),
        (", |side", "13:11", "10:7"),
        ("this.|area", "4:11", "9:11"),
        ("this.|side", "13:11", "10:7"),
        ("next.|area", "4:11", "4:11"),
        // A name at the top level goes first, and in an extension its own members do.
        (", |top", "2:5", "2:5"),
        ("{ |side", "13:11", "13:11"),
    ];
    let config = r#"{"packages": [{"name": "a", "rootUri": "../", "languageVersion": "3.14"}]}"#;
    let newer = config.replace("3.14", "3.15");
    let file = ".dart_tool/package_config.json";
    let pubspec = "name: a\nenvironment:\n  sdk: ^3.15.0";
    let own = format!("// @dart=3.14{text}");
    for (path, says, text, is_newer) in [
        (file, config, text, false),
        (file, newer.as_str(), text, true),
        // Nobody has run `pub get`.
        ("pubspec.yaml", pubspec, text, true),
        // This file is older than its package.
        (file, newer.as_str(), own.as_str(), false),
    ] {
        let sources = [(path, says), ("lib/a.dart", text)];
        let asked = places.map(|(around, ..)| ("lib/a.dart", around));
        let (found, open) = ask(&Sources::new(&sources), &asked);
        let expected = places.map(|(_, older, newer)| {
            let at = if is_newer { newer } else { older };
            vec![format!("lib/a.dart:{at}")]
        });
        assert_eq!(found, expected, "{says} {}", &text[..14]);
        assert_eq!(open, []);
    }
}

#[test]
fn files_that_conditions_choose() {
    let config = r#"{"packages": [{"name": "far", "rootUri": "../../far"}]}"#;
    let sources = [
        (".dart_tool/package_config.json", config),
        (
            "../far/lib/far.dart",
            "export 'a.dart' if (dart.library.html) 'b.dart';",
        ),
        ("../far/lib/a.dart", "int far() => 1;"),
        ("../far/lib/b.dart", "int far() => 2;"),
        (
            "lib/store.dart",
            "export 'stub.dart' if (dart.library.io) 'io.dart' if (dart.library.js_interop) 'web.dart';",
        ),
        ("lib/stub.dart", "class Store {}\nStore open() => throw '';"),
        (
            "lib/io.dart",
            "class Store { int path = 1; }\nStore open() => Store();",
        ),
        ("lib/web.dart", "class Store {}\nStore open() => Store();"),
        (
            "lib/a.dart",
            "import 'package:far/far.dart';\nimport 'store.dart';\nfinal all = [open(), open().path, far(), open().gone];",
        ),
    ];
    let at = |around| ("lib/a.dart", around);
    let places = [at("[|open"), at(").|path"), at("|far()"), at(").|gone")];
    let (found, open) = ask(&Sources::new(&sources), &places);
    let expected: [&[&str]; 4] = [
        &["lib/stub.dart:2:7", "lib/io.dart:2:7", "lib/web.dart:2:7"],
        // The others do not have it, and nobody misses it there.
        &["lib/io.dart:1:19"],
        &["…/far/lib/a.dart:1:5", "…/far/lib/b.dart:1:5"],
        &[],
    ];
    assert_eq!(found, expected);
    assert_eq!(open, [(Why::Missing, "gone is not declared".to_owned())]);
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

/// Who asks where a name is declared stands at the variable already. Who asks for its uses means the variable, too.
#[test]
fn names_that_stand_for_two_things() {
    let config = r#"{"packages": [{"name": "far", "rootUri": "../../far"}]}"#;
    let text = "import 'package:far/far.dart';
class Cart { int? total; Cart({this.total}); }
class Order extends Cart { Order({super.total}); }
class Near extends Far { Near(super.size, {super.gone}); }
void f(Cart cart, Object any) {
  final Cart(:total) = cart;
  if (any case Cart(:final total?)) {}
  if (any case Far(:var size)) {}
  if (any case Cart(:final none)) {}
  if (any case Gone(:final some)) {}
  if (any case (:final count, _)) {}
  int here, there;
  Cart(total: here) = cart;
}
void g(Cart cart, int total) {
  Cart(:total) = cart;
  Gone(:total) = cart;
}";
    let sources = [
        (".dart_tool/package_config.json", config),
        (
            "../far/lib/far.dart",
            "class Far {\n  int size = 1;\n  Far(this.size);\n}",
        ),
        ("lib/a.dart", text),
    ];
    let at = |around| ("lib/a.dart", around);
    let places = [
        at("final Cart(:|total)"),
        at("Cart(:final |total?)"),
        at("Far(:var |size)"),
        at("Cart(:final |none)"),
        at("Gone(:final |some)"),
        at("(:final |count, _)"),
        at("(total: |here)"),
        at("{\n  Cart(:|total)"),
        at("Gone(:|total)"),
        at("super.|total"),
        at("super.|size"),
        at("super.|gone"),
    ];
    let sources = Sources::new(&sources);
    let (field, far, given) = (
        "lib/a.dart:2:19",
        "…/far/lib/far.dart:2:7",
        "lib/a.dart:15:23",
    );
    let (above, far_above) = ("lib/a.dart:2:37", "…/far/lib/far.dart:3:12");
    let open = [
        (Why::Missing, "the field none is not found".to_owned()),
        (Why::Missing, "the type Gone is not found".to_owned()),
        (Why::Missing, "the type Gone is not found".to_owned()),
        (
            Why::Missing,
            "no parameter for super.gone is found".to_owned(),
        ),
    ];

    let (found, doubts) = ask(&sources, &places);
    let expected: [&[&str]; 12] = [
        &[field],
        &[field],
        &[far],
        &[],
        &[],
        &["lib/a.dart:11:24"],
        &["lib/a.dart:12:7"],
        &[field, given],
        &[given],
        &[above],
        &[far_above],
        &[],
    ];
    assert_eq!(found, expected);
    assert_eq!(doubts, open);

    let (found, doubts) = ask_for(meanings, &sources, &places);
    let expected: [&[&str]; 12] = [
        &[field, "lib/a.dart:6:15"],
        &[field, "lib/a.dart:7:28"],
        &[far, "lib/a.dart:8:25"],
        &["lib/a.dart:9:28"],
        &["lib/a.dart:10:28"],
        &["lib/a.dart:11:24"],
        &["lib/a.dart:12:7"],
        &[field, given],
        &[given],
        // Its uses are also uses of the one above, unless that is not in the project.
        &[above],
        &[far_above, "lib/a.dart:4:37"],
        &["lib/a.dart:4:50"],
    ];
    assert_eq!(found, expected);
    assert_eq!(doubts, open);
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
fn names_in_parts_without_a_library() {
    let sources = [
        ("lib/a.dart", "import 'b.dart';\nint _x = 1;"),
        ("lib/b.dart", "class Y {}"),
        // Left over from a generator. The analyzer finds no name in it either.
        ("lib/a.g.dart", "part of 'a.dart';\nfinal a = [_x, Y()];"),
        ("lib/c.g.dart", "part of 'c.dart';\nfinal c = Y();"),
        ("lib/d.g.dart", "part of shop;\nfinal d = Y();"),
    ];
    let places = [
        ("lib/a.g.dart", "[|_x"),
        ("lib/a.g.dart", ", |Y"),
        ("lib/c.g.dart", "= |Y"),
        ("lib/d.g.dart", "= |Y"),
    ];
    let (found, open) = ask(&Sources::new(&sources), &places);
    assert_eq!(found, [[""; 0]; 4]);
    let reason = |text: &str| (Why::Missing, text.to_owned());
    let expected = [
        reason("a.dart does not list this part"),
        reason("a.dart does not list this part"),
        reason("c.dart is not found"),
        reason("shop is not found"),
    ];
    assert_eq!(open, expected);
}

#[test]
fn names_behind_lines_that_are_not_understood() {
    let sources = [
        (
            "lib/a.dart",
            "part 'p.dart';\nexport 'b.dart'\nint one = 1;\nfinal a = _x;",
        ),
        (
            "lib/p.dart",
            "part of 'a.dart'\nint two = 2;\nfinal p = _y;",
        ),
        ("lib/q.dart", "part of 'a.dart';\nfinal q = _z;"),
        ("lib/b.dart", "class Y {}"),
        ("lib/c.dart", "import 'a.dart';\nfinal c = Y();"),
    ];
    let places = [
        ("lib/a.dart", "= |_x"),
        ("lib/p.dart", "= |_y"),
        ("lib/q.dart", "= |_z"),
        ("lib/c.dart", "= |Y"),
    ];
    let (found, open) = ask(&Sources::new(&sources), &places);
    assert_eq!(found, [[""; 0]; 4]);
    let reason = "an import, export or part in lib/a.dart is not understood";
    let reason = (Why::Syntax, reason.to_owned());
    assert_eq!(open, vec![reason; 4]);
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

#[test]
fn packages_for_definitions_and_for_uses() {
    use oma_code_core::Position;
    use oma_code_core::testing::{Project, git};
    let project = Project::new(&[
        ("packages/kit/pubspec.yaml", "name: kit\n"),
        ("packages/kit/lib/kit.dart", "class Kit {}"),
        (
            "app/a.dart",
            "import 'package:kit/kit.dart';\nKit a = Kit();",
        ),
        (
            "app/b.dart",
            "import 'package:other/other.dart';\nOther b = Other();",
        ),
        ("packages/other/lib/other.dart", "class Other {}"),
        ("far/lib/thing.dart", "class Thing {}"),
        (
            "app/c.dart",
            "import 'package:far/thing.dart';\nThing c = Thing();",
        ),
        ("sdk/lib/core/core.dart", "class Object {}"),
    ]);
    git(&project, "", "init -q");
    git(&project, "", "add .");
    project.write("packages/other/pubspec.yaml", "name: other\n");
    project.write("far/pubspec.yaml", "name: far\n");
    let sdk = project
        .root()
        .path()
        .join("sdk")
        .to_string_lossy()
        .replace('\\', "/");
    let place = |path| Place {
        path: ProjectPath::new(path).unwrap(),
        at: Position::new(2, 1).unwrap(),
    };
    let context = project.context();
    let places = [place("app/a.dart"), place("app/b.dart")];
    let found = parts(definition(&context, &places, Some(&sdk)));
    assert!(!context.is_listed());
    let all = project.context();
    let _ = all.files().unwrap();
    assert_eq!(found, parts(definition(&all, &places, Some(&sdk))));
    let file = |path| Location::Project(ProjectPath::new(path).unwrap());
    assert_eq!(found.0[0][0].path, file("packages/kit/lib/kit.dart"));
    assert_eq!(found.0[1][0].path, file("packages/other/lib/other.dart"));
    let found = parts(meanings(
        &project.context(),
        &[place("app/c.dart")],
        Some(&sdk),
    ));
    assert_eq!(found.0[0][0].path, file("far/lib/thing.dart"));
}
