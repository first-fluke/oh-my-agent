"""Compare an answer of `oma-code` with the truth. CONVENTIONS.md says what counts as a use.

right     nothing false, nothing required missing
wrong     something false: a line that is no use, a name the file does not declare, an error that is none, "clean" for a broken file
silent    a required part is missing and the answer did not say so
open      a required part is missing, and the answer said that it may be incomplete and named places
refused   the answer was an error (no such symbol, a limit was reached, not supported)
form      there is no reply that can be read: a crash, another shape, a path that is not relative with `/`, a line or column below 1, a column that is not at
          the name, a text that is not the line
"""
import re

SUFFIX = {
    "ts": (".ts", ".tsx", ".mts", ".cts", ".js", ".jsx", ".mjs", ".cjs"),
    "py": (".py", ".pyi"),
    "dart": (".dart",),
}
GRADES = ("right", "wrong", "silent", "open", "refused", "form")


def _missing(answer):
    return "open" if answer.open else "silent"


def _verdict(false, lost, answer):
    return "wrong" if false else _missing(answer) if lost else "right"


def references(question, answer, tree):
    must = {tuple(place) for place in question["must"]}
    may = {(place[0], place[1]) for place in question["may"]}
    counted = tree.files() | {path for path, _ in must}
    suffix = SUFFIX[question["lang"]]
    got = {(i.path, i.line) for i in answer.items if i.path.endswith(suffix) and i.path in counted}
    false, lost = sorted(got - must - may), sorted(must - got)
    return _verdict(false, lost, answer), {"found": len(must) - len(lost), "of": len(must), "false": false, "lost": lost}


def _top(tree, path, line):
    """A declaration may be reported from its comment, decorator or annotation on, and in Dart from its type on the line before the name."""
    try:
        text = tree.text(path).split("\n")
    except OSError:
        return line
    pattern = r"\s*(///|//|/\*|\*|@|#(?!!)|\)$)"
    if path.endswith(".dart"):
        pattern += r"|[\w$<>?,. ]*[\w>?]\s*$"
    while line > 1 and re.match(pattern, text[line - 2]):
        line -= 1
    return line


def definition(question, answer, tree):
    goal = [tuple(place) for place in question["any"]]
    may = {tuple(place) for place in question.get("may", ())}
    files = tree.files()
    hit, false = set(), []
    for path, line in sorted({(i.path, i.line) for i in answer.items}):
        near = next((g for g in goal if g[0] == path and _top(tree, *g) <= line <= g[1]), None)
        if near:
            hit.add(near)
        elif (path, line) not in may:
            false.append((path, line))
    if hit:  # another place outside of the repository beside a right one is no error
        false = [place for place in false if place[0] in files]
    if not answer.items:
        return _missing(answer), {"of": goal}
    return ("wrong" if false or not hit else "right"), {"found": sorted(hit), "of": goal, "false": false}


def outline(question, answer, tree):
    """`must` holds {name path: [[first line with decorators, line of the name], ...]}; `*/name` is a member of an unnamed extension."""
    must, words = question["must"], set(re.findall(r"[\w$#]+", tree.text(question["path"])))
    places, false = {}, []
    for item in answer.items:
        parts = [part.strip("\"' ") for part in item.name.split("/")]
        name, last = "/".join(parts), parts[-1]
        for key in (name, "*/" + last):
            if key in must:
                places.setdefault(key, []).append(item.line)
        free = words | {"default", "constructor", "new", "unknown", "anonymous"}
        if name not in must and re.fullmatch(r"[A-Za-z_$#][\w$]*", last) and last not in free:
            false.append((name, item.line))
    seen = {name for name, lines in places.items() if any(first <= line <= end for line in lines for first, end in must[name])}
    false += [(name, places[name][0]) for name in places if name not in seen and not name.startswith("*/")]
    lost = sorted(name for name in must if name not in places or (name.startswith("*/") and name not in seen))
    return _verdict(false, lost, answer), {"found": len(must) - len(lost), "of": len(must), "false": false, "lost": lost}


def diagnostics(question, answer, tree):
    must, may = set(question["must"]), set(question.get("may", ()))
    errors = [i for i in answer.items if i.path == question["path"]]
    got = {i.line for i in errors}
    lost, false = sorted(must - got), sorted(got - must - may)
    detail = {"lost": lost, "false": [(i.line, i.name[:120]) for i in errors if i.line in false]}
    if false or lost:  # "clean" for a broken file is a false statement, not a gap
        return ("open" if answer.open and not false else "wrong"), detail
    return "right", detail


KINDS = {"references": references, "definition": definition, "outline": outline, "diagnostics": diagnostics}


def places(question, answer, tree):
    """Places that do not fit the text of the file. Only what is certain: there is no such line; the shown text is another one; the asked name occurs in the line,
    and the column points at something that is no name."""
    if question["kind"] not in ("references", "definition"):
        return []
    word, bad = (question.get("name") or question["ident"]).split("/")[-1].strip("\"'"), []
    for item in answer.items:
        if not item.line:  # outside of the project
            continue
        try:
            text = tree.text(item.path).split("\n")[item.line - 1].rstrip("\r")
        except (OSError, IndexError):
            bad.append((item.path, item.line, item.column, "no such line"))
            continue
        if item.text is not None and item.text != text:
            bad.append((item.path, item.line, item.column, f"the text of the line is {text[:80]!r}"))
        starts = {m.start() + 1 for m in re.finditer(rf"(?<![\w$]){re.escape(word)}(?![\w$])", text)}
        if question["kind"] == "references" and starts and item.column not in starts and not re.match(r"[\w$#\"'`\[]", text[item.column - 1 : item.column]):
            bad.append((item.path, item.line, item.column, f"the name stands at {sorted(starts)}"))
    return bad


def same(question, answer, alone, tree):
    """A definition that was asked together with others: graded like any other, and wrong when it is not the answer that the question got alone."""
    mark, detail = grade(question, answer, tree)
    here, there = ({(i.path, i.line, i.column) for i in one.items} for one in (answer, alone))
    if mark == "right" and here != there:
        return "wrong", {"why": "another answer than alone", "here": sorted(here), "alone": sorted(there)}
    return mark, detail


def grade(question, answer, tree):
    if answer.status != "ok":
        return answer.status, {"why": answer.why[:300]}
    mark, detail = KINDS[question["kind"]](question, answer, tree)
    if answer.open:
        detail["open"] = [f"{one['path']}:{one.get('line') or '-'} {one['why']}: {one['message']}" for one in answer.open[:3]]
    bad = places(question, answer, tree)
    if bad:
        return "form", {"why": f"{len(bad)} places do not fit the file", "places": bad[:5], "otherwise": mark}
    return mark, detail
