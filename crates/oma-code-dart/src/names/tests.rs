use super::*;
use crate::testing::Sources;

/// Every marked name, with all that packages declare.
fn check(files: &[(&str, &str)]) {
    Sources::new(files).check(|types, name| {
        let found = by_scope(&mut types.project, name, Whose::Anybody);
        Some(found.and_then(Result::ok).unwrap_or_default().to_vec())
    });
}

/// The same without reading a package.
fn check_ours(files: &[(&str, &str)]) {
    Sources::new(files).check(|types, name| {
        let found = by_scope(&mut types.project, name, Whose::Ours);
        Some(found.and_then(Result::ok).unwrap_or_default().to_vec())
    });
}

fn check_file(text: &str) {
    check(&[("lib/a.dart", text)]);
}

#[test]
fn variables_of_a_function() {
    check_file(
        r"
final /*top*/x = 0;
void f(int /*p*/a, [int b = /*=top*/x, int c = /*=*/unknown]) {
  /*=p*/a;
  { /*=inner*/a; int /*inner*/a = 1; /*=inner*/a; }
  final g = (int /*c*/a) => /*=c*/a + /*=top*/x;
  for (var /*i*/i = 0, n = /*=i*/i; /*=i*/i < n; /*=i*/i++) { /*=i*/i; }
  for (final /*e*/a in [/*=p*/a]) { /*=e*/a; }
  for (final (/*l*/l, /*r*/r) in [(1, 2)]) { /*=l*/l; /*=r*/r; }
  try { /*=p*/a; } on Object catch (/*err*/a, /*st*/s) { /*=err*/a; /*=st*/s; } finally { /*=p*/a; }
  int /*local*/h(int /*z*/a) => /*=local*/h(/*=z*/a);
  label: /*=local*/h(1);
  other: final /*far*/far = 1;
  /*=far*/far;
}
",
    );
}

#[test]
fn variables_of_patterns() {
    check_file(
        r"
void f(Object /*p*/a, List<int> /*k*/k) {
  if (/*=p*/a case int /*v*/a when /*=v*/a > 0) { /*=v*/a; } else { /*=p*/a; }
  switch (/*=p*/a) {
    case int /*w*/a when /*=w*/a > 0: /*=w*/a;
    case 1: /*=d*/a; int /*d*/a = 2;
    case (int /*one*/a, _) || (_, int /*two*/a): /*=one,two*/a;
    case > 2 && < /*=p*/a: break;
    default: /*=p*/a;
  }
  final s = switch (/*=p*/a) { int(isEven: final /*q*/a) when /*=q*/a => /*=q*/a, _ => /*=p*/a };
  final l = [for (final /*x*/a in /*=k*/k) /*=x*/a, if (a case final /*m*/a?) /*=m*/a else /*=p*/a];
  final (/*o*/o, second: /*u*/u) = (1, second: 2);
  (/*=o*/o, second: /*=u*/u) = (/*=u*/u, second: /*=o*/o);
  final [_, /*first*/first, ...] = /*=k*/k;
  /*=first*/first;
  /*=*/_;
}
",
    );
}

#[test]
fn members_and_type_parameters() {
    check_file(
        r"
const /*tag*/tag = 0;
class /*base*/Base<X> {}
mixin /*plus*/Plus {}
@/*=tag*/tag
class /*A*/A</*T*/T extends Comparable</*=T*/T>> extends /*=base*/Base</*=T*/T> with /*=plus*/Plus {
  static const /*own*/tag = 1;
  @/*=own*/tag
  final /*=T*/T /*value*/value;
  int /*Plus*/Plus = 0;
  final other;
  /*=A*/A(this./*param*/value) : other = /*=param*/value { /*=value*/value; }
  /*=A*/A.named(/*=T*/T /*plain*/value) : this(/*=plain*/value);
  int get /*get*/size => /*=get,set*/size;
  set /*set*/size(int /*v*/v) => /*=v*/v;
  /*=U*/U /*method*/method</*U*/U>(/*=U*/U /*u*/value, [int x = /*=own*/tag]) => /*=u*/value;
  void call() { /*=method*/method; /*=Plus*/Plus; /*=*/toString; }
}
/*=S*/S swap</*S*/S>(/*=S*/S Function</*Q*/Q>(/*=Q*/Q) f) => throw 0;
typedef /*Pair*/Pair</*L*/L> = (/*=L*/L, /*=L*/L);
/*=Pair*/Pair<int>? pair;
",
    );
}

#[test]
fn primary_constructors() {
    check_file(
        r"
class Point(var int /*x*/x, int /*hint*/hint) {
  final /*twice*/twice = /*=hint*/hint * 2;
  int sum = /*=x*/x + /*=hint*/hint;
  late int far = /*=x*/x + /*=*/hint;
  static int none = /*=*/hint;
  this : assert(/*=hint*/hint > 0) { /*=hint*/hint; /*=x*/x; }
  int get m => /*=x*/x + /*=*/hint;
}
class Named extends Point {
  Named(super.x, int /*h*/h) : super(/*=h*/h) { /*=*/x; }
}
extension type Id(int /*id*/id) {
  int get next => /*=id*/id + 1;
}
",
    );
}

#[test]
fn the_values_of_an_enum() {
    check_file(
        r"
const /*outer*/values = 0;
enum Color {
  /*red*/red(1), blue(2);
  const Color(this.n);
  final int n;
  static final first = /*=*/values.first;
  static final one = /*=red*/red;
}
final all = /*=outer*/values;
",
    );
}

#[test]
fn names_that_no_scope_knows() {
    check_file(
        r"
int name = 0;
class C { C(); C.name(); int get other => 0; }
void f(C c, {int /*param*/name = 0}) {
  c./*=*/name;
  f(c, /*=*/name: /*=param*/name);
  C./*=*/name();
  new C./*=*/name();
  (/*=*/name: 1);
  #/*=*/name;
  final C(/*=*/other: x) = c;
  /*=*/name: while (true) { break /*=*/name; }
}
",
    );
}

#[test]
fn imports_and_exports() {
    check(&[
        (
            "lib/a.dart",
            r"
import 'src/all.dart' hide Hidden;
import 'src/all.dart' as /*p*/p show /*=one*/One, Private;
import 'src/b%20c.dart';
/*=one*/One one = /*=one*/One();
/*=*/Hidden? hidden;
/*=p*/p./*=one*/One? other;
/*=p*/p./*=*/Two? two;
/*=two*/Two? three;
/*=space*/Space? space;
final f = /*=*/_private;
g(q) => q./*=*/One;
",
        ),
        (
            "lib/src/all.dart",
            "export 'one.dart' show One, Hidden, Loop;\nexport 'two.dart' hide Nothing, One;",
        ),
        (
            "lib/src/one.dart",
            "export 'all.dart';\nclass /*one*/One {}\nclass Hidden {}\nint _private = 0;",
        ),
        (
            "lib/src/two.dart",
            "export 'one.dart';\nclass /*two*/Two {}\nclass One {}\nclass Nothing {}",
        ),
        ("lib/src/b c.dart", "class /*space*/Space {}"),
    ]);
}

#[test]
fn parts_belong_to_their_library() {
    check(&[
        (
            "lib/main.dart",
            "library my.main;\nimport 'x.dart';\npart 'src/new.dart';\npart 'src/old.dart';\npart 'src/gone.g.dart';\n\
             int /*secret*/_secret = /*=deep*/_deep;\n/*=x*/X? x;",
        ),
        (
            "lib/src/new.dart",
            "part of '../main.dart';\nimport '../y.dart';\npart 'deep.dart';\n/*=x*/X? a;\n/*=y*/Y? b;\nfinal c = /*=secret*/_secret;",
        ),
        (
            "lib/src/old.dart",
            "part of my.main;\n/*=x*/X? d;\n/*=*/Y? e;\nfinal f = /*=secret*/_secret;",
        ),
        (
            "lib/src/deep.dart",
            "part of 'new.dart';\nint /*deep*/_deep = 0;\n/*=x*/X? g;\n/*=y*/Y? h;",
        ),
        (
            "lib/src/lonely.dart",
            "part of '../main.dart';\nint /*own*/_own = 0;\nfinal i = /*=secret*/_secret + /*=own*/_own;",
        ),
        ("lib/x.dart", "class /*x*/X {}"),
        ("lib/y.dart", "class /*y*/Y {}"),
    ]);
}

#[test]
fn packages_of_a_configuration() {
    let config = r#"{"configVersion": 2, "packages": [
        {"name": "app", "rootUri": "../", "packageUri": "lib/"},
        {"name": "near", "rootUri": "../../near"},
        {"name": "odd", "rootUri": "../../o%64d/", "packageUri": "src/"}
    ]}"#;
    let main = r"
import 'package:near/near.dart';
import 'package:odd/odd.dart';
import 'package:app/other.dart';
import 'package:gone/gone.dart';
/*=near*/Near? a;
/*=odd*/Odd? b;
/*=other*/Other? c;
/*=*/Gone? d;
";
    let files = [
        (".dart_tool/package_config.json", config),
        ("lib/other.dart", "class /*other*/Other {}"),
        ("lib/main.dart", main),
        ("../near/lib/near.dart", "export 'src/near.dart';"),
        ("../near/lib/src/near.dart", "class /*near*/Near {}"),
        ("../odd/src/odd.dart", "class /*odd*/Odd {}"),
    ];
    check(&files);
    let ours = main.replace("=near", "=").replace("=odd", "=");
    let mut files = files;
    files[2].1 = &ours;
    check_ours(&files);
}

#[test]
fn packages_without_a_configuration() {
    check_ours(&[
        (
            "packages/one/pubspec.yaml",
            "name: one # the first\nversion: 1.0.0",
        ),
        ("packages/one/lib/one.dart", "class /*one*/One {}"),
        ("packages/two/pubspec.yaml", "name: 'two'"),
        (
            "packages/two/lib/two.dart",
            "import 'package:one/one.dart';\n/*=one*/One? one;",
        ),
    ]);
}

#[test]
fn every_project_has_its_own_packages() {
    let published = r#"{"packages": [{"name": "shape", "rootUri": "../../../shape-1.0"}]}"#;
    let here = r#"{"packages": [{"name": "shape", "rootUri": "../"}]}"#;
    let text = "import 'package:shape/shape.dart';\n/*=here*/Shape? shape;";
    let old = text.replace("=here", "=old");
    check(&[
        ("shape/.dart_tool/package_config.json", here),
        ("shape/lib/shape.dart", "class /*here*/Shape {}"),
        ("shape/test/shape_test.dart", text),
        ("example/.dart_tool/package_config.json", published),
        ("example/lib/main.dart", &old),
        ("../shape-1.0/lib/shape.dart", "class /*old*/Shape {}"),
    ]);
}

#[test]
fn a_package_that_gives_back_what_is_ours() {
    let config = r#"{"packages": [
        {"name": "core", "rootUri": "../packages/core"},
        {"name": "tools", "rootUri": "../../tools"},
        {"name": "other", "rootUri": "../../other"}
    ]}"#;
    check_ours(&[
        (".dart_tool/package_config.json", config),
        ("packages/core/lib/core.dart", "class /*ours*/Ours {}"),
        (
            "lib/a.dart",
            "import 'package:tools/tools.dart';\n/*=ours*/Ours? a;",
        ),
        (
            "lib/b.dart",
            "import 'package:other/other.dart';\n/*=*/Ours? b;",
        ),
        (
            "../tools/pubspec.yaml",
            "name: tools\ndependencies:\n  core: ^1.0.0\n",
        ),
        (
            "../tools/lib/tools.dart",
            "export 'package:core/core.dart';",
        ),
        ("../other/pubspec.yaml", "name: other\n"),
        (
            "../other/lib/other.dart",
            "export 'package:core/core.dart';",
        ),
    ]);
}

#[test]
fn names_of_the_sdk() {
    check(&[
        (
            "lib/a.dart",
            r"
import 'dart:async';
import 'dart:collection' as c;
import 'mine.dart';
/*=mine*/Future? a;
/*=<Stream>*/Stream? b;
c./*=<Queue>*/Queue? d;
/*=*/Queue? e;
/*=<String>*/String? f;
",
        ),
        (
            "lib/b.dart",
            "import 'dart:core' show int;\n/*=<int>*/int? a;\n/*=*/String? b;",
        ),
        ("lib/mine.dart", "class /*mine*/Future {}"),
    ]);
}
