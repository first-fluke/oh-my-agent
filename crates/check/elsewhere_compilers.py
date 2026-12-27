"""What the compiler of a language says about a whole project. `elsewhere.py` takes it for the truth."""
import json
import os
import pathlib
import re
import shutil
import subprocess

import tools

TY = "1.5.0"  # as in crates/oma-code-ty: the question is who is found, not whose rules are better
SUFFIXES = {"ts": (".ts", ".tsx", ".mts", ".cts"), "py": (".py", ".pyi"), "dart": (".dart",)}
TSC_ROW = re.compile(r"(?P<path>.+?)\((?P<line>\d+),(?P<column>\d+)\): error TS(?P<code>\d+): (?P<message>.*)")
TY_ROW = re.compile(r"(?P<path>.+?):(?P<line>\d+):(?P<column>\d+): error\[(?P<code>[\w-]+)\] (?P<message>.*)")


def program(name):
    """Where a program lies. The Dart of a Flutter also needs to know where that is."""
    found = os.environ.get("OMA_CODE_DART") or tools.dart() or shutil.which("dart") if name == "dart" else shutil.which(name)
    if not found:
        raise SystemExit(f"`{name}` is not on the PATH")
    return found


def environment(**more):
    env = {**os.environ, "NO_COLOR": "1", **more}
    dart = pathlib.Path(env.get("OMA_CODE_DART") or tools.dart() or "dart")
    if dart.parts[-5:-1] == ("bin", "cache", "dart-sdk", "bin"):
        env.setdefault("FLUTTER_ROOT", str(dart.parents[4]))
    return env


def call(command, folder, fine):
    done = subprocess.run(command, cwd=folder, capture_output=True, text=True, encoding="utf-8", errors="replace", env=environment())
    if not fine(done):
        raise RuntimeError(f"{' '.join(map(str, command))} in {folder}: exit {done.returncode}; {done.stdout[-500:]} {done.stderr[-500:]}")
    return done.stdout


def rows(pattern, text):
    """The errors in the output of a compiler, by place and code. What it says about one on more lines is left out."""
    hits = filter(None, map(pattern.fullmatch, text.splitlines()))
    return {(hit["path"].replace("\\", "/"), int(hit["line"]), int(hit["column"]), hit["code"]): hit["message"] for hit in hits}


def typescript(root, pin, tracked):
    """The project's own compiler, once for each config"""
    tsc = [shutil.which("node") or program("bun"), str(root / "node_modules" / "typescript" / "bin" / "tsc")]
    found, seen = {}, set()
    for config in pin["configs"]:
        command = [*tsc, "--project", config, "--noEmit", "--pretty", "false", "--listFiles"]
        text = call(command, root, lambda done: not done.returncode or ": error TS" in done.stdout)
        if text.startswith("error TS") or f"{config}(" in text:
            raise RuntimeError(f"{root}: tsc does not take {config}: {text[:300]}")
        found.update(rows(TSC_ROW, text))
        files = (row for row in text.splitlines() if os.path.isabs(row) and os.path.splitdrive(row)[0].lower() == root.drive.lower())
        seen.update(os.path.relpath(file, root).replace("\\", "/") for file in files)
    return found, sorted(set(tracked) - seen)


def python(root, pin, tracked):
    text = call([program("uvx"), f"ty@{TY}", "check", "--output-format", "concise", "--no-progress", "."], root,
                lambda done: not done.returncode or re.search(r"^Found \d+ diag", done.stdout, re.M))
    return rows(TY_ROW, text), []


def dart(root, pin, tracked):
    return dart_rows(call([program("dart"), "analyze", "--format=json", "."], root, lambda done: '{"version"' in done.stdout), root), []


def dart_rows(text, root):
    found = {}
    for one in json.loads(text[text.index('{"version"'):].splitlines()[0])["diagnostics"]:
        if one["severity"] == "ERROR":
            begin = one["location"]["range"]["start"]
            path = pathlib.Path(one["location"]["file"]).relative_to(root).as_posix()
            found[path, begin["line"], begin["column"], one["code"]] = one["problemMessage"]
    return found


def ask(language, root, pin, tracked):
    """The errors as {(path, line, column, code): message}, and the tracked files of the language that the compiler has not looked at"""
    return {"ts": typescript, "py": python, "dart": dart}[language](root, pin, [path for path in tracked if path.endswith(SUFFIXES[language])])
