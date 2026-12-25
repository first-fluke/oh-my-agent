---
name: oma-orchestration
description: Dispatch and supervise parallel specialist agents with durable task
  state. Use for automated multi-agent execution, to coordinate agents step by
  step, or to hand a task to a named vendor or model.
---

# Orchestration

## Scheduling

### Goal
Get one request done by several agents, or one task done by the agent, vendor or model that the user named.

### Intent signature
- User asks to orchestrate, to run work in parallel, or to coordinate full-stack work end to end.
- User names the agent, vendor, or model that should do a task.
- User hands over a worklist of items of one kind.

### When to use
- A change needs several specialists, for example backend, frontend and QA
- The user wants it to run by itself, or wants to approve each agent before it starts
- A task or a worklist goes to the agent of another vendor

### When NOT to use
- One specialist can do it -> use that skill
- A quick fix or a small change

### Expected inputs
- The request, its acceptance criteria, and the limits that the user set
- For a named vendor: the task, or the worklist and the check for one item

### Expected outputs
- The reviewed change, and a report of what is done, what is open, and the checks that prove it

### Dependencies
- `references/_shared/core/dispatch.md`: where an agent runs, how to start it, its receipt, limits, merging
- The `oma` CLI, or Orca workers inside an Orca session

## Structural Flow

### Transitions
- Several agents: follow `.agents/skills/work/SKILL.md`.
- Step by step: the same way, one agent at a time. Show the next task that is ready, start it when the user says go, and report its result before the next one.
- A named vendor or model, or a worklist: Delegating to a named vendor.

### Failure and recovery
- An attempt fails: take the next one as Limits in `references/_shared/core/dispatch.md` says. At a limit, report `partial` or `failed`, never `completed`.
- A vendor has no edit-only mode and refuses `--edit-only`: say so, and ask before you give it more rights.
- A decision is missing: ask for it, and go on with the work that does not depend on it.

### Exit
- Every task has a `completed` receipt and the review has no CRITICAL or HIGH finding, or the report names what is missing.

## Logical Operations

### Canonical command path
Follow `.agents/skills/work/SKILL.md`. It owns the steps, the records and the report.

Loaded without that file:

1. Divide the request into tasks, each with an agent, its scope, its dependencies and acceptance criteria that a command can check.
2. Start every task whose dependencies are done, and wait for the messages. `references/_shared/core/dispatch.md` says how.
3. Check each result: its receipt, then `oma verify agent <role> --workspace <workspace> --session-id <session-id> --task-id <task-id>`.
4. Merge, have the merged result reviewed once by a new `qa-reviewer`, and repair what it finds within the limits.
5. Report what is done, what is not, and what you saw.

### Delegating to a named vendor
The delegate knows only the brief. Put the goal, the files, the constraints and the check that proves the work into a file, and start it with one of these commands, not with a launcher of your own.

Outside Orca:

```bash
oma agent spawn <role> <brief.md> <session-id> --vendor <vendor> --model-id <model> --edit-only
```

Inside Orca, a worker of that vendor. Then end the turn; Orca wakes you with the result:

```bash
orca orchestration worker-start --spec-file <brief.md> --worktree current --agent <vendor> --model <model>
```

- **Rights**: the narrowest mode that the task allows. `--read-only` for inspection and review. `--edit-only` for edits: the delegate runs no commands, and you run the checks. Leave both out only when the task needs commands and the user accepted the vendor's auto-approve mode. An Orca worker has no such flags, so write the limits into the brief: "do not edit files", or "edit only these files and run no commands".
- **Model**: the name that the vendor's CLI uses (`grok models`, `agy models`, `cursor-agent models`). It replaces the configured model for this run. Leave it out when the user named only the vendor.
- **Many items of one kind** (files to translate, modules to migrate): one short session for each item, and a command decides what is done. This way stays the same inside Orca.
  ```bash
  oma agent batch <role> <template.md> --items <file> --check "<command with {item}>" --vendor <vendor> --fallback-vendors <v1,v2> --edit-only
  ```
  Items whose check passes already are skipped, the check runs again after each session, and a second run goes on with what still fails. After two failures of a vendor in a row the batch takes the next fallback vendor, or stops when none is left.
- **Commits**: do not commit while an agent edits the same folder. A pre-commit hook that stashes unstaged changes can throw its edits away. The SCM guard refuses the commit while a subagent of the session is open.

### Resource scope and effects
Starts agent processes, which change the code in their scope and use the user's accounts. Writes the plan, notes and reports of the run under `.agents/results/` and `.agents/state/`.

### Guardrails
1. Choose the way for each agent with `references/_shared/core/dispatch.md`, not from memory.
2. Use the plan's task ID on every start, and stay within the limits of `references/_shared/core/dispatch.md`.
3. The agent that made a change does not judge its quality. A reviewer who did not make it does.
4. Take the skill that fits a task as its reference. Do not add others because one of them matches.

## References
- Dispatch, limits, merging: `references/_shared/core/dispatch.md`
- Form for the prompt of an agent: `resources/subagent-prompt-template.md`
- Receipts, frozen plans, repair of evidence: `references/_shared/runtime/result-contract.md`
- Task board, progress, reports: `references/_shared/runtime/memory-protocol.md`
- Which skill owns what: `references/_shared/core/skill-routing.md`
- How `oma agent spawn` calls each CLI: `config/cli-config.yaml` (it does not choose the vendor)
- A retrospective that the user asked for: `references/_shared/conditional/experiments.md`