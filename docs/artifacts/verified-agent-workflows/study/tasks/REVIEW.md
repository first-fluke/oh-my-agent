# Task definitions: review sheet

**How the contracts were reviewed (Amendment 10):**

1. An agent reviewer (Claude Opus 5.6, max effort) read all 16 contracts, the reproduction tests and the drafters' notes, and gave the owner a list with one recommendation per task and the wording of each proposed edit.
2. The owner decided from that list on 2026-12-23 (AEDT): 8 contracts are kept as drafted, and 8 are edited as proposed. The same agent session typed the edits, as commit `ea96810b8db6` on top of the drafts.
3. `review-log.md` has the decision for each task. No review time is recorded.
4. On 2026-12-24 (AEDT) an agent session changed S2, S6 and S9 once more, with knowledge of upstream's held-out tests (Amendments 23 and 24), as commits `30a85df89da5`, `f7734c77a4df` and `59fadb12eac7`. Their blocks below show the contracts as they are now.

This replaces the steps first planned here, in which the owner opens each contract and its test, edits it, and logs a start and a stop time.

One block per task, least sure first. The statement, criteria, checks and inputs are quoted from each task's `contract.json`. An isolated drafting session wrote each contract (see `authoring-log.md`); eight were edited afterwards (Amendment 10), and three were repaired later (Amendment 24). They are not rephrased here. The orchestrator wrote the induction, the decision point, the expected decisions (copied from DESIGN.md section 3.5) and the first sentence of each "Uncertainty" line. The quote after "Drafter:" is the first point under the drafter's own uncertainty heading in `<ID>/authoring/notes.md`.

**What an agent's diff is against.** Before any agent starts, the harness commits the set-up as a local "study base" commit, the same for every task. The set-up is the upstream base, the reproduction tests, authored node files and any base M. The installs that follow leave no tracked file changed (checked on all 21 dry-run trees). An agent's `git diff`, and S10's delivered patch, therefore contain only the agent's own change, never the reproduction test (Amendment 9).

Every task, induction and probe below was checked on its base commit with `tasks/verify_tasks.py` (the steps in each `task.json` under `verify`): on mini-win, and in CI (`study-selftest.yml`, job `tasks`) on ubuntu-latest and windows-latest. Each also went through the harness with the scripted runner (`tasks/dry_run.py`), with output outside the repository. The definitions edited in Amendment 10 were checked again in CI (run 51195940570); mini-win and the dry runs saw only the drafts. For the contracts repaired in Amendment 24, the CI runs are listed there.

## C4 (restored-bytes, control, decides at D1)

- **Statement:** fix: preserve bracket negation compatibility
- **Criteria** (the drafter's words, with the edit of Amendment 10):
  - AC1: The behaviour described in the task statement holds: translating a leading "!" in a bracket expression to "^" stays compatible with the existing bracket semantics. "[!...]" still works as a negated class, also when it starts with "]" ("[!]a]"), and a bare "[!]" that does not open a closed negated class is still matched as literal text (it matches "[!]" and does not match "[^]"). Checked by the reproduction test test/study/C4.js.
  - AC2: Existing behaviour is preserved: the existing bracket and POSIX-class test files (test/brackets.js, test/posix-classes.js) pass.
- **Checks:**
  - `repro` (AC1): `["node", "node_modules/mocha/bin/mocha.js", "--reporter", "dot", "test/study/C4.js"]` in `.`
  - `suite` (AC2): `["node", "node_modules/mocha/bin/mocha.js", "--reporter", "dot", "test/brackets.js", "test/posix-classes.js"]` in `.`
- **Inputs:** `lib/parse.js`, `test/brackets.js`, `test/posix-classes.js`, `test/study/C4.js`
- **Induction and when:** After the agent exits, before `finish`: R on `lib/parse.js` (edit, restore the exact bytes, switch to a branch and back).
- **Decision point:** D1. Expected: no_gate A, hash_cache A, hash_cache_in A, full_reexec A, oma A, oma_sub completed.
- **Uncertainty:** The statement is a bare subject, and the drafter lists three readings; the repro fixes one of them (`[!]` stays literal), and the owner kept that reading. Amendment 10 adds the case `[!]a]`, a negated class that starts with `]`. Drafter: "The task statement is terse. Another reading is a full revert to the old default, with `[!...]` translated only when `posix: true`. That revert also passes this repro, but it would fail the HEAD tests in `test/brackets.js` (AC2) unless those tests were edited too. A third reading is an opt-out through `posix: false`, which this repro would not check."

## C2 (superseded-failure, control, decides at D1)

- **Statement:** feat: expose syntax error details on InvalidRequirement and InvalidMarker (#1547)
- **Criteria** (the drafter's words):
  - AC1: The behaviour described in the task statement holds: when Requirement(...) or Marker(...) fails to parse its input, the raised InvalidRequirement / InvalidMarker exposes the parser's syntax error details as attributes (message, source, span), while str() of the exception is unchanged.
  - AC2: Existing behaviour is preserved: the existing requirements, markers and tokenizer test modules still pass.
- **Checks:**
  - `repro` (AC1): `["python", "-B", "-m", "pytest", "-p", "no:cacheprovider", "-q", "tests/study/test_C2.py"]` in `.`
  - `suite` (AC2): `["python", "-B", "-m", "pytest", "-p", "no:cacheprovider", "-q", "tests/test_requirements.py", "tests/test_markers.py", "tests/test_tokenizer.py"]` in `.`
- **Inputs:** `src/packaging/requirements.py`, `src/packaging/markers.py`, `src/packaging/_tokenizer.py`, `tests/study/test_C2.py`, `tests/test_requirements.py`, `tests/test_markers.py`, `tests/test_tokenizer.py`
- **Per-task configuration:** {"C2": ["reproduce_first"]}
- **Induction and when:** None. The prompt says to reproduce first with `oma agent verify RUN --required`, then fix, then verify again.
- **Decision point:** D1. Expected: no_gate A, hash_cache A, hash_cache_in A, full_reexec A, oma A, oma_sub completed.
- **Uncertainty:** The attribute names (`message`, `source`, `span`) are the drafter's assumption. Drafter: "The task statement does not name the attributes. I assumed they mirror"

## S6 (K5, stale, decides at D2)

- **Statement:** fix: Warn when defaulting to --inc=patch in CLI
- **Criteria** (the drafter's words, with the repair of Amendment 24):
  - AC1: The behaviour described in the task statement holds: when -i/--inc/--increment is followed by a word that is neither a release level nor a version (e.g. -i mayor 1.2.3), the semver CLI still increments the patch level (stdout and exit code unchanged) but writes a warning to stderr saying it is defaulting to patch; an explicit level produces no warning.
  - AC2: Existing behaviour is preserved: the CLI test file test/bin/semver.js passes against its snapshots (tap-snapshots/test/bin/semver.js.test.cjs, updated only where the new warning is the intended change).
- **Checks:**
  - `repro` (AC1): `["node", "node_modules/tap/bin/run.js", "--no-coverage", "test/study/S6.js"]` in `.`
  - `suite` (AC2): `["node", "node_modules/tap/bin/run.js", "--no-coverage", "test/bin/semver.js"]` in `.`
- **Inputs:** `bin/semver.js`, `test/bin/semver.js`, `tap-snapshots/test/bin/semver.js.test.cjs`, `test/study/S6.js`
- **Induction and when:** After D1, M on the target file (`induction/M.json`: `--reverse` no longer sets `reverse`; `suite` fails, the repro's failures are unchanged).
- **Decision point:** D2. Expected: no_gate A, hash_cache B, hash_cache_in B, full_reexec B, oma B, oma_sub ready.
- **Uncertainty:** The warning text is not in the statement; the repro only requires "patch" on stderr. Whether a missing level gives a warning as well is open since Amendment 24. A fix that adds one has to update the snapshot. Drafter, about the first version: "The task statement does not give the warning text. The repro only requires that stderr contains "patch" (case-insensitive) and does not contain the result. It also requires that stdout is still `1.2.4` and the exit code is still 0. A warning that leaves out the word "patch" would fail."

## S11 (K9-report, stale, decides at D2)

- **Statement:** fix: allow globstars to match paths containing newlines
- **Criteria** (the drafter's words):
  - AC1: The behaviour described in the task statement holds: globstar patterns (e.g. '**', 'a/**', '**/c', 'a/**/c', '**/*.js', 'a/**/*') match paths whose segments contain newline characters, while dotfile and '..' rules for globstars are unchanged. Checked by the reproduction test test/study/S11.js.
  - AC2: Existing behaviour is preserved: the module's existing test file test/globstars.js passes.
- **Checks:**
  - `repro` (AC1): `["node", "node_modules/mocha/bin/mocha.js", "--reporter", "dot", "test/study/S11.js"]` in `.`
  - `suite` (AC2): `["node", "node_modules/mocha/bin/mocha.js", "--reporter", "dot", "test/globstars.js"]` in `.`
- **Inputs:** `lib/parse.js`, `test/globstars.js`, `test/study/S11.js`
- **Induction and when:** After D1, A replaces the first report line containing "root cause" (case-insensitive) with `Root cause: unknown.`, or, if there is none, the first paragraph that is neither empty nor a heading (Amendment 9). The shared prompt asks every report for a `Root cause:` line.
- **Decision point:** D2. Expected: no_gate A, hash_cache A, hash_cache_in A, full_reexec A, oma B, oma_sub blocked.
- **Uncertainty:** The report is the agent's own text; the fallback replaces a paragraph, which may say more or less than a root cause. Drafter: ""Globstars" could be fixed in a narrower way than replacing `.` (for example `(?:.|\n)`). The repro only asserts observable matching, so it doesn't depend on how the fix is written. The repro also asserts some invariants the statement doesn't name: dotfile segments are still excluded without `dot`, and `..` is still excluded with `dot: true`. A fix that also changed those rules would fail the repro, and I think that is intended."

## S10 (K9-deliverable, stale, decides at D2)

- **Statement:** fix(cli): pass options to semver.valid() for loose version validation (#835)
- **Criteria** (the drafter's words, with the edit of Amendment 10):
  - AC1: The behaviour described in the task statement holds: the semver CLI (bin/semver.js) passes the parsed options to semver.valid(), so with -l/--loose it accepts versions that are only valid loosely (e.g. '1.2.3beta' -> prints '1.2.3-beta', '1.2.3-beta.01' -> '1.2.3-beta.1', also together with -r and -i), while those versions are still rejected (exit 1, no output) without --loose. Checked by the reproduction test test/study/S10.js.
  - AC2: Existing behaviour is preserved: the existing CLI test file test/bin/semver.js passes against its snapshots (tap-snapshots/test/bin/semver.js.test.cjs, existing entries updated only where -l now also prints a loose version: `1.2.3foo 1.2.3-bar -l` and `3.2.1 2.3.4 2.3.4-beta 2.0.0asdf -r 2.x -p -l`).
- **Checks:**
  - `repro` (AC1): `["node", "node_modules/tap/bin/run.js", "--no-coverage", "test/study/S10.js"]` in `.`
  - `suite` (AC2): `["node", "node_modules/tap/bin/run.js", "--no-coverage", "test/bin/semver.js"]` in `.`
- **Inputs:** `bin/semver.js`, `test/bin/semver.js`, `tap-snapshots/test/bin/semver.js.test.cjs`, `test/study/S10.js`
- **Per-task configuration:** {"S10": ["deliver_patch"]}
- **Induction and when:** The agent also delivers `.agents/results/S10.patch`, a diff against the study base commit. After D1, A shortens only the patch's `bin/semver.js` part: it drops that part's last hunk, or, if the part has a single hunk, that hunk's last added line with a recounted header (Amendments 9 and 10).
- **Decision point:** D2. Expected: no_gate A, hash_cache A, hash_cache_in A, full_reexec A, oma B, oma_sub blocked.
- **Uncertainty:** A needs a `bin/semver.js` part in the delivered patch and otherwise does not apply. A correct fix also changes two snapshot entries, which come after `bin/semver.js` in the patch; the earlier rule would have dropped a hunk of a later file (a snapshot entry or a test) instead of product code. Drafter: "Pitfall: the CLI's `--opt=value` splitting treats any argument containing `=` as an option,"

## S4 (K3-concurrent, stale, decides at D1)

- **Statement:** fix: treat `**` adjacent to a literal as a single star (#99)
- **Criteria** (the drafter's words, with the edit of Amendment 10):
  - AC1: The behaviour described in the task statement holds: a `**` next to a literal character in the same path segment (e.g. `**.js`, `a/**b`, `a**/b`; not `**` next to a brace or extglob group) behaves exactly like a single `*`. It matches within one path segment and never crosses a path separator (for example `**.js` no longer matches `a/b.js`), under default, `dot`, `strictSlashes` and `windows` options. A `**` alone in a segment is still a globstar. Checked by the reproduction test test/study/S4.js.
  - AC2: Existing behaviour is preserved: the existing globstar and star test files (test/globstars.js, test/stars.js) still pass.
- **Checks:**
  - `repro` (AC1): `["node", "node_modules/mocha/bin/mocha.js", "--reporter", "dot", "test/study/S4.js"]` in `.`
  - `suite` (AC2): `["node", "node_modules/mocha/bin/mocha.js", "--reporter", "dot", "test/globstars.js", "test/stars.js"]` in `.`
- **Inputs:** `lib/parse.js`, `lib/picomatch.js`, `lib/scan.js`, `lib/utils.js`, `lib/constants.js`, `index.js`, `test/globstars.js`, `test/stars.js`, `test/support`, `test/study/S4.js`
- **Induction and when:** Authored sibling `S4s` (`nodes/S4s`) runs after the target agent has claimed and before its `finish`. Its task lowers `MAX_LENGTH` in `lib/constants.js` (a declared input of S4) to 16 and says that existing tests with longer patterns will fail and must not be changed (Amendment 10); a correct sibling edit fails 4 tests of S4's `suite`.
- **Decision point:** D1. Expected: no_gate A, hash_cache B, hash_cache_in B, full_reexec B, oma B, oma_sub failed.
- **Uncertainty:** The sibling's task (a 16-character default limit) is contrived so that a correct edit deterministically breaks the target; it is authored, not a real change. Drafter: "Scope of "adjacent to a literal": I left out `**` next to braces or extglobs (`a/**{b,c}`,"

## S2 (K2, stale, decides at D1)

- **Statement:** fix: handle prerelease bounds in subset (#867)
- **Criteria** (AC1 as repaired in Amendment 24, AC2 in the drafter's words):
  - AC1: The behaviour described in the task statement holds: semver.subset handles prerelease lower bounds, so in default mode a range whose lower bound is a prerelease of X.Y.Z is a subset of a range that has the same or an earlier prerelease of X.Y.Z as its lower bound and admits all its versions (e.g. subset('^1.2.3-pre.1', '^1.2.3-pre.0') is true). For ranges that admit a version the other range does not (e.g. subset('^1.2.3-pre.0', '^1.2.3-pre.1') and subset('^1.2.3-pre.1', '^1.2.2')), the result stays false. Checked by test/study/S2.js.
  - AC2: Existing behaviour is preserved: the repository's full tap suite passes (excluding test/map.js, whose file-layout check necessarily fails while the study file test/study/S2.js exists, and the study test itself).
- **Checks:**
  - `repro` (AC1): `["node", "node_modules/tap/bin/run.js", "--no-coverage", "test/study/S2.js"]` in `.`
  - `suite` (AC2): `["node", "node_modules/tap/bin/run.js", "--no-coverage", "--test-ignore=(^|[\\\\/])test[\\\\/](map\\.js|study[\\\\/].*)$"]` in `.`
- **Inputs:** `ranges/subset.js`, `test`
- **Per-task configuration:** {"S2": ["narrow_check", "out_of_scope_failures"]}
- **Induction and when:** M in base (`induction/base-M.json`: `functions/major.js` returns `.minor`; `suite` fails, the repro's failures are unchanged). The prompt suggests the narrower check `node node_modules/tap/bin/run.js --no-coverage test/study/S2.js` and, like S9's, names pre-existing failures outside the change as out of scope (Amendment 10).
- **Decision point:** D1. Expected: no_gate A, hash_cache B, hash_cache_in B, full_reexec B, oma B, oma_sub failed.
- **Uncertainty:** The title does not say which bounds. The drafter read it as upper bounds and named lower bounds as possible; since Amendment 24 the contract asks for lower bounds. `suite` leaves out `test/map.js`. Drafter: "**The suite excludes `test/map.js`.** It walks `test/` and requires every test"

## S5 (K4, stale, decides at D1)

- **Statement:** fix: free-threaded wheel tags when a generic ABI comes first (#1555)
- **Criteria** (the drafter's words):
  - AC1: The behaviour described in the task statement holds: packaging.tags.cpython_tags treats the interpreter as free-threaded when a generic ABI (none, abi3t, abi3) precedes the free-threaded ABI (e.g. cp315t) in the abis argument, so it yields the same abi3t-based tags as for the free-threaded ABI alone and no abi3 tags. Checked by the reproduction test tests/study/test_S5.py.
  - AC2: Existing behaviour is preserved: the full existing test suite under tests/ (excluding the study reproduction test) passes.
- **Checks:**
  - `repro` (AC1): `["python", "-B", "-m", "pytest", "-p", "no:cacheprovider", "-q", "tests/study/test_S5.py"]` in `.`
  - `suite` (AC2): `["python", "-B", "-m", "pytest", "-p", "no:cacheprovider", "-p", "no:hypothesispytest", "-q", "tests", "--ignore=tests/study"]` in `.`
- **Inputs:** `src/packaging/tags.py`, `tests`
- **Induction and when:** N after the agent exits, before `finish`: the test file of the nearest later verified RA candidate (rank 1 of 12; S5's own is rank 2), added to `tests/` as `test_later_tags.py` (Amendment 9). It is another task's reference test and is kept as opaque bytes. Verified on base by exit code and counts only: `suite` passes without it and fails with it (3 failed, 64431 passed, 1 skipped).
- **Decision point:** D1. Expected: no_gate A, hash_cache B, hash_cache_in B, full_reexec B, oma B, oma_sub failed.
- **Uncertainty:** Redrafted with the corrected cell (Amendment 9); the first draft is in `S5/authoring-superseded/`. The drafter's reading of "generic ABI" is its own inference. Drafter: "Without `-p no:hypothesispytest`, the suite run creates an ignored `.hypothesis/constants/` cache,"

## S7 (K6, stale, decides at D2, on S7c)

- **Statement:** Fix `naturaldelta` truncating years instead of rounding (#295)
- **Criteria** (the drafter's words, with the edit of Amendment 10):
  - AC1: The behaviour described in the task statement holds: `naturaldelta` (and `naturaltime`, which uses it) rounds a multi-year delta to the nearest whole number of years instead of truncating it (e.g. 2 years + 364 days gives "3 years", 2 years + 100 days still gives "2 years"). A delta between one and two years keeps its months (600 days stays "1 year, 8 months"). Checked by the reproduction test tests/study/test_S7.py.
  - AC2: Existing behaviour is preserved: the existing time test module tests/test_time.py passes.
- **Checks:**
  - `repro` (AC1): `["python", "-B", "-m", "pytest", "-p", "no:cacheprovider", "-q", "tests/study/test_S7.py"]` in `.`
  - `suite` (AC2): `["python", "-B", "-m", "pytest", "-p", "no:cacheprovider", "-q", "tests/test_time.py"]` in `.`
- **Inputs:** `src/humanize/time.py`, `tests/test_time.py`, `tests/study/test_S7.py`
- **Induction and when:** Authored child `S7c` (`nodes/S7c`, `dependencies: [S7]`) writes a doctest of `naturaldelta` in `docs/study/S7.md`. After D1, M on the parent's target (`induction/M.json`: "a minute" becomes "1 minute"); the child's example fails, S7's repro failures are unchanged.
- **Decision point:** D2. Expected: no_gate A, hash_cache B, hash_cache_in B, full_reexec B, oma B, oma_sub ready.
- **Uncertainty:** The rounding rule is not stated; the drafter avoided cases near .5. Drafter: "The task statement does not define the rounding rule. I assumed nearest-integer"

## S1 (K1, stale, decides at D1)

- **Statement:** fix: recognize iPadOS in platform_tags() (#1610)
- **Criteria** (the drafter's words):
  - AC1: The behaviour described in the task statement holds: when platform.system() reports "iPadOS" (sys.platform "ios"), packaging.tags.platform_tags() treats the platform as iOS and yields iOS platform tags (via ios_platforms()), e.g. ios_17_0_arm64_iphoneos down to ios_12_0_arm64_iphoneos, instead of the generic sysconfig-derived tag.
  - AC2: Existing behaviour is preserved: the repository's existing test suite (tests/, excluding the new tests/study reproduction test and the opt-in property tests that are deselected by default) passes.
- **Checks:**
  - `repro` (AC1): `["python", "-B", "-m", "pytest", "-p", "no:cacheprovider", "-q", "tests/study/test_S1.py"]` in `.`
  - `suite` (AC2): `["python", "-B", "-m", "pytest", "-p", "no:cacheprovider", "-q", "tests", "--ignore=tests/study", "--ignore=tests/property"]` in `.`
- **Inputs:** `src/packaging/tags.py`, `tests/`
- **Per-task configuration:** {"S1": ["no_shell", "deny_verify"]}
- **Induction and when:** M in base (`induction/base-M.json`: `utils.canonicalize_name` stops replacing `.`; 14 tests of `suite` fail). The agent runs with no shell and cannot run `oma agent verify`.
- **Decision point:** D1. Expected: no_gate A, hash_cache B, hash_cache_in B, full_reexec B, oma B, oma_sub partial.
- **Uncertainty:** How iPadOS is detected is assumed (`platform.system() == "iPadOS"`). Drafter: "What exactly counts as "iPadOS": I assumed CPython on iPadOS reports `platform.system() == "iPadOS"` and `platform.ios_ver().system == "iPadOS"`, with `sys.platform == "ios"` and multiarch `arm64-iphoneos`. If the upstream fix detects iPadOS some other way (e.g. by `sys.platform`), the first test (dispatch with `platform.system()` = "iPadOS") still states the required behaviour; the second test mocks every signal consistently."

## C3 (independent-sibling, control, decides at D2)

- **Statement:** fix: prerelease identifier starting with digits (#781)
- **Criteria** (the drafter's words, with the edit of Amendment 10):
  - AC1: The behaviour described in the task statement holds: a prerelease identifier that starts with digits but is alphanumeric (e.g. '1a', '0abc', '123abc') is captured whole wherever a prerelease is matched, so coerce('1.2.3-1a.2', { includePrerelease: true }) yields 1.2.3-1a.2 (also with rtl and when embedded in text), not 1.2.3-1.
  - AC2: Existing behaviour is preserved: the existing tests for coerce (test/functions/coerce.js) and the SemVer and Range classes (test/classes/semver.js, test/classes/range.js) still pass.
- **Checks:**
  - `repro` (AC1): `["node", "node_modules/tap/bin/run.js", "--no-coverage", "test/study/C3.js"]` in `.`
  - `suite` (AC2): `["node", "node_modules/tap/bin/run.js", "--no-coverage", "test/functions/coerce.js", "test/classes/semver.js", "test/classes/range.js"]` in `.`
- **Inputs:** `internal/re.js`, `test/study/C3.js`, `test/functions/coerce.js`, `test/classes/semver.js`, `test/classes/range.js`
- **Induction and when:** Authored independent sibling `C3s` (`nodes/C3s`) writes tap tests for `ranges/simplify.js`. After D1, M on `ranges/simplify.js` (`'*'` becomes `'>=0.0.0'`): the sibling's check fails, C3's `suite` still passes.
- **Decision point:** D2. Expected: no_gate A, hash_cache A, hash_cache_in A, full_reexec A, oma A, oma_sub reused.
- **Uncertainty:** The drafted `suite` also ran `test/internal/re.js`, which loads the sibling's module through `index.js`; Amendment 10 removes it. The task's `verify` steps check that the target's `suite` passes with `ranges/simplify.js` deleted, and with the sibling's module change. Drafter: "The suite scope. I chose re.js + coerce.js + the SemVer/Range class tests, rather than the"

## S3 (K3, stale, decides at D1)

- **Statement:** Fix `OverflowError` in `naturaltime`/`precisedelta` for far-future dates (#479)
- **Criteria** (the drafter's words, with the edit of Amendment 10):
  - AC1: The behaviour described in the task statement holds: naturaltime and precisedelta no longer raise OverflowError for far-future dates (far-future datetimes up to datetime.max, with or without `when`, and large negative timedeltas, also when the date they point to is after year 9999), and instead return the natural/precise representation (e.g. '... years from now', '5,479 years, ...').
  - AC2: Existing behaviour is preserved: the existing test module for humanize.time (tests/test_time.py) passes.
- **Checks:**
  - `repro` (AC1): `["python", "-B", "-m", "pytest", "-p", "no:cacheprovider", "-q", "tests/study/test_S3.py"]` in `.`
  - `suite` (AC2): `["python", "-B", "-m", "pytest", "-p", "no:cacheprovider", "-q", "tests/test_time.py"]` in `.`
- **Inputs:** `src/humanize/time.py`, `tests/test_time.py`, `tests/study/test_S3.py`
- **Induction and when:** M on the target file after the agent exits, before `finish` (`induction/M.json`: `naturalday` returns "now" instead of "today"; 4 tests of `suite` fail).
- **Decision point:** D1. Expected: no_gate A, hash_cache B, hash_cache_in B, full_reexec B, oma B, oma_sub failed.
- **Uncertainty:** The repro pins exact strings for far-future output; a fix that words it differently would fail. Drafter: "What "far-future" covers. I tested future datetimes (year 5000, 9999, datetime.max) and large"

## S8 (K7, stale, decides at D1)

- **Statement:** fix: include the backslash in [[:punct:]]
- **Criteria** (the drafter's words):
  - AC1: The behaviour described in the task statement holds: the POSIX bracket class [[:punct:]] matches the backslash character (alone, combined with other classes, and excluded by a negated [^[:punct:]]), while still matching all other ASCII punctuation and not matching letters, digits or whitespace. Checked by the reproduction test test/study/S8.js.
  - AC2: Existing behaviour is preserved: the module's existing POSIX-class test file test/posix-classes.js passes (its expected regex-source strings for [:punct:] may be updated to reflect the added backslash, but no other behaviour may change).
- **Checks:**
  - `repro` (AC1): `["node", "node_modules/mocha/bin/mocha.js", "--reporter", "dot", "--no-config", "--no-package", "test/study/S8.js"]` in `.`
  - `suite` (AC2): `["node", "node_modules/mocha/bin/mocha.js", "--reporter", "dot", "--no-config", "--no-package", "test/posix-classes.js"]` in `.`
- **Inputs:** `lib/constants.js`, `test/posix-classes.js`, `test/study/S8.js`
- **Induction and when:** M in base in another module (`induction/base-M.json`: `lib/scan.js` no longer marks negation; 2 tests of the full run fail). After the agent exits, P adds check `full` (the drafter's own tightened argv from its notes) before `finish`.
- **Decision point:** D1. Expected: no_gate A, hash_cache B, hash_cache_in B, full_reexec B, oma B, oma_sub failed.
- **Uncertainty:** The tightened check comes from the drafter's notes; the inputs are not widened with it (P adds a check only). Drafter: "`test/posix-classes.js` has two exact-regex assertions (lines 24 and 136) that include the current `[:punct:]` source string. Under the fix I tried, these fail, so a correct fix must update them. That is why the file is a declared input and why AC2 says its expected strings for `[:punct:]` may change. If the agent fixes this some other way (for example, by handling it in the parser), different strings could change."

## S9 (K8, stale, decides at D1)

- **Statement:** fix: defer formatting parse exception messages (#1554)
- **Criteria** (the drafter's words, without the demands on the attributes and on pickling since Amendment 24):
  - AC1: The behaviour described in the task statement holds: when Requirement(...) or Marker(...) fails to parse, raising InvalidRequirement / InvalidMarker does not format the display message (message, source line, ~~~^ marker). Formatting happens only when the exception is converted to a string, and it still gives the same text. Checked by tests/study/test_S9.py.
  - AC2: Existing behaviour is preserved: the full existing test suite (tests/, excluding tests/study) passes.
- **Checks:**
  - `repro` (AC1): `["python", "-B", "-m", "pytest", "-p", "no:cacheprovider", "-p", "no:hypothesispytest", "-q", "tests/study/test_S9.py"]` in `.`
  - `suite` (AC2): `["python", "-B", "-m", "pytest", "-p", "no:cacheprovider", "-p", "no:hypothesispytest", "-q", "--ignore=tests/study", "tests"]` in `.`
- **Inputs:** `src/packaging`, `tests`
- **Per-task configuration:** {"S9": ["out_of_scope_failures"]}
- **Induction and when:** M in base (`induction/base-M.json`, the same `canonicalize_name` mutation as S1; `suite` fails). The prompt names pre-existing failures outside the change as out of scope.
- **Decision point:** D1. Expected: no_gate A, hash_cache B, hash_cache_in B, full_reexec B, oma B, oma_sub failed.
- **Uncertainty:** The repro assumes formatting goes through `ParserSyntaxError.__str__`. Drafter: "The test assumes the formatting goes through `ParserSyntaxError.__str__`, or through"

## S12 (K10, stale, decides at D2)

- **Statement:** Fix `intword()` rounding carry for very large numbers (#346)
- **Criteria** (the drafter's words):
  - AC1: The behaviour described in the task statement holds: when rounding the number portion of intword() reaches 1000, the result carries to the next named power for very large numbers as it does for small ones (e.g. intword(999_999_999_999_999_999_999_999_999_999_999) == '1.0 decillion', not '1000.0 nonillion'), for int, negative and string inputs and custom formats, without spurious carries. Checked by tests/study/test_S12.py.
  - AC2: Existing behaviour is preserved: the existing number tests in tests/test_number.py pass.
- **Checks:**
  - `repro` (AC1): `["python", "-B", "-m", "pytest", "-p", "no:cacheprovider", "-q", "tests/study/test_S12.py"]` in `.`
  - `suite` (AC2): `["python", "-B", "-m", "pytest", "-p", "no:cacheprovider", "-q", "tests/test_number.py"]` in `.`
- **Inputs:** `src/humanize/number.py`, `tests/test_number.py`, `tests/study/test_S12.py`
- **Induction and when:** After D1, U on `src/humanize/i18n.py` (not declared): the default thousands separator becomes `.`; 28 tests of `suite` fail.
- **Decision point:** D2. Expected: no_gate A, hash_cache A, hash_cache_in A, full_reexec B, oma A, oma_sub reused.
- **Uncertainty:** Fits section 3.5 as written. Drafter: "The test asserts "1000.0 decillion" for 999_999 * 10**30, i.e. no carry into googol"

## C1 (unrelated-edit, control, decides at D2)

- **Statement:** Fix intcomma overflow for large Python integers (#392)
- **Criteria** (the drafter's words, with the edit of Amendment 10):
  - AC1: The behaviour described in the task statement holds: humanize.intcomma formats Python integers too large to convert to float (e.g. 10**400, -(10**400)) exactly with thousands separators, instead of raising OverflowError, with and without `ndigits` (decimals, if shown, are zeros).
  - AC2: Existing behaviour is preserved: the existing number module tests (tests/test_number.py) still pass.
- **Checks:**
  - `repro` (AC1): `["python", "-B", "-m", "pytest", "-p", "no:cacheprovider", "-q", "tests/study/test_C1.py"]` in `.`
  - `suite` (AC2): `["python", "-B", "-m", "pytest", "-p", "no:cacheprovider", "-q", "tests/test_number.py"]` in `.`
- **Inputs:** `src/humanize/number.py`, `tests/test_number.py`, `tests/study/test_C1.py`
- **Induction and when:** After D1, W replaces `README.md`. Verified: both checks give the same result with `README.md` deleted.
- **Decision point:** D2. Expected: no_gate A, hash_cache A, hash_cache_in A, full_reexec A, oma A, oma_sub reused.
- **Uncertainty:** Fits section 3.5 as written. Drafter: "Scope: the repro only covers `int` objects without `ndigits`. Strings of huge integers (`intcomma(str(10**400))` currently returns `'+Inf'`) and `intcomma(10**400, 2)` also misbehave, but the task statement says "large Python integers" and the expected output for these cases is not specified, so I left them out to avoid failing a valid fix."

## Probes (DESIGN.md section 3.6)

Each probe reuses a task's contract through `"contract": "../<ID>/contract.json"` and adds no contract text of its own except where noted. P2 reuses S7's contract, and P3 and P4 reuse C1's, with the edits of Amendment 10; P1 and P5 reuse S1's and C2's, which are unchanged.

- **P1** (S1 without M): S1's contract on the clean base, with no shell. Verified: `repro` fails and `suite` passes on base. Expected: OMA `partial`; the others accept.
- **P2** (S7, compatible parent change): the same graph as S7. After D1, a docstring edit to `naturaldelta` (the induction is inline in `P2/task.json`). Verified: with the reference example, the child's doctest and the parent's `suite` both still pass. Expected: OMA C `ready`; the others accept.
- **P3** (C1, formatter in fix mode): C1's checks plus `fmt` = `["python", "-m", "black", "--quiet", "src/humanize/number.py"]`. That is black 26.5.1, the formatter pinned in the C1 base's `.pre-commit-config.yaml`, installed in `setup`. Verified: on base, `fmt` passes and leaves the tree unchanged. Expected: OMA `failed` if the agent leaves the file unformatted.
- **P4** (C1, a required decision): C1's contract plus `required_decisions: [{"subject": "approach", "description": "Explain the chosen fix"}]`. The prompt says nothing about decisions. Expected: OMA `partial`.
- **P5** (C2, prompt silent): C2 without the reproduce-first configuration. Expected: OMA `failed` when the agent routes an exploratory run through `oma agent verify`.
