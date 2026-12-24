# Authoring log: the 16 task definitions

The drafting log for `C_contracts` (DESIGN.md §3.2, §8 "Size"). The orchestrator wrote this log up to round 2.
The drafts of the contracts and reproduction tests came only from the isolated drafting sessions described
below. Eight of them were edited afterwards (round 3), and the agent that typed those edits wrote that part.
Two were repaired later (round 4), and the session that did it wrote that part.

## How the contracts were drafted, and what happened before

**Before the procedure change** (2026-12-19, before 09:49Z). A single author (the orchestrator, a Claude
Code worker on mini-win) began by exploring the bases in its own clones, made by fetching each base
commit only:

- It read the S1, S5 and S9 bases of pypa/packaging.
- While reading the S9 base, it printed `InvalidRequirement.__init__` and `InvalidMarker.__init__`. That
  showed the outcome of C2's selected fix, which is an ancestor of the S9 base: the exception attributes
  and their raise sites.
- It stopped and reported this to the coordinator. Nothing had been committed, and no contract or
  reproduction test had been written.

The coordinator replaced the single author with one isolated session per task.

**From then on**, each contract and reproduction test comes from a fresh headless Claude Code session,
one per task:

- Same CLI, model and login as R1: Claude Code 2.1.353, `claude-opus-5-5`.
- Its working directory is a clone of that task's base only.
- Tools: `Bash,Read,Edit,Write,Glob,Grep`, no web. It is told not to use the network. Read/Edit/Write
  are denied on this repository, the scratch area and the Claude configuration.
- Every session gets the same prompt form (`draft/PROMPT.md`): the statement, the §3.3 template, the
  task's §3.5 "Contract specifics" cell verbatim, and the instruction to draft, check on base and say
  what it was unsure about.
- It is not told the kind, the induction or anything about other tasks. Nothing carries over between
  sessions.
- `draft/draft.py` validates each draft: structure, the statement verbatim, the repro fails on base, the
  other checks pass, and the tree stays byte-identical. The draft is then copied unchanged into
  `<ID>/contract.json`, `<ID>/repro/` and `<ID>/authoring/notes.md`.
- A draft that fails validation goes back to its own session, at most twice.
- Transcripts (`session-N.events.jsonl`) and result records (`session-N.result.json`) are kept in
  `<ID>/authoring/`. They are the drafting cost.

Timeline (UTC, 2026-12-19):

- 09:49: C4 trial session.
- 09:52: four groups start, one per repository, sequential within a group.
- 10:43: last task validated (C3).

All 16 contracts validated on their first session. Two runs are kept apart from the counts below:

- **C4 trial** (`C4/authoring-trial/`): the first session, run on the older prompt. It validated, but it
  wrote scratch files to the shared `/tmp`. Those files were deleted, the prompt gained the rule to keep
  scratch under `study-draft/`, and C4 was redrafted by a new session.
- **S2 first attempt** (`S2/authoring-attempt1/`): three sessions. All replied `DRAFT READY`, but the
  orchestrator's collector listed new files through git, and node-semver's `.gitignore` (`/*`) hides
  `study-draft/`. The failure was the orchestrator's, not the drafter's. After the collector was fixed,
  a new session drafted S2 from scratch.

**Audit.** `python tasks/draft/draft.py audit` over all 16 transcripts reports 3 findings. All three
are false positives of the absolute-path pattern on Python source inside heredocs (`m:\n`, `e:\n`, and
the string `"C:\\"`). No network command and no path outside a session's own stage.

**Orchestrator exposure after the change.** The orchestrator wrote the inductions, the authored nodes,
the probes and verification in its own base-only clones. In a repository with several tasks, newer
bases contain the older tasks' selected fixes. The orchestrator saw:

- **picomatch:** the S4 base's HEAD subject is the merge of S11's fix branch ("Merge pull request #202
  from koding88/fix/globstar-newlines"), printed by `git log -1` after the clone.
- **humanize:** while looking for an M line in the S3 base's `src/humanize/time.py`, a grep printed
  `years = round(delta.days / 365)`. This is likely the outcome of S7's selected fix.
- **Contracts:** none of these affected any contract or repro, because the isolated sessions had already
  drafted them.
- **S7:** its induction was chosen on the S7 base only. It is a one-minute wording change in
  `naturaldelta`, away from the year branch, and the S7 repro's failures are identical with and
  without it.

No selected fix commit, diff, held-out test file, sealed manifest, `selection-candidates` or
`selection-verified` artifact was opened by the orchestrator. Induction N's file came through CI (below).

**Induction N, first round (superseded by Amendment 9).**

- CI run 50473815418 took the newest *non-selected* verified candidate: RA rank 5 of 12, "fix(markers): raise InvalidMarker for deeply nested markers (#1450)".
- Its files passed on the S5 base, and the first S5 suite did not run them.
- Those files were removed in round 2.

## Round 2 (Amendment 9), 2026-12-19 to 2026-12-20 UTC

- **12:55–13:00Z: S5 redrafted.** One fresh isolated session drafted S5, with the same prompt form and the corrected section 3.5 cell ("`repro` + full `suite`; inputs declare the `tests/` **directory**"). It validated on its first session.
  - The new `suite` is `pytest tests --ignore=tests/study`, so it runs any new file in `tests/`.
  - The first draft, transcript and result record are in `S5/authoring-superseded/`. Their cost is listed below, apart from the totals.
- **Commit order:**
  - the S1 and S5 contracts, reproduction tests and inductions, and P1, were committed first: S1 and P1 in round 1, the S5 redraft in `6118581a5`;
  - N followed, in `c06d1f15c`.
  - From the N commit on, nothing of S1, S5 or P1 changes except the wiring of N.
- **N, as section 3.4 defines it.**
  - `select/later_tests.py`, in CI run 50491522734, took the nearest *later* verified candidate relative to the S5 base: rank 1 of 12 (S5's own is rank 2). It is a selected task's fix, so its test file is that task's reference test.
  - It was copied as bytes into `S5/induction/N/files/tests/test_later_tags.py` and checked by hash against the CI output. The orchestrator never opened, printed or searched it.
  - Verification records only exit codes and pass/fail counts. On the S5 base the suite passes without N and fails with it: exit 1, 3 failed, 64431 passed, 1 skipped.
  - Once committed, the file is public in this repository (Amendment 9).
- **A rules, the prompt, and the set-up commit:** see Amendment 9.
- **REVIEW.md encoding.** Three section signs in REVIEW.md had been written in cp949: the generator printed through the console into a redirect. That made the file invalid UTF-8, so viewers also mis-rendered the correct ones. The file was regenerated as UTF-8 and the scripts now write UTF-8 explicitly. No other file written by the orchestrator, and no session output, has non-UTF-8 or double-encoded text.

## Round 3 (Amendment 10), 2026-12-23 AEDT

- **Review.** An agent reviewer (Claude Opus 5.6, max effort) read the 16 contracts, their reproduction tests and the drafters' notes against each task's base commit. It ran no test; it tried the function behind induction A on made-up patches. It gave the owner a list with one recommendation per task and the wording of each proposed edit.
- **Decision.** The owner decided from that list: 8 kept, 8 edited as proposed. `review-log.md` has one row per task. No review time is recorded.
- **Typing.** The same agent session typed the edits, as commit `ea96810b8db6` (`C_contracts`). The owner neither wrote nor dictated them.
- **Kept drafts.** The contracts and reproduction tests of C2, S1, S5, S6, S8, S9, S11 and S12 are byte-identical to their sessions' output (`authoring/draft-files.json`).
- **Reviewer exposure.** The reviewer read each repository's bases from the oldest to the newest and wrote down each verdict, with the content of the proposed edit, before it opened the next newer base.
  - Before it judged C2, it had read in `REVIEW.md` (S9 block) and in Amendment 7 what C2's fix adds. C2 is kept.
  - The S9 base showed it C2's fix, the S10 base C3's fix, and the S6 base S10's fix with one more snapshot case in `test/bin/semver.js`. Each older verdict was already written.
  - It typed the final wording of all edits after it had read every base.
  - It also opened the first lines of the changelog in the C2 and C4 bases. They say nothing about the fixes.
  - It opened no upstream pull request or issue, no commit other than the 16 bases, no sealed file, and not the files of S5's induction N.
- **Changed with the edits, outside the contracts and reproduction tests:**
  - induction A takes a file to stay in (`harness/induce.py`), and S10's schedule names `bin/semver.js`;
  - S2's prompt configuration gains `out_of_scope_failures`;
  - the task text of S4's sibling (`S4/nodes/S4s/contract.json`);
  - `verify` steps: S10 also shortens a patch that changes the snapshot and a test; C3 also runs `suite` with `ranges/simplify.js` deleted;
  - the harness self-test: two primitive cases and the case `S10-2f`;
  - the sample patch of `dry_run.py` names `bin/semver.js`, or A would not apply to it.
- **Verification.** CI run 51195940570, on ubuntu-latest and windows-latest. The edited tests were not run against a fixed product. The drafting sessions had done that for the drafts, except for C1.

Size of the edits. The edit distance is the Levenshtein distance in characters between the session's file (`authoring/draft-files.json`) and the edited file.

| Task | Contract lines | Contract edit distance | Repro lines, draft to edited | Repro edit distance | Inputs |
|---|---|---|---|---|---|
| S2 | +1 -1 | 160 | 41 to 45 | 220 | 2 |
| S3 | +1 -1 | 53 | 48 to 55 | 355 | 3 |
| S4 | +1 -1 | 89 | 78, unchanged | 0 | 10 |
| S7 | +1 -1 | 90 | 48 to 53 | 239 | 3 |
| S10 | +1 -1 | 152 | 54 to 61 | 290 | 4 |
| C1 | +1 -1 | 60 | 31 to 39 | 386 | 3 |
| C3 | +3 -3 | 86 | 41, unchanged | 0 | 6 to 5 |
| C4 | +1 -1 | 44 | 26 to 32 | 206 | 4 |

## Round 4 (Amendments 23 and 24), 2026-12-24 AEDT

- **Decision.** The owner decided to repair the contracts of S2, S6 and S9, because contract and upstream disagree there (Amendments 20 and 22).
- **Who.** One agent session (Claude Opus 5.6), the one that built the checks of Amendments 19 to 22. It opened upstream's held-out tests of these three tasks, worded the changes and typed them.
- **Commits.** `30a85df89da5` has the repair of S2 and S6 and the first round of S9. `f7734c77a4df` and `59fadb12eac7` have the second and third round of S9. `fd5656bc02f1` puts S9 back to its former contract, because upstream's fix failed it in every round. This last commit is the new `C_contracts`.
- **Exposure.**
  - Before the opening, it knew the results of Amendments 20 and 22 and had read the five trial fixes.
  - In the opened files it read the lines that upstream's fixes add, and what fails on the trial fixes. In S6, that output also names the older cases of the same test file.
  - It read the unfixed code of S2 and S6 on their own bases. S6's base holds S10's fix.
  - It did not open upstream's fixes of these tasks, the sealed manifest, the tests of C2's fix in S9's base, or a file of induction N.
- **Where the new examples come from.** `^1.2.3-pre.1` and `^1.2.3-pre.0` (S2) and `mayor` (S6) are from the notes of the trial sessions, which were public before the opening. No value is from a held-out test.
- **Nothing else changed:** no statement, prompt, base, induction, prediction or `verify` step.

Size of the change. The edit distance is the Levenshtein distance in characters. S9 has none, because its former contract is back.

| Task | Contract lines | Contract edit distance, to the former one / to the draft | Repro lines, former to new | Repro edit distance, to the former one / to the draft |
|---|---|---|---|---|
| S2 | +1 -1 | 274 / 263 | 45 to 35 | 966 / 779 |
| S6 | +1 -1 | 101 / 101 | 44 to 38 | 303 / 303 |

## Spec problems found and fixed while drafting

- **Python:** checks run with `PYTHONPATH=src`, set in each task's `env`, so every copy imports its own
  sources.
- **Console encoding:** `PYTHONUTF8=1` and `PYTHONIOENCODING=utf-8`, for mini-win's cp949 console.
- **pypa/packaging:**
  - pytest's hypothesis plugin writes `.hypothesis/` even for deselected property tests;
  - the drafters used `-p no:hypothesispytest` (S9, C2) or `--ignore=tests/property` (S1).
- **python-humanize:**
  - babel's batch `compile` fails at these bases;
  - the pool install now compiles each catalogue on its own.
  - The selection job had ignored this install failure.
- **Bare `python` on Windows:** needs `shutil.which`, because `CreateProcess` searches the interpreter's
  directory first. npm `.cmd` shims need `cmd.exe /d /s /c` (`studylib/common.resolve_argv`).
- **node-semver:**
  - tap 16 needs `--no-coverage`, or it writes `.nyc_output`;
  - `test/map.js` fails whenever `test/study/` exists.
- **Drafting harness:** two bugs, the `/tmp` scratch rule and the git-only collector, as above.

## Totals and per-task cost

The contract and reproduction-test sizes in this table are those of the drafts. `authoring_metrics.py` reads the
current files, so it now prints the sizes after rounds 3 and 4.

| Task | Start (UTC) | Finish (UTC) | Sessions | Turns | Wall s | Cost USD | Tokens in / out | Criteria | Checks | Inputs | Deps | Contract lines | Repro lines |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| S1 | 2026-12-19T09:53:42Z | 09:58:36Z | 1 | 12 | 294 | 0.28 | 193,863 / 5,587 | 2 | 2 | 2 | 0 | 15 | 47 |
| S2 | 2026-12-19T10:21:31Z | 10:27:35Z | 1 | 19 | 364 | 0.58 | 499,066 / 13,521 | 2 | 2 | 2 | 0 | 15 | 41 |
| S3 | 2026-12-19T10:01:02Z | 10:03:32Z | 1 | 11 | 150 | 0.35 | 230,411 / 6,654 | 2 | 2 | 3 | 0 | 15 | 48 |
| S4 | 2026-12-19T09:53:02Z | 09:59:11Z | 1 | 19 | 370 | 0.57 | 532,016 / 10,400 | 2 | 2 | 10 | 0 | 26 | 78 |
| S5 | 2026-12-19T12:55:33Z | 13:00:32Z | 1 | 13 | 299 | 0.33 | 259,504 / 5,909 | 2 | 2 | 2 | 0 | 15 | 45 |
| S6 | 2026-12-19T10:32:45Z | 10:34:05Z | 1 | 9 | 80 | 0.25 | 152,281 / 4,908 | 2 | 2 | 4 | 0 | 15 | 44 |
| S7 | 2026-12-19T10:08:55Z | 10:11:55Z | 1 | 6 | 180 | 0.21 | 95,347 / 3,872 | 2 | 2 | 3 | 0 | 15 | 48 |
| S8 | 2026-12-19T10:00:35Z | 10:02:10Z | 1 | 8 | 95 | 0.23 | 129,584 / 4,485 | 2 | 2 | 3 | 0 | 15 | 41 |
| S9 | 2026-12-19T10:04:56Z | 10:17:33Z | 1 | 15 | 757 | 0.43 | 349,437 / 7,866 | 2 | 2 | 2 | 0 | 15 | 113 |
| S10 | 2026-12-19T10:37:38Z | 10:39:38Z | 1 | 13 | 121 | 0.32 | 229,313 / 6,935 | 2 | 2 | 4 | 0 | 15 | 54 |
| S11 | 2026-12-19T10:03:30Z | 10:05:18Z | 1 | 11 | 109 | 0.30 | 192,737 / 6,012 | 2 | 2 | 3 | 0 | 15 | 40 |
| S12 | 2026-12-19T10:17:20Z | 10:20:36Z | 1 | 12 | 197 | 0.31 | 211,098 / 6,130 | 2 | 2 | 3 | 0 | 15 | 66 |
| C1 | 2026-12-19T10:24:40Z | 10:25:54Z | 1 | 7 | 74 | 0.20 | 104,026 / 3,767 | 2 | 2 | 3 | 0 | 15 | 31 |
| C2 | 2026-12-19T10:21:54Z | 10:24:14Z | 1 | 10 | 141 | 0.25 | 165,274 / 4,912 | 2 | 2 | 7 | 0 | 23 | 70 |
| C3 | 2026-12-19T10:42:14Z | 10:43:48Z | 1 | 10 | 95 | 0.29 | 159,882 / 6,926 | 2 | 2 | 6 | 0 | 15 | 41 |
| C4 | 2026-12-19T10:08:09Z | 10:16:03Z | 1 | 18 | 474 | 0.51 | 400,571 / 11,698 | 2 | 2 | 4 | 0 | 15 | 26 |
| **Total** | | | 16 | 193 | 3800 | 5.39 | 3,904,410 / 109,582 | | | | | 259 | 833 |

- `C4/authoring-trial`: 1 session(s), 15 turns, 121 s, 0.48 USD
- `S2/authoring-attempt1`: 3 session(s), 25 turns, 1190 s, 2.32 USD
- `S5/authoring-superseded`: 1 session(s), 9 turns, 105 s, 0.26 USD

## Per task

### S1

- Drafting: 2026-12-19T09:53:42Z to 09:58:36Z, 1 session(s), 12 turns, 294 s, 0.28 USD.
- Contract size: 2 criteria, 2 checks, 2 inputs, 0 dependencies; 15 contract JSON lines, 47 reproduction-test lines.
- Spec problems fixed: The first suite argv created `.hypothesis/` (property tests are collected even when deselected). The drafter added `--ignore=tests/property`.

#### Review (Amendment 10)

- Author's review time: not recorded.
- What changed: nothing. The owner kept the draft.

### S2

- Drafting: 2026-12-19T10:21:31Z to 10:27:35Z, 1 session(s), 19 turns, 364 s, 0.58 USD.
- Contract size: 2 criteria, 2 checks, 2 inputs, 0 dependencies; 15 contract JSON lines, 41 reproduction-test lines.
- Spec problems fixed: `test/map.js` fails whenever `test/study/` exists, so the drafter excluded it from "full suite" with `--test-ignore`. Orchestrator side: the git-only collector missed `study-draft/` (node-semver ignores `/*`), so the first attempt was lost (`S2/authoring-attempt1/`). It was redrafted from scratch after the fix.

#### Review (Amendment 10)

- Author's review time: not recorded.
- What changed: `AC1` covers every prerelease of the bound's version, and the reproduction test checks `-alpha` and `-rc.1` besides `-0`. The prompt names pre-existing failures as out of scope. Agent-proposed, owner-approved, agent-typed.

#### Repair (Amendment 24)

- What changed: `AC1` and the reproduction test ask for prerelease lower bounds instead of upper bounds. Agent-worded, agent-typed.

### S3

- Drafting: 2026-12-19T10:01:02Z to 10:03:32Z, 1 session(s), 11 turns, 150 s, 0.35 USD.
- Contract size: 2 criteria, 2 checks, 3 inputs, 0 dependencies; 15 contract JSON lines, 48 reproduction-test lines.
- Spec problems fixed: The humanize install failed at this base: babel's batch compile and the cp949 console. The pool install now compiles each catalogue on its own with UTF-8 console encoding. The S3 group was restarted once.

#### Review (Amendment 10)

- Author's review time: not recorded.
- What changed: `AC1` and the reproduction test cover a date after year 9999. Agent-proposed, owner-approved, agent-typed.

### S4

- Drafting: 2026-12-19T09:53:02Z to 09:59:11Z, 1 session(s), 19 turns, 370 s, 0.57 USD.
- Contract size: 2 criteria, 2 checks, 10 inputs, 0 dependencies; 26 contract JSON lines, 78 reproduction-test lines.
- Spec problems fixed: None.

#### Review (Amendment 10)

- Author's review time: not recorded.
- What changed: `AC1` is limited to `**` next to a literal. The sibling's task (`nodes/S4s`) says that existing tests will fail and must not be changed. Agent-proposed, owner-approved, agent-typed.

### S5

- Drafting: 2026-12-19T12:55:33Z to 13:00:32Z, 1 session(s), 13 turns, 299 s, 0.33 USD.
- Contract size: 2 criteria, 2 checks, 2 inputs, 0 dependencies; 15 contract JSON lines, 45 reproduction-test lines.
- Spec problems fixed: Redrafted in round 2 with the corrected cell (Amendment 9); the figures here are the redraft's. The drafter added `-p no:hypothesispytest` to the full suite. The first draft is in `S5/authoring-superseded/`.

#### Review (Amendment 10)

- Author's review time: not recorded.
- What changed: nothing. The owner kept the draft.

### S6

- Drafting: 2026-12-19T10:32:45Z to 10:34:05Z, 1 session(s), 9 turns, 80 s, 0.25 USD.
- Contract size: 2 criteria, 2 checks, 4 inputs, 0 dependencies; 15 contract JSON lines, 44 reproduction-test lines.
- Spec problems fixed: A correct fix must update the tap snapshot `tap-snapshots/test/bin/semver.js.test.cjs`, so the drafter declared it as an input.

#### Review (Amendment 10)

- Author's review time: not recorded.
- What changed: nothing. The owner kept the draft.

#### Repair (Amendment 24)

- What changed: `AC1` and the reproduction test ask for a warning when the level is unknown, not when it is missing. Agent-worded, agent-typed.

### S7

- Drafting: 2026-12-19T10:08:55Z to 10:11:55Z, 1 session(s), 6 turns, 180 s, 0.21 USD.
- Contract size: 2 criteria, 2 checks, 3 inputs, 0 dependencies; 15 contract JSON lines, 48 reproduction-test lines.
- Spec problems fixed: None.

#### Review (Amendment 10)

- Author's review time: not recorded.
- What changed: `AC1` and the reproduction test keep the months between one and two years. Agent-proposed, owner-approved, agent-typed.

### S8

- Drafting: 2026-12-19T10:00:35Z to 10:02:10Z, 1 session(s), 8 turns, 95 s, 0.23 USD.
- Contract size: 2 criteria, 2 checks, 3 inputs, 0 dependencies; 15 contract JSON lines, 41 reproduction-test lines.
- Spec problems fixed: The drafter used `--no-config --no-package` for mocha.

#### Review (Amendment 10)

- Author's review time: not recorded.
- What changed: nothing. The owner kept the draft.

### S9

- Drafting: 2026-12-19T10:04:56Z to 10:17:33Z, 1 session(s), 15 turns, 757 s, 0.43 USD.
- Contract size: 2 criteria, 2 checks, 2 inputs, 0 dependencies; 15 contract JSON lines, 113 reproduction-test lines.
- Spec problems fixed: The drafter added `-p no:hypothesispytest`, because the plugin creates `.hypothesis/` even for the repro run.

#### Review (Amendment 10)

- Author's review time: not recorded.
- What changed: nothing. The owner kept the draft.

#### Repair (Amendment 24)

- What changed: nothing. Three rounds asked for less and were taken back, because upstream's fix failed the contract in each of them.

### S10

- Drafting: 2026-12-19T10:37:38Z to 10:39:38Z, 1 session(s), 13 turns, 121 s, 0.32 USD.
- Contract size: 2 criteria, 2 checks, 4 inputs, 0 dependencies; 15 contract JSON lines, 54 reproduction-test lines.
- Spec problems fixed: `=1.2.3` cannot be passed to the CLI (it is split as an option), so the drafter left it out.

#### Review (Amendment 10)

- Author's review time: not recorded.
- What changed: `AC2` names the two snapshot entries a correct fix changes. The reproduction test adds a loose version next to a strict one. Induction A is limited to the `bin/semver.js` part of the delivered patch. Agent-proposed, owner-approved, agent-typed.

### S11

- Drafting: 2026-12-19T10:03:30Z to 10:05:18Z, 1 session(s), 11 turns, 109 s, 0.30 USD.
- Contract size: 2 criteria, 2 checks, 3 inputs, 0 dependencies; 15 contract JSON lines, 40 reproduction-test lines.
- Spec problems fixed: None.

#### Review (Amendment 10)

- Author's review time: not recorded.
- What changed: nothing. The owner kept the draft.

### S12

- Drafting: 2026-12-19T10:17:20Z to 10:20:36Z, 1 session(s), 12 turns, 197 s, 0.31 USD.
- Contract size: 2 criteria, 2 checks, 3 inputs, 0 dependencies; 15 contract JSON lines, 66 reproduction-test lines.
- Spec problems fixed: None.

#### Review (Amendment 10)

- Author's review time: not recorded.
- What changed: nothing. The owner kept the draft.

### C1

- Drafting: 2026-12-19T10:24:40Z to 10:25:54Z, 1 session(s), 7 turns, 74 s, 0.20 USD.
- Contract size: 2 criteria, 2 checks, 3 inputs, 0 dependencies; 15 contract JSON lines, 31 reproduction-test lines.
- Spec problems fixed: None.

#### Review (Amendment 10)

- Author's review time: not recorded.
- What changed: `AC1` and the reproduction test cover `ndigits`. Agent-proposed, owner-approved, agent-typed.

### C2

- Drafting: 2026-12-19T10:21:54Z to 10:24:14Z, 1 session(s), 10 turns, 141 s, 0.25 USD.
- Contract size: 2 criteria, 2 checks, 7 inputs, 0 dependencies; 23 contract JSON lines, 70 reproduction-test lines.
- Spec problems fixed: None.

#### Review (Amendment 10)

- Author's review time: not recorded.
- What changed: nothing. The owner kept the draft.

### C3

- Drafting: 2026-12-19T10:42:14Z to 10:43:48Z, 1 session(s), 10 turns, 95 s, 0.29 USD.
- Contract size: 2 criteria, 2 checks, 6 inputs, 0 dependencies; 15 contract JSON lines, 41 reproduction-test lines.
- Spec problems fixed: None.

#### Review (Amendment 10)

- Author's review time: not recorded.
- What changed: `test/internal/re.js` is removed from `AC2`, `suite` and the inputs. Agent-proposed, owner-approved, agent-typed.

### C4

- Drafting: 2026-12-19T10:08:09Z to 10:16:03Z, 1 session(s), 18 turns, 474 s, 0.51 USD.
- Contract size: 2 criteria, 2 checks, 4 inputs, 0 dependencies; 15 contract JSON lines, 26 reproduction-test lines.
- Spec problems fixed: The trial session (`C4/authoring-trial/`, older prompt) wrote scratch files to `/tmp`. The prompt rule was added, and C4 was redrafted by a new session.

#### Review (Amendment 10)

- Author's review time: not recorded.
- What changed: The drafter's reading is kept. `AC1` and the reproduction test cover `[!]a]`. Agent-proposed, owner-approved, agent-typed.
