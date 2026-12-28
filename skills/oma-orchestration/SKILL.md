---
name: oma-orchestration
description: Dispatch and supervise parallel specialist agents with durable task
  state. Use for automated multi-agent execution, to coordinate agents step by
  step, or to hand a task to a named vendor or model.
---

# Orchestration

Gets one request done by several agents, or one task done by the agent, vendor or model that the user named. When one specialist can do it, or the change is small, use that skill instead.

## Choose the way
- **A change that needs several specialists**: follow `.agents/skills/work/SKILL.md`. It owns the steps, the records and the report.
- **The user wants to approve each agent**: the same way, one agent at a time. Show the next task that is ready, start it when the user says go, and report its result before the next one.
- **A named vendor or model, or a worklist of items of one kind**: Delegating to a named vendor.

## Steps when `work` is not loaded
1. Divide the request into tasks, each with an agent, its scope, its dependencies and acceptance criteria that a command can check. Take the skill that fits a task as its reference, and no others because one of them matches.
2. Start every task whose dependencies are done, and wait for the messages. Use the plan's task ID on every start. `references/_shared/core/dispatch.md` says where an agent runs, how to start it, and what its limits are; choose the way for each agent there, not from memory.
3. Check each result: its receipt, then `oma verify agent <role> --workspace <workspace> --session-id <session-id> --task-id <task-id>`.
4. Merge, and have the merged result reviewed once by a new `qa-reviewer`, because the agent that made a change does not judge its quality. Repair what it finds within the limits.
5. Report what is done, what is not, and what you saw. It is done when every task has a `completed` receipt and the review has no CRITICAL or HIGH finding; otherwise the report names what is missing.

- An attempt fails: take the next one as Limits in `references/_shared/core/dispatch.md` says. At a limit, report `partial` or `failed`, never `completed`.
- A decision is missing: ask for it, and go on with the work that does not depend on it.
- Plan, notes and reports of the run go to `.agents/results/` and `.agents/state/`.

## Delegating to a named vendor
The delegate knows only the brief. Put the goal, the files, the constraints and the check that proves the work into a file, and start it with one of these commands, not with a launcher of your own. It runs on the user's account with that vendor.

Outside Orca:

```bash
oma agent spawn <role> <brief.md> <session-id> --vendor <vendor> --model-id <model> --edit-only
```

Inside Orca, a worker of that vendor. Then end the turn; Orca wakes you with the result:

```bash
orca orchestration worker-start --spec-file <brief.md> --worktree current --agent <vendor> --model <model>
```

- **Rights**: the narrowest mode that the task allows. `--read-only` for inspection and review. `--edit-only` for edits: the delegate runs no commands, and you run the checks. Leave both out only when the task needs commands and the user accepted the vendor's auto-approve mode. A vendor without an edit-only mode refuses `--edit-only`: say so, and ask before you give it more rights. An Orca worker has no such flags, so write the limits into the brief: "do not edit files", or "edit only these files and run no commands".
- **Model**: the name that the vendor's CLI uses (`grok models`, `agy models`, `cursor-agent models`). It replaces the configured model for this run. Leave it out when the user named only the vendor.
- **Many items of one kind** (files to translate, modules to migrate): one short session for each item, and a command decides what is done. This way stays the same inside Orca.
  ```bash
  oma agent batch <role> <template.md> --items <file> --check "<command with {item}>" --vendor <vendor> --fallback-vendors <v1,v2> --edit-only
  ```
  Items whose check passes already are skipped, the check runs again after each session, and a second run goes on with what still fails. After two failures of a vendor in a row the batch takes the next fallback vendor, or stops when none is left.
- **Commits**: do not commit while an agent edits the same folder. A pre-commit hook that stashes unstaged changes can throw its edits away. The SCM guard refuses the commit while a subagent of the session is open.

## When it is needed
- The prompt of an agent: `resources/subagent-prompt-template.md`.
- Receipts, frozen plans, repair of evidence: `references/_shared/runtime/result-contract.md`.
- Task board, progress, reports: `references/_shared/runtime/memory-protocol.md`.
- Which skill owns what: `references/_shared/core/skill-routing.md`.
- How `oma agent spawn` calls each CLI: `config/cli-config.yaml` (it does not choose the vendor).
- A retrospective that the user asked for: `references/_shared/conditional/experiments.md`.