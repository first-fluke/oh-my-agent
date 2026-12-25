"""Is what the server takes from its cache still right after a change in another library?

random_meaning.py SDK SEED SECONDS

One library declares many things, a second one passes them on, and small ones use one each. Every step changes some
declarations. The folder with a cache that lasts over all steps is compared with a server that has an empty cache.
"""
import collections
import json
import os
import random
import shutil
import sys
import tempfile
import time

from server import Server

sdk, seed, seconds = sys.argv[1], int(sys.argv[2]), float(sys.argv[3])
version = open(f"{sdk}/version").read().strip()
home = os.path.realpath(tempfile.mkdtemp(prefix="oma-meaning-"))
app = os.path.join(home, "app")

from forms import A, META, MID, OPTIONS

A_HEAD = "import 'dart:async';\nimport 'package:meta/meta.dart';\nimport 'mid.dart' show Cz, cm, im, Tm, Xm, Fm, Bm, Vm, Mm;\n"
# Each of these is a library of its own.
USES = {
    "const": "import 'a.dart';\nconst m = 1 ~/ n;\n",
    "const_chain": "import 'mid.dart';\nconst m = 1 ~/ mn;\n",
    "const_case": "import 'a.dart';\nint c(int x) { switch (x) { case 0: return 1; case n: return 2; } return 3; }\n",
    "enum": "import 'a.dart';\nint e(E x) => switch (x) { E.a => 1, E.b => 2 };\n",
    "enum_old": "import 'a.dart';\nvoid e(E x) { switch (x) { case E.a: print(1); case E.b: print(2); } }\n",
    "enum_mid": "import 'mid.dart';\nint e(E x) => switch (x) { E.a => 1, E.b => 2 };\n",
    "sealed": "import 'a.dart';\nint s(S x) => switch (x) { S1() => 1 };\n",
    "sealed_deep": "import 'a.dart';\nint s(({S a, bool b}) x) => switch (x) { (a: S1(), b: _) => 1 };\n",
    "deprecated": "import 'a.dart';\nvoid use() => d();\n",
    "deprecated_doc": "import 'a.dart';\n/// See [d], [Mid] and [E].\nvoid use() {}\nS? x;\n",
    "shown": "import 'a.dart' show d, E;\nE? x;\n",
    "value": "import 'a.dart';\nint x = v;\n",
    "value_check": "import 'a.dart';\nbool x = v == null;\nbool y = v == 'a';\n",
    "value_chain": "import 'mid.dart';\nint x = mv;\n",
    "value_infer": "import 'mid.dart';\nfinal x = mv;\nvoid f() { for (final y in x) { print(y); } }\n",
    "never": "import 'a.dart';\nint g(bool x) { if (x) { return 1; } stop(); }\nint h() { stop(); return 1; }\n",
    "override": "import 'a.dart';\nclass Q extends P { @override void m(int a) {} }\n",
    "override_none": "import 'a.dart';\nclass Q extends P { void m(int a) {} }\n",
    "implement": "import 'a.dart';\nclass Q implements P {}\n",
    "outside": "import 'a.dart';\nvoid q(P p) { p.m(1); }\n",
    "alias": "import 'a.dart';\nT t = 1;\n",
    "alias_generic": "import 'a.dart';\nList<T> t = [1];\nvoid f(T x) { if (x is int) { print(x + 1); } }\n",
    "extension": "import 'a.dart';\nint x = 1.dbl;\n",
    "extension_type": "import 'a.dart';\nint x = I(1);\nconst y = I(2);\n",
    "generic": "import 'a.dart';\nG<int> g = G();\nclass H extends G<num> {}\n",
    "named": "import 'a.dart';\nvoid f() { dv(); dv(a: 1); }\n",
    "modifier": "import 'a.dart';\nclass B1 extends B0 {}\n",
    "modifier_impl": "import 'a.dart';\nclass B1 implements B0 {}\nclass B2 with B0 {}\n",
    "const_class": "import 'a.dart';\nfinal c = C0();\nconst e = C0();\nconst s = {C0(): 1};\n",
    "future": "import 'a.dart';\nvoid f() async { fu(); await fu(); }\nvoid g() { fu(); }\n",
    "setter": "import 'a.dart';\nvoid f() { p = 2; p++; print(p); }\n",
    "static": "import 'a.dart';\nint x = St.s;\nint y(St s) => s.s;\n",
    "record": "import 'a.dart';\nString f(R x) => x.b;\nint g(R x) { final (:a, :b) = x; return a; }\n",
    "call": "import 'a.dart';\nint x = Ca()();\nint Function() y = Ca();\n",
    "inherited": "import 'mid.dart';\nint x = Mid().inh();\n",
    "inherited_override": "import 'mid.dart';\nclass M2 extends Mid { @override int inh() => 3; }\n",
    "inferred": "import 'mid.dart';\nint x = Inf1().z();\n",
    "promoted": "import 'a.dart';\nint f(F f) => f.x != null ? f.x : 0;\nint g(F f) => f.x!;\n",
    "mixin": "import 'a.dart';\nclass K extends Object with M {}\nint x = K().mm();\n",
    "nullable": "import 'a.dart';\nint x = nn();\nint y = nn()!;\nint z = nn() ?? 1;\nvoid f() => nn().abs();\n",
    "cycle": "import 'mid.dart';\nObject c = Cz();\nclass Cq extends Cz {}\n",
    "nsm": "import 'mid.dart';\nint x = Nsm1().a();\nclass Nq extends Nsm1 {}\n",
    "pattern": "import 'a.dart';\nint f(Object o) => switch (o) { F(x: int y) => y, St() => 1, Base0(:final inh) => 2, _ => 3 };\n",
    "hidden": "import 'a.dart' hide Ca, d;\nimport 'mid.dart';\nE? e;\nMid? m;\nvoid f() => d();\n",
    "exports": "export 'a.dart';\nexport 'mid.dart';\nclass Q {}\n",
    "through": "import 'exports.dart';\nE? e;\nMid? m;\nint x = v;\n",
    "circle_const": "import 'mid.dart';\nimport 'a.dart';\nconst a = cm;\nconst b = cc;\n",
    "circle_type": "import 'mid.dart';\nimport 'a.dart';\nint a = im;\nString b = ci;\nTm? c;\nCt? d;\nint e = c ?? 1;\n",
    "circle_extension": "import 'mid.dart';\nimport 'a.dart';\nint a = Xm(1);\nint b = Cx(1).i;\n",
    "circle_class": "import 'mid.dart';\nimport 'a.dart';\nFm a = Cf();\nCf b = Fm();\nint c = Vm().w;\nString d = Cv().w;\nMc? e = Mm();\nBm? f;\nCb? g;\nclass H extends Fm {}\nclass I extends Vm { get w => ''; }\n",
    "ignored": "import 'a.dart';\n// ignore: unused_element, invalid_assignment\nint x = v;\n// ignore: deprecated_member_use\nvoid f() => d();\n",
}


def put(path, text):
    file = os.path.normpath(f"{app}/{path}")
    os.makedirs(os.path.dirname(file), exist_ok=True)
    with open(file, "w", encoding="utf-8", newline="\n") as out:
        out.write(text)


def show(errors):
    if errors is None:
        return None
    # oma-code shows neither the notes beside a finding nor how to correct it.
    return sorted(f"{one['location']['offset']}+{one['location']['length']} {one['severity']} {one['code']}: {one['message']}" for one in errors)


put("pubspec.yaml", "name: app\nenvironment:\n  sdk: ^3.10.0\n")
put("analysis_options.yaml", OPTIONS)
put("../meta/lib/meta.dart", META)
put("../meta/pubspec.yaml", "name: meta\n")
packages = [
    {"name": "app", "rootUri": "../", "packageUri": "lib/", "languageVersion": "3.10"},
    {"name": "meta", "rootUri": "../../meta", "packageUri": "lib/", "languageVersion": "3.10"},
]
put(".dart_tool/package_config.json", json.dumps({"configVersion": 2, "packages": packages}))
for name, text in USES.items():
    put(f"lib/{name}.dart", text)
choose = random.Random(seed)
state = {"a": dict.fromkeys(A, 0), "mid": dict.fromkeys(MID, 0)}


def write():
    put("lib/a.dart", A_HEAD + "\n".join(forms[state["a"][name]] for name, forms in A.items()) + "\n")
    put("lib/mid.dart", "\n".join(forms[state["mid"][name]] for name, forms in MID.items()) + "\n")


write()
begin, steps, different, silent, findings, seen, wrong = time.monotonic(), 0, 0, 0, 0, set(), collections.Counter()
last = "the beginning"
paths = [os.path.normpath(f"{app}/lib/{name}.dart") for name in [*USES, "a", "mid"]]
while time.monotonic() - begin < seconds:
    server = Server(sdk, os.path.join(home, "lasting"), app, plugins=False)
    folder = server.folder(app)
    server.end()
    fresh = os.path.join(home, "fresh")
    server = Server(sdk, fresh, app, plugins=False)
    files = server.files(paths)
    server.end()
    shutil.rmtree(fresh, ignore_errors=True)
    steps += 1
    for path in paths:
        said, right = show(folder.get(path)), show(files[path])
        findings += len(right or [])
        seen.update(line.split()[2] for line in right or [])
        if said is None:
            silent += 1
        elif said != right:
            different += 1
            wrong.update(f"{sign}{one.split()[2]}" for sign, some in (("+", set(said) - set(right or [])), ("-", set(right or []) - set(said))) for one in some)
            print(f"Dart {version}, seed {seed}, step {steps}, after {last}: {os.path.relpath(path, app)}")
            for one in sorted(set(said) - set(right or [])):
                print(f"    only of the folder: {one[:260]}")
            for one in sorted(set(right or []) - set(said)):
                print(f"    only when asked:    {one[:260]}")
    changes = []
    for _ in range(choose.choice([1, 1, 2, 3])):
        file, forms = choose.choice([("a", A), ("a", A), ("a", A), ("mid", MID)])
        name = choose.choice(list(forms))
        state[file][name] = choose.randrange(len(forms[name]))
        changes.append(f"{name} [{state[file][name]}]")
    write()
    last = ", ".join(changes)
print(f"Dart {version}, seed {seed}: {steps} steps, {findings} findings of {len(seen)} kinds, {different} files with others, {silent} times nothing said; {dict(wrong)}")
shutil.rmtree(home, ignore_errors=True)
