---
title: "Guide: Agent Results and Resume"
sidebar_label: Results and Resume
description: Record agent work with verifiable claims, understand automatic rechecks, restore changed deliverables, and resume incomplete sessions.
---

# Agent results and resume

OMA treats an agent result as an evidence record, not just a process exit code. A run record stores the task and session IDs, working-tree hashes, check receipts, changed files, unresolved points, notes, and delivered-file hashes.

Use this lifecycle directly for native agents. Workflows and `oma agent spawn` create the same records and let the spawning parent run the final step. For definitions, see [Run record and claim](../getting-started/glossary.md#run-record-and-claim), [Recheck](../getting-started/glossary.md#recheck), and [Plan](../getting-started/glossary.md#plan) in the glossary.

## When a task is not accepted

Run `oma agent resume SESSION_ID --dry-run` first. It runs nothing, changes nothing, and gives the reason for every task of the session. What you do next depends on that reason:

1. **Missing or outdated checks** — OMA settles this itself. When a check has not run, a file changed after it ran, or a dependency has a new result, `finish`, `spawn`, and `resume` run the pinned checks first. If they pass, the claim holds and no agent starts. Run `oma agent resume SESSION_ID --no-agents` to settle this afterwards without starting agents.
2. **The work is not done** — a check fails on the files as they are, `unresolved` names an open point, a required decision is missing, or the agent ended with an error. No check runs before that. An agent has to work again, or a person decides about the open point. `oma agent resume SESSION_ID` starts the agent when the plan says `retry_policy: "safe"`; otherwise begin a new run yourself. A changed plan needs a new session.
3. **A delivered file is not what was claimed (`blocked`)** — a person decides. Restore the claimed file with `oma agent restore`, or claim the new content in a new run.

## Lifecycle at a glance

| Step | Command | Records | Keep |
| --- | --- | --- | --- |
| 1. Contract | Edit `.agents/results/plan-SESSION_ID.json` | Task `acceptance_criteria` and `required_checks` | Session ID, task ID |
| 2. Begin | `oma agent begin AGENT TASK SESSION_ID --workspace .` | Run record with status `running` | `runId`, `claimPath` |
| 3. Context (optional) | `oma agent context AGENT --difficulty Medium` | Nothing | Prompt context |
| 4. Verify | `oma agent verify RUN_ID --required` | One receipt per check (JSON on stdout, check output on stderr) | Exit code |
| 5. Claim | Write JSON at `claimPath` | Claim file | Nothing |
| 6. Finish | `oma agent finish RUN_ID CLAIM_PATH` | Runs missing or outdated checks, then records final status | `status` |
| 7. Recover | `oma agent resume SESSION_ID --dry-run`, `--no-agents`, or without either | Recovery checkpoint and session lease | Per-task status |

`oma agent spawn` performs steps 2 and 6 for you: the parent begins the run and finalizes it when the child exits, including any recheck.

```mermaid
flowchart TD
  plan["Task contract in plan-SESSION_ID.json"] --> begin["oma agent begin, or spawn"]
  begin --> running(["running"])
  running -->|"oma agent verify"| running
  running --> claim["Claim written at claimPath"]
  claim --> finish["oma agent finish, or the spawning parent"]
  finish -->|"unresolved items, missing decisions, invalid claim"| partial(["partial"])
  finish -->|"claim reports blocked"| blocked(["blocked"])
  finish -->|"non-zero exit, failed check on current files, changed contract"| failed(["failed"])
  finish -->|"claim completed, all checks passed and nothing changed"| completed(["completed"])
  finish -->|"claim completed, check missing or files changed"| recheck["OMA runs missing or outdated checks"]
  recheck -->|"all pass"| completed
  recheck -->|"a check fails"| failed
```

A claim can report `partial`, `blocked`, or `failed` directly. `finish` never upgrades a claim, and a non-zero exit code makes any run `failed`. With `--no-recheck`, OMA skips the recheck step: missing checks leave the run `partial` and stale receipts make it `failed`.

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
        { "id": "diff-clean", "description": "The current Git diff has no whitespace errors" }
      ],
      "required_checks": [
        { "id": "whitespace", "criteria": ["diff-clean"], "command": ["git", "diff", "--check"], "cwd": "." }
      ],
      "retry_policy": "manual"
    }
  ]
}
```

Replace the task, criterion, and check with the project's real acceptance contract. Optional `inputs` narrows hashing to declared project-relative files or folders. What Git ignores inside a declared folder does not count (such as `__pycache__`), unless Git ignores everything in that folder. Declare an ignored file or folder explicitly when a check depends on it.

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

`begin` creates the run record under `~/.oma/u/<profile>/projects/<project-hash>/agent-runs/` and snapshots the task contract.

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

`verify` prints only the receipt array as JSON on stdout; what the checks print goes to stderr, so `oma agent verify RUN_ID --required | jq` works.

```json
[
  {
    "command": ["git", "diff", "--check"],
    "cwd": "…/proj",
    "checkId": "whitespace",
    "exitCode": 0,
    "before": "ce140e65…",
    "after": "ce140e65…",
    "tree": {
      "before": "3a3f0841…",
      "after": "3a3f0841…"
    },
    "alone": true
  }
]
```

A single exact command can be recorded when the task contract includes it:

```bash
oma agent verify 492b44a0-e5db-47e9-b9b3-47f673a333d0 -- git diff --check
```

Use `--affected PATH...` only when the graph has a complete test selection for those paths. Checks run serially per run. A non-zero exit code or a workspace change during a check invalidates that receipt.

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
- `unresolved` lists what the task still lacks, such as an unmet criterion or a doubt about your own work. Any entry in `unresolved` blocks the claim, so claim `partial` when something is open.
- `notes` lists what else a person should know, such as an unrelated failure on `main` or a change you did not make. Notes block nothing; `finish`, `resume`, and `spawn` print them.
- If you could not run a required check (for example, in a restricted sandbox), claim `completed`, say so in `notes`, and let `finish` run the check.
- `artifacts` lists project-relative regular files inside the workspace. `finish` keeps a copy of each delivered file up to 10 MB beside the run records.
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

`finish` records the claim first, then runs any pinned checks that are missing or out of date. If a time limit interrupts `finish`, the claim stays on record and the next `oma agent resume` continues from there. While OMA runs those checks, `oma agent status` reports `running`.

When `finish` runs a missing check itself, stdout prints the updated run record with `checksRun`, `changed`, `notes`, and a `recheck` receipt marked `"recheck": true`:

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
    "changed": []
  },
  "checksRun": 1,
  "changed": []
}
```

`finish` refuses to finalize a managed run started by `oma agent spawn`; the parent process owns it.

## Spawned and native behavior

`oma agent spawn` creates a run, injects the run identity and claim instructions into the child prompt, captures the child exit code, and runs any missing or outdated pinned checks when the child exits. A read-only child ends its last message with one `OMA_RESULT_JSON: {...}` line; the parent persists it and saves the rest as a report in `.agents/results/`.

Human-readable reports in `.agents/results/` and notes in `.agents/state/memories/` help people follow progress. The run record in `~/.oma/u/<profile>/projects/<project-hash>/agent-runs/` is the evidence used for reuse and resume. In a Codex session you start yourself, see [Codex Permissions](./codex-permissions.md) so agents can write under `.agents/`.

## Inspect and resume a session

First inspect what OMA would do without running anything:

```bash
oma agent resume demo-1 --dry-run
```

Each task is classified as `reused`, `ready`, `running`, or `blocked`. For a `ready` task, `due` tells you whether it waits for a `recheck` or an `agent`:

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
  live -->|no| current{"Completed claim, current contract, nothing unresolved?"}
  current -->|no| safe{"retry_policy safe, replayable prompt and agent, attempts left?"}
  current -->|yes| delivered{"Delivered file changed since the claim?"}
  delivered -->|yes| blocked(["blocked"])
  delivered -->|no| stale{"Pinned check missing, or something changed since it ran?"}
  stale -->|yes| recheck["ready (due: recheck)"]
  recheck -->|"resume runs checks: all pass"| reused(["reused"])
  recheck -->|"resume runs checks: one fails"| safe
  stale -->|no| passed{"Did every pinned check pass?"}
  passed -->|yes| reused
  passed -->|no| safe
  safe -->|yes| ready(["ready (due: agent)"])
  safe -->|no| blocked
```

Key rules during `resume`:

- **Rechecks need no `retry_policy: "safe"` and use no attempt.** A check shared by several tasks runs once per file state.
- **What triggers a recheck:** a pinned check has not run, a declared input changed, another file in the working tree changed, or a parent task has a new agent result. A parent that passed its own recheck counts as current.
- **Final check round:** after the last agent finishes, OMA runs one more round of rechecks for tasks whose files changed, then inspects once more without running checks. Only a task that still fails or whose files keep changing becomes `blocked`.
- **Automatic agent replay** requires `retry_policy: "safe"`, a replayable prompt and agent, and remaining attempts (`--max-attempts` defaults to `3`, including the original attempt). The default policy is `manual`.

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

OMA writes a checkpoint under `.agents/state/agent-resume/` and holds a session lease so two coordinators cannot resume the same session at once. Resume starts a new attempt; it does not restore an interrupted model conversation. Mark an interrupted native run `partial` or `failed` before resuming.

### Skip automatic rechecks (`--no-recheck`)

Rechecks run with the permissions of whoever runs `finish`, `resume`, or `spawn`—not inside an agent's sandbox—on code that an agent wrote. Pin only checks that are safe to repeat.

Pass `--no-recheck` to `finish`, `resume`, or `spawn` when you do not want OMA to execute checks automatically:

```bash
oma agent resume demo-1 --dry-run --no-recheck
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

When checks pass and nothing they cover has changed, but a delivered file (`artifacts`) differs from what was claimed, `resume` marks the task `blocked` with `WORKFLOW_EVIDENCE_FAILURE` and names the file and both SHA-256 hashes:

```json
{
  "sessionId": "demo-1",
  "tasks": [
    {
      "taskId": "docs",
      "status": "blocked",
      "reason": "WORKFLOW_EVIDENCE_FAILURE: the checks of run 492b44a0-… passed and nothing that they cover has changed, but a delivered file is not what was claimed: .agents/results/report.md (SHA-256 at the claim 8bab9808…, now 25b8cd14…). …",
      …
    }
  ],
  "checksRun": 0,
  "ok": false
}
```

First inspect what changed without writing anything:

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
   OMA saves a copy of what it replaced and prints its path in `replaced`. After restore, the claim holds again (`reused`). If another run has claimed that file since (such as a shared changelog), `restore` leaves it alone and exits `1` unless you name the file explicitly.
2. **The new content is right:** leave the product and plan as they are, and claim the new file in a new run (`begin` / `spawn` with `verify --required` and the file listed in `artifacts`). This works once for a task; OMA refuses a second run that only repairs the evidence.

## Recovery examples

| Situation | Action | Expected result |
| --- | --- | --- |
| A required check was not run or inputs changed | Run `oma agent finish` or `oma agent resume SESSION_ID --no-agents`. | OMA runs the missing or outdated checks. If they pass, the claim holds without starting an agent. |
| A required check failed | Fix the task, run `oma agent verify RUN_ID --required`, then finish with a new claim. | The new receipt replaces the failed outcome when the working tree matches. |
| A delivered file changed after the claim | Run `oma agent restore RUN_ID --dry-run`, then `oma agent restore RUN_ID` or claim the new content in a new run. | Restoring makes the claim `reused` again; a new run binds the new content. |
| The process died before writing a claim | Mark the run `partial` or `failed`, then run `oma agent resume SESSION_ID --dry-run`. | A `safe` task is `ready` (`due: "agent"`); a `manual` task is `blocked`. |
| A dependency has a new agent result | Run `oma agent resume SESSION_ID --no-agents` (or without `--no-agents`). | Dependent tasks are rechecked first; an agent starts only if a check fails. |
| The plan contract changed | Start a new session and run after the plan is stable. | The new run snapshots the new contract; old evidence is not reused. |
| A task needs a decision | Record it as `blocked` or list the open point in `unresolved`. | `resume` leaves it blocked until a person decides or an agent resolves it. |

## Next steps

- Error messages from `begin`, `verify`, `finish`, `restore`, and `resume`: [Troubleshooting](./troubleshooting.md#find-your-error)
- Parse errors, missing vendor tools, schedules, and stale evaluation data: [Troubleshooting](./troubleshooting.md)
- Define plans with task contracts: [Multi-Agent Projects](./multi-agent-project.md)
