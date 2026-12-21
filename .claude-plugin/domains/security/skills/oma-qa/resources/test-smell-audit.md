# Test-Smell Audit (Vitest and pytest, through the Serena REPL)

[test-smell-audit.py](test-smell-audit.py) finds the test smells a linter cannot see
because they need symbols, declarations and references: which callee is production
code, whether two tests touch the same declaration, what a setup builds and who
reads it. It runs inside Serena's `serena_repl` tool as plain Python and uses only
the documented REPL facades, so it needs no change to Serena and no extra tool.

Use it when a review covers changed or existing Vitest (TS/JS) or pytest tests and
the code-intelligence provider is Serena (`serena_repl` is available). Without that
tool, report the audit as not run; do not approximate it with text search.

It complements, and does not repeat, the two syntactic layers: lint rules (for
example Biome test rules) and the `Test Smells` check of `oma verify` (no
assertion, focused or skipped tests, duplicate titles, floating promises,
tautologies).

## Run it

Call `initial_instructions` once for the Serena session ID, then run this in
`serena_repl`. `<skill-directory>` is the absolute path of this skill's directory.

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
| An explicit list | `tsa["audit_json"](s, files=["src/cart.test.ts", "tests/test_cart.py"])` |
| Every test file Serena does not ignore | `tsa["audit_json"](s)` |
| With options | `tsa["audit_json"](s, base="origin/main", options={"verbose_max_lines": 40})` |
| A checkout below Serena's project root | add `root="packages/app"`; `files` are then relative to it |

`audit(...)` takes the same arguments and returns the dict instead of JSON text.
Start with the changed-files call: each language-server answer can take seconds
on a large workspace, and the changed files are where the fix is cheapest.

Test files are `*.test.*` / `*.spec.*` (`js`, `jsx`, `ts`, `tsx`, `mjs`, `cjs`,
`mts`, `cts`), files directly under `__tests__/` (explicit or changed files only),
`test_*.py` and `*_test.py`.

## Result

```json
{
  "tool": "oma-test-smell-audit", "version": 1,
  "mode": "changed", "base": "origin/main", "root": ".",
  "options": {"verbose_max_lines": 30},
  "checked": ["tests/cart.test.ts"],
  "unchecked": [{"file": "tests/broken.test.ts", "reason": "cannot parse: unclosed '{' on line 3"}],
  "findings": [
    {
      "file": "tests/cart.test.ts", "line": 5, "end_line": 11,
      "symbol": "cart > checks total, count and formatting at once",
      "smell": "eager-test", "framework": "vitest",
      "message": "test checks 3 distinct production callables (limit 1)",
      "evidence": {
        "callables": [{"callable": "src/cart.ts::Cart/total", "lines": [8]}],
        "limit": 1, "counted": "asserted production calls"
      }
    }
  ],
  "unresolved": [{"file": "...", "symbol": "...", "smell": "lazy-test", "reason": "language-server budget (max_lsp_calls=400) is used up"}],
  "summary": {"files_checked": 1, "findings": 1, "by_smell": {"eager-test": 1}},
  "lsp": {"calls": 5, "limit": 400, "failures": []}
}
```

- Paths are relative to Serena's project root; lines are 1-based. `symbol` is the
  test (`suite > title` for Vitest, `Class/test` name path for pytest), or the hook,
  fixture or factory a `general-fixture` finding is about.
- `unchecked` lists files no rule ran on. `unresolved` lists candidates that needed
  a language-server answer and did not get one (budget used up, server failure).
  A clean result means `findings`, `unchecked` and `unresolved` are all empty.
- `evidence` carries the lines, symbols and numbers behind the finding; quote it in
  the review finding.

## Smells and evidence

| Smell | Counts as the smell | Evidence |
|-------|---------------------|----------|
| `general-fixture` | A setup builds something that tests in its scope never use: a variable assigned in `beforeEach`/`beforeAll`, a field set in `setUp`/`setup_method`/`setup_class`, a part of a dict or tuple a pytest fixture returns, a key of the object a test-file factory returns, or a value-building pytest fixture a test requests and never touches | field, line, `unused_by` tests, `resolution` |
| `eager-test` | One test checks more than `eager_max_checked_calls` distinct production callables with assertions | callables with declaration and lines |
| `lazy-test` | At least `lazy_min_tests` tests in one suite or class check the same call to one production callable after the same arrange/act code, and differ only in what they assert | callable, the tests |
| `dependent-test` | A test reads state declared outside the tests (module or suite variable, imported production state) that another test writes, with no per-test reset; a pytest test calls another test; a pytest test carries an order marker (`order`, `run`, `dependency(depends=...)`) | state and its declaration, writers, readers |
| `verbose-test` | More than `verbose_max_lines` code lines in the test body | `code_lines` |
| `overcommented-test` | Comment-only lines exceed `overcommented_max_density` of the body, with at least `overcommented_min_comment_lines` of them | `comment_lines`, `code_lines`, `density` |
| `complex-snapshot` | An inline, stored (`__snapshots__/*.snap`, syrupy `*.ambr`) or file snapshot has more than `snapshot_max_lines` non-blank lines or nests deeper than `snapshot_max_depth` | `lines`, `depth`, snapshot file and key |

Definitions follow the test-smell literature (van Deursen et al.; tsDetect, PyNose
and SNUTS.js as detector references). "Production callable" means the language
server places the declaration in a workspace file that is neither a test file nor
under `test_support_patterns`.

### Limits

- `eager-test` / `lazy-test`: a call counts as checked when it sits in an
  assertion (`expect(...)`, `assert`, `pytest.raises` body, an `assert*`/`expect*`
  helper) or produces a variable an assertion reads. A call used only as another
  production call's argument or receiver is input, not a checked call. Calls made
  through helpers declared in the test file are followed; `foo<T>(x)` generic call
  syntax and calls inside template-literal substitutions are not seen. pytest
  methods on a fixture value resolve when the fixture is declared in the same file
  and returns a constructor call; fixtures from `conftest.py` and factory fixtures
  do not.
- `lazy-test` compares code as written: the same call with different arguments is
  a different fixture and is not reported.
- `dependent-test`: writes are assignments, `x.prop = ...`, `x[k] = ...`, `delete`,
  and calls of the usual mutating methods (`push`, `set`, `add`, `append`,
  `update`, ...). Mutation through other methods, helpers, environment variables,
  files and mocks is not seen. Class attributes are not tracked for pytest. A
  per-test reset is a `beforeEach`/`afterEach` hook, an autouse fixture, a
  requested fixture or an xunit setup/teardown that touches the state.
- `general-fixture`: pytest injects fixtures by parameter name, which the language
  server does not model, so fixture usage is read from the test's parameters and
  body. Vitest setup fields are confirmed with the server's reference list
  (`resolution: "lsp"`); factories and pytest setups are read from source.
- `complex-snapshot`: stored snapshots are matched to tests by Vitest's
  `suite > test N` key or syrupy's `# name:`; an entry that matches no test (for
  example from `it.each`) is still reported, with its key as the symbol.
- JS/TS is read with a lexer, not a full parser. A file it cannot balance is listed
  under `unchecked`, not guessed at.
- No Testing Library rules.

## Options

Options change what counts as each smell. Unknown keys are rejected.

| Option | Default | Meaning |
|--------|---------|---------|
| `verbose_max_lines` | `30` | Code lines allowed in one test body (blank, comment-only and docstring lines and the inside of multi-line string or snapshot literals do not count) |
| `overcommented_max_density` | `0.3` | Comment-only lines / (comment-only + code lines) |
| `overcommented_min_comment_lines` | `3` | Fewest comment-only lines before density is considered |
| `snapshot_max_lines` | `50` | Non-blank lines of one snapshot |
| `snapshot_max_depth` | `5` | `{}`/`[]` nesting of one snapshot |
| `eager_max_checked_calls` | `1` | Distinct production callables one test may check |
| `eager_count_unasserted_calls` | `false` | Count every production call in the test, asserted or not |
| `lazy_min_tests` | `2` | Tests sharing one call and fixture before they are reported |
| `general_fixture_min_unused_tests` | `1` | In-scope tests that leave a setup field unused |
| `general_fixture_min_unused_share` | `0.0` | Share of in-scope tests that leave it unused (`1.0`: no test uses it) |
| `test_support_patterns` | tests, fixtures, mocks, `conftest.py`, test utils | Path regexes whose declarations are test support, not production |
| `max_lsp_calls` | `400` | Language-server requests per audit; what is left goes to `unresolved` |

## Acting on findings

- Fix each finding in the test code: split an eager test, merge lazy tests into one
  test with all assertions, move a general fixture's unused part to the tests that
  need it (or request a side-effect-only pytest fixture with
  `@pytest.mark.usefixtures`), give each test its own state or a per-test reset,
  shorten the test, delete comments that restate the code, assert on the values
  that matter instead of a large snapshot.
- There is no ignore comment, severity setting or per-smell switch. Do not add lint
  suppressions or raise a threshold to make a finding disappear; a threshold changes
  only when the project's definition of the smell changes.
- Re-run the same call after the fix and report the before/after `summary`.
- Report the audit in the review's verification summary: the call, `checked`,
  `unchecked`, `unresolved`, and each finding as `file:line`, smell, evidence, fix.

## Requirements

- Serena 2.x with the REPL tool (`serena_repl`); verified against 2.1.0 with the
  TypeScript and Python language servers.
- Facades used: `s.fs.read_file`, `s.fs.find_file`, `s.lsp.find_declaration`,
  `s.lsp.find_referencing_symbols`, `s.lsp.find_symbol`, and
  `s.shell.execute_shell_command` for `git` in changed-files mode only. When the
  shell facade is unavailable, pass `files=[...]`.
- The module reads files and asks the language server; it writes nothing and runs
  no test.
