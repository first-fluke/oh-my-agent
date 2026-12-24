use oma_code_core::{Reason, Refusal, UseKind, Why};

use crate::testing::Sources;

fn check(files: &[(&str, &str)]) {
    Sources::new(files).check_references();
}

#[test]
fn declarations_of_a_file() {
    check(&[
        (
            "lib/a.dart",
            r"
import 'b.dart' as other;
/// Not here: [Shape]
class /*Shape*/Shape {
  /*=Shape*/Shape();
  /*=Shape*/Shape.named() : this();
  factory /*=Shape*/Shape.of(/*=Shape*/Shape shape) => shape;
  final /*=Shape*/Shape? next = null;
}
int /*count*/count = 0;
int get /*size*/size => /*=count*/count;
set /*size*/size(int count) { print(count); }
void f(Object x) {
  /*=size*/size = /*=size*/size + 1;
  /*=count*/count++;
  x.count;
  print('${/*=count*/count} and ${/*=Shape*/Shape} and count');
  if (x is /*=Shape*/Shape) {}
  /*=Shape*/Shape.named();
  int /*local*/local(int count) => count + /*=local*/local(1);
  final a = {'count': 1, /*=count*/count: /*=local*/local(2)};
  other.count;
}
",
        ),
        (
            "lib/b.dart",
            "import 'a.dart' show /*=count*/count;\nfinal b = /*=count*/count;\nclass Shape {}\nShape? s;",
        ),
        (
            "lib/c.dart",
            "import 'a.dart' hide /*=count*/count;\nfinal count = 1, d = count;\n/*=Shape*/Shape? s;",
        ),
        (
            "test/d.dart",
            "import '../lib/a.dart' as a;\nfinal e = a./*=count*/count + a./*=size*/size;\na./*=Shape*/Shape? s;",
        ),
        ("test/e.dart", "class Shape {}\nfinal count = Shape();"),
    ]);
}

#[test]
fn other_kinds_of_declarations() {
    check(&[
        (
            "lib/a.dart",
            r"
mixin /*Loud*/Loud {}
enum /*Color*/Color { red }
extension /*More*/More on /*=Color*/Color {}
extension type /*Id*/Id(int value) {}
typedef /*Make*/Make = /*=Color*/Color Function();
typedef void /*Old*/Old(/*=Color*/Color color);
class /*Both*/Both = Object with /*=Loud*/Loud;
final /*one*/one = /*=More*/More(/*=Color*/Color.red), /*two*/two = /*=one*/one;
part 'late.dart';
",
        ),
        (
            "lib/b.dart",
            r"
import 'a.dart' as /*a*/a;
import 'a.dart';
part 'c.dart';
/*=Make*/Make? make;
/*=a*/a./*=Old*/Old? old;
final both = /*=Both*/Both(), id = /*=a*/a./*=Id*/Id(/*=two*/two);
",
        ),
        (
            "lib/c.dart",
            "part of 'b.dart';\nfinal c = /*=a*/a./*=one*/one;",
        ),
    ]);
}

#[test]
fn what_a_function_declares() {
    check(&[(
        "lib/a.dart",
        r"
/*=T*/T f</*T*/T>(/*=T*/T a, (int, int) pair) {
  final (/*x*/x, y) = pair;
  void /*g*/g([int /*p*/p = 0]) { /*=g*/g(/*=p*/p + /*=x*/x); }
  switch (a) {
    case (int /*l*/v, _) || (_, int /*r*/v) when /*=l,r*/v > 0:
      print(/*=l,r*/v);
    case [int /*m*/v]:
    case int /*n*/v:
      print(/*=m,n*/v);
    case String v:
      print(v);
  }
  for (final /*i*/i in [1]) { (int i) => i; print(/*=i*/i); }
  try {} catch (/*e*/e) { print(/*=e*/e); }
  return a;
}
final x = 1, z = x;
",
    )]);
}

#[test]
fn private_names_stay_in_their_library() {
    check(&[
        ("lib/a.dart", "part 'src/b.dart';\nint /*count*/_count = 0;"),
        (
            "lib/src/b.dart",
            "part of '../a.dart';\nfinal b = /*=count*/_count;",
        ),
        ("lib/c.dart", "import 'a.dart';\nfinal c = _count;"),
    ]);
}

#[test]
fn places_that_nobody_can_decide() {
    check(&[
        ("lib/a.dart", "class /*A*/A {}\nclass /*B*/B {}"),
        // What is not there can export everything of ours.
        (
            "lib/b.dart",
            "import 'gone.dart';\nimport 'a.dart' show /*=A*/A;\n/*=A*/A? a;\n/*?B*/B? b;",
        ),
        // A package cannot, and a part cannot either.
        (
            "lib/c.dart",
            "import 'package:gone/gone.dart';\nimport 'dart:gone';\npart 'c.g.dart';\nA? a;",
        ),
        // A name in a text that is not understood.
        (
            "lib/d.dart",
            "import 'a.dart';\nfinal = /*?A*/A();\n/*=A*/A? a;",
        ),
        (
            "lib/e.dart",
            "import 'a.dart';\nclass C { f() { ( } }\n/*=A*/A? a;",
        ),
        ("lib/f.dart", "import 'a.dart\n/*?A*/A? a;"),
        ("lib/g.dart", "part of gone;\n/*?A*/A? a;"),
        // Its own one comes first.
        ("lib/h.dart", "import 'gone.dart';\nclass A {}\nA? a;"),
    ]);
}

#[test]
fn reasons_of_open_places() {
    let text = "import 'gone.dart';\nA? a;\nfinal = A();";
    let sources = [("lib/a.dart", "class A {}"), ("lib/b.dart", text)];
    let sources = Sources::new(&sources);
    let (uses, open) = sources.references("lib/a.dart", 6);
    assert_eq!(uses, []);
    let open: Vec<_> = open
        .iter()
        .map(|one| (one.why, one.message.as_str()))
        .collect();
    let syntax = "the text here is not understood: line 3 should have a name";
    let expected = [
        (Why::Missing, "gone.dart is not found"),
        (Why::Syntax, syntax),
    ];
    assert_eq!(open, expected);
}

#[test]
fn an_example_with_another_copy_of_the_package() {
    let published = r#"{"packages": [{"name": "shape", "rootUri": "../../../shape-1.0"}]}"#;
    let here = r#"{"packages": [{"name": "shape", "rootUri": "../"}]}"#;
    let sources = [
        ("shape/.dart_tool/package_config.json", here),
        ("shape/lib/shape.dart", "class /*A*/A {}\nclass /*B*/B {}"),
        (
            "shape/test/a.dart",
            "import 'package:shape/shape.dart';\n/*=A*/A? a;",
        ),
        ("example/.dart_tool/package_config.json", published),
        (
            "example/lib/main.dart",
            "import 'package:shape/shape.dart';\n/*?A*/A? a;\nB? b;",
        ),
        ("example/lib/own.dart", "class A {}\nA? a;"),
        ("../shape-1.0/lib/shape.dart", "class A {}"),
    ];
    Sources::new(&sources).check_references();
    let (_, open) = Sources::new(&sources).references("shape/lib/shape.dart", 11);
    assert_eq!(open[0].why, Why::Undecided);
}

#[test]
fn a_file_that_git_ignores() {
    // Whoever asks about it knows it. Nobody else has to see its uses.
    check(&[
        (".gitignore", "*.g.dart\n"),
        ("lib/a.g.dart", "class /*A*/A {}\n/*=A*/A? a;"),
        ("lib/a.dart", "import 'a.g.dart';\n/*=A*/A? a;"),
        ("lib/b.g.dart", "import 'a.g.dart';\nA? a;"),
    ]);
}

#[test]
fn an_import_that_names_it() {
    let sources = [
        ("lib/a.dart", "class A {}"),
        (
            "lib/b.dart",
            "export 'a.dart' show A;\nimport 'a.dart' hide A;",
        ),
        ("lib/c.dart", "import 'b.dart';\nA? a;"),
    ];
    let (uses, _) = Sources::new(&sources).references("lib/a.dart", 6);
    let kinds: Vec<UseKind> = uses.iter().map(|one| one.kind).collect();
    assert_eq!(kinds, [UseKind::Import, UseKind::Import, UseKind::Use]);
}

#[test]
fn questions_without_an_answer() {
    let text = "class A { operator +(A a) => a; }\nextension on A {}\n// A";
    let files = [("lib/a.dart", text)];
    let sources = Sources::new(&files);
    let reason = |at: usize, name: &str| {
        let refusal: Refusal = sources.ask("lib/a.dart", at, name).expect_err("no answer");
        refusal.reason
    };
    assert_eq!(reason(19, "operator +"), Reason::Unsupported);
    assert_eq!(reason(34, "extension on A"), Reason::Unsupported);
    assert_eq!(reason(55, "A"), Reason::NoSymbol);
}
