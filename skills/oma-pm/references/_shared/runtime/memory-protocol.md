# Notes of a Run

Files through which the agents of one run tell each other what they do. Whoever goes on with an interrupted run reads them first and starts at the first step without a result. What proves that a task is done is its receipt (`result-contract.md`).

| File | Who writes it | When |
|---|---|---|
| `session-{workflow}-{sessionId}.md` | coordinator | at the start, and after each step or phase; the reason when one does not apply |
| `task-board-{sessionId}.md` | coordinator | when the state of a task changes |
| `progress-{agentId}-{taskId}-{runId}-{sessionId}.md` | that agent | when something changed: a finished part, a blocker, another approach |
| `lessons-{sessionId}.md` | coordinator | when a cause is worth knowing next time (`../conditional/experiments.md`) |
| `experiment-ledger-{sessionId}.md` | coordinator, from the results of the agents | for an experiment (`../conditional/experiments.md`) |
| `.agents/results/result-{agentId}-{taskId}-{runId}-{sessionId}.md` | that agent; `oma agent spawn` for one with `--read-only` | once, at the end, also after a failure |

Everyone may read a file, only its owner writes it. Inside Orca there is no task board and no progress file, because Orca keeps the state of the tasks.

## Where and how

- The reports are always in `.agents/results/`, the other files in `memoryConfig.basePath` of `.agents/mcp.json` (default `.agents/state/memories/`). Both folders are at the root of the project, also in a monorepo. Create them when they are missing.
- Use the file tools that `memoryConfig.tools` names (default `Read`, `Write`, `Edit`). The `.mcp.json` at the root of the repository is another file: it lists MCP servers for Claude Code.
- `{sessionId}` is the id of the run (below). `{taskId}` comes from the plan and `{runId}` from `oma agent begin` or `oma agent spawn`. A run without them takes ids of its own; the workspace or the agent alone never names a file.
- Do not move or rename the claim at `claimPath`, and do not edit a receipt. Finish a file before a claim names it as an artifact, because the receipt holds its hash.
- Older reports in the notes folder or in `.serena/memories/` stay readable until `oma docs migrate` moves them. Write new ones only to `.agents/results/`.

## The id of a run

One `{sessionId}` names all of a run: its decisions, notes, plan, agent runs and reports. `/work`, `/ultrawork` and `/oma-mode` take the first of these:

1. The id that the caller passed.
2. To go on with a run that stopped halfway, after a compaction or in a new session: the id of its notes. `session-{workflow}-{sessionId}.md` holds the request of its run.
3. The `sid` of the newest `[OMA STATE SNAPSHOT]` with the reason `workflow of this chat`. A snapshot with another reason can name the run of another chat.
4. Without such a snapshot, a new one in the form `YYYYMMDD-HHmmss`, without a prefix.

When a plan or notes under the id of 3 or 4 are for another goal, as after a second `/work` in one chat, add `-2`, then `-3`, and so on. A plan that `/work` loads brings its own id (`work.md`, step 2).

Every other workflow takes the id that the caller passed, or else one in the form of 4.

## Task board

The text and the criteria of a task stand in the plan, its state stands here.

```markdown
# Task Board
## Session: 20261225-101500

### task-1
- **Agent**: backend
- **Status**: pending | in_progress | completed | partial | blocked | failed
- **Run**: {runId}
- **References**: oma-backend, oma-db (the API changes the table of the users)
```

## Progress and report

```markdown
# Progress: backend
## Task: task-1

### Sign-up and sign-in
- **Status**: in_progress
- **Files**: app/models/user.py, app/api/auth.py
- **Next**: rate limit
```

```markdown
# Result: backend
## Task: task-1
## Status: partial

## Summary
Sign-up and sign-in with JWT. Passwords are hashed with Argon2id. The rate limit is missing.

## Files
- `app/api/auth.py` (new)

## Acceptance criteria
- [x] POST /api/auth/login returns access and refresh tokens
- [x] Passwords are hashed with Argon2id
- [ ] Rate limit on the sign-in

## Open
- The rate limit needs Redis, and the project has none. Decision needed.
```

`## Status:` is `completed`, `partial`, `blocked` or `failed`. It is `completed` only when every criterion is met as the plan states it.
