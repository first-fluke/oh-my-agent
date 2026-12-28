use std::collections::BTreeMap;
use std::fmt::Write;

use oma_code_core::{Open, Reason, Refusal, Use, UseKind, Why};

use super::declared_by;
use crate::syntax::arena::Arena;
use crate::syntax::parser::{self, Need};
use crate::testing::{Sources, parts};

fn check(files: &[(&str, &str)]) {
    Sources::new(files).check_references();
}

#[test]
fn only_top_level_names_can_skip_the_program_graph() {
    let arena = Arena::default();
    let source = "class Box { int count = 0; void add({int by = 1}) {} }
                  extension More on Box { void twice() {} }
                  int total = 0;";
    let tree = parser::file(&arena, 0, source, Need::All);
    let declarations = tree.hits.iter().filter_map(|hit| {
        let node = declared_by(hit)?;
        Some((hit.word(), super::is_top_level(node)))
    });
    assert_eq!(
        declarations.collect::<Vec<_>>(),
        [
            ("Box", true),
            ("count", false),
            ("add", false),
            ("by", false),
            ("More", true),
            ("twice", false),
            ("total", true),
        ]
    );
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
        (
            "lib/late.dart",
            "part of 'a.dart';\nfinal late = /*=two*/two;",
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
    case (int /*lr*/v, _) || (_, int /*lr*/v) when /*=lr*/v > 0:
      print(/*=lr*/v);
    case [int /*mn*/v] when /*=mn*/v > 0:
    case int /*mn*/v when /*=mn*/v > 1:
      print(/*=mn*/v);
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

/// They are one variable, also where only one of them can be meant.
#[test]
fn alternatives_that_declare_a_variable_together() {
    check_file(
        r"
int f(Object any, int v) {
  if (any case (int /*a*/v, _) || [int /*a*/v] when /*=a*/v > 0) { /*=a*/v; } else { v; }
  switch (any) {
    case 1:
    case int /*b*/v when /*=b*/v > 0:
    case [int /*b*/v] when /*=b*/v > 1:
      return /*=b*/v;
    case (int /*c*/v, _):
      return /*=c*/v;
    case String _:
    case [_, int /*d*/v] when /*=d*/v > 1:
    default:
      break;
  }
  final (/*e*/w, _) = (1, v);
  { final (_, /*g*/w) = (1, 2); /*=g*/w; }
  return switch (any) { int /*h*/v when /*=h*/v > 0 => /*=h*/v, [int /*i*/v] => /*=i*/v, _ => /*=e*/w };
}
",
    );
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
fn a_package_of_others_that_is_not_there() {
    // Others can need a package that is published. Then they may pass on what it declares, or stand below it. Those that
    // it needs itself do not.
    check(&[
        (
            "pubspec.yaml",
            "name: a\nversion: 1.0.0\ndependencies:\n  needed: any\n  b:\ndev_dependencies:\n  gone: any",
        ),
        ("b/pubspec.yaml", "name: b\ndependencies:\n  far: any"),
        (
            "lib/needed.dart",
            "import 'package:needed/needed.dart';\nimport 'package:far/far.dart';\nA? a;\nclass N extends Needed { void /*?b*/run() {} }",
        ),
        (
            "lib/a.dart",
            "class /*A*/A { static int /*s*/s = 1; void /*run*//*?b*/run() {} }\nint /*x*/x = 1;",
        ),
        (
            "lib/b.dart",
            r"
import 'package:gone/gone.dart';
/*?A*/A? a;
final b = /*?A*/A./*?s*/s;
class B extends Gone { void /*b*//*?run*/run() {} }
",
        ),
        (
            "lib/c.dart",
            "export 'package:gone/gone.dart';\nfinal c = 1;",
        ),
        ("lib/d.dart", "import 'c.dart';\n/*?A*/A? a;"),
        // Somebody else declares the name, or the import does not let it through.
        (
            "lib/e.dart",
            "import 'package:gone/gone.dart';\nclass A { static int s = 1; }\nfinal e = A.s, x = 1, y = x;",
        ),
        (
            "lib/f.dart",
            "import 'package:gone/gone.dart' show B;\nA? a;\nfinal f = A.s;",
        ),
        ("lib/g.dart", "import 'dart:gone';\nA? a;"),
        // Nobody outside sees a test.
        ("test/h.dart", "int /*t*/t = 1;"),
        (
            "test/i.dart",
            "import 'package:gone/gone.dart';\nfinal i = t;",
        ),
    ]);
}

#[test]
fn a_package_that_nobody_outside_can_need() {
    // Without a version it cannot be published either.
    for pubspec in ["name: a\nversion: 1.0.0\npublish_to: none", "name: a"] {
        check(&[
            ("pubspec.yaml", pubspec),
            ("lib/a.dart", "class /*A*/A { void /*run*/run() {} }"),
            (
                "lib/b.dart",
                "import 'package:gone/gone.dart';\nA? a;\nclass B extends Gone { void run() {} }",
            ),
        ]);
    }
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

// ---- members

fn check_file(text: &str) {
    check(&[("lib/a.dart", text)]);
}

#[test]
fn members_that_override_each_other() {
    // Up and down, but two that only override the same third one have nothing to do with each other.
    check(&[
        (
            "lib/a.dart",
            r"
abstract class Base {
  int get /*base*//*=one,two,far*/size;
  void f() { /*=base,one,two,far*/size; }
}
class One extends Base {
  int get /*one*//*=base,far*/size => 1;
  int g() => super./*=base*/size + this./*=base,one,far*/size;
}
class Far extends One {
  final int /*far*//*=base,one*/size = 2;
  int h() => super./*=base,one*/size;
}
class Two implements Base {
  int /*two*//*=base*/size = 3;
  void f() {}
}
class Other { int /*other*/size = 4; }
",
        ),
        (
            "lib/b.dart",
            r"
import 'a.dart';
void f(Base base, One one, Far far, Two two, Other other) {
  base./*=base,one,two,far*/size;
  one./*=base,one,far*/size;
  far./*=base,one,far*/size;
  two./*=base,two*/size = 1;
  other./*=other*/size;
  if (base case Base(/*=base,one,two,far*/size: 1)) {}
  if (base case Two(:final /*=base,two*/size)) { size; }
  final size = 1;
  size;
}
",
        ),
    ]);
}

/// A name in a pattern can take a member and declare or set a variable. Both have it among their uses.
#[test]
fn names_that_take_a_member_for_a_variable() {
    check_file(
        r"
class Cart { int /*total*/total = 1; int get /*count*/count => 1; Cart? /*next*/next; }
class Order { int /*other*/total = 2; }
int declared(Cart cart, Object any, List<Cart> all) {
  final Cart(:/*a*//*=total*/total, /*=count*/count: /*b*/size) = cart;
  /*=a*/total + /*=b*/size;
  if (any case Cart(:final /*c*//*=total*/total) when /*=c*/total > 0) return /*=c*/total;
  if (any case Cart(:var /*d*//*=next*/next?)) /*=d*/next = Cart();
  if (any case Cart(/*=next*/next: Cart(:final /*e*//*=total*/total)?)) return /*=e*/total;
  for (final Cart(:/*g*//*=total*/total) in all) print(/*=g*/total);
  for (final (/*i*/i, Cart(:/*h*//*=count*/count)) in [(1, cart)]) print(/*=i*/i + /*=h*/count);
  switch (any) {
    case Cart(:final /*k*//*=total*/total) || Order(:final /*k*//*=other*/total) when /*=k*/total > 0:
      return /*=k*/total;
  }
  return switch (any) {
    Cart(:final /*n*//*=total*/total, /*=next*/next: Cart(:var /*o*//*=count*/count)!) => /*=n*/total + /*=o*/count,
    Order(:int /*p*//*=other*/total) => /*=p*/total,
    (:int /*q*/total, count: int _) => /*=q*/total,
    _ => /*=a*/total,
  };
}
int set(Cart cart, List<Cart> all, {int? /*given*/count}) {
  int /*m*/total;
  Cart(:/*=total,m*/total, :/*=count,given*/count) = cart;
  [Cart(:/*=total,m*/total, /*=next*/next: Cart(:/*=count,given*/count)!)] = all;
  (:/*=m*/total, count: /*=given*/count) = (total: 1, count: 2);
  return /*=m*/total + /*=given*/count;
}
",
    );
}

/// Without the type nobody knows whose getter it is. The variable is known all the same, and a record has no getters.
#[test]
fn names_that_take_something_unknown() {
    check_file(
        r"
class Cart { int /*total*/total = 1; static int /*made*/made = 1; }
int f(Object any, {int? /*given*/total}) {
  if (any case Gone(:final /*a*//*?total*/total, :final /*b*/made)) return /*=a*/total + /*=b*/made;
  if (any case Gone(/*?total*/total: 1, made: 2)) return 1;
  Gone(:/*?total*//*=given*/total) = any;
  if (gone() case (:final /*c*/total, made: 1)) return /*=c*/total;
  (:/*=given*/total) = gone();
  return /*=given*/total;
}
",
    );
}

#[test]
fn halves_of_a_property() {
    check_file(
        r"
class A {
  int get /*x*//*=b*/x => 1;
  set /*x*//*=b*/x(int value) {}
  int y = 1;
}
class B extends A {
  set /*b*//*=x*/x(int value) { /*=x,b*/x = value; /*=x,b*/x; }
  int get y => /*=x,b*/x;
}
void f(A a, B b) { a./*=x,b*/x += 1; b./*=x,b*/x = 1; b./*=x,b*/x; b.y; }
",
    );
}

#[test]
fn members_of_mixins() {
    // `super` in a mixin is what the class with the mixin has above it.
    check_file(
        r"
class Base { void /*base*//*=loud,sub*/run() {} }
mixin Loud on Base {
  void /*loud*//*=base*/run() { super./*=base,loud,sub*/run(); }
}
class Sub extends Base { void /*sub*//*=base*/run() { super./*=base*/run(); } }
class Both extends Sub with Loud { void f() { /*=base,loud*/run(); super./*=base,loud*/run(); } }
void f(Both both, Sub sub) { both./*=base,loud*/run(); sub./*=base,sub*/run(); }
",
    );
}

#[test]
fn members_that_nothing_overrides() {
    check(&[
        (
            "lib/a.dart",
            r"
class A {
  static int /*stat*/stat = 1;
  static void /*make*/make() { /*=stat*/stat; /*=make*/make(); }
  int /*hid*/_x = 1;
  int f() => /*=hid*/_x;
}
class B extends A {
  static int /*other*/stat = 2;
  int g() => /*=other*/stat + A./*=stat*/stat + /*=hid*/_x;
}
",
        ),
        (
            "lib/b.dart",
            r"
import 'a.dart' as a;
import 'a.dart';
class C extends B { int /*own*/_x = 1; int h() => /*=own*/_x + a.A./*=stat*/stat; }
typedef Short = A;
void f(a.A one) { Short./*=stat*/stat; Short./*=make*/make; one.stat; one./*?own*/_x; A.gone; }
",
        ),
    ]);
}

#[test]
fn constructors_with_a_name() {
    check(&[
        (
            "lib/a.dart",
            r"
class A {
  A();
  A./*of*/of(int a);
  A.two() : this./*=of*/of(1);
  factory A./*make*/make() = B./*=b*/of;
}
class B extends A { B./*b*/of() : super./*=of*/of(1); }
class C { C.of(); }
extension type Id(int value) { Id./*id*/of() : this(1); }
",
        ),
        (
            "lib/b.dart",
            r"
import 'a.dart' as a;
import 'a.dart' show A, B, C, Id;
void f() {
  A./*=of*/of(1);
  new a.A./*=of*/of(1);
  const tear = A./*=of*/of;
  A./*=make*/make();
  B./*=b*/of();
  C.of();
  Id./*=id*/of();
  A one = ./*=of*/of(1);
}
",
        ),
    ]);
}

#[test]
fn constants_of_an_enum() {
    check_file(
        r"
enum Side {
  /*left*/left(1), /*right*/right(2);
  const Side(this./*=weight*/weight);
  final int /*weight*/weight;
  Side get /*other*/other => this == /*=left*/left ? /*=right*/right : Side./*=left*/left;
}
enum Hand { left, right }
int f(Side side) => switch (side) {
  Side./*=left*/left => side./*=weight*/weight,
  ./*=right*/right => side./*=other*/other./*=weight*/weight,
};
Hand hand = .left;
",
    );
}

#[test]
fn fields_that_a_constructor_sets() {
    // `this.x` is the field, `super.x` the parameter above, and a label is what stands behind it.
    check(&[
        (
            "lib/a.dart",
            r"
class A {
  A(this./*=x*/x, {this./*=y*/y, required this./*=z*/_z, int? /*w*/w}) : v = /*=w*/w;
  A.of(int x) : this(x, /*=y*/y: 1, /*=z*/z: 2, /*=w*/w: 3);
  final int /*x*/x;
  final int? /*y*/y;
  final int /*z*/_z;
  final int? v;
}
class B extends A {
  B(super./*=x*/x, {super./*=y*/y, required super./*=z*/z, super./*own*//*=w*/w}) : assert(/*=w,own*/w == 1);
}
",
        ),
        (
            "lib/b.dart",
            r"
import 'a.dart';
void f(A a, B b) {
  A(1, /*=y*/y: 2, /*=z*/z: 3, /*=w*/w: 4);
  B(1, /*=y*/y: 2, /*=z*/z: 3, /*=w,own*/w: 4);
  b./*=x*/x + a./*=y*/y!;
  a.w;
}
",
        ),
        // Only the label of `_z` stands here.
        (
            "lib/c.dart",
            "import 'a.dart';\nfinal c = B(1, /*=z*/z: 3);",
        ),
        ("lib/d.dart", "void g({int? z}) => g(z: 1);"),
    ]);
}

#[test]
fn a_constructor_knows_its_class() {
    // Whoever sets a field above says which one it is. Whoever reads it can get the one that overrides it.
    check_file(
        r"
class Widget {
  Widget({this./*=key*/key});
  Widget.none() : /*=key*/key = null;
  final int? /*key*//*=own*/key;
}
class Box extends Widget { Box({super./*=key*/key}); }
class Own extends Widget {
  Own({super./*=key*/key});
  int? get /*own*//*=key*/key => super./*=key*/key;
}
class Camera({var int? /*world*//*=three*/world});
class Three({super./*=world*/world}) extends Camera { int? get /*three*//*=world*/world => 1; }
void f(Widget widget, Own own, Camera camera) {
  Box(/*=key*/key: 1);
  Own(/*=key*/key: 1);
  widget./*=key,own*/key;
  own./*=key,own*/key;
  Camera(/*=world*/world: 1)./*=world,three*/world;
  if (camera case Camera(/*=world,three*/world: 1)) {}
}
",
    );
}

#[test]
fn primary_constructors() {
    check_file(
        r"
class A(final int /*x*/x, {var int /*y*/y = 1, int /*z*/z = 2}) {
  int get sum => /*=x*/x + /*=y*/y;
  this : assert(/*=z*/z > 0);
}
class B(super./*=x*/x) extends A;
void f(A a, B b) {
  A(1, /*=y*/y: 2, /*=z*/z: 3);
  a./*=x*/x + b./*=x*/x + b./*=y*/y;
}
",
    );
}

#[test]
fn parameters_with_a_label() {
    check(&[
        (
            "lib/a.dart",
            r"
class Up { void m({int? /*up*//*=down*/a}) { /*=up,down*/a; } }
class Down extends Up {
  void m({/*down*//*=up*/a, int? /*more*/b}) { /*=up,down*/a; super.m(/*=up*/a: /*=up,down*/a); }
}
void g(int /*first*/first, {int? /*g*/a}) { /*=first*/first; /*=g*/a; g(1, /*=g*/a: 1); }
",
        ),
        (
            "lib/b.dart",
            r"
import 'a.dart';
class Caller { void call({int? /*call*/a}) {} }
void f(Up up, Down down, Caller caller, void Function({int? a}) any) {
  up.m(/*=up,down*/a: 1);
  down.m(/*=up,down*/a: 1, /*=more*/b: 2);
  g(1, /*=g*/a: 2);
  caller(/*=call*/a: 1);
  any(a: 1);
}
",
        ),
    ]);
}

#[test]
fn members_of_extensions() {
    check(&[
        (
            "lib/a.dart",
            r"
class A { int own = 1; }
class B extends A {}
extension OnA on A { int get /*onA*/twice => 2; int get /*never*/own => 1; static int /*stat*/stat = 1; }
extension OnB on B { int get /*onB*/twice => OnA./*=stat*/stat; }
extension type Id(int /*value*/value) { int get /*next*/next => /*=value*/value + 1; }
",
        ),
        (
            "lib/b.dart",
            r"
import 'a.dart';
void f(A a, B b, Id id, dynamic any) {
  a./*=onA*/twice;
  b./*=onB*/twice;
  OnA(b)./*=onA*/twice;
  a.own;
  OnA(a)./*=never*/own;
  OnA./*=stat*/stat;
  id./*=next*/next + id./*=value*/value;
  // An extension is found by the type, so nothing is meant here.
  any.twice;
}
",
        ),
        // Nobody has it, so something is wrong here.
        (
            "lib/c.dart",
            "import 'a.dart' hide OnA;\nfinal c = A()./*?onB*/twice;",
        ),
    ]);
}

#[test]
fn members_with_the_name_of_something_else() {
    // A name without anything in front of it is looked for around it first, then above the class.
    check(&[
        (
            "lib/a.dart",
            r"
class A { int /*x*/x = 1; int /*y*/y = 1; int /*z*/z = 1; }
class B extends A {
  void f(int x) { x; this./*=x*/x; { int y = 1; y; } /*=y*/y; /*=z*/z; }
  void g() { final (:x, y: b) = (x: 1, y: 2); x; ({int? x}) => x; }
}
int x = 1;
void h(({int x, int y}) pair, Map<String, int> map) { x; pair.x; map['x']; #/*?x*/x; 'x'; }
",
        ),
        (
            "lib/b.dart",
            "import 'a.dart';\nint y = 1;\nclass C extends A { f() => y + x + /*=z*/z; }",
        ),
        (
            "lib/c.dart",
            "class D { int x = 1, y = 2, z = 3; f(D d) => d.x + x + d.y; }",
        ),
    ]);
}

// ---- members that nobody can decide

#[test]
fn members_of_values_without_a_type() {
    check(&[
        (
            "lib/a.dart",
            "class A { int /*x*/x = 1; static int /*s*/s = 1; A./*n*/n(); }",
        ),
        (
            "lib/b.dart",
            r"
import 'gone.dart';
import 'a.dart';
void f(dynamic any, untyped, Gone gone, A a) {
  any./*?x*/x;
  untyped./*?x*/x;
  gone./*?x*/x;
  a./*=x*/x./*?x*/x;
  // A value has neither static members nor constructors.
  any.s;
  any.n();
}
",
        ),
    ]);
}

#[test]
fn members_below_a_class_that_is_missing() {
    // What is not there can lie between any two classes of ours. What a package has cannot.
    check(&[
        ("lib/a.dart", "class A { void /*run*//*?b*/run() {} }"),
        (
            "lib/b.dart",
            r"
import 'gone.dart';
import 'a.dart';
class B extends Gone { void /*b*//*?run,c*/run() {} }
void f(B b) => b./*?run,c*//*=b*/run();
",
        ),
        (
            "lib/c.dart",
            r"
import 'package:gone/gone.dart';
class C extends Gone { void /*c*//*?b*/run() {} }
void f(C c) => c./*=c*//*?b*/run();
",
        ),
    ]);
}

#[test]
fn members_of_a_package() {
    // What a package calls on a value of its own class can end in ours, and only places in the project are listed.
    let config = r#"{"packages": [{"name": "far", "rootUri": "../../far"}]}"#;
    check(&[
        (".dart_tool/package_config.json", config),
        (
            "../far/lib/far.dart",
            "class Far { void run() {} }\nclass Near extends Far {}",
        ),
        (
            "lib/a.dart",
            r"
import 'package:far/far.dart';
class A extends Near { void /*a*/run() { super.run(); } }
class B extends Far { void /*b*/run() {} }
void f(A a, B b, Far far, Near near) {
  a./*=a*/run();
  b./*=b*/run();
  far./*=a,b*/run();
  near./*=a,b*/run();
}
",
        ),
    ]);
}

#[test]
fn an_example_with_another_copy_of_a_class() {
    let published = r#"{"packages": [{"name": "shape", "rootUri": "../../../shape-1.0"}]}"#;
    let here = r#"{"packages": [{"name": "shape", "rootUri": "../"}]}"#;
    let shape = "class A { int /*x*//*=b*//*?far*/x = 1; void /*m*/m({int? /*a*/a}) {} String /*text*//*?text*/toString() => ''; }";
    // There is only one SDK. What it declares belongs to members in both projects, and does not relate these.
    let used = "import 'package:shape/shape.dart';
class B extends A { int /*b*//*=x*/x = 2; }
class C { String /*c*//*?c*/toString() => ''; }
void f(A a, B b, C c, Object any) {
  a./*=x,b*//*?far*/x + b./*=x,b*/x;
  a./*=m*/m(/*=a*/a: 1);
  c./*=c*/toString(); any./*=text,c,other*/toString();
}";
    let far = "import 'package:shape/shape.dart';
class B extends A { int /*far*//*?x*/x = 2; }
class C { String /*other*//*?other*/toString() => ''; }
void f(A a, B b, C c, Object any) {
  a./*?x,b*//*=far*/x + b./*?x*//*=far*/x;
  a./*?m*/m(/*?a*/a: 1);
  c./*=other*/toString(); any./*=text,c,other*/toString();
}";
    check(&[
        ("shape/.dart_tool/package_config.json", here),
        ("shape/lib/shape.dart", shape),
        ("shape/test/a.dart", used),
        ("example/.dart_tool/package_config.json", published),
        ("example/lib/main.dart", far),
        (
            "../shape-1.0/lib/shape.dart",
            "class A { int x = 1; void m({int? a}) {} String toString() => ''; }",
        ),
    ]);
}

#[test]
fn the_second_sdk_of_flutter() {
    // `sky_engine` is a package with a copy of the SDK. What both declare is the same.
    let flutter = r#"{"packages": [{"name": "sky_engine", "rootUri": "../../../sky_engine"}]}"#;
    let list = r#"embedded_libs:
  "dart:core": "core/core.dart"
  "dart:async": "async/async.dart"
"#;
    let core = include_str!("../testing/sdk/core.dart");
    let later = include_str!("../testing/sdk/async.dart");
    check(&[
        (
            "app/.dart_tool/package_config.json",
            r#"{"packages": [{"name": "app", "rootUri": "../"}]}"#,
        ),
        (
            "app/test/a.dart",
            r"
abstract class Mock implements Stream<int> {
  Future<int> get /*first*/first;
  String /*text*//*?text*/toString() => '';
}
void f(Stream<int> stream, Object any) { stream./*=first*/first; any./*=text*/toString(); }
",
        ),
        ("view/.dart_tool/package_config.json", flutter),
        (
            "view/lib/b.dart",
            "void f(Stream<int> stream, Object any) { stream./*=first*/first; any./*=text*/toString(); }",
        ),
        ("../sky_engine/lib/_embedder.yaml", list),
        ("../sky_engine/lib/core/core.dart", core),
        ("../sky_engine/lib/async/async.dart", later),
    ]);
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

// ---- the ways from one file to another

#[test]
fn files_that_conditions_choose() {
    check(&[
        (
            "lib/store.dart",
            "export 'src/stub.dart'\n    if (dart.library.io) 'src/io.dart'\n    if (dart.library.js_interop) 'src/web.dart';",
        ),
        (
            "lib/src/stub.dart",
            "class /*stub*/Store { void /*stubClose*//*=ownClose*/close() {} }\n/*=stub*/Store /*stubOpen*/open() => throw '';",
        ),
        (
            "lib/src/io.dart",
            "class /*io*/Store { void /*ioClose*//*=ownClose*/close() {} int? /*ioPath*/path; }\n/*=io*/Store /*ioOpen*/open() => /*=io*/Store();",
        ),
        (
            "lib/src/web.dart",
            "class /*web*/Store { void /*webClose*//*=ownClose*/close() {} }\n/*=web*/Store /*webOpen*/open() => /*=web*/Store();",
        ),
        (
            "lib/main.dart",
            "import 'store.dart';\nfinal s = /*=stubOpen,ioOpen,webOpen*/open();\nvoid f(/*=stub,io,web*/Store t) { s./*=stubClose,ioClose,webClose,ownClose*/close(); t./*=stubClose,ioClose,webClose,ownClose*/close(); }",
        ),
        (
            "lib/direct.dart",
            "import 'src/stub.dart' if (dart.library.io) 'src/io.dart' as store;\nfinal s = store./*=stubOpen,ioOpen*/open();",
        ),
        (
            "lib/shown.dart",
            "export 'src/stub.dart' if (dart.library.io) 'src/io.dart' show /*=stub,io*/Store;\nimport 'src/stub.dart' if (dart.library.io == 'true') 'src/io.dart' hide /*=stubOpen,ioOpen*/open;",
        ),
        // What stands above it depends on the condition, and so does who else is meant.
        (
            "lib/below.dart",
            "import 'store.dart';\nclass /*own*/Own extends /*=stub,io,web*/Store { void /*ownClose*//*=stubClose,ioClose,webClose*/close() {} }",
        ),
        (
            "lib/io_only.dart",
            "import 'src/io.dart';\nvoid g(/*=io*/Store s) { s./*=ioClose,ownClose*/close(); s./*=ioPath*/path; }",
        ),
    ]);
}

#[test]
fn exports_with_show_and_hide() {
    check(&[
        (
            "lib/a.dart",
            "class /*A*/A {}\nclass /*B*/B {}\nint /*x*/x = 1;",
        ),
        ("lib/show.dart", "export 'a.dart' show /*=A*/A;"),
        ("lib/hide.dart", "export 'a.dart' hide /*=A*/A;"),
        (
            "lib/both.dart",
            "export 'show.dart';\nexport 'hide.dart' show /*=B*/B;",
        ),
        (
            "lib/two.dart",
            "export 'a.dart' show /*=A*/A, /*=B*/B hide /*=B*/B;",
        ),
        (
            "lib/m.dart",
            "import 'show.dart';\n/*=A*/A? a; B? b; final y = x;",
        ),
        (
            "lib/n.dart",
            "import 'hide.dart';\nA? a; /*=B*/B? b; final y = /*=x*/x;",
        ),
        (
            "lib/o.dart",
            "import 'both.dart';\n/*=A*/A? a; /*=B*/B? b; final y = x;",
        ),
        ("lib/p.dart", "import 'two.dart';\n/*=A*/A? a; B? b;"),
        (
            "lib/q.dart",
            "import 'both.dart' hide /*=A*/A;\nimport 'a.dart' as a show /*=A*/A;\nA? b; a./*=A*/A? c; a.B? d; /*=B*/B? e;",
        ),
    ]);
}

#[test]
fn names_that_belong_to_one_library() {
    check(&[
        (
            "lib/a.dart",
            "part 'b.dart';\nint /*x*/_x = 1;\nclass /*A*/A { int /*y*/_y = /*=x*/_x; }\nclass L { final int /*size*/_size; L({required this./*=size*/_size}); }",
        ),
        (
            "lib/b.dart",
            "part of 'a.dart';\nint b(/*=A*/A a) => /*=x*/_x + a./*=y*/_y;",
        ),
        // The library does not list it, so it sees nothing of it.
        (
            "lib/c.dart",
            "part of 'a.dart';\nint c(/*?A*/A a, L l) => _x + a._y + l._size;",
        ),
        (
            "lib/d.dart",
            "import 'a.dart';\nint d(/*=A*/A a, dynamic any) => _x + a._y + any._y;",
        ),
    ]);
}

#[test]
fn a_part_names_its_library() {
    check(&[
        (
            "lib/a.dart",
            "part 'b.dart'\nint one = 1;\nfinal a = /*?y*/_y;",
        ),
        ("lib/b.dart", "part of 'a.dart';\nint /*y*/_y = 1;"),
        // A line of this one is not understood either, but the part belongs to another.
        ("lib/c.dart", "import 'd.dart'\nint two = 2;\nfinal c = _y;"),
        ("lib/d.dart", "class D {}"),
    ]);
}

#[test]
fn files_with_parts() {
    check(&[
        (
            "lib/a.dart",
            "library shop.a;\nimport 'c.dart' as c;\npart 'src/p.dart';\npart 'src/q.dart';\nclass /*A*/A { int /*x*/_x = 1; }",
        ),
        (
            "lib/src/p.dart",
            "part of '../a.dart';\nimport '../d.dart';\npart 'r.dart';\nfinal p = /*=A*/A()./*=x*/_x + c./*=c*/one + /*=d*/two;",
        ),
        (
            "lib/src/q.dart",
            "part of shop.a;\nfinal q = /*=A*/A()./*=x*/_x + c./*=c*/one + two;",
        ),
        (
            "lib/src/r.dart",
            "part of 'p.dart';\nfinal r = /*=A*/A()./*=x*/_x + c./*=c*/one + /*=d*/two;",
        ),
        ("lib/c.dart", "int /*c*/one = 1;"),
        ("lib/d.dart", "int /*d*/two = 1;"),
        ("lib/e.dart", "import 'src/p.dart';\nA? a;"),
    ]);
}

#[test]
fn extension_types() {
    check(&[
        (
            "lib/a.dart",
            r"
extension type /*Id*/Id(int /*value*/value) implements int {
  /*=Id*/Id.zero() : this(0);
  /*=Id*/Id./*named*/named(this./*=value*/value);
  static /*=Id*/Id /*parse*/parse(String s) => /*=Id*/Id(int.parse(s));
  bool get /*isZero*/isZero => /*=value*/value == 0;
  int get next => this./*=value*/value + 1;
}
extension type /*Sub*/Sub(/*=Id*/Id id) implements /*=Id*/Id {
  bool get /*subEmpty*/isEmpty => /*=isZero*/isZero || id./*=isZero*/isZero;
}
extension type Other(int value) { bool get isZero => value == 0; }
",
        ),
        (
            "lib/b.dart",
            r"
import 'a.dart';
void f(/*=Id*/Id a, /*=Sub*/Sub b, Other c, dynamic d) {
  a./*=isZero*/isZero; a./*=value*/value; b./*=isZero*/isZero; b./*=subEmpty*/isEmpty; c.isZero; c.value;
  /*=Id*/Id./*=parse*/parse('1'); /*=Id*/Id./*=named*/named(2); d.isZero;
  (a as Other).isZero;
}
",
        ),
    ]);
}

#[test]
fn other_ways_to_a_class() {
    check(&[(
        "lib/a.dart",
        r"
class Cart { Cart./*named*/named(); static int /*tax*/tax = 0; static int /*call*/call() => 1; }
typedef Basket = Cart;
extension on Type { int get /*tag*/tag => 1; }
final all = [Basket./*=named*/named(), Basket./*=tax*/tax];
final type = Cart;
final tags = [(Cart)./*=tag*/tag, (Basket)./*=tag*/tag, type./*=tag*/tag, [Cart].first./*=tag*/tag];
",
    )]);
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
    assert_eq!(kinds, [UseKind::Import, UseKind::Import, UseKind::Type]);
}

#[test]
fn questions_without_an_answer() {
    let text = "class A { operator +(A a) => a; }\nextension on A {}\n// A\nclass B { B(); }";
    let files = [("lib/a.dart", text)];
    let sources = Sources::new(&files);
    let reason = |at: usize, name: &str| {
        let refusal: Refusal = sources.ask("lib/a.dart", at, name).expect_err("no answer");
        refusal.reason
    };
    assert_eq!(reason(19, "operator +"), Reason::Unsupported);
    assert_eq!(reason(34, "extension on A"), Reason::Unsupported);
    assert_eq!(reason(55, "A"), Reason::NoSymbol);
    assert_eq!(reason(67, "B"), Reason::Unsupported);
}

// ---- what the prototype had to learn

#[test]
fn mistakes_that_the_prototype_made() {
    check(&[
        (
            "lib/a_setter_below_a_getter.dart",
            r"
class Request { String get /*get*//*=set*/method => ''; }
class Mutable extends Request {
  set /*set*//*=get*/method(String v) {}
  void f() { print(/*=get,set*/method); }
}
void f(Mutable m) { m./*=get,set*/method = 'x'; print(m./*=get,set*/method); }
",
        ),
        (
            "lib/the_last_mixin_answers_for_super.dart",
            r"
class Component { void /*component*//*=retainer*/mount() {} }
mixin Paint on Component {}
mixin Retainer on Component { void /*retainer*//*=component*/mount() {} }
class Sprite extends Component with Retainer, Paint {
  void f() { super./*=component,retainer*/mount(); }
}
",
        ),
        (
            "lib/a_type_without_arguments_takes_the_bound.dart",
            r"
class World { void /*world*/add() {} }
class Other { void /*other*/add() {} }
class Game<W extends World> { late W world; }
void f(Game g) { g.world./*=world*/add(); Game().world./*=world*/add(); }
",
        ),
        (
            "lib/the_extension_of_the_narrower_type.dart",
            r"
extension Nums on Iterable<num> { num get /*nums*/sum => 0; }
extension Ints on Iterable<int> { int get /*ints*/sum => 0; }
extension Doubles on Iterable<double> { double get /*doubles*/sum => 0; }
void f(List<int> a, List<double> b, List<num> c) {
  a./*=ints*/sum + b./*=doubles*/sum + c./*=nums*/sum + a.map((x) => x + 1)./*=ints*/sum;
}
",
        ),
        (
            "lib/an_extension_behind_an_annotation.dart",
            r"
class Meta { const Meta(); }
const /*meta*/meta = Meta();

@/*=meta*/meta
extension $Tools$ on int { int /*run*/run$1() => 1; }
void f(int x) { x./*=run*/run$1(); }
",
        ),
        (
            "lib/primary_constructors.dart",
            r"
class Effect(final double /*effect*/duration) {
  this : assert(/*=effect*/duration > 0);
  void f() => print(/*=effect*/duration);
}
class Curved(super./*=effect*/duration) extends Effect;
class Plain({double? /*plain*/duration}) { this { print(/*=plain*/duration); } }
",
        ),
        (
            "lib/what_a_cast_and_an_end_say.dart",
            r"
class Shape {}
class Polygon extends Shape { int get /*polygon*/sides => 3; }
class Star extends Shape { int get /*star*/sides => 5; }
Never fail() => throw 'x';
void f(Shape a, Shape b, Shape c) {
  print((a as Polygon).hashCode);
  print(a./*=polygon*/sides);
  if (b is! Polygon) { fail(); }
  print(b./*=polygon*/sides);
  if (c is Star) print(c./*=star*/sides);
}
",
        ),
        (
            "lib/private_fields_with_a_label.dart",
            r"
class Box {
  final int /*box*/_size;
  Box({required this./*=box*/_size});
  int get area => /*=box*/_size * /*=box*/_size;
}
class Crate { final int /*crate*/_size = 1; int get area => /*=crate*/_size; }
Box one = Box(/*=box*/size: 1);
",
        ),
    ]);
}

// ---- every form of a name

/// `uses.txt` has a line for each declaration of these files. `code-tool-dart.yml` compares the same answers with those of
/// the analyzer, so a new line is right when that finds no difference.
#[test]
fn every_form_of_a_name() {
    let files = [
        (
            "pubspec.yaml",
            include_str!("../../compare/traps/pubspec.yaml"),
        ),
        (
            "lib/app.dart",
            include_str!("../../compare/traps/lib/app.dart"),
        ),
        (
            "lib/traps.dart",
            include_str!("../../compare/traps/lib/traps.dart"),
        ),
        (
            "lib/src/shapes.dart",
            include_str!("../../compare/traps/lib/src/shapes.dart"),
        ),
        (
            "lib/src/shapes_part.dart",
            include_str!("../../compare/traps/lib/src/shapes_part.dart"),
        ),
        (
            "lib/src/tools.dart",
            include_str!("../../compare/traps/lib/src/tools.dart"),
        ),
    ];
    let sources = Sources::new(&files);
    let mut found = String::new();
    for (path, text) in &files[1..] {
        let arena = Arena::default();
        let tree = parser::file(&arena, 0, text, Need::All);
        for name in tree.hits.iter().filter(|name| declared_by(name).is_some()) {
            let answer = sources.ask(path, name.start as usize, name.word());
            if matches!(&answer, Err(refusal) if refusal.reason == Reason::Unsupported) {
                continue;
            }
            let (uses, open) = parts(answer);
            let at = sources.place(path, name.start as usize);
            write!(found, "{at} {}:", name.word()).expect("a text");
            let mut places: BTreeMap<String, Vec<String>> = BTreeMap::new();
            for one in uses {
                let places = places.entry(one.place.path.to_string()).or_default();
                places.push(one.place.at.to_string());
            }
            for (path, places) in places {
                write!(found, " {path} {}", places.join(" ")).expect("a text");
            }
            for one in open {
                let at = one.at.expect("a place");
                write!(found, " open {} {at}", one.path).expect("a text");
            }
            found.push('\n');
        }
    }
    let expected = include_str!("../../compare/traps/uses.txt");
    assert!(found.lines().eq(expected.lines()), "found:\n{found}");
}

#[test]
fn directives_behind_a_declaration() {
    // The analyzer reports them, and they count all the same.
    check(&[
        (".gitignore", "*.g.dart\n"),
        ("lib/a.dart", "class /*A*/A {}"),
        ("lib/b.dart", "int one = 1;\nexport 'a.dart';"),
        (
            "lib/c.dart",
            "import 'b.dart';\nint two = 2;\npart 'c.g.dart';\nfinal c = /*=A*/A();",
        ),
        ("lib/c.g.dart", "part of 'c.dart';\nfinal g = /*=A*/A();"),
        ("lib/d.dart", "int three = 3;\npart 'e.dart';"),
        ("lib/e.dart", "part of 'd.dart';\nclass /*E*/E {}"),
        (
            "lib/f.dart",
            "class F {}\nimport 'd.dart';\nfinal f = /*=E*/E();",
        ),
        // Only a text, as in the tests of a generator.
        (
            "lib/g.dart",
            "const code = \"\"\"\nimport 'a.dart';\n\"\"\";\nfinal a = A();",
        ),
    ]);
}

#[test]
fn lines_that_bring_names_and_are_not_understood() {
    // The analyzer does without a semicolon. The other lines give it no address.
    let lines = [
        "export 'b.dart'",
        "export 'b.dart;",
        "export b.dart;",
        "export 'c.dart'\nexport 'b.dart';",
        "class A {\nexport 'b.dart';",
    ];
    for line in lines {
        check(&[
            ("lib/a.dart", line),
            ("lib/b.dart", "class /*Y*/Y {}"),
            ("lib/c.dart", "class C {}"),
            ("lib/d.dart", "export 'a.dart';"),
            ("lib/e.dart", "import 'd.dart';\nfinal e = /*?Y*/Y();"),
            // Nothing leads from here to the line.
            ("lib/f.dart", "import 'c.dart';\nfinal f = Y();"),
            // What is found is certain.
            (
                "lib/g.dart",
                "import 'a.dart';\nimport 'b.dart';\nfinal g = /*=Y*/Y();",
            ),
        ]);
        let line = line.replace("export", "import");
        let import = format!("{line}\nint one = 1;\nfinal h = /*?Y*/Y();");
        if !line.starts_with("class") {
            check(&[("lib/b.dart", "class /*Y*/Y {}"), ("lib/h.dart", &import)]);
        }
    }
}

#[test]
fn parts_in_lines_that_are_not_understood() {
    // How a file lists a part, whether that can be understood, and how the part answers.
    let lists = [
        ("part 'b.dart';", true),
        ("part\n'b.dart';", true),
        ("import 'c.dart' shw A;\npart 'b.dart';", true),
        ("final broken = ;\npart 'b.dart';", true),
        ("class A {}\npart 'b.dart';", true),
        ("part 'b.dart'", false),
        ("part 'b.dart;", false),
        ("part b.dart;", false),
        ("import 'c.dart'\npart 'b.dart';", false),
        (
            "<<<<<<< HEAD\npart 'b.dart';\n=======\npart 'b.dart';",
            false,
        ),
    ];
    let says = [
        "part of 'a.dart';",
        "part of shop;",
        "part of 'a.dart'",
        "part of shop",
        "part of 'a.dart;",
        "part of;",
        "import 'c.dart'\npart of 'a.dart';",
    ];
    let all = |(uses, open): (Vec<Use>, Vec<Open>)| {
        let uses = uses.iter().map(|one| one.place.to_string());
        let open = open.iter().map(|one| match one.at {
            Some(at) => format!("{}:{at}", one.path),
            None => one.path.to_string(),
        });
        (uses.collect::<Vec<_>>(), open.collect::<Vec<_>>())
    };
    for (list, is_listed) in lists {
        for part in says {
            let whole = format!("library shop;\n{list}\nint one = 1;\nint _x = 1;\nfinal a = _y;");
            let text = format!("{part}\nint two = 2;\nint _y = 1;\nfinal b = _x;");
            let files = [
                ("lib/a.dart", whole.as_str()),
                ("lib/b.dart", text.as_str()),
                ("lib/c.dart", "final c = [_x, _y];"),
            ];
            let sources = Sources::new(&files);
            let end = |text: &str| text.matches('\n').count() + 1;
            let in_part = vec![format!("lib/b.dart:{}:11", end(&text))];
            let in_whole = vec![format!("lib/a.dart:{}:11", end(&whole))];
            let ask = |path, text: &str, name| {
                let at = text.find(name).expect("the declaration");
                all(sources.references(path, at))
            };
            let case = format!("{list} and {part}");
            let expected = |place| match is_listed {
                true => (place, vec![]),
                false => (vec![], place),
            };
            let (used, back) = (expected(in_part), expected(in_whole));
            assert_eq!(ask("lib/a.dart", &whole, "_x"), used, "_x, {case}");
            assert_eq!(ask("lib/b.dart", &text, "_y"), back, "_y, {case}");
        }
    }
}

// ---- who can have a use at all

#[test]
fn another_declaration_with_the_same_name() {
    // What a missing part can use is what its library sees, and here that is another class.
    check(&[
        ("lib/a.dart", "class /*A*/A {}"),
        ("lib/other.dart", "class A {}"),
        ("lib/b.dart", "import 'other.dart';\npart 'b.g.dart';"),
        (
            "lib/c.dart",
            "import 'other.dart';\nimport 'a.dart' as a;\n/*?A*/part 'c.g.dart';",
        ),
    ]);
}

#[test]
fn an_extension_that_a_file_does_not_see() {
    check(&[
        (
            "lib/a.dart",
            r"
extension OnInt on int { int get /*twice*/twice => 2; }
extension on int { int get /*half*/half => 1; int f() => /*=half*/half; }
extension _Own on int { int get /*own*/own => 1; int g() => /*=own*/own; }
",
        ),
        // The type can be anything, so only the extension counts.
        (
            "lib/b.dart",
            "import 'package:gone/gone.dart';\nimport 'a.dart';\nfinal b = gone./*?twice*/twice + gone.half + gone.own;",
        ),
        (
            "lib/c.dart",
            "import 'package:gone/gone.dart';\nimport 'a.dart' hide OnInt;\nfinal c = gone.twice + gone.half;",
        ),
        (
            "lib/d.dart",
            "import 'package:gone/gone.dart';\nfinal d = gone.twice + gone.half;\npart 'd.g.dart';",
        ),
        // It can export everything of ours, but nobody can export what has no name.
        (
            "lib/e.dart",
            "import 'gone.dart';\nfinal e = gone./*?twice*/twice + gone.half;",
        ),
        (
            "lib/f.dart",
            "import 'a.dart' hide OnInt;\npart 'f.g.dart';",
        ),
        ("lib/g.dart", "import 'a.dart';\n/*?twice*/part 'g.g.dart';"),
    ]);
}

#[test]
fn values_from_a_name_that_nobody_declares() {
    // The text is wrong there, and such a value has no type. An extension is found by the type.
    check(&[
        (
            "lib/a.dart",
            "class A { int /*x*/x = 1; }\nextension OnA on A { int get /*twice*/twice => 2; }\nextension type Id(int id) { int get /*next*/next => 1; }",
        ),
        (
            "lib/b.dart",
            r"
import 'a.dart';
final b = nobody((it) => it./*?x*/x + it.twice + it.next);
final c = nobody.f()./*?x*/x + nobody.twice + (nobody as Nothing).next;
",
        ),
        // Here it can be declared.
        (
            "lib/c.dart",
            "import 'a.dart';\nimport 'gone.dart';\nfinal c = somebody((it) => it./*?x*/x + it./*?twice*/twice + it./*?next*/next);",
        ),
    ]);
}

#[test]
fn a_symbol_that_names_a_parameter() {
    check(&[
        (
            "lib/a.dart",
            "class A { int /*x*/x = 1; }\nvoid f({int? /*p*/p}) {}",
        ),
        (
            "lib/b.dart",
            r"
import 'a.dart';
final a = Invocation.method(#call, [#/*?x*/x], {#x: #/*?x*/x, #/*?p*/p: 2});
final b = Invocation.genericMethod(#call, [], [], {#x: 1, #/*?p*/p: 2});
final c = Invocation.getter(#/*?x*/x), d = {#/*?x*/x: 1};
",
        ),
    ]);
}

// ---- packages of one project

/// A `pubspec.yaml` of a package that nobody else can have.
fn own(name: &str, needs: &[&str]) -> &'static str {
    let needs: String = needs.iter().map(|one| format!("  {one}: any\n")).collect();
    format!("name: {name}\npublish_to: none\ndependencies:\n{needs}").leak()
}

#[test]
fn packages_that_no_program_has_together() {
    let [a, b, c, d] = [
        ("a", vec![]),
        ("b", vec![]),
        ("c", vec!["d"]),
        ("d", vec!["a"]),
    ]
    .map(|(name, needs)| own(name, &needs));
    let use_ = "void f(dynamic any) { any.x; }";
    let open = "void f(dynamic any) { any./*?x*/x; }";
    check(&[
        ("a/pubspec.yaml", a),
        ("a/lib/a.dart", "class A { int /*x*/x = 1; }"),
        ("a/test/t.dart", open),
        ("b/pubspec.yaml", b),
        ("b/lib/b.dart", use_),
        // It needs the package through another one.
        ("c/pubspec.yaml", c),
        ("c/lib/c.dart", open),
        ("d/pubspec.yaml", d),
        ("d/test/d.dart", open),
        // It lies in no package, and leads to none.
        ("tool/e.dart", use_),
    ]);
}

#[test]
fn a_package_that_brings_two_others_together() {
    let [a, b, app] = [("a", vec![]), ("b", vec![]), ("app", vec!["a", "b"])]
        .map(|(name, needs)| own(name, &needs));
    check(&[
        ("a/pubspec.yaml", a),
        ("a/lib/a.dart", "class A { int /*x*/x = 1; }"),
        ("a/test/t.dart", "class T { int /*t*/x = 1; }"),
        ("b/pubspec.yaml", b),
        ("b/lib/b.dart", "void f(dynamic any) { any./*?x*/x; }"),
        // Nobody else can import a test.
        ("b/test/b.dart", "void f(dynamic any) { any.x; }"),
        ("app/pubspec.yaml", app),
        ("app/bin/app.dart", "void f(dynamic any) { any./*?x*/x; }"),
    ]);
}

#[test]
fn packages_that_others_can_have() {
    let both = "void f(dynamic any) { any./*?x*/x; }";
    check(&[
        ("a/pubspec.yaml", "name: a\nversion: 1.0.0"),
        ("a/lib/a.dart", "class A { int /*x*/x = 1; }"),
        (
            "a/bin/a.dart",
            "class M { int /*m*/x = 1; void f(dynamic any) { any./*?x,m*/x; } }",
        ),
        ("b/pubspec.yaml", "name: b\nversion: 1.0.0"),
        ("b/lib/b.dart", both),
        ("b/test/b.dart", "void f(dynamic any) { any.x; }"),
        (
            "c/pubspec.yaml",
            "name: c\nversion: 1.0.0\npublish_to: none",
        ),
        ("c/lib/c.dart", "void f(dynamic any) { any.x; }"),
        // One without a version is only for this project.
        ("d/pubspec.yaml", "name: d"),
        ("d/lib/d.dart", "void f(dynamic any) { any.x; }"),
    ]);
}

#[test]
fn ways_that_no_pubspec_names() {
    let [a, b, c, d] = ["a", "b", "c", "d"].map(|name| own(name, &[]));
    check(&[
        ("a/pubspec.yaml", a),
        ("a/lib/a.dart", "class A { int /*x*/x = 1; }"),
        ("a/test/a.dart", "class T { int /*t*/x = 1; }"),
        ("b/pubspec.yaml", b),
        ("b/lib/b.dart", "import '../../a/lib/a.dart';"),
        ("b/lib/c.dart", "void f(dynamic any) { any./*?x*/x; }"),
        ("c/pubspec.yaml", c),
        (
            "c/lib/c.dart",
            "import 'package:a/a.dart';\nvoid f(dynamic any) { any./*?x*/x; }",
        ),
        ("d/pubspec.yaml", d),
        (
            "d/lib/d.dart",
            "import '../../a/test/a.dart';\nvoid f(dynamic any) { any./*?x,t*/x; }",
        ),
    ]);
}

/// The other one lies in the folder of the first.
#[test]
fn a_way_to_a_package_inside() {
    let [a, b] = ["a", "b"].map(|name| own(name, &[]));
    check(&[
        ("a/pubspec.yaml", a),
        ("a/lib/a.dart", "import '../b/lib/b.dart';"),
        ("a/lib/c.dart", "void f(dynamic any) { any./*?x*/x; }"),
        ("a/b/pubspec.yaml", b),
        ("a/b/lib/b.dart", "class B { int /*x*/x = 1; }"),
    ]);
}

#[test]
fn packages_from_outside_that_bring_ours() {
    let config = r#"{"packages": [
        {"name": "a", "rootUri": "../a"}, {"name": "b", "rootUri": "../b"}, {"name": "c", "rootUri": "../c"},
        {"name": "d", "rootUri": "../d"}, {"name": "g", "rootUri": "../g"}, {"name": "far", "rootUri": "../../far"},
        {"name": "mid", "rootUri": "../../mid"}, {"name": "plain", "rootUri": "../../plain"},
        {"name": "h", "rootUri": "../../h-1.0"}]}"#;
    let graph = r#"{"packages": [
        {"name": "far", "dependencies": ["mid"]}, {"name": "mid", "dependencies": ["a", "h"]},
        {"name": "plain"}, {"name": "h"}]}"#;
    let [a, b, c, d, g, h] = [
        ("a", vec![]),
        ("b", vec!["far"]),
        ("c", vec!["plain"]),
        ("d", vec!["gone"]),
        ("g", vec![]),
        ("h", vec![]),
    ]
    .map(|(name, needs)| own(name, &needs));
    check(&[
        (".dart_tool/package_config.json", config),
        (".dart_tool/package_graph.json", graph),
        ("a/pubspec.yaml", a),
        ("a/lib/a.dart", "class A { int /*x*/x = 1; }"),
        ("a/test/a.dart", "class T { int /*t*/x = 1; }"),
        ("e/pubspec.yaml", "name: e\nversion: 1.0.0"),
        ("e/lib/e.dart", "class E { int /*e*/x = 1; }"),
        // What the others have is a copy of it from somewhere else.
        ("h/pubspec.yaml", h),
        ("h/lib/h.dart", "class H { int /*h*/x = 1; }"),
        ("b/pubspec.yaml", b),
        ("b/lib/b.dart", "void f(dynamic any) { any./*?x*/x; }"),
        ("c/pubspec.yaml", c),
        ("c/lib/c.dart", "void f(dynamic any) { any.x; }"),
        // Nobody has installed what it needs. That cannot need a package that says that it is for nobody.
        ("d/pubspec.yaml", d),
        ("d/lib/d.dart", "void f(dynamic any) { any./*?e*/x; }"),
        // Its `pubspec.yaml` does not say that it needs one from outside.
        ("g/pubspec.yaml", g),
        (
            "g/lib/g.dart",
            "import 'package:far/far.dart';\nvoid f(dynamic any) { any./*?x*/x; }",
        ),
        ("../far/lib/far.dart", ""),
        ("../mid/lib/mid.dart", ""),
        ("../plain/lib/plain.dart", ""),
        ("../h-1.0/lib/h.dart", ""),
    ]);
}

#[test]
fn packages_from_outside_that_nobody_has_installed() {
    let [a, c] = ["a", "c"].map(|name| own(name, &[]));
    let a = [
        ("a/pubspec.yaml", a),
        ("a/lib/a.dart", "class A { int /*x*/x = 1; }"),
    ];
    let open = ("c/lib/c.dart", "void f(dynamic any) { any./*?x*/x; }");
    // One that does not come from a server can need everything that lies near it.
    for way in ["path: ../../near", "git: https://host.org/near"] {
        let pubspec = format!("name: c\npublish_to: none\ndependencies:\n  near:\n    {way}\n");
        check(&[a[0], a[1], ("c/pubspec.yaml", pubspec.as_str()), open]);
    }
    // Nobody says where those of a file come from that lies in no package.
    let tool = ("tool/t.dart", "import 'package:far/far.dart';");
    check(&[a[0], a[1], ("c/pubspec.yaml", c), open, tool]);
    // And nobody knows what a file needs that does not lie in the project.
    let tool = ("tool/t.dart", "import '../../else/e.dart';");
    let other = ("../else/e.dart", "");
    check(&[a[0], a[1], ("c/pubspec.yaml", c), open, tool, other]);
}

#[test]
fn packages_that_stand_in_for_others() {
    let [a, c] = ["a", "c"].map(|name| own(name, &[]));
    let instead = "dependency_overrides:\n  a:\n    path: ../a\n";
    let both = format!("{c}{instead}");
    for (pubspec, more) in [(both.as_str(), ""), (c, instead)] {
        check(&[
            ("a/pubspec.yaml", a),
            ("a/lib/a.dart", "class A { int /*x*/x = 1; }"),
            ("c/pubspec.yaml", pubspec),
            ("c/pubspec_overrides.yaml", more),
            ("c/lib/c.dart", "void f(dynamic any) { any./*?x*/x; }"),
        ]);
    }
}

#[cfg(unix)]
#[test]
fn a_link_to_another_package() {
    let [a, c] = ["a", "c"].map(|name| own(name, &[]));
    let files = [
        ("a/pubspec.yaml", a),
        ("a/lib/a.dart", "class A { int /*x*/x = 1; }"),
        ("c/pubspec.yaml", c),
        (
            "c/lib/c.dart",
            "import 'more/a.dart';\nvoid f(dynamic any) { any./*?x*/x; }",
        ),
    ];
    let sources = Sources::new(&files);
    let [from, to] = ["app/a/lib", "app/c/lib/more"].map(|path| sources.absolute(path));
    std::os::unix::fs::symlink(from, to).unwrap();
    sources.check_references();
}

#[test]
fn a_folder_of_a_larger_repository() {
    // What lies beside it can bring the two together.
    let [a, b] = ["a", "b"].map(|name| own(name, &[]));
    check(&[
        ("../.git/HEAD", "ref: refs/heads/main\n"),
        ("a/pubspec.yaml", a),
        ("a/lib/a.dart", "class A { int /*x*/x = 1; }"),
        ("b/pubspec.yaml", b),
        ("b/lib/b.dart", "void f(dynamic any) { any./*?x*/x; }"),
        ("b/test/b.dart", "void f(dynamic any) { any.x; }"),
    ]);
}

#[test]
fn a_value_that_a_test_makes_narrower() {
    // Nobody here follows what the test makes of it. But a name on a value with a type means what the file sees.
    let [a, b, c] = [("a", vec![]), ("b", vec![]), ("c", vec!["a", "b"])]
        .map(|(name, needs)| own(name, &needs));
    check(&[
        ("a/pubspec.yaml", a),
        ("a/lib/a.dart", "class A { int /*x*/x = 1; }"),
        ("b/pubspec.yaml", b),
        (
            "b/lib/b.dart",
            "class B {}\nvoid f(B b, dynamic any) { if (b is! B || any is! B) { b.x; any./*?x*/x; } }",
        ),
        ("c/pubspec.yaml", c),
        (
            "c/lib/c.dart",
            "import 'package:a/a.dart';\nclass C {}\nvoid f(C c) { if (c is! C || c is A) { c./*?x*/x; } }",
        ),
    ]);
}

#[test]
fn a_test_that_makes_this_narrower() {
    let newer = "
class Shape {
  Shape get next => this;
  int get /*area*//*=own*/area => 0;
  void a() { if (this is Circle) { /*=x*/x; this./*=x*/x; /*=area,own*/area; next./*=area,own*/area; } }
  void b() { if (this is! Circle) return; /*=x*/x++; }
  int c() => switch (this) { Circle _ => /*=x*/x, _ => 0 };
  // Nobody here follows what this makes of it.
  void d() { while (this is! Circle) { return; } /*?x*/x; }
  void e() { x; }
}
class Circle extends Shape { int /*x*/x = 1; int get /*own*//*=area*/area => 1; }";
    // `this` keeps its type there.
    let older = "import 'package:a/a.dart';
mixin M on Shape { void f() { if (this is Circle) { x; this./*?x*/x; /*=area,own*/area; } } }";
    let config = r#"{"packages": [
        {"name": "a", "rootUri": "../", "languageVersion": "3.15"},
        {"name": "b", "rootUri": "../b", "languageVersion": "3.14"}]}"#;
    check(&[
        (".dart_tool/package_config.json", config),
        ("lib/a.dart", newer),
        ("b/test/b.dart", older),
    ]);
}
