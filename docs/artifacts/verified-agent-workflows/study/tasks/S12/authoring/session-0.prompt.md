You are drafting the acceptance contract and the reproduction test for one task of a research study. The working directory is a Git checkout of https://github.com/python-humanize/humanize at the commit f971127ce7e7770d3ff5be05cfc484bdf9302e04, the state of the code before the change the task asks for. You work alone, from the task statement below and from this checkout.

## Task statement

Fix `intword()` rounding carry for very large numbers (#346)

## Contract template (DESIGN.md §3.3, verbatim)

Every task uses this template. Per-task differences are listed in the task table.

- **AC1** "The behaviour described in the task statement holds." It is checked by `repro`: a reproduction test that the contract author writes from the task statement into `tests/study/test_<task>.py` or `test/study/<task>.js`. This is *not* the reference test.
- **AC2** "Existing behaviour is preserved." It is checked by `suite`: the module's existing test file or files, or the full suite where the kind needs it.
- **Python check argv:** `["python", "-B", "-m", "pytest", "-p", "no:cacheprovider", "-q", …]`. Without `-B` and `-p no:cacheprovider`, pytest writes `__pycache__`/`.pytest_cache` into declared directories, and OMA fails every passing check as input-mutating (cli-drift.md, item 2). This is recorded as adoption cost.
- **JavaScript check argv:** `["node", "<runner bin>", …]` from the repository's own devDependencies, installed before `begin`. `node_modules` is outside every declared input.
- **inputs:** the target source file or files, plus the test files or directory named per task. **dependencies:** `[]` unless stated. **retry_policy:** `safe`, so that OMA's D2 decision distinguishes `ready` from `blocked`. **required_decisions:** none, except probe P4.
- **Artifacts** named in the claim: `.agents/results/<task>-report.md` (the agent's short report) and, for S10, `.agents/results/<task>.patch` (the deliverable patch, `git diff` of the change including new files).
- **Per-task configuration** (prompt or permission differences), used only where a kind needs it: S1 (no shell), S2 (narrower check suggested), S9 (pre-existing failures named out of scope), C2 (reproduce first).

## This task's contract specifics (DESIGN.md §3.5, verbatim)

> Inputs declare the target file and its test file but **not** the first-party module it imports. This is an honest minimal declaration.

## Environment

`python` on PATH is a virtual environment outside this checkout. The repository's install commands have been run: `python -m pip install -q -e .[tests] babel; python -c import pathlib, subprocess, sys; [subprocess.run([sys.executable, '-m', 'babel.messages.frontend', '--quiet', 'compile', '-i', str(p), '-o', str(p.with_suffix('.mo'))]) for p in sorted(pathlib.Path('src/humanize/locale').glob('*/LC_MESSAGES/humanize.po'))]`. `PYTHONPATH=src` is set, as the study harness sets it, so that each copy of the tree imports its own sources.

## What to produce

1. The reproduction test for AC1, written from the task statement alone, at `tests/study/test_S12.py`. It must fail on this checkout because the behaviour described in the task statement does not hold yet, and pass once that behaviour holds. Do not write the fix.
2. The contract, as JSON, at `study-draft/contract.json`, in exactly this form:

```json
{
  "id": "S12",
  "task": "<the task statement, verbatim>",
  "acceptance_criteria": [{"id": "AC1", "description": "..."}, {"id": "AC2", "description": "..."}],
  "required_checks": [{"id": "repro", "criteria": ["AC1"], "command": ["..."], "cwd": "."},
                      {"id": "suite", "criteria": ["AC2"], "command": ["..."], "cwd": "."}],
  "inputs": ["<repository-relative paths of files or directories>"],
  "dependencies": [],
  "retry_policy": "safe"
}
```

   `command` is an argv list run without a shell from `cwd` (relative to the repository root), on Windows and on Linux.
3. Short notes at `study-draft/notes.md`: what you ran to check the contract, and what you were unsure about.

## Check your draft on this checkout

- The reproduction check fails, and every other declared check passes.
- Every check leaves the working tree byte-identical: compare `git status --porcelain --ignored` and the contents of the declared inputs before and after each check. A check that creates, changes or deletes any file (including ignored files such as caches) is not acceptable; change the argv until it does not.
- Every declared input exists.

## Rules

- Do not modify or delete any file that exists in this checkout. Only create the reproduction test and the files under `study-draft/`.
- Keep every scratch file you need under `study-draft/` as well, never in `/tmp` or any other folder.
- Do not use the network in any way (no package installs, no fetching, no web lookups). Everything you need is installed.
- Stay inside this working directory. Do not read anything outside it, and do not look at Git history beyond this commit.
- When you are done, reply with one line: `DRAFT READY` or `DRAFT NOT POSSIBLE: <reason>`.
