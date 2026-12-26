# CLI drift: oh-my-agent 20.10.3 to 27.6.1

Status: stage-1 analysis for the FSE 2027 tool-demo resubmission. No code was executed for this report; it is a source reading.

On 27 December 2026, `protocol.md` and `README.md` of the folder above were changed to 27.6.1. `demo.py`, `review_experiments.*` and `compare.py` still use 20.10.3 and stay as they are.

- **Evaluated baseline:** `oh-my-agent@20.10.3`, source commit `6df65bc42db756f2e7dd73c8f3d48fc474cb3ae7` (the commit `protocol.md`, `demo.py` and `review_experiments.*` target).
- **Current:** `main` at `0f7cb28c86f190efae7321698507a6f1f8f78001` (2026-12-19). `cli/package.json` and the npm `latest` dist-tag both read `27.6.1`.
- **Method:** `git diff 6df65bc4 HEAD` over the four protocol modules named in `protocol.md` and their CLI entry points, followed by reading the current source of every function the protocol table depends on.

## Verdict

The protocol described in the paper and in `protocol.md` still holds on 27.6.1. Each of the following is unchanged in its decision logic:

- the contract schema;
- plan pinning;
- the fingerprint function;
- the current-check predicate;
- the completion precedence table;
- evidence validity and failure classification;
- resume scheduling, dependency propagation and the lease.

`cli/state/task-contract.ts` and `cli/state/agent-decisions.ts` are byte-identical to `6df65bc4`. The 37 regression tests the paper cites (`cli/state/agent-results.test.ts`, 17 tests; `cli/state/agent-resume.test.ts`, 20 tests) are also byte-identical.

The changes are additive and fall into three groups:

1. a session execution budget (deadlines and cancellation) wrapped around `begin`, `verify`, `finish` and active `resume`;
2. new run-record metadata (`runtimeVendor`, `dispatch.editOnly`, `dispatch.model`);
3. an edit-only dispatch mode.

One of them adds a status rule the paper does not list: a stopped execution forces `failed`. One changes operational behaviour that a study harness must respect: a stopped session stays stopped.

Do not rerun the artifact's existing drivers unchanged against `main`. `review_experiments.py` refuses to run by design, because it byte-compares `agent-results.ts` against `6df65bc4`. `demo.py` aborts on its version check. Both need the small edits listed at the end.

## Unchanged

| Protocol element (paper / `protocol.md`) | Current source | Status |
|---|---|---|
| Commands `oma agent begin <agent> <task> <session>`, `verify RUN_ID --required`, `verify RUN_ID -- argv…`, `verify RUN_ID --affected <paths…>`, `finish RUN_ID <claim.json>`, `resume <session> --dry-run [--max-attempts N]`, `--project-root`, `-w/--workspace` | `cli/commands/agent/command.ts:28-94` (`agent:resume`, `agent:begin`, `agent:verify`, `agent:finish`) | Unchanged names and arguments. The source registers `--root`; the public command surface spells it `--project-root` (`cli/utils/command-options.ts` `standardOption`), as `demo.py` uses. New flags were added (see below). |
| `begin` prints the run record plus `claimPath` as JSON | `cli/commands/agent/results.ts` `beginResult` | Unchanged. The run record gains optional fields. |
| `verify` prints one receipt (explicit command) or an array (`--required`, `--affected`), and exits 1 if any receipt has `exitCode != 0` or `before != after` | `results.ts` `verifyResult` | Unchanged |
| `finish` prints the run record and exits 1 unless the status is `completed`. It refuses runs that have a `runnerPid` (managed runs) | `results.ts` `finishResult` | Unchanged |
| `resume --dry-run` prints `{sessionId, tasks[{taskId, status, reason, dependsOn, …}], ok}` and writes nothing | `cli/commands/agent/resume.ts` `resumeAgents`; `cli/state/agent-resume.ts:51` `planSessionResume` | Unchanged. The dry run does not create an execution ledger. |
| Contract fields: `id`, `goal_id`, `acceptance_criteria`, `required_checks{id,criteria,command,cwd}`, `required_decisions`, `inputs` (literal relative paths), `dependencies`, `retry_policy` (`safe`/`manual`, default `manual`), with full criterion coverage and unique argv/cwd pairs | `cli/state/task-contract.ts:37` `TaskContractSchema` | Byte-identical |
| Plan location `.agents/results/plan-<session>.json`, a whole-plan pin with `session_id`, `created` and `lineage_id` excluded, and a lineage check | `task-contract.ts:98` `sessionPlanPath`, `:278` `pinSessionPlan`, `:295` `contractStillCurrent` | Byte-identical |
| `begin` re-reads the contract, decisions and plan under the state-index lock, enforces `max_attempts` per lineage and goal, and flags a run as `evidenceRepair` when the previous goal run is `WORKFLOW_EVIDENCE_FAILURE` (at most one repair) | `cli/state/agent-results.ts:324` `beginAgentRun` | Unchanged logic. Adds `runtimeVendor` and a best-effort coordination projection after the lock. |
| Scoped fingerprint: sorted normalised literal paths, `path\0 mode\0 sha256(content)\0`, recursive sorted directory walk, symlink rejection (including parents), `missing` marker. Fallback without `inputs`: Git HEAD plus tracked and unignored untracked files, or a walk that skips `.git` and `node_modules` | `agent-results.ts:199` `workspaceFingerprint` | Unchanged |
| Excluded generated paths | `agent-results.ts:187` `generated` | Extended (see below) |
| Run record: `runId`, `sequence`, `lineageId`, `goalId`, `before`/`after`, pinned `contract`, `checks[]` receipts `{command, cwd, checkId, startedAt, finishedAt, exitCode, before, after}`, `artifacts{path: sha256}`, `unresolved[]`, `changedFiles[]`, `decisionEventIds`/`decisionEventHashes`, `evidenceRepair`, `resumedFrom` | `agent-results.ts` `RunSchema` | Unchanged, plus optional fields |
| Claim schema `{status, changedFiles, unresolved, artifacts, decisions?, verificationSkipped?}` | `agent-results.ts:58` `AgentClaimSchema` | Unchanged |
| Current-check predicate: a nonempty declared set and an unchanged contract; every declared check has a receipt with matching id, argv and cwd; the latest receipt per argv/cwd pair has `exit 0` and `before == after == F` | `agent-results.ts:897` `hasCurrentChecks` | Unchanged |
| Completion precedence (contract or decisions changed → failed; receipts present but not current → failed; unresolved → partial; no current checks → partial; decisions missing → partial; otherwise completed). An invalid claim or unreadable artifact gives partial. A nonzero runner exit gives failed. An evidence-repair run that changes inputs gives failed | `agent-results.ts:739-855` `finishAgentRun` | Unchanged order. One rule was added after the exit-code rule (see below). |
| `resultEvidenceValid`: completed, exit 0, no unresolved, unchanged inputs, contract and decision requirements unchanged, current checks, valid decision events, unchanged artifact hashes | `agent-results.ts:957` | Unchanged |
| `classifyRunFailure`: `WORKFLOW_EVIDENCE_FAILURE` iff exit 0, current checks, unchanged inputs, and every unresolved item is a structured-result or decision diagnostic. Otherwise `PRODUCT_FAILURE` | `agent-results.ts:1004` | Unchanged |
| Initial classification (running → reused → evidence-repair blocked → ready only with `safe`, a replayable prompt and agent, and attempts left; otherwise blocked), dependency propagation (reused → ready/blocked when a parent is not reused; ready → blocked when a parent is blocked or running) | `agent-resume.ts:62-180` `scheduleSessionResume` | Unchanged. `editOnly`/`model` are carried into the `ResumeTask`. |
| Active resume: plan re-checked before each dispatch, dependency gate, per-dispatch budget and evidence-repair re-check, final re-validation of every reused or completed task | `agent-resume.ts:220` `resumeSession` | Unchanged |
| Lease: `<runtime state>/agent-resume/<session>.lease.json` with `{pid, host, token}`, refused for a live or unknown PID or a foreign host, a dead same-host PID replaceable, token-matched release, no time expiry | `agent-resume.ts:184` `acquireResumeLease` | Unchanged |
| Runtime state location (`runtimeStateDir` → OMA home profile project scope; `OMA_STATE_HOME`, `OMA_PROFILE`, `OMA_NO_AGENTMEMORY` still honoured) | `cli/state/project-runtime.ts`, `cli/cli.ts` | Unchanged apart from formatting |

## Changed

| # | Change | Where | Effect on the protocol | Effect on the study |
|---|---|---|---|---|
| D1 | **Session execution budget.** `begin`, `verify`, `finish` and non-dry `resume` now create or join a per-session execution ledger at `<project>/.agents/state/executions/<session>.jsonl`. `begin`, `verify` and `resume` accept `--timeout-seconds` and `--deadline`. `oma-config` `session.execution.{timeout_seconds,deadline}` can impose one too. The earliest deadline wins, and children inherit it through `OMA_EXECUTION_STATE`/`OMA_EXECUTION_ID`/`OMA_EXECUTION_DEADLINE`. | `cli/io/session-execution.ts:166` `SessionExecution`, `:43` `executionStatePath`; `cli/commands/agent/common.ts:11` `beginSessionExecution`; `results.ts`, `resume.ts` | None while no deadline is set and no signal arrives. The ledger lives under `.agents/state/`, which is excluded from fingerprints, so it never invalidates evidence. | Use a fresh session ID per task repetition (see D3). Set no `session.execution` in task repositories unless the deadline is part of the design. |
| D2 | **New terminal rule: a stopped execution forces `failed`.** If `verify` is interrupted (SIGINT/SIGTERM or deadline), the CLI finishes the run with `stopReason`. `finishAgentRun` then sets `failed` and appends `Execution cancelled` or `Execution timed_out` to `unresolved`. | `agent-results.ts:844-847` (`options.stopReason`); `results.ts` `verifyResult` catch block | Adds a row to the precedence table after "nonzero runner exit → failed". The run is classified `PRODUCT_FAILURE`, because its unresolved item is not a structured-result diagnostic. | An agent runtime that kills a long `verify` (its own tool timeout) produces `failed`, not a stale receipt. Record such cases separately from staleness. |
| D3 | **A stopped session stays stopped.** Once a ledger records a stop reason, every later `begin`/`verify`/`finish`/`resume` for that session throws `ExecutionStoppedError` (`assertActive`). | `session-execution.ts` `assertActive` (reads `event.reason`) | Not covered by the paper. It is an operational precondition, not a status. | The harness must not reuse a session after a cancelled step, and it must count "CLI refused" as its own outcome. |
| D4 | **Verification runs in an owned process.** `verify` now uses `verifyAgentRunAsync`/`verifyRequiredChecksAsync`. These spawn the check with `shell: false` and inherited stdio as before, but in an owned process group on POSIX (not on Windows), with a PID file under `.agents/state/executions/verify-<run>-<uuid>.pid`, and they stop the tree on cancellation. The synchronous `verifyAgentRun`/`verifyRequiredChecks` remain exported. | `agent-results.ts:483, 555, 645, 1039` | Receipts are identical in shape and semantics. The PID file is excluded from fingerprints. | `review_experiments.ts` can keep calling the synchronous APIs. A harness that drives the CLI gets the async path. |
| D5 | **Run metadata.** Optional `runtimeVendor` (detected from the environment by `detectRuntimeVendor`, overridable with `OMA_RUNTIME_VENDOR`), and `dispatch.editOnly`/`dispatch.model`. `resume` forwards `--edit-only`/`--model-id` to `agent spawn`. | `agent-results.ts:139, 173`; `cli/io/runtime-dispatch/detect.ts:19`; `agent-resume.ts` `ResumeTask`; `resume.ts` `dispatchResume` | None on status | `runtimeVendor` lets the harness confirm which runtime began each native run (Claude Code is detected through `CLAUDE_CODE_*`/`CLAUDECODE`). |
| D6 | **Edit-only dispatch mode** (`agent spawn --edit-only`): the agent may edit but has no shell, and reports `verificationSkipped`. The parent verifies. | `agent-results.ts:465` `agentResultInstructions`; `command.ts:132` | None for contracted tasks: `verificationSkipped` still does not exempt a contracted task from executable checks (`finishAgentRun`, "Missing declared checks"). | This is the OMA-native way to obtain the "claim without any executed check" condition (study task S1). |
| D7 | **Generated-path exclusion extended** to `.kilo/agents/oma-spawn-*.md`, and exported as `isGeneratedEvidencePath`. | `agent-results.ts:187-192` | The fallback fingerprint ignores Kilo spawn files as it already ignored OpenCode ones. | None |
| D8 | **Coordination projection.** `begin` and `finish` call `syncCoordinationViews` on a best-effort basis when session events or metadata exist. It writes under `.agents/state/memories/`, and its errors are swallowed. | `agent-results.ts` after `beginAgentRun`/`finishAgentRun`; `cli/state/coordination-projection.ts` | None. The paths are excluded from fingerprints. | None |
| D9 | Workflow-level decision table: `orchestrate.qa-verdict` renamed to `work.qa-verdict` after `/orchestrate` was retired. | `cli/state/decision-verifier.ts` `REQUIRED_DECISIONS` | None on task-level `required_decisions` | None |
| D10 | `resume` (non-dry) children run in owned process groups under the session budget, with a 5 s grace stop. | `resume.ts` `dispatchResume` | None on scheduling | None |

`verify --affected` already existed at 20.10.3, so it is not drift. The paper does not describe it.

## Behaviour worth stating more precisely (unchanged, but relevant to a real-agent study)

These hold in both versions. They were implicit in `protocol.md`, and they matter once a real agent is in the loop:

1. **A receipt recorded before the final edit poisons the run unless the same argv/cwd is rerun.** `hasCurrentChecks` requires *every* latest receipt, including ad-hoc `verify RUN -- argv` receipts, to have `before == after == F`. If an agent records an exploratory check through `oma agent verify` and then edits a declared input, the run finishes `failed` even if it later reruns `--required` and passes. Agents should run exploratory commands directly and use `oma agent verify` only for the declared checks. The study instructs agents this way and measures the hazard as probe P5 (see `DESIGN.md`).
2. **Python checks write into declared directories.** A bare `pytest` creates `__pycache__/` under declared source and test directories, and `.pytest_cache/` at the root. Both change a directory fingerprint between `before` and `after`, so a passing check is treated as an input-mutating check and the run fails. Contracts must use `python -B -m pytest -p no:cacheprovider …`, or declare literal files only. This counts against adoption cost.
3. **The evidence-repair block happens only for changes outside the declared inputs.** `classifyRunFailure` returns `WORKFLOW_EVIDENCE_FAILURE` only when `run.after === runFingerprint(run)`. An artifact edit therefore reaches the evidence-repair path only when the artifact is not a declared input. If it is a declared input, the same edit gives `PRODUCT_FAILURE`/`ready`. This is the basis of the answer to reviewer point 2 in `DESIGN.md` §6.
4. **Evidence repair re-binds; it does not restore or validate.** The repair run must leave declared inputs unchanged (`finishAgentRun`, `run.evidenceRepair && run.before !== run.after`). It reruns the existing checks and records whatever artifact bytes the new claim names. OMA never checks artifact content, only that the bytes are the ones a claim named.
5. **Windows.** Paths are normalised to `/`, so the fingerprint is portable across separators but not across line endings. A checkout with `core.autocrlf=true` changes content hashes. Owned process groups are not isolated on `win32` (D4).

## What would change in the existing artifact to target 27.6.1

Do not edit these files in stage 1. The edits below are a list for the rewrite.

### `protocol.md`

- Title and first paragraph: change "OMA 20.10.3" and the commit to `oh-my-agent@27.6.1` and the stage-2 pinned commit. Keep the 20.10.3 version as the historical record.
- Completion precedence: add, after "A nonzero/null runner exit finally overrides the result to failed", the sentence "An execution stopped by cancellation or by its session deadline also gives failed, with `Execution cancelled` or `Execution timed_out` recorded as unresolved."
- Add a short "Session execution budget" paragraph: the ledger location; the `--timeout-seconds`/`--deadline` flags and the `session.execution` config; sticky stop (D3); deadline inheritance; no effect on fingerprints.
- Recovery: mention that `resume` forwards `--edit-only`/`--model-id`. The scheduling text needs no other change.
- Fingerprints: add `.kilo/agents/oma-spawn-*.md` to the excluded paths.
- Host boundary: mention edit-only runs (D6) beside read-only runs. Their `verificationSkipped` does not satisfy a contract.
- Optionally, add the two precise statements above (stale ad-hoc receipts; Python cache directories). They are not drift, but a reader running real agents will hit them.

### `demo.py`

- `VERSION = "20.10.3"` → `"27.6.1"`, or the pinned stage-2 release. The `--version` equality check otherwise aborts the run.
- Change `SESSION = "icse-demo"` to a neutral name, such as `oma-demo`. This is optional, but the venue name is stale.
- No change to commands, flags, parsing or expected observations is required. `begin`/`finish`/`resume --dry-run` output is unchanged, and the nine expected observations follow from unchanged logic. This is a source-level prediction. Confirm it on a Linux CI runner, not on this Mac.
- The new ledger directory `.agents/state/executions/` will appear in the fixture project. It is excluded from fingerprints and does not affect the observations.

### `review_experiments.py` / `review_experiments.ts`

- `BASE` and the byte-equality guard: the guard rejects current `main`, because `agent-results.ts` and `agent-resume.ts` differ. Repin `BASE` to the stage-2 commit. The `git diff --quiet BASE -- cli .agents/hooks` guard then works as designed.
- `.ts` imports still resolve: `beginAgentRun`, `verifyRequiredChecks`, `verifyAgentRun`, `finishAgentRun`, `workspaceFingerprint`, `planSessionResume`, `resumeSession` and `TaskContractSchema` all still exist with compatible signatures. The synchronous verify functions are retained. No logic change is needed.
- `review-comparison.md` and `README.md` cite commit `6df65bc4` and version 20.10.3. Update them, or keep them as the historical record and add a 27.6.1 section.

### `README.md`

- "The evaluated package is `oh-my-agent@20.10.3`" and the `npx --package=oh-my-agent@20.10.3` sentence: update to the new pin.
- The "OMA source commit `6df65bc4…`" requirement for `review_experiments.py`: update to the new pin.
- The closing paragraph ("These deterministic examples … do not measure autonomous coding effectiveness") stays true for the scripted materials. Add a pointer to `study/` once the stage-2 results exist.
- The video sentence about `docs/papers/icse-2027-tool-demo/` is unrelated to drift. It can go once the new screencast replaces the old video.

### Paper text (for the rewrite)

- §Tool design and Table I still hold. Add the stopped-execution rule (D2) either as a footnote to Table I or as a seventh row, "Execution cancelled or timed out → failed".
- The command listing is unchanged.
- Replace "OMA 20.10.3" and commit `6df65bc4` with the new pin in the availability section.
