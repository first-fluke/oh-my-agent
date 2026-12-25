"""Is the answer of the program about a whole package right after random changes?

random_program.py DART PROGRAM SEED SECONDS [few]

The project has the libraries of random_meaning.py and of random_edits.py, and so many other files that the program
looks at the folder as a whole. Its cache lasts over all steps. What is right comes from the same program with an empty
cache, asked about these files alone: then the server works on each of them anew.
"""
import collections
import json
import os
import random
import re
import shutil
import subprocess
import sys
import tempfile
import time

from forms import A, META, MID, OPTIONS

here = os.path.dirname(os.path.abspath(__file__))
dart, program, seed, seconds = sys.argv[1], sys.argv[2], int(sys.argv[3]), float(sys.argv[4])
# Asked only about the libraries, the program does not look at the folder. Its cache lasts all the same.
FEW = len(sys.argv) > 5


def constant(file, name):
    """What another script gives this name, without running the script."""
    text = open(os.path.join(here, file), encoding="utf-8").read()
    names = {}
    for one in ("PUBSPEC", "LINTS", "A_HEAD", name):
        if found := re.search(rf"^{one} = .*?(?=^\S(?<![\]}})]))", text, re.S | re.M):
            exec(found[0], names)
    return names[name]


USES = constant("random_meaning.py", "USES")
A_HEAD = constant("random_meaning.py", "A_HEAD")
STATES = constant("random_edits.py", "STATES")
# The options are those of the first script and of the second one together, in their forms.
STATES["analysis_options.yaml"] = [
    OPTIONS,
    OPTIONS + "    - avoid_print\n    - always_use_package_imports\n",
    OPTIONS.replace("strict-inference: true", "strict-casts: true"),
    None,
]
# What a comment imports.
STATES["lib/told.dart"] = ["/// @docImport 'shapes.dart';\nlibrary;\n\n/// See [Shape] and [Round].\nint told = 1;\n"]

home = os.path.realpath(tempfile.mkdtemp(prefix="oma-program-"))
app = os.path.join(home, "app")


def put(path, text):
    file = os.path.normpath(f"{app}/{path}")
    os.makedirs(os.path.dirname(file), exist_ok=True)
    if text is None:
        if os.path.exists(file):
            os.remove(file)
        return
    with open(file, "w", encoding="utf-8", newline="\n") as out:
        out.write(text)


def configure(version):
    names = (("app", "../"), ("meta", "../../meta"), ("other", "../../other"))
    packages = [{"name": name, "rootUri": root, "packageUri": "lib/", "languageVersion": version} for name, root in names]
    put(".dart_tool/package_config.json", json.dumps({"configVersion": 2, "packages": packages}))


VERSIONS = ["3.10", "3.10", "3.0", "2.19"]
put("../meta/lib/meta.dart", META)
put("../meta/pubspec.yaml", "name: meta\n")
configure(VERSIONS[0])
for name, text in USES.items():
    put(f"lib/uses/{name}.dart", re.sub(r"'(a|mid|exports)\.dart'", r"'../\1.dart'" if name != "through" else r"'\1.dart'", text))
for path, states in STATES.items():
    put(path, states[0])
others = [f"lib/many/m{number}.dart" for number in range(100)]
for path in others:
    put(path, "int m = 1;\n")
choose = random.Random(seed)
state = {"a": dict.fromkeys(A, 0), "mid": dict.fromkeys(MID, 0)}


def write():
    put("lib/a.dart", A_HEAD + "\n".join(forms[state["a"][name]] for name, forms in A.items()) + "\n")
    put("lib/mid.dart", "\n".join(forms[state["mid"][name]] for name, forms in MID.items()) + "\n")


def ask(cache, paths):
    environment = dict(os.environ, OMA_CODE_DART=dart, ANALYZER_STATE_LOCATION_OVERRIDE=os.path.join(home, cache))
    question = json.dumps({"operation": "diagnostics", "severity": "info", "paths": paths})
    begin = time.monotonic()
    said = subprocess.run([program, "ask", "--project", app], input=question.encode(), stdout=subprocess.PIPE, env=environment)
    said = json.loads(said.stdout)
    found = said.get("result", said.get("partial"))
    if not isinstance(found, list):
        raise SystemExit(f"no answer: {json.dumps(said)[:600]}")
    return [json.dumps(one, sort_keys=True) for one in found], said, time.monotonic() - begin


write()
subprocess.run(["git", "init", "-q", app], check=True)
begin, steps, wrong, findings, whole, alone = time.monotonic(), 0, 0, 0, 0, 0
kinds, seen = collections.Counter(), set()
last = "the beginning"
while time.monotonic() - begin < seconds:
    asked = [f"lib/uses/{name}.dart" for name in USES] + ["lib/a.dart", "lib/mid.dart"]
    asked += [path for path in STATES if path.endswith(".dart") and not path.startswith("..")]
    asked = [path for path in asked if os.path.exists(f"{app}/{path}")]
    said, answer, took = ask("lasting", asked if FEW else asked + others)
    whole += took
    right, truth, took = ask("fresh", asked)
    alone += took
    shutil.rmtree(os.path.join(home, "fresh"), ignore_errors=True)
    steps += 1
    findings += len(right)
    seen.update(re.findall(r'"code": "(\w+)"', " ".join(right)))
    status = lambda one: (one["status"], sorted(json.dumps(x, sort_keys=True) for x in one.get("open", [])))
    if sorted(said) != sorted(right) or status(answer) != status(truth):
        wrong += 1
        print(f"seed {seed}, step {steps}, after {last}: NOT THE SAME, {status(answer)} {status(truth)}"[:700])
        for sign, some in (("+", collections.Counter(said) - collections.Counter(right)), ("-", collections.Counter(right) - collections.Counter(said))):
            for one in some.elements():
                kinds[sign + json.loads(one).get("code", "?")] += 1
                print(f"    {'only of the folder' if sign == '+' else 'only when asked   '}: {one[:300]}")
    changes = []
    for _ in range(choose.choice([1, 1, 2, 3])):
        what = choose.choice(["a", "a", "a", "mid", "file", "file", "version"])
        if what == "file":
            path = choose.choice([path for path, states in STATES.items() if len(states) > 1])
            number = choose.randrange(len(STATES[path]))
            put(path, STATES[path][number])
            changes.append(f"{path} [{number}]")
        elif what == "version":
            version = choose.choice(VERSIONS)
            configure(version)
            changes.append(f"version {version}")
        else:
            forms = A if what == "a" else MID
            name = choose.choice(list(forms))
            state[what][name] = choose.randrange(len(forms[name]))
            changes.append(f"{name} [{state[what][name]}]")
    write()
    last = ", ".join(changes)
print(
    f"{'few files' if FEW else 'whole folder'}, seed {seed}: {steps} steps, {findings} findings of {len(seen)} kinds, {wrong} answers that are not the same {dict(kinds)}; "
    f"{whole / steps:.1f} s for the folder, {alone / steps:.1f} s for each file with an empty cache"
)
shutil.rmtree(home, ignore_errors=True)
