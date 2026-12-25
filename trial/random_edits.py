"""Does the server say the same about a folder, with what it has in its cache, as when it is asked for each file?

random_edits.py SDK SEED SECONDS

Every step puts one file of a small project into one of its states, and asks in both ways. Each way has a cache of its
own that lasts over all steps, as on the computer of a user.
"""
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
number = tuple(int(part) for part in version.split(".")[:2])
home = os.path.realpath(tempfile.mkdtemp(prefix="oma-random-"))
app = os.path.join(home, "app")

PUBSPEC = "name: app\nenvironment:\n  sdk: ^3.0.0\n"
LINTS = "linter:\n  rules:\n    - avoid_print\n    - depend_on_referenced_packages\n    - unreachable_from_main\n    - prefer_const_constructors\n    - always_use_package_imports\n    - overridden_fields\n    - annotate_overrides\n    - unnecessary_import\n    - library_private_types_in_public_api\n    - avoid_unused_constructor_parameters\n    - comment_references\n    - use_super_parameters\n"
STATES = {
    "pubspec.yaml": [PUBSPEC, PUBSPEC + "dependencies:\n  other:\n    path: ../other\n", PUBSPEC + "dev_dependencies:\n  other:\n    path: ../other\n"],
    "analysis_options.yaml": [
        LINTS,
        "linter:\n  rules: []\n",
        LINTS + "analyzer:\n  errors:\n    unused_import: error\n    avoid_print: ignore\n",
        LINTS + "analyzer:\n  language:\n    strict-casts: true\n",
        LINTS + "analyzer:\n  exclude: ['lib/shapes.dart']\n",
        None,
    ],
    "test/analysis_options.yaml": [None, "linter:\n  rules: [avoid_print]\n", "include: ../analysis_options.yaml\n"],
    # A library of three files. What one of them needs, another one has.
    "lib/whole.dart": [
        "import 'dart:math';\nimport 'dart:convert';\n\npart 'one.dart';\npart 'two.dart';\n\nint _shared() => 1;\nint _other = 2;\nvoid main() { one(); two(); }\n",
        "import 'dart:math';\n\npart 'one.dart';\npart 'two.dart';\n\nint _shared() => 1;\nvoid main() { one(); }\n",
        "import 'dart:math';\n\npart 'one.dart';\n\nint _shared() => 1;\nint _other = 2;\nvoid main() { one(); }\n",
    ],
    "lib/one.dart": [
        "part of 'whole.dart';\n\nint one() => max(_shared(), 2);\n",
        "part of 'whole.dart';\n\nint one() => 3;\n",
        "part of 'whole.dart';\n\nint one() => _other;\n",
        "part of 'whole.dart';\n\nString one() => jsonEncode(_shared());\n",
    ],
    "lib/two.dart": [
        "part of 'whole.dart';\n\nint two() { var x = min(1, 2); return x; }\n",
        "part of 'whole.dart';\n\nint two() { var x = 1; return 2; }\n",
        "part of 'whole.dart';\n\nint two() => _other + _shared();\n",
        None,
    ],
    # Something that others use, in several forms.
    "lib/shapes.dart": [
        "class Shape {\n  final int size;\n  const Shape(this.size);\n  int area() => size;\n}\nclass Round extends Shape { const Round() : super(1); }\nconst big = Shape(3);\n",
        "class Shape {\n  final int size;\n  const Shape(this.size);\n  int area() => size * 2;\n}\nclass Round extends Shape { const Round() : super(2); }\nconst big = Shape(3);\n",
        "class Shape {\n  final String size;\n  Shape(this.size);\n  @deprecated\n  int area() => 1;\n}\nclass Round extends Shape { Round() : super(''); }\nfinal big = Shape('');\n",
        "abstract class Shape {\n  int get size;\n  int area();\n}\nsealed class Round implements Shape {}\n",
        "class Shape {\n",
        None,
    ],
    "lib/uses.dart": [
        "import 'more.dart';\n\nint uses(Shape s) => s.area() + s.size;\nfinal x = Shape(1);\nclass Mine extends Shape { Mine() : super(1); int area() => 2; }\n",
        "import 'more.dart';\nimport 'shapes.dart';\n\nint uses(Shape s) => s.area();\nfinal x = Round();\n",
        "import 'more.dart' show Shape;\n\n/// See [Round] and [Shape].\nint uses(Shape s) => switch (s) { Shape(size: 1) => 1, _ => 2 };\n",
    ],
    "lib/more.dart": [
        "export 'shapes.dart';\nexport 'gone.dart';\n",
        "export 'shapes.dart' hide Round;\n",
        "import 'shapes.dart';\nclass Shape {}\n",
        "export 'gone.dart';\n",
    ],
    # A file that comes and goes.
    "lib/gone.dart": [None, "", "int gone = 1;\n", "class Round {}\n", "library gone;\nint _private = 1;\n", "part of 'whole.dart';\n"],
    "lib/asks.dart": [
        "import 'gone.dart';\n",
        "import 'gone.dart';\nint asks = gone;\n",
        "import 'gone.dart' if (dart.library.io) 'shapes.dart';\nimport 'package:other/other.dart';\nint asks = other;\n",
        "import 'package:other/other.dart';\nimport 'package:other/src/deep.dart';\nint asks = deep(other);\n",
        "part 'gone.dart';\n",
    ],
    "lib/mix.dart": [
        "mixin Loud { void say() => print('x'); }\nclass Base { void say() {} }\n",
        "mixin Loud on Base { void say() { super.say(); } }\nclass Base { void say() {} }\n",
        "mixin Loud on Base { void say() { super.say(); } }\nabstract class Base { void say(); }\n",
    ],
    "lib/mixed.dart": ["import 'mix.dart';\n\nclass All extends Base with Loud {}\nvoid all() => All().say();\n"],
    "test/a_test.dart": [
        "import 'package:app/uses.dart';\nimport 'package:app/shapes.dart';\n\nvoid main() { print(uses(Shape(1))); }\n",
        "import '../lib/uses.dart';\n\nvoid main() { print(x); }\n",
    ],
    "../other/lib/other.dart": ["int other = 1;\n", "String other = '';\n", "export 'src/deep.dart';\nint other = 1;\n"],
    "../other/lib/src/deep.dart": ["int deep(int x) => x;\n", "@Deprecated('no')\nint deep(int x) => x;\n", None],
    "../other/pubspec.yaml": ["name: other\n"],
}


def put(path, text):
    file = os.path.normpath(f"{app}/{path}")
    os.makedirs(os.path.dirname(file), exist_ok=True)
    if text is None:
        if os.path.exists(file):
            os.remove(file)
        return
    with open(file, "w", encoding="utf-8", newline="\n") as out:
        out.write(text)


def show(errors):
    if errors is None:
        return None
    return sorted(
        f"{one['location']['offset']}+{one['location']['length']} {one['severity']} {one['code']}: {one['message']}" for one in errors
    )


packages = [
    {"name": "app", "rootUri": "../", "packageUri": "lib/", "languageVersion": "3.0"},
    {"name": "other", "rootUri": "../../other", "packageUri": "lib/", "languageVersion": "3.0"},
]
put(".dart_tool/package_config.json", json.dumps({"configVersion": 2, "packages": packages}))
choose = random.Random(seed)
now = {path: 0 for path in STATES}
for path, states in STATES.items():
    put(path, states[0])
begin, steps, different, silent, findings = time.monotonic(), 0, 0, 0, 0
last = "the beginning"
while time.monotonic() - begin < seconds:
    ways = []
    for way in ("folder", "files"):
        os.makedirs(os.path.join(home, way), exist_ok=True)
        server = Server(sdk, os.path.join(home, way), app, plugins=number < (3, 12))
        asked = [os.path.normpath(f"{app}/{path}") for path in STATES if path.endswith(".dart") and not path.startswith("..")]
        asked = [path for path in asked if os.path.exists(path)]
        if way == "folder":
            ways.append(server.folder(app))
        else:
            # Every group of options with a root of its own, as oma-code asks.
            tests = [path for path in asked if f"{os.sep}test{os.sep}" in path]
            others = [path for path in asked if path not in tests]
            ways.append(server.files(others) | server.files(tests))
        server.end()
    folder, files = ways
    steps += 1
    for path in asked:
        said, right = show(folder.get(path)), show(files[path])
        findings += len(right or [])
        if said is None:
            silent += 1
        elif said != right:
            different += 1
            print(f"Dart {version}, seed {seed}, step {steps}, after {last}: {os.path.relpath(path, app)}")
            for one in sorted(set(said) - set(right or [])):
                print(f"    only of the folder: {one[:150]}")
            for one in sorted(set(right or []) - set(said)):
                print(f"    only when asked:    {one[:150]}")
    path = choose.choice([path for path, states in STATES.items() if len(states) > 1])
    state = choose.randrange(len(STATES[path]))
    put(path, STATES[path][state])
    last = f"{path} [{state}]"
print(f"Dart {version}, seed {seed}: {steps} steps, {findings} findings, {different} files with others, {silent} times nothing said")
shutil.rmtree(home, ignore_errors=True)
