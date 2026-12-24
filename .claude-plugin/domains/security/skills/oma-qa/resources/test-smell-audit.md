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

For Vitest and pytest it complements, and does not repeat, the two syntactic
layers: lint rules (for example Biome test rules) and the `Test Smells` check of
`oma verify` (no assertion, focused or skipped tests, duplicate titles, floating
promises, tautologies). Dart has no such layer: the Dart linter has one test rule
(`use_test_throws_matchers`). For Dart files the audit therefore also reports
those syntactic smells, under their own names, and leaves to the Dart lints only
what they already report ([Dart-only smells](#dart-only-smells)).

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

## Result

```json
{
  "tool": "oma-test-smell-audit", "version": 2,
  "mode": "changed", "base": "origin/main", "root": ".",
  "options": {"verbose_max_lines": 60},
  "checked": ["tests/cart.test.ts"],
  "unchecked": [{"file": "tests/broken.test.ts", "reason": "cannot parse: unclosed '{' on line 3"}],
  "findings": [
    {
      "file": "tests/cart.test.ts", "line": 5, "end_line": 11,
      "symbol": "cart > checks total, count and formatting at once",
      "smell": "eager-test", "framework": "vitest",
      "message": "test checks 4 distinct production callables (limit 3)",
      "evidence": {
        "callables": [{"callable": "src/cart.ts::Cart/total", "lines": [8]}],
        "limit": 3, "counted": "asserted production calls"
      }
    }
  ],
  "unresolved": [{"file": "...", "symbol": "...", "smell": "lazy-test", "reason": "language-server budget (max_lsp_calls=400) is used up"}],
  "summary": {"files_checked": 1, "findings": 1, "by_smell": {"eager-test": 1}},
  "lsp": {"calls": 5, "limit": 400, "failures": []}
}
```

- Paths are relative to the root of the project; lines are 1-based. `symbol` is the
  test (`suite > title` for Vitest, `Class/test` name path for pytest,
  `group > description` for Dart), or the hook, fixture or factory a
  `general-fixture` finding is about. `framework` is `vitest`, `pytest`,
  `package:test` or `flutter_test`.
- `unchecked` lists files no rule ran on. `unresolved` lists candidates that needed
  an answer about a symbol and did not get one: the budget was used up, the provider
  failed, or `oma-code` left the place open. `reason` says which, and names the place.
  A clean result means `findings`, `unchecked` and `unresolved` are all empty.
- `evidence` carries the lines, symbols and numbers behind the finding; quote it in
  the review finding.

## Smells and evidence

| Smell | Counts as the smell | Evidence |
|-------|---------------------|----------|
| `general-fixture` | A setup builds something that tests in its scope never use: a variable assigned in `beforeEach`/`beforeAll` or in Dart `setUp`/`setUpAll`, a field set in `setUp`/`setup_method`/`setup_class`, a part of a dict or tuple a pytest fixture returns, a key of the object (Dart: a named field of the record) a test-file factory returns, or a value-building pytest fixture a test requests and never touches | field, line, `unused_by` tests, `resolution` |
| `eager-test` | One test checks more than `eager_max_checked_calls` distinct production callables with assertions | callables with declaration and lines |
| `lazy-test` | At least `lazy_min_tests` tests in one suite or class check the same call to one production callable after the same arrange/act code, and differ only in what they assert | callable, the tests |
| `dependent-test` | A test reads state declared outside the tests (module or suite variable, imported production state) that another test writes, with no per-test reset; a pytest test calls another test; a pytest test carries an order marker (`order`, `run`, `dependency(depends=...)`) | state and its declaration, writers, readers |
| `verbose-test` | More than `verbose_max_lines` code lines in the test body | `code_lines` |
| `overcommented-test` | Comment-only lines exceed `overcommented_max_density` of the body, with at least `overcommented_min_comment_lines` of them | `comment_lines`, `code_lines`, `density` |
| `complex-snapshot` | An inline, stored (`__snapshots__/*.snap`, syrupy `*.ambr`) or file snapshot has more than `snapshot_max_lines` non-blank lines or nests deeper than `snapshot_max_depth`. Dart: the list, map or set literal or multi-line string that `expect`/`expectLater` compares with (inline), and a text file read with `File('...').readAs*()` inside the `expect` (file) | `lines`, `depth`, snapshot file and key |

Definitions follow the test-smell literature (van Deursen et al.; tsDetect, PyNose
and SNUTS.js as detector references). "Production callable" means the code
provider places the declaration in a file of the project that is neither a test file
nor under `test_support_patterns`.

### Dart-only smells

Reported for `*_test.dart` only, in the same `findings` list. Each row is a smell a
lint reports for JS/TS in a Biome-linted project and no Dart lint reports
(checked against `very_good_analysis` 11.1.0).

| Smell | Counts as the smell | Evidence |
|-------|---------------------|----------|
| `missing-assertion` | A `test`/`testWidgets` body makes no assertion: no call named `expect*`, `verify*`, `assert*`, `check`, `fail`, `screenMatchesGolden` or `multiScreenGolden`, no function or method of the test file that makes one, and no function of another test-support file that makes one (found through the code provider) | `assertions: 0` |
| `conditional-assertion` | An assertion (`expect*`, `verify*`, `assert*`, `check`) runs only inside `if`/`else`, a `for`/`while`/`do` loop or `forEach` callback, a `switch`, or a `catch` block of the test body | each assertion: name, line, `inside` |
| `exception-handling` | The test body has a `try` with a `catch`/`on` clause that neither asserts in the clause (that is `conditional-assertion`) nor rethrows: the outcome is kept in a flag or swallowed where a `throwsA` matcher belongs | `try_line`, `catch_lines` |
| `sleepy-test` | A test or hook waits a fixed real time: `Future.delayed(d)` or `sleep(d)` with a duration other than `Duration.zero`; in a file that uses `IntegrationTestWidgetsFlutterBinding` or `LiveTestWidgetsFlutterBinding`, also `pump(duration)` | each wait: call, line, argument |
| `skipped-without-reason` | `skip: true` or `skip: ''` on a test or group, or a file-level `@Skip()` with no reason | the `skip` value, its line, `scope` |
| `duplicate-test-name` | Two tests have the same full name (group descriptions and test description, all plain string literals) | the name, the lines |
| `empty-test` | A test whose body is `{}`, or a group that declares no test | `kind`: `test` or `group` |
| `print-in-test` | A test or hook calls `debugPrint` or `debugPrintStack` | each call and line |
| `redundant-assertion` | An `expect`/`expectLater` cannot fail on the code under test: the actual value is a constant (`expect(true, isTrue)`, `expect(1 + 1, 2)`), or a call-free expression is compared with itself (`expect(a, a)`, `expect(a, equals(a))`, `expect(a == a, isTrue)`, `expect(identical(a, a), ...)`) | each assertion: `kind`, `actual`, line |

Left to the Dart lints, because `very_good_analysis` 11.1.0 already reports them:

- `print(...)` in a test: `avoid_print`.
- `try { ...; fail('...'); } catch (e) { ... }` (the body ends with `fail`, exactly one
  catch clause, no `finally`): `use_test_throws_matchers`. The audit reports
  neither that `try` nor the assertions in its catch block.
- A destructured or assigned variable that is never read: the analyzer's
  `unused_local_variable`.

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
- `general-fixture`: pytest injects fixtures by parameter name, which no code
  provider models, so fixture usage is read from the test's parameters and body.
  Vitest setup fields are confirmed with the provider's references
  (`resolution: "lsp"`); factories and pytest setups are read from source.
- `complex-snapshot`: stored snapshots are matched to tests by Vitest's
  `suite > test N` key or syrupy's `# name:`; an entry that matches no test (for
  example from `it.each`) is still reported, with its key as the symbol.
- JS/TS is read with a lexer, not a full parser. A file it cannot balance is listed
  under `unchecked`, not guessed at.
- No Testing Library rules.

### Limits for Dart

- Dart is read with a lexer and bracket matching, like JS/TS. Tests are calls of
  `test` and `testWidgets`, suites are `group`, hooks are `setUp`, `setUpAll`,
  `tearDown`, `tearDownAll`, including tests declared inside a loop or an `if`.
  Other declaring functions (`blocTest`, `goldenTest`, `patrolTest`, a project's
  own wrappers) are not read as tests: such a file is listed under `checked` with
  nothing to find. A test or hook whose body is a function from another file is
  not read; a hook passed that way counts as a setup and a reset of everything in
  its scope.
- `eager-test` / `lazy-test`: a call needs parentheses. Getter and field reads,
  operators, calls inside string interpolation and calls in a cascade section
  (`..add(x)`) are not seen. Constructors are arrangement, not checked callables.
  In `expect(actual, matcher)` only calls in `actual` are checked; the matcher
  builds the expected value. Calls inside `when(...)`, `verify(...)`,
  `verifyNever(...)`, `verifyInOrder(...)` and `untilCalled(...)` (mocktail,
  mockito) are interactions with a test double, and every class declared in the
  test file is test support, so neither counts as production code.
- Dart imports do not name what they bring in. A call whose root name the test
  file does not declare is sent to the code provider when the file imports a
  library that is not the SDK, `test`, `flutter_test`, `flutter`, `matcher`,
  `mocktail`, `mockito` or a similar test package; names those packages declare
  (`expect`, `find`, `when`, `Duration`, ...) are never sent. Expect about one
  request per distinct call, so a full audit of a large suite can reach
  `max_lsp_calls`; what is left is listed under `unresolved`.
- Serena has no symbol for a variable that is local to a Dart function, and the
  usual `late` fixture variable is local to `main()`. For those, `general-fixture`
  and `dependent-test` read usage from source (`resolution: "source"`, string
  interpolation included); top-level variables and imported state are confirmed
  by the server (`resolution: "lsp"`). `oma-code` confirms local variables, too.
- `general-fixture`: variables that `setUp`/`setUpAll` assign and that are declared
  outside it, and the named fields of a record a test-file function returns
  (`final (:a, b: _) = make()` leaves `b` unused). Positional records, maps and
  classes returned by a factory are not followed.
- `dependent-test`: writes are assignments, `x.prop = ...`, `x[k] = ...`, compound
  assignments, `++`/`--` and calls of the usual mutating methods (`add`, `addAll`,
  `remove`, `clear`, `sort`, `update`, `putIfAbsent`, ...), also in a cascade. Static
  members reached through a class name, singletons, files, platform channels and
  mock state are not seen. A per-test reset is a `setUp`/`tearDown` that touches
  the state or an `addTearDown(...)` in the test that names it.
- `complex-snapshot`: the literal must be the second argument of `expect` /
  `expectLater` or the argument of `equals(...)` there; an expected value held in
  a variable or built by another matcher is not measured. Its inner lines are data
  and do not count toward `verbose-test`. A text file is found when
  `File('<literal path>').readAs*()` appears inside the `expect`, relative to the
  package root (the directory above `test/` or `integration_test/`) or to the test
  file. Image goldens (`matchesGoldenFile`) are binary and have no lines or
  nesting to measure, so they are not a `complex-snapshot`.
- `missing-assertion`: an assertion made by a function of another package under a
  different name is not recognised, so such a test is reported. A function from
  another file is followed one file deep, and only when the code provider
  places it in a test file or under `test_support_patterns`.
- `conditional-assertion`: a loop or condition around the `test(...)` call itself
  (generated cases) is not a conditional assertion. Assertions in a conditional
  expression (`a ? expect(...) : ...`) or in a helper are not seen.
- `exception-handling`: only `try` statements written in the test body.
- `sleepy-test`: under `testWidgets` the clock is fake, so `Future.delayed` counts
  only inside `tester.runAsync(...)`, and `pump(duration)` only in a file that uses
  a live binding; whether a `pump(duration)` on the fake clock stands in for a
  wait is not decidable from source and is not reported. Calls inside
  `fakeAsync(...)` are virtual time. `Timer` and polling loops are not seen.
- `skipped-without-reason`: a `skip:` that is a variable or another expression is
  not judged. `duplicate-test-name`: descriptions with interpolation are not
  compared.
- With Serena, `flutter_test` and Flutter types resolve only when its Dart server
  runs with a Flutter SDK. Without one the source-level checks still run; calls that go
  through Flutter types stay unresolved or count as not production.

## Options

Options change what counts as each smell. Unknown keys are rejected. The same
options apply to all three languages; the Dart-only smells have none.

| Option | Default | Meaning |
|--------|---------|---------|
| `verbose_max_lines` | `60` | Code lines allowed in one test body (blank, comment-only and docstring lines and the inside of multi-line string or snapshot literals do not count) |
| `overcommented_max_density` | `0.3` | Comment-only lines / (comment-only + code lines) |
| `overcommented_min_comment_lines` | `3` | Fewest comment-only lines before density is considered |
| `snapshot_max_lines` | `50` | Non-blank lines of one snapshot |
| `snapshot_max_depth` | `5` | `{}`/`[]` nesting of one snapshot |
| `eager_max_checked_calls` | `3` | Distinct production callables one test may check |
| `eager_count_unasserted_calls` | `false` | Count every production call in the test, asserted or not |
| `lazy_min_tests` | `2` | Tests sharing one call and fixture before they are reported |
| `general_fixture_min_unused_tests` | `1` | In-scope tests that leave a setup field unused |
| `general_fixture_min_unused_share` | `0.5` | Share of in-scope tests that leave it unused (`1.0`: no test uses it) |
| `test_support_patterns` | tests, fixtures, mocks, `conftest.py`, test utils, `integration_test/`, `test_driver/` | Path regexes whose declarations are test support, not production |
| `max_lsp_calls` | `400` | Questions about symbols per audit; what is left goes to `unresolved` |

## Acting on findings

A finding is a candidate. Read the test, then decide:

- A real defect (tests that share state, an assertion inside a condition, an assertion that cannot fail): fix it.
- A matter of style (several functions in one test, a setup value that one test does not need): change it only when
  the test becomes clearer. Otherwise leave the test and say why in one line.

To fix one: split an eager test, merge lazy tests into one test with all assertions, move a general fixture's unused
part to the tests that need it (or request a side-effect-only pytest fixture with `@pytest.mark.usefixtures`), give
each test its own state or a per-test reset, shorten the test, delete comments that restate the code, assert on the
values that matter instead of a large snapshot. Dart-only smells: add the assertion, assert unconditionally (one
test per case, `throwsA(...)` for an exception), wait for the condition instead of a duration (`pumpAndSettle`,
`expectLater` with a stream or future matcher, `fakeAsync`), give the skip a reason string, rename or delete the
duplicate, delete or fill the empty test, remove the `debugPrint`, assert on a value the code under test produced.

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
