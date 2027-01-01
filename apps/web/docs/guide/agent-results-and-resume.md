---
title: "Guide: Agent Results and Resume"
sidebar_label: Results and Resume
description: Record agent work with verifiable claims, understand automatic rechecks, restore changed deliverables, and resume incomplete sessions.
---

# Agent results and resume

OMA treats an agent result as an evidence record, not just a process exit code. A run record stores the task and session IDs, working-tree hashes, check receipts, changed files, unresolved points, notes, and delivered-file hashes.

Use this lifecycle directly for native agents. Workflows and `oma agent spawn` create the same records and let the spawning parent run the final step. For definitions, see [Run record and claim](../getting-started/glossary.md#run-record-and-claim), [Recheck](../getting-started/glossary.md#recheck), and [Plan](../getting-started/glossary.md#plan) in the glossary.

## When a task is not accepted

Run `oma agent resume SESSION_ID --dry-run` first. It runs nothing, changes nothing, and gives a status and a reason for every task of the session. They tell you what to do next:

| Status and reason | What it means | Next step |
| --- | --- | --- |
| `ready`, `due: "recheck"` | A check has not run, a file or a dependency changed after it ran, or it failed only in the session of an agent | Run `oma agent resume SESSION_ID --no-agents`. OMA runs the checks, and the claim holds if they pass |
| `ready`, `TASK goes first, because its last run has left FILE changed` | Another task is not done, and it has changed a file that this one delivered | Run `oma agent resume SESSION_ID`. It starts an agent for that task first. This one holds again once the new claim names the file |
| `ready`, `due: "agent"` | The work is not done: a check fails, `unresolved` names an open point, or the agent ended with an error | Fix it yourself, or run `oma agent resume SESSION_ID` to start an agent |
| `ready` or `blocked`, `... If something else than the files is the reason, ...` | A check failed, and nothing has changed since. The work can be wrong, but the reason can also be a sandbox, an old login, or a service that was down | If it is not the work, settle the reason and [run the check again](#run-a-failed-check-again---rerun-failed): `oma agent resume SESSION_ID --no-agents --rerun-failed` |
| `blocked`, `A current contract with retry_policy=safe is required ...` | The work is not done, and OMA may not start an agent, because the policy is `manual` (the default). The rest of the reason names the cause | Fix it yourself, or begin a new run |
| `blocked`, `WORKFLOW_EVIDENCE_FAILURE: ... a delivered file is not what was claimed` | The checks hold, but a delivered file has changed, and no later claim names it as it is now | [Restore the file or claim its new content](#restore-a-changed-delivered-file) |
| `blocked`, `WORKFLOW_EVIDENCE_FAILURE: ... its claim does not hold` | The checks hold, but the claim lacks a required decision, a field, or a delivered file | Begin one new run with a corrected claim |
| `blocked`, `A dependency is blocked, failed or still running` | This task waits for another one | Settle that task first |
| `blocked`, `TASK has to be settled first, because ...` | That task has changed a file that this one delivered. It is not done, and OMA may not start an agent for it | [Settle that task first](#files-that-several-tasks-write). Restore the file only if nobody goes on with it |
| `blocked`, `Attempt limit reached` | The attempts of the plan are used up, so no new run is possible | Fix it yourself |
| `running`, but nobody works on it | Nobody has finished a native run | Finish it with a claim that says `partial` or `failed` |

**To fix it yourself**, change the files and run `oma agent resume SESSION_ID --no-agents`. OMA runs the check again because a file has changed, and the old claim holds if it passes. This needs no new claim, no new run, and no attempt, and it also works with `retry_policy: "manual"`.

**Run a failed check again** when the files are right and something else was the reason, such as a sandbox without a network or a service that was down. Settle that, then run `oma agent resume SESSION_ID --no-agents --rerun-failed`. This needs no new claim, no new run, and no attempt either.

**Begin a new run** when neither of these can help. A finished run keeps its claim. So you need a new run when an open point is settled or was only a remark (put it in `notes` this time), or when a required decision is missing.

Only a session with a plan can be resumed. Without a plan, the reason stands in `unresolved` in the output of `finish`.

## Lifecycle at a glance

| Step | Command | Records | Keep |
| --- | --- | --- | --- |
| 1. Contract | Edit `.agents/results/plan-SESSION_ID.json` | Task `acceptance_criteria` and `required_checks` | Session ID, task ID |
| 2. Begin | `oma agent begin AGENT TASK SESSION_ID --workspace .` | Run record with status `running` | `runId`, `claimPath` |
| 3. Context (optional) | `oma agent context AGENT --difficulty Medium` | Nothing | Prompt context |
| 4. Verify | `oma agent verify RUN_ID --required` | One receipt per check (JSON on stdout, check output on stderr) | Exit code |
| 5. Claim | Write JSON at `claimPath` | Claim file | Nothing |
| 6. Finish | `oma agent finish RUN_ID CLAIM_PATH` | The claim, then the missing or outdated checks that OMA runs, then the final status | `status` |
| 7. Recover | `oma agent resume SESSION_ID --dry-run`, `--no-agents`, or without either | Nothing with `--dry-run`; otherwise a progress report and what was decided | Per-task status |

`oma agent spawn` performs steps 2 and 6 for you: the parent begins the run and finalizes it when the child exits, including any recheck.

```mermaid
flowchart TD
  plan["Task contract in plan-SESSION_ID.json"] --> begin["oma agent begin, or spawn"]
  begin --> running(["running"])
  running -->|"oma agent verify"| running
  running --> claim["Claim written at claimPath"]
  claim --> finish["oma agent finish, or the spawning parent"]
  finish -->|"claim says partial, open points, missing decisions, invalid claim"| partial(["partial"])
  finish -->|"claim says blocked"| blocked(["blocked"])
  finish -->|"claim says failed, non-zero exit, failed check on current files, changed contract"| failed(["failed"])
  finish -->|"claim completed, all checks passed and nothing changed"| completed(["completed"])
  finish -->|"claim completed, check missing or files changed"| recheck["OMA runs missing or outdated checks"]
  recheck -->|"all pass"| completed
  recheck -->|"a check fails"| failed
```

A claim can report `partial`, `blocked`, or `failed` directly. `finish` never upgrades a claim, and a non-zero exit code makes any run `failed`. With `--no-recheck`, a run without any receipt ends `partial`. A run with receipts ends `failed` when a pinned check is missing, failed, or older than a change of the inputs. A change outside the declared `inputs` leaves it `completed`, with the message `Nobody has checked this`.

## Start a native run

Define the task, its `acceptance_criteria`, and its `required_checks` in `.agents/results/plan-SESSION_ID.json` first:

```json
{
  "tasks": [
    {
      "id": "docs",
      "agent": "docs",
      "task": "Review README.md and write a short report",
      "workspace": ".",
      "inputs": ["README.md"],
      "acceptance_criteria": [
        { "id": "diff-clean", "description": "README.md has no whitespace errors" }
      ],
      "required_checks": [
        { "id": "whitespace", "criteria": ["diff-clean"], "command": ["git", "diff", "--check", "--", "README.md"], "cwd": "." }
      ],
      "retry_policy": "manual"
    }
  ]
}
```

Replace the task, criterion, and check with the project's real acceptance contract. Optional `inputs` narrows hashing to declared project-relative files or folders. List everything that the checks read, also tests, configuration, and dependency files. If you are not sure, leave `inputs` out; then the whole tree counts. What Git ignores inside a declared folder does not count (such as `__pycache__`), unless Git ignores everything in that folder. Declare an ignored file or folder explicitly when a check depends on it.

From the project root, begin the run:

```bash
oma agent begin docs docs demo-1 --workspace .
```

The command prints JSON with a generated UUID `runId` and `claimPath`:

```json
{
  "schemaVersion": 1,
  "runId": "492b44a0-e5db-47e9-b9b3-47f673a333d0",
  "sequence": 1,
  "taskId": "docs",
  "sessionId": "demo-1",
  "status": "running",
  "claimPath": "…/agent-runs/492b44a0-e5db-47e9-b9b3-47f673a333d0.claim.json",
  …
}
```

`begin` creates the run record under `~/.oma/u/<profile>/projects/<project-hash>/agent-runs/` and snapshots the task contract. If an earlier run has worked on the same task, `begin` says on stderr what that run has left to do.

## Load context and run the task

Load graph-selected references before editing:

```bash
oma agent context docs --difficulty Medium
```

The difficulty must be `Simple`, `Medium`, or `Complex`. If no graph-backed context exists, fix the task definition or continue with the project's documented native search path; do not fabricate a receipt.

Run the task in the workspace recorded by `begin`. Keep the session plan fixed while the run is active. If the acceptance criteria or required checks change, update the plan under a new session ID and start a new run.

## Record verification

Run every check pinned to the acceptance contract:

```bash
oma agent verify 492b44a0-e5db-47e9-b9b3-47f673a333d0 --required
```

`verify` prints only JSON on stdout: an array of receipts for `--required` and `--affected`, a single receipt for `-- <command>`. What the checks print goes to stderr, so `oma agent verify RUN_ID --required | jq` works.

```json
[
  {
    "command": ["git", "diff", "--check", "--", "README.md"],
    "cwd": "…/proj",
    "checkId": "whitespace",
    "startedAt": "2026-12-26T18:38:39.054Z",
    "finishedAt": "2026-12-26T18:38:39.500Z",
    "exitCode": 0,
    "before": "ce140e65…",
    "after": "ce140e65…",
    "tree": {
      "before": "3a3f0841…",
      "after": "3a3f0841…"
    },
    "alone": true,
    "place": "claude"
  }
]
```

`place` names the agent in whose session the check ran, with the signs of its sandbox, for example `codex (CODEX_SANDBOX_NETWORK_DISABLED)`. The receipt of a check that you run in your own terminal has no `place`.

You can also record any single command:

```bash
oma agent verify 492b44a0-e5db-47e9-b9b3-47f673a333d0 -- git diff --check -- README.md
```

It counts for a criterion only if its command and folder are those of a pinned check. Another command that fails on the files as they are makes OMA refuse the claim, even if every pinned check passed.

Use `--affected PATH...` only when the graph has a complete test selection for those paths. Checks run serially per run. A non-zero exit code is a failed check. When a file changes during a check or after it, OMA runs the check again before it accepts the claim.

## Write and finish the claim

For tasks that make an architectural, API, or migration decision that later work depends on, declare `required_decisions` in the task before dispatch:

```json
"required_decisions": [
  {
    "subject": "db.migration-strategy",
    "description": "Choose the compatibility window and rollback strategy for the account migration."
  }
]
```

Omit this field when a task follows an existing decision. List suggested subjects with `oma state decisions list --agent db-engineer --json`.

Write the claim file:

```json
{
  "status": "completed",
  "changedFiles": ["README.md"],
  "unresolved": [],
  "notes": ["src/app.js had an unrelated warning on main"],
  "artifacts": [".agents/results/report.md"]
}
```

- `status` is `completed`, `partial`, `blocked`, or `failed`.
- `changedFiles` lists every file that you changed, moved, or removed. OMA notes their hashes, so it knows later which run stands for [a file that several tasks write](#files-that-several-tasks-write).
- `unresolved` lists what the task still lacks, such as an unmet criterion or a doubt about your own work. Any entry in `unresolved` blocks the claim, so claim `partial` when something is open.
- `notes` lists what else a person should know, such as an unrelated failure on `main` or a change you did not make. Notes block nothing; `finish`, `resume`, and `spawn` print them.
- If a required check could not run, or failed only because of the place where you work (no network, a missing tool, no login), claim `completed` and say so in `notes`. OMA runs the check itself. If `finish` runs in the same sandbox, the check fails there too, and the run ends `failed` for now. The next decision [at another place](#run-a-failed-check-again---rerun-failed) runs it once more. A check that fails because of the work is no such case.
- `artifacts` lists regular files by their path from the project root. `finish` keeps a copy of each delivered file up to 10 MB beside the run records.
- Use `verificationSkipped` only for a non-executable review; it never overrides a failed check.

Include substantive decisions in the optional `decisions` array:

```json
"decisions": [
  {
    "subject": "db.migration-strategy",
    "decision": "Use an expand-and-contract migration; retain the old column for one release.",
    "rationale": "Both deployed app versions must work during the rollout; rollback switches reads to the retained column.",
    "alternatives": ["Replace the column during a maintenance window"],
    "evidence": ["docs/account-migration.md"]
  }
]
```

A missing required decision keeps the result `partial` even when checks pass. Decisions from another task or attempt do not count.

Finalize a native run after writing the claim:

```bash
oma agent finish 492b44a0-e5db-47e9-b9b3-47f673a333d0 …/agent-runs/492b44a0-e5db-47e9-b9b3-47f673a333d0.claim.json
```

You can use `claimPath` from `begin` or another filename written during the run. `finish` refuses two kinds of files and leaves the run open:

- a file written before the run began, and
- the `claimPath` of another run.

`finish` records the claim first, then runs any pinned checks that are missing or out of date. If a time limit interrupts `finish`, the claim stays on record and the next `oma agent resume` continues from there. While OMA runs those checks, `oma agent status` reports `running`. When another run is at work in the same folder, `finish` leaves changes outside the `inputs` to the next `resume`. Then a run can end `completed`, and `resume` still answers `ready`.

`finish` prints the run record with `checksRun`, the number of checks that OMA ran itself, and `changed`, the files that had changed since the checks of the claim. The receipt of such a check says `"recheck": true`. `recheck` in the record says when OMA accepted the claim, what had been open, and which files had changed:

```json
{
  "runId": "42b5fa40-9d97-42f7-b63a-545de559b407",
  "status": "completed",
  "checks": [
    {
      "checkId": "whitespace",
      "exitCode": 0,
      "recheck": true,
      …
    }
  ],
  "notes": ["Could not run git diff in this sandbox"],
  "recheck": {
    "at": "2026-12-26T18:09:59.900Z",
    "because": "whitespace has not run",
    "changed": [],
    "after": "ce140e65…"
  },
  "checksRun": 1,
  "changed": []
}
```

`finish` exits with `0` only when the run ends `completed`.

`finish` refuses to finalize a managed run started by `oma agent spawn`; the parent process owns it.

## Spawned and native behavior

`oma agent spawn` creates a run, injects the run identity and claim instructions into the child prompt, captures the child exit code, and runs any missing or outdated pinned checks when the child exits. A read-only child ends its last message with one `OMA_RESULT_JSON: {...}` line; the parent persists it and saves the rest as a report in `.agents/results/`. When a spawned agent fails, the end of its output is in `RUN_ID.output.txt` beside the run record.

Human-readable reports in `.agents/results/` and notes in `.agents/state/memories/` help people follow progress. The run record in `~/.oma/u/<profile>/projects/<project-hash>/agent-runs/` is the evidence used for reuse and resume. In a Codex session you start yourself, see [Codex Permissions](./codex-permissions.md) so agents can write under `.agents/`.

## Inspect and resume a session

First inspect what OMA would do without running anything:

```bash
oma agent resume demo-1 --dry-run
```

Each task is classified as `reused`, `ready`, `running`, or `blocked`. After it has run something, `resume` also answers `completed` (accepted just now) and `failed` (the new agent brought no valid evidence either). For a `ready` task, `due` tells you whether it waits for a `recheck` or an `agent`:

```json
{
  "sessionId": "demo-1",
  "tasks": [
    {
      "taskId": "docs",
      "status": "ready",
      "checksRun": 0,
      "changed": ["src/app.js"],
      "notes": ["src/app.js had an unrelated warning on main"],
      "reason": "A recheck is due, because src/app.js changed after whitespace ran",
      "due": "recheck",
      …
    }
  ],
  "checksRun": 0,
  "ok": false
}
```

```mermaid
flowchart TD
  task["Plan task and its latest run"] --> live{"Latest run still running, with a live or unknown process?"}
  live -->|yes| running(["running"])
  live -->|no| parent{"A dependency blocked, failed or running?"}
  parent -->|yes| blocked(["blocked"])
  parent -->|no| work{"Agent has run, ended without an error and left no open point, contract unchanged?"}
  work -->|no| safe{"retry_policy safe, replayable prompt and agent, attempts left?"}
  work -->|yes| claim{"Claim valid, says completed, and has the required decisions?"}
  claim -->|no| covered{"Every check passed, and nothing changed that they cover?"}
  covered -->|"yes: WORKFLOW_EVIDENCE_FAILURE"| blocked
  covered -->|no| safe
  claim -->|yes| stale{"Pinned check missing, failed only at another place, or a file or a dependency changed since it ran?"}
  stale -->|yes| recheck["ready (due: recheck)"]
  recheck -->|"resume runs checks: one fails"| safe
  recheck -->|"resume runs checks: all pass"| files{"Every delivered file as claimed, or named as it is now by a later accepted claim?"}
  stale -->|no| passed{"Did every check pass?"}
  passed -->|no| safe
  passed -->|yes| files
  files -->|no| unfinished{"Left like that by the last run of an unfinished task?"}
  unfinished -->|"no: WORKFLOW_EVIDENCE_FAILURE"| blocked
  unfinished -->|"yes, but a person has to settle that task"| blocked
  unfinished -->|"yes, and that task can go on"| waits(["ready (due: recheck): that task goes first"])
  files -->|yes| accepted(["completed after a recheck, otherwise reused"])
  safe -->|yes| ready(["ready (due: agent)"])
  safe -->|no| blocked
```

Key rules during `resume`:

- **Rechecks need no `retry_policy: "safe"` and use no attempt.** A check shared by several tasks runs once per file state.
- **What triggers a recheck:** a pinned check has not run, it failed only at another place, a declared input changed, another file in the working tree changed, or a parent task has a new agent result. A parent that passed its own recheck counts as current. Files that OMA writes itself do not count, nor does what the checks write anew in every run, such as a report.
- **Final check round:** after the last agent finishes, OMA runs one more round of rechecks for tasks whose files changed, then inspects once more without running checks. Only a task that still fails, whose files keep changing, or whose delivered file has changed without a later claim that names it becomes `blocked`.
- **Files that several tasks write:** a delivered file, such as a changelog, does not count as changed when a later accepted claim names it as it is now. If an unfinished task has left it changed, that task goes first. See [below](#files-that-several-tasks-write).
- **Automatic agent replay** requires `retry_policy: "safe"`, a replayable prompt and agent, and remaining attempts. The default policy is `manual`. The plan's `max_attempts` defaults to `3`, including the original attempt; `--max-attempts` can lower it, not raise it.
- **Exit code:** `resume` exits with `0` only when every task is accepted. `--dry-run` always exits with `0`.

### Recheck without starting agents (`--no-agents`)

To check in the morning whether overnight work still holds, run:

```bash
oma agent resume demo-1 --no-agents
```

`--no-agents` runs every due recheck and decides about each task, even if the session's time limit has passed, without starting any agent:

```json
{
  "sessionId": "demo-1",
  "tasks": [
    {
      "taskId": "docs",
      "status": "completed",
      "checksRun": 1,
      "changed": ["src/app.js"],
      "notes": ["src/app.js had an unrelated warning on main"],
      "reason": "Accepted after a recheck, because src/app.js changed after whitespace ran",
      …
    }
  ],
  "checksRun": 1,
  "ok": true
}
```

To also run `ready` (`due: "agent"`) tasks in dependency order:

```bash
oma agent resume demo-1
oma agent resume demo-1 --max-attempts 2
```

OMA writes a progress report to `~/.oma/u/<profile>/projects/<project-hash>/agent-resume/` and holds a session lease so two coordinators cannot resume the same session at once. Resume starts a new attempt; it does not restore an interrupted model conversation. Finish an interrupted native run with a claim that says `partial` or `failed` before resuming.

### Run a failed check again (`--rerun-failed`)

A check can fail although the files are right: the sandbox of an agent has no network, a tool is missing, a login is too old, or a service was down. Then no change of a file helps.

OMA settles the most common case itself. A check that failed in the session of an agent runs once more when somebody decides at another place: when you run `resume` in your terminal, for example, or when the parent of a spawned agent finalizes the run.

```json
{
  "taskId": "docs",
  "status": "ready",
  "reason": "A recheck is due, because net failed with exit code 1 in the session of codex (CODEX_SANDBOX_NETWORK_DISABLED). OMA runs net once more here",
  "due": "recheck",
  …
}
```

At the same place the check does not run again. A failure outside of every agent is the last word everywhere, and so is one that an older release has recorded. So a check that is really wrong fails at most once at each place, and a check that passed counts everywhere.

In all other cases, settle the reason and ask for the check again:

```bash
oma agent resume demo-1 --no-agents --rerun-failed
```

OMA then runs the failed checks of every claim again, wherever they failed. The claim holds if they pass, and the record says that somebody has asked for it. Add `--dry-run` to see first which checks these are. The option does not go together with `--no-recheck`.

The name of the place comes from the environment of the command. These variables show a sandbox:

| Agent | Variables |
| --- | --- |
| Codex | `CODEX_SANDBOX` (only on macOS), `CODEX_SANDBOX_NETWORK_DISABLED` |
| Claude Code | `SANDBOX_RUNTIME` |
| Cursor | `CURSOR_SANDBOX` |
| Qwen Code | `SANDBOX` |

Without such a variable, the inside and the outside of a sandbox are one place for OMA. Use `--rerun-failed` there. OMA never accepts a claim because of its place.

### Skip automatic rechecks (`--no-recheck`)

Rechecks run with the permissions of whoever runs `finish`, `resume`, or `spawn`, on code that an agent wrote. The parent of `oma agent spawn` runs them outside the agent's sandbox; when a native agent calls `finish` itself, they run inside its sandbox. Pin only checks that are safe to repeat.

Pass `--no-recheck` to `finish`, `resume`, or `spawn` when you do not want OMA to execute checks automatically:

```bash
oma agent resume demo-1 --no-agents --no-recheck
```

With `--no-recheck`, declared `inputs` alone decide whether evidence holds, and the reason names any files outside `inputs` that nobody checked:

```json
{
  "sessionId": "demo-1",
  "tasks": [
    {
      "taskId": "docs",
      "status": "reused",
      "checksRun": 0,
      "changed": ["src/app.js"],
      "reason": "Acceptance evidence and declared inputs remain current. Nobody has checked this: src/app.js changed after whitespace ran",
      …
    }
  ],
  "checksRun": 0,
  "ok": true
}
```

## Restore a changed delivered file

When a delivered file (`artifacts`) differs from what was claimed, OMA first runs the checks that are missing or older than a change. If one fails, the work is not done, and an agent or a person has to work again. If all of them pass, `resume` marks the task `blocked` with `WORKFLOW_EVIDENCE_FAILURE` and names the file and both SHA-256 hashes. It starts no agent for such a task, not even with `retry_policy: "safe"`, so nobody writes over what a person has just changed. While a check is still due, `--dry-run` says `ready` (`due: "recheck"`), and the reason names the file as well.

```json
{
  "sessionId": "demo-1",
  "tasks": [
    {
      "taskId": "docs",
      "status": "blocked",
      "reason": "WORKFLOW_EVIDENCE_FAILURE: the checks of run 492b44a0-… pass on the files as they are, but a delivered file is not what was claimed: .agents/results/report.md (SHA-256 at the claim 8bab9808…, now 25b8cd14…). …",
      …
    }
  ],
  "checksRun": 0,
  "ok": false
}
```

First inspect what changed without writing anything. The reason contains the command:

```bash
oma agent restore 492b44a0-e5db-47e9-b9b3-47f673a333d0 --dry-run
```

`restore --dry-run` prints JSON on stdout and a Git-style diff on stderr:

```json
{
  "runId": "492b44a0-e5db-47e9-b9b3-47f673a333d0",
  "files": [
    {
      "name": ".agents/results/report.md",
      "claimed": "8bab9808…",
      "found": "25b8cd14…",
      "asClaimed": false
    }
  ]
}
```

You then have two ways out:

1. **The claimed content was right:** restore the file byte for byte from the copy saved at `finish`:
   ```bash
   oma agent restore 492b44a0-e5db-47e9-b9b3-47f673a333d0
   # Or restore specific files only:
   oma agent restore 492b44a0-e5db-47e9-b9b3-47f673a333d0 .agents/results/report.md
   ```
   OMA saves a copy of what it replaced and prints its path in `replaced`. After restore, the claim holds again (`reused`). If another accepted claim needs the content that is there now, `restore` leaves the file alone and exits with `1` unless you name it. OMA has no copy of a file over 10 MB, of a claim that an older release recorded, or after `oma memory gc` has removed it; `restore` says so and exits with `1`.
2. **The new content is right:** leave the product and plan as they are, and claim the new file in a new run (`begin` / `spawn` with `verify --required`, and the file listed in `artifacts`, or in `changedFiles` when it is gone). This run may write the file again. It ends `failed` if it changes anything else that the checks cover, and `partial` if its claim leaves the file out. It counts as an attempt, and OMA refuses another one of its kind until a claim of the task has been accepted again.

### Files that several tasks write

Often a later task is the reason for the change, for example when three tasks in a row each add a line to `CHANGELOG.md`. A delivered file does not count as changed when OMA has accepted a later claim that names it as it is now, in `artifacts` or in `changedFiles`. The same holds when that task has moved or removed the file. The earlier task stays accepted, and the reason names the run that stands for the file:

```json
{
  "taskId": "api",
  "status": "reused",
  "reason": "Acceptance evidence and declared inputs remain current. CHANGELOG.md has changed since this claim, and run 7d1f0c9e-… of task docs has claimed it as it is now. 1 line of the claimed version is not there any more: oma agent restore 492b44a0-… --dry-run shows it",
  …
}
```

Lines that are gone decide nothing. But look at them when the reason mentions some: the later task may have written over the work of the earlier one, and a check does not always notice that.

If somebody changes the file after the last of these claims, all of these tasks are `blocked`, and one decision settles them all. Each reason names the run with the last accepted version. Restore that version, or claim the new one in a new run of any of these tasks.

The last of these tasks can also be unfinished: its agent has added a line to `CHANGELOG.md`, and then the run ended `partial`, or the computer went off. Nobody stands for the file as it is now, and only the next claim of that task can. So `resume` lets it go first, even before the tasks that it builds on, as long as their checks pass. They wait as `ready` (`due: "recheck"`), and their reason names the task that goes first.

The prompt of the new agent names the files that the last run has left changed, and `oma agent begin` prints the same on stderr. The new claim has to name these files, unless the agent brings the claimed content back. If it does neither, the earlier tasks end `blocked`. They are also `blocked` when OMA may not start an agent for the unfinished task, for example because it is `manual`. Then settle that task, and they hold again.

A report in `.agents/results/` belongs to its run alone, so a change there always needs a decision.

## Recovery examples

| Situation | Action | Expected result |
| --- | --- | --- |
| A required check was not run or inputs changed | Run `oma agent finish` or `oma agent resume SESSION_ID --no-agents`. | OMA runs the missing or outdated checks. If they pass, the claim holds without starting an agent. |
| A required check failed | Before `finish`: fix the files and run `oma agent verify RUN_ID --required` again. After `finish`: fix the files and run `oma agent resume SESSION_ID --no-agents`. | OMA runs the check again because a file has changed. The claim holds if it passes, without a new claim or a new run. |
| A check failed because of a sandbox, an old login, or a service that was down | Settle that, then run `oma agent resume SESSION_ID --no-agents --rerun-failed`. | OMA runs the failed checks again on the same files. The claim holds if they pass, without a new claim or a new run. |
| A delivered file changed after the claim | Run the `oma agent restore` command from the reason, first with `--dry-run`, or claim the new content in a new run. | Restoring makes the claim `reused` again; a new run binds the new content. |
| The process died before writing a claim | Native run: finish it with a claim that says `partial` or `failed`. Spawned run: nothing to do, `resume` sees that the process is gone. Then run `oma agent resume SESSION_ID --dry-run`. | A `safe` task is `ready` (`due: "agent"`); a `manual` task is `blocked`. |
| A dependency has a new agent result | Run `oma agent resume SESSION_ID --no-agents` (or without `--no-agents`). | Dependent tasks are rechecked first; an agent starts only if a check fails. |
| The plan contract changed | Start a new session and run after the plan is stable. | The new run snapshots the new contract; old evidence is not reused. |
| A task needs a decision | Record it as `blocked` or list the open point in `unresolved`. | A `manual` task stays `blocked`. For a `safe` task `oma agent resume` starts an agent, so decide first, or use `--no-agents`. |

## Next steps

- Error messages from `begin`, `verify`, `finish`, `restore`, and `resume`: [Troubleshooting](./troubleshooting.md#find-your-error)
- Parse errors, missing vendor tools, schedules, and stale evaluation data: [Troubleshooting](./troubleshooting.md)
- Define plans with task contracts: [Multi-Agent Projects](./multi-agent-project.md)
