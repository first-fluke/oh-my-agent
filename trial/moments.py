"""moments.py DART TREE ROUNDS PROGRAM... -- FOLDER...: what the check of a package costs, moment by moment

Each program has a cache of its own that `dart analyze` has filled. The order turns with every round.
"""
import collections
import json
import os
import re
import shutil
import statistics
import subprocess
import sys
import tempfile
import time

at = sys.argv.index("--")
dart, tree, rounds, programs, folders = sys.argv[1], sys.argv[2], int(sys.argv[3]), sys.argv[4:at], sys.argv[at + 1 :]
home = tempfile.mkdtemp(prefix="oma-moments-")


def run(command, cache, given=b""):
    """The seconds until the answer, the peak of memory in MB, and how many findings."""
    begin = time.monotonic()
    environment = dict(os.environ, OMA_CODE_DART=dart, ANALYZER_STATE_LOCATION_OVERRIDE=cache)
    process = subprocess.Popen(command, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, cwd=tree, env=environment)
    process.stdin.write(given)
    process.stdin.close()
    said, answer = None, 0
    for line in process.stdout:
        if line.startswith(b"{"):
            said, answer = json.loads(line), time.monotonic() - begin
    if os.name == "nt":
        process.wait()
        memory = 0
    else:
        memory = os.wait4(process.pid, 0)[2].ru_maxrss // 1024
        process.returncode = 0
    if not said:
        return answer, memory, "no answer"
    found = said.get("diagnostics", said.get("result", said.get("partial")))
    return answer, memory, len(found) if isinstance(found, list) else json.dumps(said)[:200]


def files(folder):
    for path, inner, names in os.walk(os.path.join(tree, folder)):
        inner[:] = [name for name in inner if not name.startswith(".")]
        for name in names:
            if name.endswith(".dart"):
                yield os.path.relpath(os.path.join(path, name), tree).replace(os.sep, "/")


for folder in folders:
    paths = sorted(files(folder))
    text = {path: open(os.path.join(tree, path), "rb").read() for path in paths}
    names = collections.Counter(os.path.basename(path) for path in paths)
    used = collections.Counter(name for one in text.values() for name in re.findall(rb"^(?:import|export) '(?:[^']*/)?([^'/]+)'", one, re.M))
    much = max((path for path in paths if names[os.path.basename(path)] == 1), key=lambda path: used[os.path.basename(path).encode()])
    few = [path for path in paths if text[path].count(b"\n") > 30]
    one = few[len(few) // 2]
    question = lambda some: json.dumps({"operation": "diagnostics", "severity": "info", "paths": some}).encode()
    analyze = [dart, "--suppress-analytics", "analyze", "--format=json", "--no-plugins", folder]
    ways = {"dart analyze": (analyze, lambda some: b"")}
    for program in programs:
        name, program = program.split("=", 1)
        ways[name] = ([program, "ask", "--project", tree], question)
    took = collections.defaultdict(lambda: collections.defaultdict(list))
    full = os.path.join(home, "full")
    shutil.rmtree(full, ignore_errors=True)
    os.makedirs(full)
    run(analyze, full)
    run(analyze, full)
    for name, (command, given) in ways.items():
        os.makedirs(os.path.join(home, name))
        took["with an empty cache"][name].append(run(command, os.path.join(home, name), given(paths)))
        shutil.rmtree(os.path.join(home, name))
        shutil.copytree(full, os.path.join(home, name))
        took["first, after dart analyze"][name].append(run(command, os.path.join(home, name), given(paths)))
        run(command, os.path.join(home, name), given(paths))

    def ask(moment, some, order):
        for name in order:
            command, given = ways[name]
            if some is not paths and name == "dart analyze":
                continue
            took[moment][name].append(run(command, os.path.join(home, name), given(some)))

    for number in range(rounds):
        order = list(ways)
        order = order[number % len(order) :] + order[: number % len(order)]
        ask("nothing changed", paths, order)
        ask("one file asked", [one], order)
        ask("20 files asked", few[:: max(1, len(few) // 20)][:20], order)
        for moment, path, added in (("a body changed", one, b"\nvoid _added%d() { print(%d); }\n"), (f"{os.path.basename(much)} changed, used in {used[os.path.basename(much).encode()]} files", much, b"\nint added%d = %d;\n")):
            with open(os.path.join(tree, path), "wb") as file:
                file.write(text[path] + added % (number, number))
            ask(moment, paths, order)
            if path is much:
                ask("then one file asked", [one], order)
            with open(os.path.join(tree, path), "wb") as file:
                file.write(text[path])
            # Everything knows the old state again.
            for name, (command, given) in ways.items():
                run(command, os.path.join(home, name), given(paths))
    print(f"## {folder}: {len(paths)} files, {os.cpu_count()} processors")
    for moment, by in took.items():
        print(f"  {moment}")
        for name, runs in by.items():
            seconds = [one[0] for one in runs]
            print(f"    {name:14} {statistics.median(seconds):6.2f} s  {max(one[1] for one in runs):5} MB   ({', '.join(f'{one:.2f}' for one in seconds)}), findings {sorted({str(one[2]) for one in runs})}", flush=True)
    for name in ways:
        shutil.rmtree(os.path.join(home, name), ignore_errors=True)
shutil.rmtree(home, ignore_errors=True)
