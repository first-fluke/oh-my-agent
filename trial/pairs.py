"""pairs.py SDK [CASE...]: is a cached finding still right after one other file has changed?

Every case has a library `a`, a library `m` and files that use them. Each goes from every state to every other one that
differs in one of the two files. The cache of the server knows only the state before. What is right comes from a server
with an empty cache.
"""
import collections
import json
import os
import re
import shutil
import sys
import tempfile
import time

from forms import A, META, MID, OPTIONS
from server import Server

sdk, only = sys.argv[1], sys.argv[2:]
version = open(f"{sdk}/version").read().strip()

# name: forms of `a`, forms of `m`, files that use them
CASES = {
    "const": (A["n"], [""], ["const m = 1 ~/ n;", "int c(int x) { switch (x) { case 0: return 1; case n: return 2; } return 3; }", "const l = [n]; const s = {0, n}; class Q { final int q; const Q([this.q = n]); }"]),
    "const_chain": (A["n"], MID["mn"], ["const m = 1 ~/ mn;", "int c(int x) => switch (x) { mn => 2, _ => 3 };"]),
    "enum": (A["E"], [""], ["int e(E x) => switch (x) { E.a => 1, E.b => 2 };", "void e(E x) { switch (x) { case E.a: print(1); case E.b: print(2); } }", "E e = .a; int f(E x) { if (x case E.a || E.b) return 1; return 2; }", "extension Y on E { int get l => index; } final v = E.values.length; final w = E.b.c;"]),
    "enum_export": (A["E"], ["export 'a.dart';", "export 'a.dart' hide E;", "export 'a.dart' show E;", "enum E { a, b }"], ["int e(E x) => switch (x) { E.a => 1, E.b => 2 };"]),
    "sealed": (A["S"], ["class S9 extends S1 {}", "class S9 extends S1 implements S {}", "sealed class S9 extends S1 {}"], ["int s(S x) => switch (x) { S1() => 1 };", "int s(({S a, bool b}) x) => switch (x) { (a: S1(), b: _) => 1 };", "int s(S x) => switch (x) { S9() => 1, S1() => 2 };"]),
    "deprecated": (A["d"], [""], ["void use() => d();", "/// See [d].\nvoid use() {}", "import 'a.dart' show d;", "final f = d; void g(void Function() x) {} void h() => g(d);"]),
    "value": (A["v"] + ["const n = 1; final v = n;"], ["final mv = v;", "final mv = [v];", "get mv => v;", "const mv = v;"], ["int x = v;", "bool x = v == null; bool y = v == 'a';", "int x = mv;", "final x = mv; void f() { for (final y in x) { print(y); } }", "void f() { v = 1; }"]),
    "never": (A["stop"], ["halt() => stop();", "Never halt() => throw stop();"], ["int g(bool x) { if (x) { return 1; } stop(); }\nint h() { stop(); return 1; }", "int g(bool x) { if (x) { return 1; } halt(); }\nint h() { halt(); return 1; }"]),
    "override": (A["P"], ["class O extends P {}", "class O extends P { void m(int a) {} }", "abstract class O implements P {}"], ["class Q extends P { @override void m(int a) {} }", "class Q extends P { void m(int a) {} }", "class Q implements P {}", "void q(P p) { p.m(1); P.m(2); }", "class Q extends O { @override void m(int a) { super.m(a); } }", "class Q extends O {} void q(Q x) => x.m(1);"]),
    "alias": (A["T"], ["typedef V = T;", "typedef V = List<T>;", "class V {}"], ["T t = 1;", "List<T> t = [1]; void f(T x) { if (x is int) { print(x + 1); } }", "V t = 1; V u = [1];"]),
    "extension": (A["X"], ["extension Y on int { int get dbl => 3; }", "extension Y on int { int get tpl => 3; }"], ["int x = 1.dbl;", "import 'm.dart'; int x = 1.dbl; int y = X(1).dbl;"]),
    "extension_type": (A["I"], [""], ["int x = I(1);", "const y = I(2);", "int f(I i) => switch (i) { int() => 1, _ => 2 };", "I z = I.other(1); int w = I(1).i;"]),
    "generic": (A["G"], ["class H<T extends num> extends G<T> {}", "class H extends G<int> {}", "typedef H = G<int>;"], ["G<int> g = G(); class K extends G<num> {}", "H h = H(); G<int> k = H();"]),
    "named": (A["dv"], [""], ["void f() { dv(); dv(a: 1); }", "void f() { dv(1); void Function() g = dv; g(); }"]),
    "modifier": (A["B0"], ["class Bk extends B0 {}", "base class Bk extends B0 {}", "abstract class Bk implements B0 {}"], ["class B1 extends B0 {}", "class B1 implements B0 {}\nclass B2 with B0 {}", "class B3 extends Bk {}", "class B3 implements Bk {}"]),
    "const_class": (A["C0"], [""], ["final c = C0(); const e = C0();", "const s = {C0(): 1};", "class C1 extends C0 { const C1(); }"]),
    "future": (A["fu"], ["fm() => fu();", "Future<void> fm() async => fu();"], ["void f() async { fu(); await fu(); }\nvoid g() { fu(); }", "void f() async { fm(); await fm(); }\nvoid g() { fm(); }"]),
    "setter": (A["p"], [""], ["void f() { p = 2; p++; print(p); }"]),
    "static": (A["St"], [""], ["int x = St.s;", "int y(St s) => s.s;"]),
    "record": (A["R"], [""], ["String f(R x) => x.b;", "int g(R x) { final (:a, :b) = x; return a; }"]),
    "call": (A["Ca"], [""], ["int x = Ca()(); int Function() y = Ca();"]),
    "inherited": (A["Base0"], MID["Mid"], ["int x = Mid().inh();", "class M2 extends Mid { @override int inh() => 3; }", "class M3 implements Mid { int inh() => 3; }"]),
    "inferred": (A["Inf0"], MID["Inf1"], ["int x = Inf1().z();", "class I2 extends Inf1 { z() => 'a'; }"]),
    "promoted": (A["F"], ["class Fk extends F { Fk() : super(1); }", "class Fk extends F { @override int? get x => 2; Fk() : super(1); }"], ["int f(F f) => f.x != null ? f.x : 0; int g(F f) => f.x!;", "int f(Fk f) => f.x != null ? f.x : 0;"]),
    "mixin": (A["M"], ["class Base0 {}", "class Base0 { int mm() => 2; }", "abstract class Base0 { String mm(); }"], ["class K extends Object with M {}\nint x = K().mm();", "class K extends Base0 with M {}\nint x = K().mm();"]),
    "nullable": (A["nn"], [""], ["int x = nn(); int y = nn()!; int z = nn() ?? 1;", "void f() => nn().abs();"]),
    "nsm": (A["Nsm"], MID["Nsm1"], ["int x = Nsm1().a();", "class Nq extends Nsm1 {}"]),
    "field": (["class P1 { final int? _x; P1(this._x); int f() => _x == null ? 0 : _x; }"], [""], ["class P2 { int? get _x => 1; }"]),
    "exports": (["int e1 = 1;", "class e1 {}", "int e2 = 1;", ""], ["export 'a.dart'; int e1 = 2;", "export 'a.dart'; int e3 = 2;", "export 'a.dart' show e1;", "int e1 = 1;"], ["int x = e1;", "import 'm.dart' show e1; int x = e1;", "export 'a.dart'; export 'm.dart';", "import 'm.dart' as p; int x = p.e1;"]),
    "prefix": (["int e1 = 1;", "class e1 {}", ""], ["int e1 = 1;", "int e2 = 1;", ""], ["import 'm.dart' as p; int x = p.e1; int y = e1;", "int x = e1;"]),
    "library": (["library;", "@deprecated library;", "part of 'm.dart';", "@internal library;", "library a;"], ["", "part 'a.dart';", "library m; import 'a.dart';"], ["int x = 1;", "import 'm.dart'; int x = 1;"]),
    "member_exports": (["class X1 { static const c = 1; }", "class X1 { static const c = 0; }", "class X1 { static final c = 1; }"], ["class X2 { static const d = X1.c; }", "class X2 { static const d = [X1.c]; }"], ["const x = 1 ~/ X2.d;"]),
    "abstract": (["abstract class Ab { void a(); }", "abstract class Ab { void a(); void b(); }", "abstract class Ab { void a() {} void b(); }", "abstract class Ab { int get a; }", "class Ab { void a() {} external void b(); }"], ["abstract class Ac extends Ab {}", "abstract class Ac extends Ab { void a() {} }", "mixin Ac on Ab { void a() {} }"], ["class Ad extends Ab { void a() {} }", "class Ad extends Ac {}", "class Ad extends Ab with Ac {}", "class Ad implements Ac {}"]),
    "constructor": (["class Co { Co(); }", "class Co { Co(int x); }", "class Co { Co.named(); }", "class Co { factory Co() => throw 1; }", "class Co { Co({required int x}); }", "class Co { Co._(); }", "class Co { @deprecated Co(); }"], ["class Cp extends Co {}", "class Cp extends Co { Cp() : super(); }", "class Cp = Co with Object;"], ["class Cq extends Co {} final c = Co();", "class Cq extends Cp {} final c = Cp();", "class Cq extends Co { Cq(super.x); }", "final f = Co.new; final Function() g = Co.new;"]),
    "iterable": (["class It extends Iterable<int> { get iterator => throw 1; }", "class It {}", "class It implements Stream<int> { noSuchMethod(i) => 1; }", "class It extends Iterable<String> { get iterator => throw 1; }"], [""], ["void f(It i) { for (int x in i) {} }", "Future<void> f(It i) async { await for (int x in i) {} }", "final x = [...It()];"]),
    "super_calls": (["mixin Su on Sb { void g() { super.f(); } }", "mixin Su on Sb { void g() {} }", "mixin Su on Sb { void g() { super.f(); super.h(); } }"], ["abstract class Sb { void f(); void h() {} }", "class Sb { void f() {} void h() {} }", "abstract class Sb { void f() {} void h(); }"], ["class Sc extends Sb with Su { void f() {} void h() {} }", "abstract class Sd extends Sb with Su {}"]),
    "names": (["class Na { void m(int a) {} set s(int a) {} operator +(int a) => 1; }", "class Na { void m(int b) {} set s(int b) {} operator +(int b) => 1; }", "class Na { void m(covariant int a) {} set s(covariant int a) {} operator +(int a) => 2; }", "class Na { void m([int a = 1]) {} set s(int a) {} operator +(int a) => 1; }"], ["class Nb extends Na {}", "class Nb extends Na { void m(int a) {} }"], ["class Nc extends Na { void m(int a) {} set s(int a) {} operator +(int a) => 1; }", "class Nd extends Nb { void m(int a) {} }"]),
    # Circles.
    "circle_class": (A["Cy"], MID["Cz"], ["Object c = Cz(); class Cq extends Cz {}", "Cy y = Cz(); class Cr extends Cy {}"]),
    "circle_const": (A["cc"], MID["cm"], ["const a = cm; const b = cc;", "int x = cm; String y = cc;"]),
    "circle_infer": (A["ci"], MID["im"], ["int a = im; String b = ci;"]),
    "circle_alias": (A["ct"], MID["Tm"], ["Tm? c; Ct? d; int e = c ?? 1;", "Ct x = 1; Tm y = 1;"]),
    "circle_extension": (A["cx"], MID["Xm"], ["int a = Xm(1); int c = Xm(1).i;", "int b = Cx(1).i;", "Cx d = Xm(1); Xm e = Cx(1);"]),
    "circle_factory": (A["cf"], MID["Fm"], ["Fm a = Cf(); Cf b = Fm();", "class H extends Fm {}", "class H extends Cf {}"]),
    "circle_bound": (A["cb"], MID["Bm"], ["Bm? f; Cb? g;", "Cb<Bm> f = Cb(); Bm<Cb> g = Bm();"]),
    "circle_member": (A["cv"], MID["Vm"], ["int c = Vm().w; String d = Cv().w;", "class I extends Vm { get w => ''; }"]),
    "circle_mixin": (A["cm2"], MID["Mm"], ["Mc? e = Mm();", "class K with Mc {} class L extends Mm with Mc {}"]),
    "circle_default": (["class D1 { final x = D2().y; }", "class D1 { final int x = D2().y; }", "class D1 { final x = 1; }"], ["class D2 { final y = D1().x; }", "class D2 { final y = 1; }", "class D2 { var y = [D1().x]; }"], ["int x = D1().x; String y = D2().y;"]),
}
if only:
    CASES = {name: case for name, case in CASES.items() if name in only}

home = os.path.realpath(tempfile.mkdtemp(prefix="oma-pairs-"))
app = os.path.join(home, "app")


def put(path, text):
    file = os.path.normpath(os.path.join(app, path))
    os.makedirs(os.path.dirname(file), exist_ok=True)
    with open(file, "w", encoding="utf-8", newline="\n") as out:
        out.write(text)
    return file


def show(errors):
    return sorted(f"{one['code']} {one['location']['offset']}+{one['location']['length']} {one['severity']}: {one['message']}" for one in errors)


put("pubspec.yaml", "name: app\nenvironment:\n  sdk: ^3.10.0\n")
put("analysis_options.yaml", OPTIONS)
put("../meta/lib/meta.dart", META)
put("../meta/pubspec.yaml", "name: meta\n")
packages = [{"name": name, "rootUri": root, "packageUri": "lib/", "languageVersion": "3.10"} for name, root in (("app", "../"), ("meta", "../../meta"))]
put(".dart_tool/package_config.json", json.dumps({"configVersion": 2, "packages": packages}))


def with_directives(text, imports):
    """The directives of a form come first, then these imports for all others."""
    if text.startswith(("part of", "library", "@deprecated library", "@internal library")):
        return text + "\n" + ("" if text.startswith("part of") else imports)
    first = "".join(re.findall(r"(?:import|export|part) '[^']+'[^;]*;\s*", text))
    rest = text.replace(first, "") if first else text
    return imports + first + "\n" + rest


for name, (_, _, uses) in CASES.items():
    for number, text in enumerate(uses):
        put(f"lib/{name}/u{number}.dart", with_directives(text, "import 'a.dart';\nimport 'm.dart';\n") + "\n")


def write(name, state):
    forms, others, _ = CASES[name]
    put(f"lib/{name}/a.dart", with_directives(forms[state[0]], "import 'dart:async';\nimport 'package:meta/meta.dart';\nimport 'm.dart';\n") + "\n")
    put(f"lib/{name}/m.dart", with_directives(others[state[1]], "import 'a.dart';\n") + "\n")


def look(cache):
    server = Server(sdk, os.path.join(home, cache), app, plugins=False)
    said = server.folder(app)
    server.end()
    found = collections.defaultdict(dict)
    for path, errors in said.items():
        parts = os.path.relpath(path, app).split(os.sep)
        if parts[0] == "lib" and path.endswith(".dart"):
            found[parts[1]][parts[2]] = show(errors)
    return found


steps = {}
for name, (forms, others, _) in CASES.items():
    states = [(one, other) for one in range(len(forms)) for other in range(len(others))]
    steps[name] = [(one, other) for one in states for other in states if (one[0] == other[0]) != (one[1] == other[1])] or [(states[0], states[0])]
begin = time.monotonic()
right, after = {}, []
PART, PARTS = int(os.environ.get("PART", 0)), int(os.environ.get("PARTS", 1))
for number in range(PART, max(map(len, steps.values())), PARTS):
    now = {name: some[number % len(some)] for name, some in steps.items()}
    for name, (old, _) in now.items():
        write(name, old)
    found = look("cache")
    for name, (old, _) in now.items():
        assert right.setdefault((name, old), found[name]) == found[name], (name, old, right[name, old], found[name])
    for name, (_, new) in now.items():
        write(name, new)
    found = look("cache")
    after += [(name, old, new, found[name]) for name, (old, new) in now.items() if number < len(steps[name])]
    shutil.rmtree(os.path.join(home, "cache"), ignore_errors=True)
# What is right for a state that no step of this part began with.
while left := {name: new for name, _, new, _ in after if (name, new) not in right}:
    for name, state in left.items():
        write(name, state)
    found = look("cache")
    for name, state in left.items():
        right[name, state] = found[name]
    shutil.rmtree(os.path.join(home, "cache"), ignore_errors=True)
wrong = collections.defaultdict(list)
kinds = collections.Counter()
for name, old, new, found in after:
    for file in sorted(set(right[name, new]) | set(found)):
        said, truth = found.get(file) or [], right[name, new].get(file) or []
        if said != truth:
            # Is there an error somewhere else in the case that shows it?
            around = sorted({one.split()[0] for errors in found.values() for one in errors if re.search("recursive|cycle|itself|circular", one.split()[0])})
            for sign, some in (("too much", set(said) - set(truth)), ("missing", set(truth) - set(said))):
                for one in sorted(some):
                    kinds[f"{sign} {one.split()[0]}"] += 1
                    wrong[name].append(f"{file} {sign}: {one[:150]}   | a {old[0]}>{new[0]} m {old[1]}>{new[1]} | circle named: {around}")
print(f"=== Dart {version}: {len(after)} changes in {len(CASES)} cases, {len(right)} states, {sum(len(f) for s in right.values() for f in s.values())} findings of {len({one.split()[0] for s in right.values() for f in s.values() for one in f})} kinds, {time.monotonic() - begin:.0f} s")
print("out of date:", dict(kinds) or "nothing")
for name, some in wrong.items():
    print(f"--- {name}: {len(some)}")
    for one in some[:14]:
        print("   ", one)
shutil.rmtree(home, ignore_errors=True)
