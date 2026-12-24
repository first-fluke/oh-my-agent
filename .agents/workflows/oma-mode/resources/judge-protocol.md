# JUDGE Protocol: Independent Verifier

This protocol governs how the judge verifies completion criteria in the `oma-mode` workflow.
The verifier MUST be independent from the implementer; evaluate only evidence, not intent.

---

## Core Principles

1. **Evidence-based only**: Every judgment must cite concrete evidence (test output, build log, file path, command result)
2. **No subjective assessment**: "Looks correct" or "should work" is NOT valid evidence
3. **Mechanical verification**: Use the verification method defined in the criterion, not alternative methods
4. **Independent perspective**: Judge as if you did not implement the code; verify what IS, not what was intended

---

## Judge Execution Mode

The judge runs as a **spawned subagent with fresh context** (see `oma-mode.md` Step 5). It receives only the criteria table, the verification cache records, and this protocol — never the implementer's narration or claims about what was fixed. Independence is structural, not a prompt-level role-play.

- **Input**: judge brief (criteria + cache records + output format)
- **Output**: write the JUDGE result (format below) to `.agents/results/result-judge-{sessionId}-iter{N}.md`
- **Model**: verification is mechanical (run command, check exit code/output); a lower-cost model tier is acceptable where the runtime supports per-agent model selection
- **Inline fallback**: when subagent spawning is unavailable, the coordinator runs this protocol inline and records the independence downgrade as `judge-inline-fallback at iteration {N}` in the session file. The protocol applies identically in both modes.

### Run receipt

`oma verify judge` accepts a JUDGE result only when a finished `qa-reviewer` run receipt of the session `{sessionId}-judge` binds it. Finish the run under `../../../skills/_shared/runtime/result-contract.md` with these fields:

- `artifacts` lists `.agents/results/result-judge-{sessionId}-iter{N}.md`. Every listed path must exist: when the run's contract names another report path, write the same JUDGE result there or leave that path out.
- `status` describes the judge run, not the verdict: `completed` once every criterion has a state, including on a `FAIL` verdict. Keep failing criteria in the report, not in `unresolved`.
- `changedFiles` is empty. A judge never edits the change it verifies.
- `verificationSkipped` states that the criterion commands and their output are recorded in the JUDGE result. Do not record them with `oma agent verify`; without a task contract those receipts fail the run.

A natively dispatched judge receives `runId` and `claimPath` in its brief and calls `oma agent finish {runId} {claimPath}` after writing the report. A judge started as an Orca worker runs `oma agent begin qa-reviewer judge-iter{N} {sessionId}-judge` itself before judging and calls `oma agent finish` the same way. A judge started by `oma agent spawn` writes the claim and leaves the finish to its parent. Write the report before the claim, and change neither afterward: the receipt stores the report's hash and the workspace fingerprint.

---

## Verification Methods

For each criterion requiring execution under Verification Execution Order, execute its defined method. Follow `../../../skills/_shared/core/execution-policy.md`: build, compile, and package commands require an explicit user build request; otherwise use relevant non-emitting checks when defining criteria.

| Verification Type | How to Execute | PASS Condition | FAIL Condition | Cacheable |
|-------------------|----------------|----------------|----------------|-----------|
| `tests pass` | Run test command via Bash | Exit code 0, all tests pass | Any test failure or exit code != 0 | Yes (heavy) |
| `build succeeds` | Only on an explicit user build request: run build command via Bash | Exit code 0, no errors | Build errors present | Yes (heavy) |
| `file exists` | Check file path | File exists at specified path | File not found | No (always fast) |
| `command output` | Run specified command | Output matches expected pattern | Output does not match | Conditional |
| `lint passes` | Run lint command via Bash | Zero errors (warnings OK) | Any lint error | Yes (medium) |
| `type check passes` | Run type-check command | Exit code 0 | Type errors present | Yes (medium) |

---

## JUDGE Result Format

```markdown
## JUDGE Result — Iteration {N}

| Criterion | Status    | Evidence                                                         |
|-----------|-----------|------------------------------------------------------------------|
| C1        | PASS      | `bun test` exit 0, 13/13 passed                                  |
| C2        | FAIL      | `tsc --noEmit` exit 1, TypeError in Form.tsx:42                     |
| C3        | BLOCKED   | Failed 3x: same import resolution error                          |
| C4        | REGRESSED | previously PASS at iter 1 — `curl :3000/health` now timeouts; docker-compose.yml modified in iter 2 |

verdict: COMPLETED | PARTIAL | FAIL
tree: {id from Working Tree Snapshot}
```

### Working Tree Snapshot

Before the first check, save the state of the working tree and write the printed id into the `tree` line. This makes no commit and touches neither the files nor the Git index:

```bash
idx=$(mktemp -u) && cp "$(git rev-parse --git-path index)" "$idx"
GIT_INDEX_FILE="$idx" git add -A && GIT_INDEX_FILE="$idx" git write-tree
```

The files that changed since iteration N, whose id is in `.agents/results/result-judge-{sessionId}-iter{N}.md`:

```bash
git diff --name-only {tree of iteration N} {tree of now} -- . ':!.agents/results' ':!.agents/state'
```

When the snapshot fails (no Git repository, or a sandbox that protects `.git`), write `tree: none`. Without both ids the changed files are unknown; say so in the evidence.

### Criterion State Transitions

This is the only definition of status and counter transitions. The judge applies it once per criterion to the input snapshot. Capture its current `status` as `previous_status` before computing the new state. The coordinator persists the returned state without applying the transition again.

Evaluate the first matching row only:

| Input / verification result | New state |
|-----------------------------|-----------|
| Input status is `BLOCKED` | Keep `BLOCKED` and the recorded evidence; do not retry in this session |
| Verification passes (or a valid PASS cache applies) | Set `PASS`; reset `fail_count` to 0 and `regressed_at_iteration` to null |
| Verification fails and input status was `PASS` | Set `REGRESSED` and `regressed_at_iteration` to the current iteration; do not increment `fail_count` on this first regression |
| Any other verification failure | Increment `fail_count` once, then set `BLOCKED` if the updated count is >= 3 and the same root cause persists despite different approaches; otherwise set `FAIL` |

`fail_count` counts consecutive non-regression verification failures since the last PASS; the first regression is a separate signal. A pass resets the streak. At `BLOCKED`, retain the failure evidence and attempted approaches and report the criterion as unresolved. A new root cause alone does not justify blocking it.

Return each criterion's updated `status`, `previous_status`, `fail_count`, and `regressed_at_iteration` with the result so the coordinator can persist exactly this transition.

### Verdict Rules

- `COMPLETED`: every criterion is PASS.
- `PARTIAL`: no criterion remains FAIL, REGRESSED, or PENDING, and at least one
  criterion is BLOCKED. The loop stopped with unresolved work; this is not a
  completed outcome.
- `FAIL`: any criterion has status FAIL or REGRESSED.

A missing criterion or a remaining PENDING status makes the JUDGE result incomplete; correct it before applying a verdict.

A `COMPLETED` verdict ends the loop with full completion. A `PARTIAL` verdict
ends it with blocked criteria and their evidence preserved. Consumers must use
the verdict and criterion states separately; loop termination alone never
means completed.

---

## Remaining Items (on FAIL verdict)

When verdict is FAIL, output the remaining work for the next iteration:

```markdown
remaining:
  - id: C{N}
    reason: "<specific failure evidence>"
    suggested_action: "<concrete next step>"
    fail_count: {N}
    regression: {true|false}            # true when a previously passing criterion now fails
    previous_pass_iteration: {N|null}   # iteration where it last passed (null if never)
```

### Suggested Action Guidelines

- Be specific: "Fix TypeError in Form.tsx:42, `props.onChange` is undefined" not "fix the error"
- Reference exact files and line numbers when available
- If the same failure recurred, suggest a DIFFERENT approach than the previous iteration
- If the next failure would meet the BLOCKED conditions in Criterion State Transitions, flag that consequence with the supporting failure history.

---

## Verification Execution Order

1. Run all verification commands in parallel when possible
2. Collect all results before producing the JUDGE result
3. Do NOT stop at the first failure. Evaluate every criterion, including prior PASS criteria, under Criterion State Transitions and the cache rules below. Carry BLOCKED criteria forward with their recorded evidence without retrying.
4. Record raw command output as evidence (not summaries)

---

## Regression Detection

A regression is detected when a criterion that was `PASS` in an earlier iteration fails verification in the current iteration.

### Why this matters

Each iteration's route freely modifies shared code (utilities, configs, migrations, dependencies). A PASS in iteration N can be silently invalidated by a change made while fixing other criteria in iteration N+1. Re-verifying every criterion every iteration, and labeling PASS → FAIL transitions explicitly, closes this gap.

The PASS-to-REGRESSED transition is defined in Criterion State Transitions above.

### Evidence to capture for REGRESSED

When emitting a REGRESSED entry, the evidence cell MUST include:

1. The iteration number where the criterion last passed
2. The current verification output showing failure
3. The files that changed since that iteration (see Working Tree Snapshot)

This gives the next iteration enough context to dispatch a diff-aware diagnosis rather than a from-scratch reimplementation.

---

## Caching for Heavy Verification

Re-verifying every criterion every iteration is correct but can be expensive when verifications include long-running steps (e2e tests, Docker rebuilds, full integration suites). Use the cache rules below to skip re-execution when no relevant files changed since the last successful verification.

### Cache eligibility

A verification is eligible for caching when ALL of:

1. The verification is one of the `Yes (heavy)` or `Yes (medium)` types in the verification table
2. The criterion's previous result was PASS
3. The criterion declares an `affected_paths` glob list (added at criterion definition time, see `oma-mode.md` Step 1)
4. No file matching `affected_paths` was modified since the last PASS

### Cache invalidation

The cache for criterion C is invalidated when ANY of:

1. Any file matching C's `affected_paths` changed since the last PASS, or the changed files are unknown (see Working Tree Snapshot)
2. The criterion's verification command changed
3. More than 3 iterations have passed since the cached result (forced re-verification for staleness)

### Cache record format

Maintain in `session-oma-mode-{sessionId}.md`:

```markdown
verification_cache:
  - id: C5
    cached_status: PASS
    cached_at_iteration: 3
    cached_evidence: "Browser E2E: 8/8 passed in 4m12s"
    affected_paths:
      - "src/admin/**"
      - "src/auth/**"
      - "e2e/admin.spec.ts"
    last_verified_iteration: 3
```

### When NOT to cache

Always re-execute (never cache) when:

- Verification type is `file exists` (always fast, no point caching)
- The criterion is REGRESSED or FAIL in the current snapshot (must re-verify after the fix attempt)
- Caching is disabled for the session: the user's request explicitly asks for full re-verification (e.g., "no cache", "always re-verify"). Record the disable reason in `session-oma-mode-{sessionId}.md`.

### Cost-benefit guideline

Apply caching only when the verification takes >30s. Below that threshold, the bookkeeping overhead is not worth the saved time, and uniform re-execution keeps the protocol simpler.
