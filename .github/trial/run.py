"""What one job of the trial does. The programs lie in programs/, results go to out/.

    run.py tests                          all tests of the crate
    run.py set <1|2|3|4|5|6> <part>/<of>      a generated project, with the program of this branch and with that of main
    run.py known <repository> <rounds>    the known questions about references and definitions in TypeScript, both programs in turns
    run.py real <repository> <part>/<of>  the members behind a test in a real repository, with both programs
    run.py mutants <part>/<of>            each mutant of mutants.py: which test notices it?
    run.py trace <repository> <id,id,…>   what both versions do for these questions, step by step
"""
import collections, gzip, json, os, pathlib, re, statistics, subprocess, sys, tempfile, time
ROOT = pathlib.Path(__file__).resolve().parents[2]
CRATE, CHECK, PROGRAMS, OUT = ROOT / "crates/oma-code-typescript", ROOT / "crates/check", ROOT / "programs", ROOT / "out"
OUT.mkdir(exist_ok=True)

def say(*words):
    line = " ".join(map(str, words)); print(line, flush=True)
    if os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(os.environ["GITHUB_STEP_SUMMARY"], "a") as file: file.write(line + "\n\n")

def tests():
    done = subprocess.run([PROGRAMS / "tests-head", "--test-threads=4", "--skip", "walk::tests::tried"], cwd=CRATE, capture_output=True, text=True)
    (OUT / "tests.txt").write_text(done.stdout + done.stderr)
    say(*[line for line in done.stdout.splitlines() if line.startswith("test result") or line.endswith("FAILED")])
    print(done.stdout[-20000:])
    return done.returncode

def set_(number, part):
    project = pathlib.Path(tempfile.mkdtemp()) / "project.txt"
    subprocess.run([sys.executable, ROOT / f".github/trial/make{number}.py", project], check=True)
    words = "label" if number != "3" else "label,text,message,value,one,v,more"
    names, code = {}, 0
    for program in ("head", "base"):
        out = OUT / f"set-{number}-{part.replace('/', '-of-')}-{program}.txt"
        env = {**os.environ, "TRIAL_PROJECT": str(project), "TRIAL_PART": part, "TRIAL_WORDS": words, "TRIAL_OUT": str(out)}
        begin = time.monotonic()
        done = subprocess.run([PROGRAMS / f"tests-{program}", "walk::tests::tried", "--exact", "--nocapture", "--test-threads=1"], cwd=CRATE, env=env, capture_output=True, text=True)
        if done.returncode: code = 1; say(program, "FAILED", done.stdout[-3000:], done.stderr[-3000:]); continue
        rows = [line.split("\t", 2) for line in out.read_text().splitlines() if not line.startswith("\t")]
        names[program] = {(level, name): outcome for level, outcome, name in rows}
        count = collections.Counter((level, outcome) for level, outcome, _ in rows)
        say(f"{program} ({time.monotonic() - begin:.0f} s):", ", ".join(f"{level} {outcome} {n}" for (level, outcome), n in sorted(count.items())))
    if len(names) == 2:
        good = ("Right", "Unknown", "Doubted")
        for key, outcome in names["head"].items():
            before = names["base"].get(key)
            if outcome not in good or before != outcome and before == "Right": print(before, "->", outcome, *key)
    return code

def real(repo, part):
    names, code = {}, 0
    for program in ("head", "base"):
        out = OUT / f"real-{repo}-{part.replace('/', '-of-')}-{program}.txt"
        env = {**os.environ, "TRIAL_ROOT": str(pathlib.Path(os.environ["TREES"]) / repo), "TRIAL_PART": part, "TRIAL_OUT": str(out)}
        begin = time.monotonic()
        done = subprocess.run([PROGRAMS / f"real-{program}", "walk::tests::real", "--exact", "--nocapture", "--test-threads=1"], cwd=CRATE, env=env, capture_output=True, text=True)
        if done.returncode: code = 1; say(program, "FAILED", done.stdout[-3000:], done.stderr[-3000:]); continue
        rows = [line.split("\t", 2) for line in out.read_text().splitlines() if not line.startswith("\t")]
        names[program] = {(level, name): outcome for level, outcome, name in rows}
        count = collections.Counter((level, outcome) for level, outcome, _ in rows)
        say(f"{program} ({time.monotonic() - begin:.0f} s):", ", ".join(f"{level} {outcome} {n}" for (level, outcome), n in sorted(count.items())))
        if program == "head": print(done.stdout[-3000:])
    if len(names) == 2:
        for key, outcome in names["head"].items():
            before = names["base"].get(key)
            if outcome in ("Wrong", "Part", "Nothing") or before not in (None, outcome): print(before, "->", outcome, *key)
        for key in names["base"].keys() - names["head"].keys(): print("only before:", names["base"][key], *key)
    return code

def known(repo, rounds):
    sys.path.insert(0, str(CHECK))
    import wire
    root = pathlib.Path(os.environ["TREES"]) / repo
    class Tree:
        def text(self, path): return (root / path).read_text(encoding="utf-8", errors="replace")
    questions = [q for q in json.load(gzip.open(CHECK / "questions.json.gz"))["questions"] if q["repo"] == repo and q["lang"] == "ts" and q["kind"] in ("references", "definition")]
    names = ("base", "head")
    def ask(name, text):
        with tempfile.TemporaryFile() as given, tempfile.TemporaryFile() as got, tempfile.TemporaryFile() as error:
            given.write(text); given.seek(0); begin = time.monotonic()
            process = subprocess.Popen([PROGRAMS / f"oma-code-{name}", "ask"], stdin=given, stdout=got, stderr=error, cwd=root)
            _, status, used = os.wait4(process.pid, 0); ms = (time.monotonic() - begin) * 1000
            process.returncode = os.waitstatus_to_exitcode(status)
            got.seek(0); error.seek(0); said = got.read()
            assert said, error.read()[-2000:]
            return {"ms": ms, "cpu": (used.ru_utime + used.ru_stime) * 1000, "mb": used.ru_maxrss / 1024, "said": json.loads(said)}
    rows, other = {}, 0
    for question in questions:
        text = json.dumps(wire.form(question, Tree())).encode(); got = {name: [] for name in names}
        for turn in range(int(rounds)):
            for name in names if turn % 2 else names[::-1]: got[name].append(ask(name, text))
        row = {name: {key: min(one[key] for one in all_) for key in ("ms", "cpu", "mb")} | {"said": all_[0]["said"], "steady": all(one["said"] == all_[0]["said"] for one in all_)} for name, all_ in got.items()}
        row["is_same"] = row["base"]["said"] == row["head"]["said"]
        if not row["is_same"]: other += 1; print("ANOTHER ANSWER", question["id"], question.get("name") or question.get("ident"), json.dumps(row["base"]["said"])[:1500], "\n      ", json.dumps(row["head"]["said"])[:1500], flush=True)
        else:
            for name in names: row[name].pop("said")
        rows[question["id"]] = row | {"name": question.get("name") or question.get("ident"), "kind": question["kind"], "tags": question.get("tags")}
    (OUT / f"known-{repo}.json").write_text(json.dumps(rows))
    for name in names:
        cpu = [row[name]["cpu"] for row in rows.values()]
        say(f"{repo} {name}: {len(cpu)} questions, CPU {sum(cpu) / 1000:.1f} s, median {statistics.median(cpu):.0f} ms; {sum(row[name]['ms'] for row in rows.values()) / 1000:.1f} s, median {statistics.median(row[name]['ms'] for row in rows.values()):.0f} ms; most {max(row[name]['mb'] for row in rows.values()):.0f} MB")
    say(repo, other, "other answers;", sum(not row[name]["steady"] for row in rows.values() for name in names), "that change from round to round")
    change = lambda row: row["head"]["cpu"] - row["base"]["cpu"]
    for id, row in sorted(rows.items(), key=lambda item: -abs(change(item[1])))[:25]: print(f"  {id} {row['name'][:40]:40} {row['base']['cpu']:6.0f} -> {row['head']['cpu']:6.0f} ms CPU")
    return 0

def mutants(part):
    space = {}; exec((ROOT / ".github/trial/mutants.py").read_text(), space)
    number, of = map(int, part.split("/"))
    env = {**os.environ, "CARGO_INCREMENTAL": "1", "CARGO_PROFILE_DEV_DEBUG": "0", "CARGO_PROFILE_TEST_DEBUG": "0"}
    def build():
        done = subprocess.run(["cargo", "test", "--locked", "--no-run", "-p", "oma-code-typescript"], cwd=ROOT / "crates", env=env, capture_output=True, text=True)
        found = re.search(r"Executable unittests src/lib.rs \((.*)\)", done.stderr)
        return (ROOT / "crates" / found.group(1) if done.returncode == 0 and found else None), done.stderr
    known = set()
    def run(program, *which, limit=600):
        """What fails, or nothing. Tests that fail without a mutant do not count."""
        try: done = subprocess.run([program, *which, "--test-threads=4", "--skip", "walk::tests::tried"], cwd=CRATE, env=env, capture_output=True, text=True, timeout=limit)
        except subprocess.TimeoutExpired: return "too long"
        failed = set(re.findall(r"^test (\S+) .*FAILED$", done.stdout, re.M))
        if not program_is_whole: known.update(failed)
        if not failed - known: return "no test has this name" if "running 0 tests" in done.stdout else None
        lines = [line.strip() for line in done.stdout.splitlines()]
        return next((line for line in lines if re.search(r" at src/|^(Files|Library|Browser|Everything) (Wrong|Part|Missing|Nothing) |assert|left:", line)), "fails")[:200]
    program, error = build()
    if not program: say("NO BUILD without a mutant", error[-3000:]); return 1
    program_is_whole = False
    if by := run(program): say("NO SUCH TEST", by)
    if known: say("FAIL WITHOUT A MUTANT", *sorted(known))
    program_is_whole = True
    for test in space["TESTS"]:
        if by := run(program, test): say("WITHOUT A MUTANT", test, by)
    left = []
    for name, file, old, new in space["ALL"][number - 1 :: of]:
        path = CRATE / "src" / file; text = path.read_text(); begin = time.monotonic()
        if text.count(old) != 1: say(f"NOT THERE ONCE ({text.count(old)}): {name}"); left.append(name); continue
        path.write_text(text.replace(old, new))
        try:
            program, error = build()
            if not program: say(f"no build: {name}: {re.search(r'^error.*', error, re.M).group(0)[:200]}"); left.append(name); continue
            by = next((f"{test}: {found}" for test in space["TESTS"] if (found := run(program, test))), None)
            # Only what these tests miss is worth the time of all tests.
            by = by or (f"another test: {found}" if (found := run(program, limit=1500)) else None)
            say(f"{'caught' if by else 'SURVIVED'}: {name} ({time.monotonic() - begin:.0f} s) {by or ''}")
            if not by: left.append(name)
        finally: path.write_text(text)
    say(f"{part}: {len(left)} left: {left}")
    return 0

def trace(repo, ids):
    root = pathlib.Path(os.environ["TREES"]) / repo
    questions = {q["id"]: q for q in json.load(gzip.open(CHECK / "questions.json.gz"))["questions"]}
    programs = {}
    for name, commit in (("base", os.environ["BASE"]), ("head", "HEAD")):
        source, mine = pathlib.Path(tempfile.mkdtemp()), pathlib.Path(tempfile.mkdtemp())
        subprocess.run(f"git fetch --quiet --depth 1 origin {commit}; git archive {commit} crates | tar x -C {source}" if name == "base" else f"git archive HEAD crates | tar x -C {source}", shell=True, check=True, cwd=ROOT)
        for one in ("instrument.py", "cost2.rs"): (mine / one).write_text((ROOT / ".github/trial/trace" / one).read_text())
        subprocess.run([sys.executable, mine / "instrument.py"], env={**os.environ, "W": str(source), "MINE": str(mine)}, check=True)
        env = {**os.environ, "CARGO_TARGET_DIR": str(ROOT / "target-trace"), "CARGO_PROFILE_DEV_DEBUG": "0", "CARGO_PROFILE_TEST_DEBUG": "0"}
        done = subprocess.run(["cargo", "test", "--locked", "--no-run", "-p", "oma-code-typescript"], cwd=source / "crates", env=env, capture_output=True, text=True)
        found = re.search(r"Executable unittests src/lib.rs \((.*)\)", done.stderr)
        if not found: say("NO BUILD", name, "\n".join(re.findall(r"^error.*(?:\n.*){0,12}", done.stderr, re.M)[:5])); return 1
        programs[name] = PROGRAMS / f"trace-{name}"; PROGRAMS.mkdir(exist_ok=True)
        programs[name].write_bytes(pathlib.Path(found.group(1)).read_bytes()); programs[name].chmod(0o755)
    for id in ids.split(","):
        q = next(q for i, q in questions.items() if id in i)
        for name, program in programs.items():
            env = {**os.environ, "OMA_ROOT": str(root), "OMA_PATH": q["path"], "OMA_WANTED": q["name"], "OMA_LINE": str(q["declared"]), "OMA_NARROW": "1", "OMA_LEFT": "1", "OMA_FILES": "1"}
            done = subprocess.run([program, "--ignored", "again", "--nocapture", "--test-threads=1"], cwd=CRATE, env=env, capture_output=True, text=True)
            (OUT / f"trace-{id}-{name}.txt").write_text(done.stdout + done.stderr)
            rows = [line for line in done.stdout.splitlines() if re.search(r"PROJECT|LEVEL|RESTART|ANSWER|COMPILER|NARROW +(Files|Library|Browser|Imports|Everything) |NARROW \d|uses, ", line)]
            print(f"== {id} {q['name']} {name}\n" + "\n".join(row[:240] for row in rows), flush=True)
    return 0

sys.exit({"trace": trace, "tests": tests, "set": set_, "known": known, "real": real, "mutants": mutants}[sys.argv[1]](*sys.argv[2:]))
