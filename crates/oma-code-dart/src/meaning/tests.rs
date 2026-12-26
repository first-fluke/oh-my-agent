use super::{Meaning, meaning};
use crate::testing::Sources;

/// Every marked name, with the types around it. What it declares itself counts only when it stands for nothing else.
fn check(files: &[(&str, &str)]) {
    Sources::new(files).check(|types, name| match meaning(types, name) {
        Meaning::Found(all) => Some(all.to_vec()),
        Meaning::Own(node) => Some(vec![node]),
        Meaning::Both(own, others) => others.ok().map(|others| {
            let set = own.iter().filter(|node| Some(**node) != name.parent());
            set.chain(others).copied().collect()
        }),
        Meaning::Nothing => Some(Vec::new()),
        Meaning::Untyped | Meaning::Unknown(_) => None,
    });
}

fn check_file(text: &str) {
    check(&[("lib/a.dart", text)]);
}

// ---- members

#[test]
fn members_of_a_class() {
    check_file(
        r"
class A {
  int /*x*/x = 1;
  static int /*s*/s = 2;
  int get /*get*/both => /*=x*/x + this./*=x*/x;
  set /*set*/both(int v) => /*=x*/x = v;
  A /*next*/next([A? /*a*/a]) => /*=a*/a ?? this;
  void /*f*/f() { /*=f*/f(); /*=s*/s; /*=next*/next()./*=x*/x; }
}
void f(A a, List<A> all, A? maybe) {
  a./*=x*/x = 2;
  a./*=get,set*/both++;
  a./*=next*/next(a)./*=next*/next()./*=x*/x;
  A./*=s*/s;
  (a)./*=x*/x;
  maybe?./*=x*/x;
  maybe!./*=x*/x;
  all[0]./*=x*/x;
  all./*=<first>*/first./*=x*/x;
  a../*=x*/x = 1../*=next*/next()./*=x*/x..f();
  a./*?*/gone;
}
",
    );
}

#[test]
fn members_from_above() {
    check_file(
        r"
class Top { int /*top1*/one = 1; int /*top2*/two = 1; int /*top3*/three = 1; void /*topF*/f() {} }
mixin First on Top { int /*first1*/one = 1; int /*first2*/two = 1; }
mixin Last on Top { int /*last1*/one = 1; void f() { super./*=topF*/f(); } }
class A extends Top with First, Last {
  void g() { super./*=last1*/one; super./*=first2*/two; super./*=top3*/three; /*=last1*/one; }
}
abstract class Port { int get /*port*/port; }
abstract class B implements Port, Top { void g() { super./*?*/port; } }
class C<T extends Port> { T? t; void f() { t./*=port*/port; } }
void f(A a, B b) {
  a./*=last1*/one;
  a./*=first2*/two;
  b./*=port*/port;
  b./*=top3*/three;
  a./*=<hashCode>*/hashCode;
  b./*=<toString>*/toString();
}
",
    );
}

#[test]
fn halves_of_a_property_in_two_classes() {
    check_file(
        r"
class A { int get /*get*/x => 1; set /*set*/x(int v) {} }
class B extends A {
  set /*own*/x(int v) { if (/*=get,set*/x != v) { /*=own*/x = v; } }
}
void f(B b) {
  b./*=get,set*/x;
  b./*=own*/x = 1;
  b./*=get,set,own*/x += 1;
}
",
    );
}

#[test]
fn hidden_names_belong_to_a_library() {
    check(&[
        (
            "lib/a.dart",
            "class A { int /*a*/_x = 1; }\nclass B extends A { int f() => /*=a*/_x; }",
        ),
        (
            "lib/b.dart",
            r"
import 'a.dart';
class C extends B { int /*c*/_x = 3; void f(B b, C c) { /*=c*/_x; c./*=c*/_x; b./*?*/_x; } }
",
        ),
    ]);
}

#[test]
fn what_a_class_has_without_declaring_it() {
    check_file(
        r"
enum /*E*/E {
  /*one*/one, two;
  static E f() => /*=E*/values./*=<first>*/first./*=other*/other;
  E get /*other*/other => /*=one*/one;
}
class /*A*/A {}
mixin M {}
class /*B*/B = A with M;
class C { C.named(); }
void f(E e) {
  E./*=E*/values./*=<first>*/first./*=other*/other;
  E./*=one*/one./*=<index>*/index;
  e./*=<name>*/name;
  E.values./*=<byName>*/byName('one')./*=other*/other;
  /*=A*/A./*=A*/new;
  /*=B*/B./*=B*/new();
  /*=A*/A();
  C./*?*/new;
}
",
    );
}

#[test]
fn members_of_extensions() {
    check(&[
        (
            "lib/a.dart",
            r"
import 'b.dart';
class A {}
class B extends A { int get /*own*/own => 1; }
extension OnA on A { int get /*onA*/twice => 2; int get own => 2; static int /*stat*/stat = 1; }
extension OnB on B { int get /*onB*/twice => 2; }
extension on List<A> { A get /*list*/one => /*=<first>*/first; }
extension More<T extends A> on Iterable<T> { T get /*more*/some => /*=<first>*/first; }
extension Fun on int Function(int) { void /*fun*/run() { this(1); } }
extension Rec on (int, {A a}) { A get /*rec*/it => /*=*/a; }
void f(A a, B b, List<B> all, int Function(int) g) {
  a./*=onA*/twice;
  b./*=onB*/twice;
  b./*=own*/own;
  OnA(b)./*=onA*/twice;
  OnA./*=stat*/stat;
  all./*=list*/one./*=onA*/twice;
  all./*=more*/some./*=onB*/twice;
  g./*=fun*/run();
  (1, a: a)./*=rec*/it./*=onA*/twice;
  1./*=far*/far;
  1./*?*/hidden;
}
",
        ),
        (
            "lib/b.dart",
            r"
extension Far on num { int get /*far*/far => 1; }
extension _Hidden on num { int get hidden => 1; }
",
        ),
    ]);
}

#[test]
fn members_of_extension_types() {
    check_file(
        r"
extension type /*Id*/Id(int /*value*/value) implements int {
  Id./*zero*/zero() : /*=value*/value = 0;
  Id get /*next*/next => /*=Id*/Id(/*=value*/value + 1);
  Id operator +(int other) => this;
}
void f(Id id) {
  id./*=value*/value./*=<isEven>*/isEven;
  id./*=next*/next./*=<isEven>*/isEven;
  Id./*=zero*/zero()./*=next*/next;
  (id + 1)./*=next*/next;
  (id - 1)./*=<isEven>*/isEven;
}
",
    );
}

// ---- constructors and parameters

#[test]
fn constructors_and_their_parameters() {
    check_file(
        r"
class A {
  A(this./*ax*//*=x*/x, {this./*ay*//*=y*/y, int? /*z*/z, this./*hid*/_p}) : assert(/*=z*/z != 1);
  A./*named*/named(int a) : this(a, /*=ay*/y: 1);
  A.other() : this./*=named*/named(1);
  factory A./*make*/make({int? /*m*/m}) = B./*=B.make*/make;
  final int /*x*/x;
  final int? /*y*/y;
  int? _p;
}
class B extends A {
  B(super./*bx*//*=ax*/x, {super./*by*//*=ay*/y});
  B./*B.make*/make({int? m}) : /*=b*/b = 1, super./*=named*/named(1);
  final int? /*b*/b = null;
}
class C extends B with M { C(super./*=bx*/x) : super(/*=by*/y: 1) { /*=x*/x; } }
class D extends A { D(this./*own*//*=d*/d) : super(1); final int /*d*/d; }
class E = A with M;
mixin M {}
void f() {
  A(1, /*=ay*/y: 2, /*=z*/z: 3, /*=hid*/p: 1);
  A./*=named*/named(1);
  new A./*=named*/named(1);
  A./*=make*/make(/*=m*/m: 1);
  B(1, /*=by*/y: 1);
  E(1, /*=ay*/y: 1);
  E./*=named*/named(1);
  A./*=named*/named./*=<hashCode>*/hashCode;
}
",
    );
}

#[test]
fn primary_constructors() {
    check_file(
        r"
class /*A*/A(final int /*x*/x, {var int /*y*/y = 1, int /*z*/z = 2}) {
  final int /*sum*/sum = /*=x*/x + /*=z*/z;
  late final int far = /*=far*/farther(/*=x*/x);
  int /*far*/farther(int a) => a + /*=y*/y;
  this : assert(/*=z*/z > 0) { /*=x*/x; }
}
class B(super.x, List<int> /*list*/list) extends A {
  final int /*len*/len = /*=list*/list./*=<length>*/length;
  late final late = /*?*/list;
  static final none = /*?*/list;
}
void f(A a, B b) {
  a./*=x*/x + a./*=y*/y + b./*=len*/len;
  A(1, /*=y*/y: 2, /*=z*/z: 3)./*=sum*/sum;
  /*=A*/A./*=A*/new;
}
",
    );
}

#[test]
fn labels_of_functions() {
    check_file(
        r"
typedef Make = int Function(int, {int? /*typed*/a});
void g({int? /*g*/a, void /*on*/on({int? /*inner*/a})?}) { on!(/*=inner*/a: 1); }
class Caller { void call({int? /*call*/a}) {} }
class Up { void /*up*/m({int? /*upA*/a}) {} }
class Down extends Up { @override void m({/*down*/a, int? /*b*/b}) { /*=down*/a./*=<isEven>*/isEven; } }
void f(Make make, Caller caller, Down down, Up up, dynamic any, bool yes) {
  g(/*=g*/a: 1, /*=on*/on: ({a}) { a./*=<isEven>*/isEven; });
  make(1, /*=typed*/a: 1);
  caller(/*=call*/a: 1);
  caller.call(/*=call*/a: 1);
  up./*=up*/m(/*=upA*/a: 1);
  down.m(/*=down*/a: 1, /*=b*/b: 1);
  (yes ? make : make)(1, /*=typed*/a: 2);
  any(/*?*/a: 1);
  void local({int? /*l*/a}) {}
  local(/*=l*/a: 1);
  Function.apply(g, []);
}
",
    );
}

// ---- types of expressions

#[test]
fn values_of_expressions() {
    check_file(
        r"
class A {
  int /*x*/x = 1;
  A operator [](String s) => this;
  A operator -() => this;
  A operator ~() => this;
  A operator <<(int i) => this;
  B? get b => null;
}
class B extends A { int /*y*/y = 1; }
class C extends A {}
A top() => A();
final inferred = top(), listed = [B()], late = <String, B>{}, set = {B()};
Future<A> later() async => A();
Stream<A> many() async* { yield A(); }
void f(bool yes, B? b, Object any) async {
  top()./*=x*/x;
  inferred./*=x*/x + listed.first./*=y*/y + late['a']!./*=y*/y + set.first./*=y*/y;
  final (record, name: other) = (B(), name: top());
  record./*=y*/y + other./*=x*/x;
  A()['a']./*=x*/x + (-A())./*=x*/x + (~A())./*=x*/x + (A() << 1)./*=x*/x;
  (yes ? B() : C())./*=x*/x;
  (yes ? B() : null)?./*=y*/y;
  (b ?? B())./*=y*/y;
  (any as B)./*=y*/y;
  (await later())./*=x*/x;
  later().then((a) => a./*=x*/x);
  await for (final a in many()) { a./*=x*/x; }
  (switch (yes) { true => B(), _ => C() })./*=x*/x;
  final local = B(), copy = local;
  copy./*=y*/y;
  var next = [for (final a in [B()]) if (yes) a, ...[B()]].first;
  next./*=y*/y;
  ({'a': B()}).values.first./*=y*/y;
  ({...{'a': B()}})['a']!./*=y*/y;
  (1, B()).$2./*=y*/y;
  (b: B()).b./*=y*/y;
  A()
    ..x = 1
    ../*=x*/x = 2;
  final make = B.new, of = A.new;
  make()./*=y*/y;
  void inner() {}
  final B Function() call = () => B();
  call()./*=y*/y;
  (() => B())()./*=y*/y;
  (() { if (yes) return B(); return C(); })()./*=x*/x;
  'text'./*=<length>*/length;
  any.runtimeType./*=<hashCode>*/hashCode;
  yes./*=<toString>*/toString();
  final x = b?.b?.b;
  x?./*=y*/y;
  try {} on B catch (e) { e./*=y*/y; } catch (e, s) { e./*=<hashCode>*/hashCode; }
}
",
    );
}

#[test]
fn what_functions_give_back() {
    check_file(
        r"
class A { int /*x*/x = 1; A self() => this; int get n => 1; }
class B extends A { self() => B(); get n => super.n; int /*y*/y = 1; }
class C { late final a = A(), b = make(); make() => A(); static get still => A(); static final held = A(); }
get untyped => A();
void f(C c, B b) {
  c.a./*=x*/x;
  c.b./*?*/x;
  b.self()./*=x*/x;
  b.self()./*?*/y;
  b.n./*=<isEven>*/isEven;
  C.still./*?*/x;
  C.held./*=x*/x;
  untyped./*?*/x;
  local() => A();
  local()./*=x*/x;
  later() async => A();
  later().then((a) => a./*=x*/x);
  all() sync* { yield A(); }
  all().first./*=x*/x;
}
",
    );
}

#[test]
fn numbers() {
    check_file(
        r"
extension OnInt on int { int get /*int*/kind => 1; }
extension OnDouble on double { int get /*double*/kind => 1; }
extension OnNum on num { int get /*num*/kind => 1; }
num any = 1;
class Box<T extends num> { T? t; void f(double d) { (t! + d)./*=double*/kind; (t! + 1)./*=num*/kind; } }
double half(double d) => d;
void f(int i, double d) {
  1./*=int*/kind + 1.5./*=double*/kind;
  (i + 1)./*=int*/kind;
  (i + d)./*=double*/kind;
  (d + i)./*=double*/kind;
  (i + any)./*=num*/kind;
  (any * d)./*=double*/kind;
  (any + 1)./*=num*/kind;
  (i / 2)./*=double*/kind;
  (i ~/ 2)./*=int*/kind;
  (i % 2)./*=int*/kind;
  i.remainder(2)./*=int*/kind;
  i.clamp(0, 9)./*=int*/kind;
  d.clamp(0, 1)./*=num*/kind;
  d.clamp(0.0, 1.0)./*=double*/kind;
  (d.clamp(0, 1) * 2)./*=num*/kind;
  (-i)./*=num*/kind;
  (++i)./*=int*/kind;
  (i += 1)./*=int*/kind;
  (d += 1)./*=double*/kind;
  final double a = 1, b = 1;
  a./*=double*/kind;
  final List<double> list = [1, 2];
  final both = [1, 2.5], whole = [1, 2];
  both.first./*=num*/kind;
  whole.first./*=int*/kind;
  half(1);
}
",
    );
}

#[test]
fn type_arguments_that_nobody_wrote() {
    check_file(
        r"
class A { int /*x*/x = 1; }
class B extends A { int /*y*/y = 1; }
class Box<T> {
  Box(this./*=value*/value);
  Box.of(List<T> all) : value = all.first;
  T /*value*/value;
  Box<R> /*map*/map<R>(R change(T t)) => Box(change(/*=value*/value));
  static Box<S> make<S>(S s) => Box(s);
}
typedef Both<X> = Box<Box<X>>;
T same<T>(T t) => t;
T pick<T extends A>(T a, [T? b]) => b ?? a;
S fold<S>(S first, S next(S s, A a)) => first;
R two<Q, R>(Q q, R make(Q q), void use(R r)) => make(q);
void f(List<B> all, Both<B> both, Map<String, B> map, bool yes) {
  Box(B())./*=value*/value./*=y*/y;
  Box<A>(B()).value./*=x*/x;
  Box<A>(B()).value./*?*/y;
  Box.of(all).value./*=y*/y;
  Box.make(B()).value./*=y*/y;
  same(B())./*=y*/y;
  pick(B())./*=y*/y;
  pick(B(), B())./*=y*/y;
  both.value.value./*=y*/y;
  Box(B()).map((b) => b./*=y*/y)./*=value*/value./*=<isEven>*/isEven;
  all.map((b) => Box(b)).map((b) => b.value./*=y*/y);
  all.map((b) => b).where((b) => b./*=y*/y > 1).toList().first./*=y*/y;
  all.fold(0, (sum, b) => sum + b./*=y*/y)./*=<isEven>*/isEven;
  fold(B(), (s, a) => s)./*=x*/x;
  two(1, (q) => B(), (r) => r./*=y*/y)./*=y*/y;
  map.map((k, v) => MapEntry(v, k)).keys.first./*=y*/y;
  map.entries.first.value./*=y*/y;
  final Box<A> wide = Box(B());
  wide.value./*=x*/x;
  final A Function(A) call = same;
  final List<void Function(B)> calls = [(b) => b./*=y*/y];
  final Map<String, void Function(B)> named = {'a': (b) => b./*=y*/y};
  void Function(B) one = yes ? (b) => b./*=y*/y : (b) { b./*=y*/y; };
  Future.wait([for (final b in all) Future.value(b)]).then((all) => all.first./*=y*/y);
}
",
    );
}

#[test]
fn names_behind_a_bare_dot() {
    check_file(
        r"
class A {
  A(); A./*named*/named();
  static A /*one*/one = A();
  static A /*make*/make() => A();
  static List<A> /*list*/list = [];
  A get next => this;
}
enum E { /*left*/left, right }
void g(A a, {E? e}) {}
Future<A> later() async => ./*=make*/make();
A h(E e) {
  A a = ./*=one*/one;
  A b = ./*=make*/make().next;
  a = ./*=named*/named();
  g(./*=one*/one, e: ./*=left*/left);
  if (e == ./*=left*/left) return ./*=one*/one;
  switch (e) { case ./*=left*/left: break; default: }
  final E? f = e == ./*=left*/left ? ./*=left*/left : null;
  final List<E> all = [./*=left*/left];
  ./*?*/left;
  return switch (e) { ./*=left*/left => ./*=one*/one, _ => ./*=make*/make() };
}
",
    );
}

// ---- patterns and tests

#[test]
fn fields_in_patterns() {
    check_file(
        r"
class A { int /*x*/x = 1; B? /*b*/b; }
class B extends A { int /*y*/y = 1; }
sealed class Result<T> {}
class Good<T> extends Result<T> { T get /*value*/value => throw 0; }
class Bad<T> extends Result<T> { Object get /*error*/error => 0; }
void f(A a, Result<B> r, (A, {B b}) pair, List<B> all, Map<String, B> map, Object any) {
  if (a case A(/*=x*/x: 1, :final /*v*//*=b*/b?)) { /*=v*/b./*=y*/y; }
  switch (r) {
    case Good(:final /*=value*/value): value./*=y*/y;
    case Bad(/*=error*/error: final e): e./*=<hashCode>*/hashCode;
  }
  final (first, :b) = pair;
  first./*=x*/x + b./*=y*/y;
  final A(:/*=x*/x, b: /*own*/other) = a;
  other?./*=y*/y;
  if (all case [final one, ...final rest]) { one./*=y*/y; rest.first./*=y*/y; }
  if (map case {'a': final one}) { one./*=y*/y; }
  for (final MapEntry(/*=<value>*/value: v) in map.entries) { v./*=y*/y; }
  for (final (i, B b) in [(1, B())]) { b./*=y*/y; }
  if (any case B(/*=y*/y: > 1) && final b) { b./*=y*/y; }
  if (any case final B b || final B b) {}
  if ((1, any) case (_, B(:final /*=y*/y) || B(:final /*=y*/y))) {}
  if (any case final A a when a./*=x*/x > 1) {}
}
",
    );
}

#[test]
fn patterns_that_set_variables() {
    check_file(
        r"
class A { int /*x*/x = 1; B? /*b*/b; }
class B extends A { int /*y*/y = 1; }
void f(A a, List<A> all, {int? /*z*/x}) {
  int /*n*/y;
  B? /*m*/b;
  A(:/*=x,z*/x, :/*=b,m*/b) = a;
  A(b: B(:/*=y,n*/y)?) = a;
  A(b: /*=m*/b) = a;
  (:/*=n*/y, x: /*=z*/x) = (y: 1, x: 2);
  [A(:/*=x,z*/x), ...] = all;
  {
    int /*inner*/x;
    (A(:/*=x,inner*/x), /*=n*/y) = (a, 1);
  }
  A(:/*?*/gone) = a;
  A(gone: /*=n*/y) = a;
}
",
    );
}

/// Whatever the type of a record is, nobody declares its fields.
#[test]
fn fields_of_records_in_patterns() {
    check_file(
        r"
class A { int /*x*/x = 1; }
typedef Pair = ({int x, A a});
void f(Pair pair, dynamic any, List<({int x})> all) {
  final (:/*own*//*=own*/x, a: A(x: /*other*/other)) = pair;
  final (/*=*/x: one, a: A(/*=x*/x: two)) = gone();
  final (:/*far*//*=far*/y) = gone();
  if (any case (:final /*late*//*=late*/z)) { /*=late*/z; }
  for (final (:/*each*//*=each*/x) in all) { /*=each*/x; }
  if (any case Pair(:final /*named*//*=named*/x)) { /*=named*/x; }
}
",
    );
}

#[test]
fn tests_make_a_type_narrower() {
    check_file(
        r"
class A { int /*x*/x = 1; A? a; final A? _a = null; A? get next => a; }
class B extends A { int /*x1*/x = 1; int /*y*/y = 1; }
class C extends B { int /*z*/z = 1; }
void f<T>(A a, Object any, T t, bool yes, List<A> all) {
  if (a is B) { a./*=y*/y; a./*=x1*/x; } else { a./*=x*/x; }
  if (a is! B) { a./*=x*/x; } else { a./*=y*/y; }
  if (a is B && a./*=y*/y > 1) a./*=y*/y;
  if (a is! B || a./*=y*/y > 1) {}
  if (a._a is B) a._a./*=y*/y;
  if (t is B) { t./*=y*/y; }
  yes && a is C ? a./*=z*/z : a./*=x*/x;
  while (any is B) { any./*=y*/y; break; }
  switch (any) { case B(): any./*=y*/y; case A(): any./*=x*/x; }
  switch (any) { case B(): case A(): any./*?*/x; }
  switch (any) { case final b when b is B: b./*=y*/y; }
  if (any case final b when b is B) { b./*=y*/y; }
  final is_b = a is B;
  if (is_b) a./*=y*/y;
  if (any is A && any is B) any./*=y*/y;
  for (final one in all) { if (one is! B) continue; one./*=y*/y; }
  for (final one in all) { if (one is B) { one./*=y*/y; } one./*=x*/x; }
}
void g(Object any, Never no()) {
  if (any is! A) return;
  any./*=x*/x;
  if (any is! B) { throw 1; }
  any./*=y*/y;
  if (any is! C) no();
  any./*=z*/z;
}
void h(Object any) {
  (any as B)./*=y*/y;
  any./*=y*/y;
  any = 1;
  any./*?*/y;
}
void i(Object any) {
  if (any is B) { any = A(); any./*?*/y; }
  if (any is B) { () { any./*?*/y; }; any = 1; }
}
",
    );
}

// ---- what nobody can know

#[test]
fn values_that_say_nothing() {
    check_file(
        r"
import 'gone.dart';
class A extends Gone { int /*x*/x = 1; }
class B<T> { T? t; }
void f(dynamic any, A a, B raw, Gone gone, untyped) {
  any./*?*/x;
  any./*=<toString>*/toString();
  untyped./*?*/x;
  raw.t./*?*/x;
  a./*=x*/x;
  a./*?*/y;
  a./*?*/hashCode;
  gone./*?*/x;
  lost()./*?*/x;
}
",
    );
}
