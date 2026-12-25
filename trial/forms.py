"""What the two libraries of the trials declare: every line is one thing in its forms."""
RULES = """avoid_renaming_method_parameters avoid_redundant_argument_values prefer_const_constructors unawaited_futures discarded_futures
comment_references annotate_overrides overridden_fields hash_and_equals unnecessary_overrides use_super_parameters deprecated_member_use_from_same_package
prefer_const_declarations avoid_types_as_parameter_names no_duplicate_case_values exhaustive_cases unreachable_from_main strict_top_level_inference
avoid_dynamic_calls unnecessary_await_in_return await_only_futures cast_nullable_to_non_nullable prefer_final_fields implicit_call_tearoffs
unnecessary_null_checks unrelated_type_equality_checks collection_methods_unrelated_type void_checks avoid_void_async invalid_case_patterns""".split()
OPTIONS = "analyzer:\n  language:\n    strict-inference: true\nlinter:\n  rules:\n" + "".join(f"    - {rule}\n" for rule in RULES)
META = """library meta;
class _One { const _One(); }
const mustCallSuper = _One(); const protected = _One(); const visibleForTesting = _One(); const internal = _One();
const immutable = _One(); const useResult = _One(); const nonVirtual = _One(); const sealed = _One(); const literal = _One(); const mustBeOverridden = _One();
const visibleForOverriding = _One(); const doNotStore = _One(); const redeclare = _One(); const reopen = _One(); const optionalTypeArgs = _One();
"""
# What `a.dart` declares: every line is one thing in one of its forms.
A = {
    "n": ["const n = 0;", "const n = 1;", "final n = 1;", "const n = 'x';", ""],
    "E": ["enum E { a, b }", "enum E { a, b, c }", "enum E { a }", "enum E { a, b; int get c => 1; }", "class E { static const a = 1; static const b = 2; }"],
    "S": ["sealed class S {} class S1 extends S {}", "sealed class S {} class S1 extends S {} class S2 extends S {}", "abstract class S {} class S1 extends S {}", "sealed class S {} class S1 implements S {} class S3 extends S1 {}"],
    "d": ["void d() {}", "@deprecated void d() {}", "@Deprecated('other') void d() {}", "@Deprecated.extend() void d() {}", "@useResult int d() => 1;", "@internal void d() {}", "@visibleForTesting void d() {}", ""],
    "v": ["final v = 1;", "final v = '';", "var v = null;", "final int? v = null;", "late final int v;", "final v = n;"],
    "stop": ["Never stop() => throw 1;", "void stop() {}", "int stop() => 1;", "Never get stop => throw 1;"],
    "P": ["class P { void m(int a) {} }", "class P { void m(int b) {} }", "class P { void m(int a, {int? c}) {} }", "class P { void m(covariant num a) {} }", "class P { int m = 1; }", "class P { static void m(int a) {} }", "class P {}", "class P { @mustCallSuper void m(int a) {} }", "class P { @nonVirtual void m(int a) {} }", "class P { @protected void m(int a) {} }"],
    "T": ["typedef T = int;", "typedef T = String;", "typedef T<X> = List<X>;", "typedef T = int Function();", "typedef T = int?;", "class T {}"],
    "X": ["extension X on int { int get dbl => this * 2; }", "extension X on int { String get dbl => ''; }", "extension X on String { int get dbl => 2; }", "extension X on int { @deprecated int get dbl => 2; }", "extension X<Q> on Q { Q get dbl => this; }"],
    "I": ["extension type I(int i) {}", "extension type I(int i) implements int {}", "extension type const I(int i) {}", "extension type I(int i) { I.other(this.i); }", "class I { I(int i); }"],
    "G": ["class G<T extends num> {}", "class G<T> {}", "class G<T extends String> {}", "class G {}", "class G<T, U> {}", "class G<T extends num> { const G(); }"],
    "dv": ["void dv({int a = 1}) {}", "void dv({int a = 2}) {}", "void dv({required int a}) {}", "void dv({int? a}) {}", "void dv([int a = 1]) {}", "void dv({@deprecated int a = 1}) {}"],
    "B0": ["base class B0 {}", "final class B0 {}", "interface class B0 {}", "class B0 {}", "abstract class B0 { int get left; }", "mixin B0 {}", "mixin class B0 {}", "abstract interface class B0 { void need(); }"],
    "C0": ["class C0 { const C0(); }", "class C0 { C0(); }", "class C0 { const C0([int x = 1]); }", "class C0 { factory C0() => C0._(); const C0._(); }", "abstract class C0 { const C0(); }", "class C0 { const C0(); operator ==(Object o) => true; }"],
    "fu": ["Future<void> fu() async {}", "void fu() {}", "Future<int> fu() async => 1;", "FutureOr<void> fu() {}", "int fu() => 1;"],
    "p": ["int get p => 1; set p(int x) {}", "int get p => 1;", "int p = 1;", "final p = 1;", "String get p => ''; set p(String x) {}", "set p(int x) {}", "int get p => 1; @deprecated set p(int x) {}"],
    "St": ["class St { static int s = 1; }", "class St { int s = 1; }", "class St { static const s = 1; }", "class St { static String s = ''; }", "enum St { s }"],
    "R": ["typedef R = ({int a, String b});", "typedef R = ({int a});", "typedef R = (int, String);", "class R { int b = 1; }"],
    "Ca": ["class Ca { int call() => 1; }", "class Ca {}", "class Ca { String call() => ''; }", "class Ca { int call(int x) => 1; }"],
    "Base0": ["class Base0 { int inh() => 1; }", "class Base0 { String inh() => ''; }", "class Base0 {}", "class Base0 { @deprecated int inh() => 1; }", "class Base0 { int get inh => 1; }", "class Base0 { Never inh() => throw 1; }", "class Base0 { @mustCallSuper int inh() => 1; }"],
    "Inf0": ["class Inf0 { num z() => 1; }", "class Inf0 { int z() => 1; }", "class Inf0 { z() => 1; }", "class Inf0 {}", "class Inf0 { String z() => ''; }"],
    "F": ["class F { final int? x; F(this.x); }", "class F { int? x; F(this.x); }", "class F { int? get x => 1; F(int? x); }", "class F { final int x; F(this.x); }", "class F { late final int? x; F(int? x); }"],
    "M": ["mixin M { int mm() => 1; }", "mixin M on Base0 { int mm() => 1; }", "mixin M { int get mm => 1; }", "base mixin M { int mm() => 1; }", "mixin M { int mm(); }"],
    "nn": ["int? nn() => 1;", "int nn() => 1;", "dynamic nn() => 1;", "Object nn() => 1;"],
    "Cy": ["class Cy {}", "class Cy extends Cz {}", "class Cy implements Cz {}"],
    "cc": ["const cc = 1;", "const cc = cm;", "const cc = 'c';", "final cc = cm;"],
    "ci": ["final ci = 1;", "final ci = im;", "var ci = [im];", "int get ci => im;"],
    "ct": ["typedef Ct = int;", "typedef Ct = Tm;", "typedef Ct = List<Tm>;", "typedef Ct = void Function(Tm);"],
    "cx": ["extension type Cx(int i) {}", "extension type Cx(Xm i) {}", "extension type Cx(int i) implements Xm {}"],
    "cf": ["class Cf { Cf(); }", "class Cf implements Fm { factory Cf() = Fm; }", "class Cf implements Fm {}"],
    "cb": ["class Cb<T> {}", "class Cb<T extends Bm> {}", "class Cb<T extends Bm<T>> {}"],
    "cv": ["class Cv { get w => 1; }", "class Cv extends Vm { get w => 1; }", "class Cv extends Vm { get w; }", "class Cv { final w = 1; }"],
    "cm2": ["mixin Mc {}", "mixin Mc on Mm {}", "mixin Mc implements Mm {}"],
    "Nsm": ["class Nsm { int a() => 1; }", "class Nsm { int a() => 1; noSuchMethod(Invocation i) => 1; }", "abstract class Nsm { int a(); }"],
}
MID = {
    "cm": ["const cm = 1;", "const cm = cc;", "const cm = [cc];"],
    "im": ["final im = 1;", "final im = ci;", "final im = () => ci;"],
    "Tm": ["typedef Tm = int;", "typedef Tm = Ct;", "typedef Tm = Map<Ct, int>;"],
    "Xm": ["extension type Xm(int i) {}", "extension type Xm(Cx i) {}", "extension type Xm(int i) implements Cx {}"],
    "Fm": ["class Fm { Fm(); }", "class Fm implements Cf { factory Fm() = Cf; }", "class Fm extends Cf {}"],
    "Bm": ["class Bm {}", "class Bm<T extends Cb> {}", "class Bm<T extends Cb<T>> {}"],
    "Vm": ["class Vm { get w => 1; }", "class Vm extends Cv { get w => 1; }", "class Vm extends Cv { get w; }"],
    "Mm": ["class Mm {}", "class Mm with Mc {}", "class Mm implements Mc {}"],
    "head": ["import 'a.dart';", "import 'a.dart';\nexport 'a.dart' show E;", "import 'a.dart';\nexport 'a.dart' hide n;", "import 'a.dart' hide v;"],
    "Mid": ["class Mid extends Base0 {}", "class Mid extends Base0 { @override int inh() => 2; }", "class Mid implements Base0 { noSuchMethod(Invocation i) => 1; }"],
    "Inf1": ["class Inf1 extends Inf0 { z() => 2; }", "class Inf1 extends Inf0 {}"],
    "mv": ["final mv = v;", "final mv = [v];", "get mv => v;"],
    "mn": ["const mn = n;", "const mn = n == 0;", "const mn = [n];"],
    "Cz": ["class Cz {}", "class Cz extends Cy {}"],
    "Nsm1": ["class Nsm1 implements Nsm { noSuchMethod(Invocation i) => 1; }", "class Nsm1 extends Nsm {}"],
}
