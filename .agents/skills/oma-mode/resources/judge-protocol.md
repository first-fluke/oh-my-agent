# JUDGE Protocol: Independent Verifier

How the judge of `/oma-mode` verifies the completion criteria.

## Principles

- Every judgment cites concrete evidence: command output, a log, a file path. "Looks correct" or "should work" is not evidence.
- Check each criterion with the method it defines, not another one.
- Judge as if you did not write the change: verify what is, not what was intended.

## Execution Mode

The judge is a spawned subagent with fresh context (`oma-mode.md` Step 5). It gets the criteria with their states and this protocol, never the implementer's account of what was fixed. A lower-cost model tier is enough where the runtime picks a model per agent. When nothing can be spawned, the coordinator runs this protocol itself and records `judge-inline-fallback at iteration {N}` in the session file.

Write the JUDGE result to `.agents/results/result-judge-{sessionId}-iter{N}.md`.

### Run receipt

`oma verify judge` accepts the result only when a finished `judge` run receipt of the session `{sessionId}-judge` binds it. Finish the run under `../../../skills/_shared/runtime/result-contract.md` with:

- `artifacts`: the JUDGE result path. Every listed path must exist: when the run's contract names another report path, write the same result there or leave that path out.
- `status`: of the judge run, not the verdict. It is `completed` once every criterion has a state, also on `FAIL`; failing criteria stay in the report, not in `unresolved`.
- `changedFiles`: empty. A judge never edits the change.
- `verificationSkipped`: the commands and their output are in the JUDGE result. Do not record them with `oma agent verify`; without a task contract those receipts fail the run.

A natively dispatched judge has `runId` and `claimPath` in its brief and calls `oma agent finish {runId} {claimPath}` after writing the report. An Orca worker judge first runs `oma agent begin judge judge-iter{N} {sessionId}-judge` itself and finishes the same way. A judge started by `oma agent spawn` writes the claim and leaves the finish to its parent. Write the report before the claim and change neither afterward: the receipt stores the report's hash and the workspace fingerprint.

## Verification

Before the first check, save the state of the working tree and write the printed id into the `tree` line. This makes no commit and touches neither the files nor the Git index. When it fails (no Git repository, or a sandbox that protects `.git`), write `tree: none`.

```bash
idx=$(mktemp -u) && cp "$(git rev-parse --git-path index)" "$idx"
GIT_INDEX_FILE="$idx" git add -A && GIT_INDEX_FILE="$idx" git write-tree
```

Then run every check again, in each round, also those that passed before: a later fix can break them. Run them in parallel where possible, do not stop at the first failure, and collect all results before writing. Carry `BLOCKED` criteria forward with their recorded evidence without retrying. Evidence is the raw command output, not a summary. Name a check that takes more than five minutes, with its time.

| Method | Passes when |
|---|---|
| `tests pass`, `type check passes` | Exit code 0, no failure |
| `lint passes` | No error (warnings are fine) |
| `build succeeds`, only on an explicit user build request (`../../../skills/_shared/core/execution-policy.md`) | Exit code 0, no error |
| `file exists` | The file is at the path |
| `command output` | The output matches the expected pattern |

## Criterion State Transitions

This is the only definition of status and counter changes. The judge applies it once to each criterion of the input: note the current `status` as `previous_status`, then take the first matching row.

| Input / verification result | New state |
|---|---|
| Input status is `BLOCKED` | Keep `BLOCKED` and the recorded evidence; do not retry in this session |
| Verification passes | `PASS`; reset `fail_count` to 0 and `regressed_at_iteration` to null |
| Verification fails and input status was `PASS` | `REGRESSED`; set `regressed_at_iteration` to this iteration; this first regression does not raise `fail_count` |
| Any other failure | Raise `fail_count` once; `BLOCKED` if it is now >= 3 and the same root cause persists despite different approaches, otherwise `FAIL` |

`fail_count` counts failures in a row since the last PASS. A new root cause alone does not block a criterion. A `BLOCKED` one keeps its failure evidence and the approaches tried and is reported as unresolved. Return each criterion's `status`, `previous_status`, `fail_count` and `regressed_at_iteration`, so the coordinator persists exactly this.

The evidence of a `REGRESSED` criterion names the iteration where it last passed, the failing output now, and the files changed since, with the tree id from `.agents/results/result-judge-{sessionId}-iter{N}.md` of that iteration:

```bash
git diff --name-only {tree of iteration N} {tree of now} -- . ':!.agents/results' ':!.agents/state'
```

Without both ids the changed files are unknown; say so.

## Result

```markdown
## JUDGE Result — Iteration {N}

| Criterion | Status    | Evidence |
|-----------|-----------|----------|
| C1        | PASS      | `bun test` exit 0, 13/13 passed |
| C2        | FAIL      | `tsc --noEmit` exit 1, TypeError in Form.tsx:42 |
| C3        | BLOCKED   | Failed 3x: same import resolution error |
| C4        | REGRESSED | PASS at iter 1; `curl :3000/health` now times out; docker-compose.yml changed in iter 2 |

verdict: COMPLETED | PARTIAL | FAIL
tree: {id from the snapshot}
```

- `COMPLETED`: every criterion is PASS.
- `PARTIAL`: none is FAIL, REGRESSED or PENDING, and at least one is BLOCKED. The loop stopped with unresolved work; this is not completion.
- `FAIL`: any criterion is FAIL or REGRESSED.

A missing criterion or a remaining PENDING makes the result incomplete: correct it before giving a verdict. The end of the loop alone never means completed; read the verdict and the states.

On `FAIL`, add the remaining work:

```markdown
remaining:
  - id: C{N}
    reason: "<specific failure evidence>"
    suggested_action: "<concrete next step, with file and line>"
    fail_count: {N}
    regression: {true|false}
    previous_pass_iteration: {N|null}
```

When the same failure came back, suggest a different approach. When one more failure would block the criterion, say so with its history.
