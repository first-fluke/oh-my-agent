# Test-Smell Audit (Vitest, pytest and Dart tests)

[test-smell-audit.py](test-smell-audit.py) finds the test smells a linter cannot see
because they need symbols, declarations and references: which callee is production
code, whether two tests touch the same declaration, what a setup builds and who
reads it. It is plain Python without packages and asks the code provider about
symbols: `oma-code`, or Serena from inside its `serena_repl` tool.

Use it when a review covers changed or existing Vitest (TS/JS), pytest or Dart
(`package:test`, `flutter_test`) tests and the code-intelligence provider is
`oma-code` or Serena (`serena_repl` is available). With any other provider, report
the audit as not run; do not approximate it with text search.

For Vitest and pytest it does not repeat lint rules or the `Test Smells` check of
`oma verify`. Dart has no such layer, so for Dart it reports those syntactic smells too.

## Run it

`<skill-directory>` is the absolute path of this skill's directory.

### With `oma-code`

Run the script in any folder of the project. It prints its result as JSON.

```sh
python3 <skill-directory>/resources/test-smell-audit.py --base origin/main
```

| Goal | Arguments |
|------|-----------|
| Test files changed against a ref (committed since the merge base, uncommitted, untracked) | `--base origin/main` |
| An explicit list | `src/cart.test.ts tests/test_cart.py test/cart_test.dart` |
| Every test file Git does not ignore | none |
| With options | `--base origin/main --options '{"verbose_max_lines": 40}'` |
| A checkout or package below the root of the project | add `--root packages/app` (`--root apps/mobile` for a Flutter app in a monorepo); files are then relative to it |

Start with the changed files: that is where the fix is cheapest.

### With Serena

Call `initial_instructions` once for the Serena session ID, then run this in
`serena_repl`.

```python
tsa = {"__name__": "oma_test_smell_audit"}
exec(compile(open("<skill-directory>/resources/test-smell-audit.py", encoding="utf-8").read(), "test-smell-audit.py", "exec"), tsa)
tsa["audit_json"](s, base="origin/main")
```

`tsa` persists in the REPL session, so later calls are one line. Always pass `s`
at call time.

| Goal | Call |
|------|------|
| Test files changed against a ref (committed since the merge base, uncommitted, untracked) | `tsa["audit_json"](s, base="origin/main")` |
| An explicit list | `tsa["audit_json"](s, files=["src/cart.test.ts", "tests/test_cart.py", "test/cart_test.dart"])` |
| Every test file Serena does not ignore | `tsa["audit_json"](s)` |
| With options | `tsa["audit_json"](s, base="origin/main", options={"verbose_max_lines": 40})` |
| A checkout or package below Serena's project root | add `root="packages/app"` (`root="apps/mobile"` for a Flutter app in a monorepo); `files` are then relative to it |

`audit(...)` takes the same arguments and returns the dict instead of JSON text.
Start with the changed-files call: each language-server answer can take seconds
on a large workspace, and the changed files are where the fix is cheapest.

### Which files are tests

Test files are `*.test.*` / `*.spec.*` (`js`, `jsx`, `ts`, `tsx`, `mjs`, `cjs`,
`mts`, `cts`), files directly under `__tests__/` (explicit or changed files only),
`test_*.py`, `*_test.py` and `*_test.dart`.

## Read the result

- `findings`: candidates with `file`, `line` (1-based, relative to the project root), `symbol` (the test, or the hook,
  fixture or factory), `smell`, `message` and `evidence`; quote the evidence in the review finding.
- `unchecked`: files no rule ran on. `unresolved`: candidates that needed an answer about a symbol and did not get one;
  `reason` says why and where. A clean result means `findings`, `unchecked` and `unresolved` are all empty.
- Before you act on a smell, read what counts, what the audit misses and the fix for the smells in the result:
  `python3 <skill-directory>/resources/test-smell-audit.py --explain eager-test lazy-test`
  (Serena: `print(tsa["explain"]("eager-test", "lazy-test"))`). The topic `limits` says what it does not read at all.
- The thresholds in use are under `options`; `--explain` names the ones that move a smell.

## Acting on findings

A finding is a candidate. Read the test, then decide:

- A real defect (tests that share state, an assertion inside a condition, an assertion that cannot fail): fix it.
- A matter of style (several functions in one test, a setup value that one test does not need): change it only when
  the test becomes clearer. Otherwise leave the test and say why in one line.
- There is no ignore comment, severity setting or per-smell switch. Do not add lint suppressions, and do not raise a
  threshold only to make a finding disappear; a threshold changes only when the project's definition of the smell
  changes.
- Re-run the same call after a fix and report the before/after `summary`.
- Report the audit in the review's verification summary: the call, `checked`, `unchecked`, `unresolved`, and each
  finding as `file:line`, smell, evidence, and the fix or the reason to leave it.

## Requirements

- Dart: the package must have its dependencies resolved (`dart pub get` or
  `flutter pub get`, which writes `.dart_tool/package_config.json`). When no package
  import of a file resolves, the audit lists `eager-test`, `lazy-test` and
  `dependent-test` for that file under `unresolved` instead of reporting it clean.
- The module reads files and asks the code provider; it writes nothing and runs
  no test.

With `oma-code`:

- The program on the `PATH`, or its path in `OMA_CODE_BIN`.
- `python3` 3.9 or newer, and Git for `--base`. pytest files are read with the parser
  of that Python: if one uses newer syntax, run the script with the Python of the
  project.

With Serena:

- Serena 2.x with the REPL tool (`serena_repl`); verified against 2.1.0 with the
  TypeScript and Python language servers and the Dart analysis server.
- Dart: Serena runs `dart language-server` from a Dart SDK it downloads itself
  (3.13.7 under OMA, 3.7.1 otherwise, unless
  `ls_specific_settings.dart.dart_sdk_version` in `.serena/project.yml` or
  `serena_config.yml` names another; verified with 3.7.1, 3.13.4 and 3.13.7), so no
  system Dart is needed for the server. The project must list `dart` under
  `languages` in `.serena/project.yml`. A Serena session whose project does not have
  Dart active cannot answer: report the Dart audit as not run.
- Facades used: `s.fs.read_file`, `s.fs.find_file`, `s.lsp.find_declaration`,
  `s.lsp.find_referencing_symbols`, `s.lsp.find_symbol`, and
  `s.shell.execute_shell_command` for `git` in changed-files mode only. When the
  shell facade is unavailable, pass `files=[...]`.
