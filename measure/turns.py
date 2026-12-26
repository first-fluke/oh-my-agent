"""Whole questions about Python with several programs in turns, on Linux: answers, wall time, processor time and memory of all processes together.
turns.py --trees DIR --repo NAME [--lang py] [--n N] [--rounds R] [--kinds …] name=program=tools[=VARIABLE:value,…] …   The first is the one that the others are compared with."""
import argparse, collections, gzip, hashlib, json, os, pathlib, re, statistics as st, subprocess, sys, threading, time
HERE = pathlib.Path(__file__).resolve().parents[1] / "crates/check"
sys.path.insert(0, str(HERE))
import grade, trees, wire  # noqa
p = argparse.ArgumentParser(); p.add_argument("programs", nargs="+"); p.add_argument("--trees", required=True); p.add_argument("--repo", required=True)
p.add_argument("--n", type=int); p.add_argument("--lang", default="py"); p.add_argument("--rounds", type=int, default=3); p.add_argument("--kinds", default="references,definition,diagnostics"); p.add_argument("--out", default="turns.jsonl")
o = p.parse_args()
programs = [(x.split("=", 3) + [""])[:4] for x in o.programs]
qs = [q for q in json.load(gzip.open(HERE / "questions.json.gz"))["questions"] if q["lang"] == o.lang and q["repo"] == o.repo and q["kind"] in o.kinds.split(",")]
if o.n: qs = sorted(qs, key=lambda q: hashlib.sha1(q["id"].encode()).hexdigest())[:o.n]
def tree(pid):
    todo, all_ = [pid], []
    while todo:
        one = todo.pop(); all_.append(one)
        try:
            for thread in os.listdir(f"/proc/{one}/task"): todo += map(int, open(f"/proc/{one}/task/{thread}/children").read().split())
        except (OSError, ValueError): pass
    return all_
def anon(pid):
    try: return int(re.search(r"RssAnon:\s+(\d+)", open(f"/proc/{pid}/status").read()).group(1))
    except (OSError, AttributeError): return 0
def ask(binary, tools, more, question, root):
    env = dict(os.environ, OMA_CODE_TOOLS=tools, **dict(x.split(":", 1) for x in more.split(",") if x))
    begin = time.monotonic(); before = os.times()
    child = subprocess.Popen([binary, "ask"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, cwd=root, env=env)
    peak, most, over = [0], [1], threading.Event()
    def watch():
        while not over.wait(0.004): all_ = tree(child.pid); most[0] = max(most[0], len(all_)); peak[0] = max(peak[0], sum(map(anon, all_)))
    w = threading.Thread(target=watch); w.start()
    child.stdin.write(question); child.stdin.close()
    out = child.stdout.read(); _, code, use = os.wait4(child.pid, 0); ms = (time.monotonic() - begin) * 1000
    child.returncode = code; over.set(); w.join()
    return out, {"ms": ms, "cpu": (use.ru_utime + use.ru_stime) * 1000, "user": use.ru_utime * 1000, "mb": peak[0] / 1024, "processes": most[0]}
def plain(text): return re.sub(r'[^"]*/oma-code-[^/"]*/types/[^/"]+/', "types/", text)
rows = collections.defaultdict(list)
def every(part, here):
    for n, q in enumerate(part):
        question = json.dumps(wire.form(q, here)).encode()
        for r in range(o.rounds):
            order = programs[(n + r) % len(programs):] + programs[:(n + r) % len(programs)]
            for name, binary, tools, more in order:
                out, cost = ask(binary, tools, more, question, here.root)
                try: mark = grade.grade(q, wire.read(q["kind"], json.loads(out)), here)[0]
                except Exception as e: mark = f"no reply: {e!r}"[:120]
                rows[q["id"], name].append({"id": q["id"], "kind": q["kind"], "who": name, "mark": mark, "reply": hashlib.sha1(plain(out.decode()).encode()).hexdigest()[:12], **cost})
with trees.Tree(o.repo, pathlib.Path(o.trees), trees.pins(HERE)) as here:
    every([q for q in qs if q["kind"] != "diagnostics"], here)
    if broken := [q for q in qs if q["kind"] == "diagnostics"]:
        with here.changed():
            here.plant(broken); every(broken, here)
with open(o.out, "w") as f: f.writelines(json.dumps(r) + "\n" for rs in rows.values() for r in rs)
base, ids = programs[0][0], sorted({i for i, _ in rows})
def value(i, name, key): v = [r[key] for r in rows[i, name]]; return max(min(v) if key != "mb" else st.median(v), 0.01)
print(f"### {o.repo}, {len(ids)} questions, {o.rounds} rounds, {os.uname().machine}, {os.cpu_count()} processors\n")
print("| program | right | other replies | ms median | sum s | ratio | cpu ms median | sum s | ratio | MB median | sum | ratio |\n|---|" + "---|" * 11)
starts = [i for i in ids if any(r["processes"] > 1 for r in rows[i, base])]
lines = [(name, name, ids) for name, *_ in programs] + [(f"{name}, the {len(starts)} questions with ty", name, starts) for name, *_ in programs if starts]
for title, name, ids_ in lines:
    right = sum(rows[i, name][0]["mark"] == "right" for i in ids_); other = sum(rows[i, name][0]["reply"] != rows[i, base][0]["reply"] for i in ids_)
    line = f"| {title} | {right} | {other} |"
    for key, unit in (("ms", 1000), ("cpu", 1000), ("mb", 1)):
        v = [value(i, name, key) for i in ids_]; b = [value(i, base, key) for i in ids_]
        line += f" {st.median(v):.1f} | {sum(v) / unit:.1f} | {st.median(x / y for x, y in zip(v, b)):.2f} / {sum(v) / sum(b):.2f} |"
    print(line)
print("\nBy kind, processor time: median of the ratios / ratio of the sums\n")
for kind in sorted({rows[i, base][0]["kind"] for i in ids}):
    own = [i for i in ids if rows[i, base][0]["kind"] == kind]
    print(f"- {kind} ({len(own)}): " + ", ".join(f"{name} " + "{:.2f} / {:.2f}".format(st.median(value(i, name, "cpu") / value(i, base, "cpu") for i in own), sum(value(i, name, "cpu") for i in own) / sum(value(i, base, "cpu") for i in own)) for name, *_ in programs[1:]))
for i in ids:
    for name, *_ in programs[1:]:
        if rows[i, name][0]["reply"] != rows[i, base][0]["reply"]: print(f"- {i}: {name} says something else: {rows[i, base][0]['mark']} -> {rows[i, name][0]['mark']}")
