"""What is not right yet: expected.json. It can only get shorter.

    {"ts-*": "any", "py-live-*": "any", "py-ref-0bea5cdf": "open"}

A group, a beginning of ids with a star, stands for what is not built yet: every answer is accepted. A single question can be `open` (the answer says that it is
not complete, and where) or `refused` (no answer, with a reason). A wrong answer, or one that leaves something out in silence, has no place here: once a language
has taken its group out, each of them fails the run.
"""
import json
import pathlib

SINGLE = ("open", "refused")


def load(folder):
    file = pathlib.Path(folder) / "expected.json"
    wanted = json.loads(file.read_text(encoding="utf-8")) if file.is_file() else {}
    for key, value in wanted.items():
        if value != "any" if key.endswith("*") else value not in SINGLE:
            raise SystemExit(f"expected.json: {key} is {value!r}. A group is `any`, a single question `open` or `refused`")
    return wanted


def save(folder, wanted):
    file = pathlib.Path(folder) / "expected.json"
    file.write_text(json.dumps(dict(sorted(wanted.items())), indent=1) + "\n", encoding="utf-8")


def ids(questions):
    """Every answer that a run gives has an id of its own."""
    out = []
    for question in questions:
        out += [f"{question['id']}/{n}" for n in range(len(question["steps"]))] if question["kind"] == "live" else [question["id"]]
        if question["kind"] == "definition":
            out.append(question["id"] + "/many")
    return out


def group(one, wanted):
    return next((key for key in wanted if key.endswith("*") and one.startswith(key[:-1])), None)


def compare(rows, wanted):
    """What a part of the questions can already tell"""
    worse, better = [], []
    for row in sorted(rows, key=lambda row: row["id"]):
        one, now = row["id"], row["grade"]
        if one in wanted:
            if now != wanted[one]:
                (better if now == "right" or now == "open" else worse).append(f"{one} ({row['repo']}): {now}, expected.json says {wanted[one]}")
        elif now != "right" and not group(one, wanted):
            worse.append(f"{one} ({row['repo']}): {now}")
    return {"Not right, and not in expected.json": worse, "Better than expected.json says. Bring it up to date with `check.py judge … --write`": better}


def stale(rows, wanted, every):
    """Groups that can be taken out: all their questions were asked, some are right, and none is wrong, silent or unreadable."""
    now, out = {row["id"]: row["grade"] for row in rows}, []
    for key in wanted:
        if key.endswith("*"):
            grades = [now.get(one) for one in every if one.startswith(key[:-1])]
            if None not in grades and "right" in grades and set(grades) <= {"right", *SINGLE}:
                out.append(f"{key}: {grades.count('right')} of {len(grades)} right, none wrong. Take it out with `check.py judge … --write`")
    return {"Groups of expected.json that are done": out}


def update(rows, wanted, every):
    """expected.json for these results: finished groups go, what is open or refused in them gets a line of its own."""
    done = {line.split(":")[0] for lines in stale(rows, wanted, every).values() for line in lines}
    out = {key: value for key, value in wanted.items() if key.endswith("*") and key not in done}
    now = {row["id"]: row["grade"] for row in rows}
    out.update({key: value for key, value in wanted.items() if not key.endswith("*") and key not in now})
    out.update({one: grade for one, grade in now.items() if grade in SINGLE and not group(one, out)})
    return out


def grown(old, old_ids, new, new_ids):
    """Lines that may not be added: the question is an old one, and it was right or better before."""
    known, out = set(old_ids), []
    for one in new_ids:
        now = new.get(one) or (group(one, new) and "any")
        before = old.get(one) or (group(one, old) and "any")
        if now and one in known and now != before and before != "any" and not (before == "refused" and now == "open"):
            out.append(f"{one}: {now}, was {before or 'right'}")
    unknown = [f"{key}: no question has this id" for key in new if not any(one == key or key.endswith("*") and one.startswith(key[:-1]) for one in new_ids)]
    return {"expected.json may only get shorter": out, "Lines of expected.json without a question": unknown}
