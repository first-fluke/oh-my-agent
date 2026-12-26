# Dispatch

How to start agents, what to give them, and how to bring their work together. Choose the way for each agent, not once for the whole run.

## Which way

`oma doctor --profile --json` prints the CLI and the model of every role, as `.agents/oma-config.yaml` and its local overlay set them. `(vendor agent default)` means that no model is set: pass no model and no effort.

Take the first row that fits:

| Situation | Way |
|---|---|
| The model comes from an LLM provider: `model_preset: free`, or a `providers.<name>` entry | `oma agent spawn`, also inside Orca: nothing else reaches that provider |
| This session runs inside Orca: `ORCA_CLI_COMMAND` or `ORCA_TERMINAL_HANDLE` is set | An Orca worker, whichever CLI the role has |
| The role's CLI is the one you run in, and this session has a tool that starts role agents | That tool |
| Everything else | `oma agent spawn` |

What the host tells you and the tools of this session show which CLI you run in. `apply_patch`, an `@` syntax or a skill folder proves nothing. When it stays unclear, take the last row: it uses `agents.default.cli`, or `claude`.

Record the way once per CLI, with the subject `orchestration.route-selection` (`../runtime/route-selection.md`).

## Roles

`architecture-reviewer`, `backend-engineer`, `db-engineer`, `debug-investigator`, `design-reviewer`, `docs-curator`, `engineer`, `frontend-engineer`, `judge`, `mobile-engineer`, `pm-planner`, `qa-reviewer`, `refactor-engineer`, `research-explorer`, `tf-infra-engineer`.

Role files and own tools use these names. The config and `oma agent spawn` use the part before the last hyphen (`backend`, `tf-infra`), and `explore` for `research-explorer`.

`qa-reviewer`, `design-reviewer` and `judge` do not edit:

- Give `oma agent spawn` the option `--read-only` for the two reviewers: `oma agent spawn qa "{prompt}" {sessionId} --task-id {task.id} -w {workspace} --vendor {cli} --read-only`. Claude Code, Codex, Grok, Pi and Qwen Code have this mode. For another CLI the command refuses to start; leave the option out there.
- On Codex, Copilot, Kilo, OpenCode and Qwen Code a native agent has the rights of the session that starts it, so a reviewer could edit. On Codex and Qwen Code start reviewers with `oma agent spawn` instead.
- Where a reviewer could edit, say in its prompt that it must not, and compare `git status` before and after.
- A `judge` runs checks and writes its report, so it is not started `--read-only`.

## oma agent spawn

`oma agent spawn {role} "{prompt or file}" {sessionId} --task-id {task.id} -w {workspace}`

- It returns when the agent is done. Start several with `&`, then `wait`.
- Exit code 0 means a `completed` result. Code 3 means that the agent ended without one: read the reason, and do not take the work as done.
- `--read-only` is for inspection and review. Such an agent changes no file, and its answer is saved as the report named after `Report:`. Its commands have no network, it has no browser, and it cannot run `required_checks`. When the review needs the output of an audit, a test or the app, make it yourself and name the files in the prompt.
- `--edit-only` allows edits and no commands.

## Own tools

One call for each agent; calls in one message run in parallel. Look at an agent's work only after its result has come. Do not poll.

| CLI | Call | The result comes |
|---|---|---|
| Claude Code | `Agent(subagent_type="{role}", prompt="…", run_in_background=true)` | as a notification for each agent |
| Codex | this session's tool for custom agents | when all the agents you wait for are done |
| Antigravity | `invoke_subagent`, after `define_subagent` when needed | as a message from the agent |
| OpenCode | `subagent(agent="{role}", description="…", prompt="…")`; version 1: `task(subagent_type="{role}", …)` | as a message; version 1: as the tool's result |
| Kilo | `task(subagent_type="{role}", …)` | as the tool's result; with `background: true` as a message |
| Others | as the `Subagents` line of the project's instruction file says | |

- Codex: a role file without `model` runs on your model. Start `docs-curator` and `research-explorer` with the fastest model the tool offers, unless their file names one. Never invent a model name.
- Antigravity: a model other than this session's needs `oma agent spawn … --vendor antigravity --model-id "<model>"`.
- OpenCode and Kilo: agents from `oma agent spawn` do not show up in this session, so use it only when the tool is missing. `opencode run --agent {role}` starts the default agent instead.
- `codex exec`, `agy acp` and an `@role` in a prompt do not start a role agent.

## Orca

- Read `orca skills get orchestration` once per run and follow it for Runs, Tasks, placement, messages and recovery. It changes between versions of Orca.
- Create one Orca Task for each task of the plan (`orca orchestration task-create`, its dependencies as `--deps`), and start a worker for each Task that is ready (`orca orchestration worker-start --task <id> --agent <id>`). Orca keeps the state: write no task board and no progress files.
- `--agent` takes an id from `orca agent installed`, where `qwen` is `qwen-code`. A CLI that is not listed takes the next row of the table above; say so.
- Pass `--model` only when the profile names one, and `--effort` only with `--model`.
- A worker knows only its spec. Name the role file `.agents/agents/{role}.md` and the skill it uses. A worker has no permission flags, so write limits as words, such as "do not edit files".
- End your turn after starting workers. Orca wakes you when one sends `worker_done` or asks something.
- `oma agent batch` keeps using `oma agent spawn`.

## What an agent gets

It sees nothing of this conversation. Give it what `context-loading.md` lists under What to hand over, and:

- the session id and the task id
- the contract of every API that it shares with another agent, written or updated before either of them starts
- who works beside it, and the section Working together

## Receipts

`oma agent spawn` begins and finishes the run. Every other agent does it itself, in the folder where it works:

1. In a worktree that `oma run worktrees` did not make: `mkdir -p .agents/results && cp {project root}/.agents/results/plan-{sessionId}.json .agents/results/`. Git ignores the plan, and a run that begins without it knows no checks.
2. `oma agent begin {role} {task.id} {sessionId}`. It prints `runId` and `claimPath`; the claim lies outside the repository, so allow the agent to write it.
3. The work, then `oma agent verify {runId} --required`. A review without checks gives its reason in `verificationSkipped`.
4. The claim file, then `oma agent finish {runId} {claimPath}`. It runs checks that are missing or out of date itself, so it can take as long as step 3.

Read the result with `oma agent status {sessionId} {role}`. For an agent in a worktree add `--project-root {worktree}`; in another folder the command does not know the run. Format and rules: `../runtime/result-contract.md`.

## Limits

These numbers stand only here.

| What | Limit | Who holds it |
|---|---|---|
| Agents at the same time | 3, unless the user names another number | you |
| Attempts of one task: the first, retries and exploration together | 3, or `max_attempts` of the plan | `oma agent begin` and `spawn` refuse the next one |
| Review rounds of one change | 2, then report to the user | `oma goal cycle` says when none is left |
| Cost and time of a session | `session.quota_cap`, `session.execution` | `oma agent spawn`, for its own runs only |

Before you have a finding repaired, ask whether the repair can still be reviewed: `oma goal cycle --session-id {session} --task-id {task}`, with the session and the task of the review. It counts the runs of that review. Exit code 3 means that no round is left. When the user allows more rounds, add `--max {n}`.

A new session or task id does not start the count again. After a failed attempt take one of two ways and say which: one retry with the findings when the cause is known, or two different hypotheses side by side (`../conditional/experiments.md`) when it is not. At a limit, stop, keep the results and report `partial` or `failed` with the checks that still fail.

## At the same time

Start all tasks whose dependencies are done, the lowest priority tier first.

- **One folder** when their `scope`s do not overlap. Each task then names its `inputs` in the plan, or the edits of the others make its evidence stale. When all of them are finished, `oma agent resume {sessionId} --no-agents` runs the checks again that the edits of the others put in doubt, and starts no agent.
- **A worktree for each** when scopes overlap, or when half-finished work of one breaks the checks of another. Not for work that builds on changes without a commit. Worktrees end in commits on the user's branch: name it and ask, once per session, before the first one. Without a yes, run these tasks one after the other.

| Way | A worktree for each task |
|---|---|
| `oma agent spawn` | `oma run worktrees --session-id {sessionId}` makes one for each task that can start now; pass it with `-w`. Installed packages and `.env` are not in it |
| Orca | `--worktree new-child --name {name} --base-branch {commit}` |
| Claude Code | `isolation="worktree"`: from the default branch of the remote, or from your `HEAD` when the setting `worktree.baseRef` is `head` |

An agent whose worktree starts elsewhere runs `git merge --ff-only {commit}` first. Do not commit while an agent edits the same folder.

## Merging

After each tier that worked in worktrees, read the receipts, then run `oma run merge --session-id {sessionId} --yes` in the project folder. `--yes` says that the user agreed. It commits what is left under the title of the task, merges in the order of the dependencies, runs the checks of the plan on the result and removes the worktrees from `oma run worktrees`. Remove the others yourself.

On exit code 1, do what the output says and run it again: it goes on with the rest. Resolve a conflict in the project folder, not in an agent, and have these edits reviewed. To repair a merged task, `oma run worktrees --task-id {task.id}` makes its worktree again.

## Working together

For agents that work at the same time:

- Settle routine questions about an interface or a handover directly with the agent concerned, when the host can send messages between agents: the task, the file or interface, what you saw, what you need. Otherwise the coordinator passes it on.
- Report blockers, and every change to the result, scope, dependencies or checks of a task, to the coordinator. Agents cannot change a frozen plan by agreement. Only the work that depends on the answer waits.
- Hand over files only when both scopes allow it and both agree on the paths and on what is left. The old owner stops before the new one starts, both note it, and the coordinator updates the task board. Between worktrees the work goes over as a commit or a patch. While it is unclear who owns a file, nobody edits it.
- When several agents write parts of one document, one of them collects the parts within its scope and keeps the run ids and the evidence of the others.
