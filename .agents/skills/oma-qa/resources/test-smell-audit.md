# Test-Smell Audit (Vitest, pytest and Dart tests)

[test-smell-audit.py](test-smell-audit.py) finds the test smells a linter cannot see
because they need symbols, declarations and references: which callee is production
code, whether two tests touch the same declaration, what a setup builds and who
reads it. It is plain Python without packages and asks the program `oma-code`
about symbols.

Use it when a review covers changed or existing Vitest (TS/JS), pytest or Dart
(`package:test`, `flutter_test`) tests and the code-intelligence provider is
`oma-code`. With any other provider, report the audit as not run; do not
approximate it with text search.

For Vitest and pytest it does not repeat lint rules or the `Test Smells` check of
`oma verify`. Dart has no such layer, so for Dart it reports those syntactic smells too.

## Run it

Run `oma test-smells` in any folder of the project. It prints a short summary by
default; pass `--json` for the full structured report.

```sh
oma test-smells --base origin/main
oma test-smells --base origin/main --json
```

| Goal | Arguments |
|------|-----------|
| Test files changed against a ref (committed since the merge base, uncommitted, untracked) | `--base origin/main` |
| An explicit list | `src/cart.test.ts tests/test_cart.py test/cart_test.dart` |
| Every test file Git does not ignore | none |
| With options | `--base origin/main --options '{"verbose_max_lines": 40}'` |
| A checkout or package below the root of the project | add `--project-root packages/app` (`--project-root apps/mobile` for a Flutter app in a monorepo); files are then relative to it |
| Structured JSON output (for agents or scripts) | `--json` |

Start with the changed files: that is where the fix is cheapest. You can also
invoke `python3 <skill-directory>/resources/test-smell-audit.py` directly (uses
`--root` instead of `--project-root`, and always prints JSON).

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
  `oma test-smells --explain eager-test lazy-test`. The topic `limits` says
  what it does not read at all.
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

- `oma-code` on the `PATH`, or the path of the program in `OMA_CODE_BIN`.
- `python3` 3.9 or newer, and Git for `--base`. pytest files are read with the parser
  of that Python: if one uses newer syntax, run the script with the Python of the
  project.
- Dart: the package must have its dependencies resolved (`dart pub get` or
  `flutter pub get`, which writes `.dart_tool/package_config.json`). When no package
  import of a file resolves, the audit lists `eager-test`, `lazy-test` and
  `dependent-test` for that file under `unresolved` instead of reporting it clean.
- The script reads files and asks `oma-code`; it writes nothing and runs no test.
