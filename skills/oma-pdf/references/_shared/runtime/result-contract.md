# Agent Result Contract

`oma agent spawn` creates a unique run and injects its result path. Use `--task-id` on spawn to match the session plan. A process exiting zero without a valid claim is `partial`, and a failed process is `failed`.

Native agents use the same contract. An Orca worker is a native agent for this purpose: it runs these steps itself, in its own session, and `oma agent begin` records that session's vendor in the receipt.

1. Define the acceptance contract in the session plan (see below), then run `oma agent begin <agent-id> <task-id> <session-id>` from the project root. Save `runId` and `claimPath` from its JSON output.
2. Load task references with `oma agent context <agent-id> --difficulty Medium`, perform the task, and execute its pinned checks with `oma agent verify <run-id> --required`. It prints the receipts as JSON on stdout; what the checks print goes to stderr. Spawn/parallel already inject this graph-selected context. Individual exact commands can also be recorded with `oma agent verify <run-id> -- <executable> <args...>`. Run checks serially per run. No build unless explicitly requested.
3. Write the claim file with `status` (`completed`, `partial`, `blocked`, or `failed`), `changedFiles` (relative paths of every file that you changed, moved or removed), `unresolved`, `notes`, and `artifacts` (relative paths to reports). Claim `completed` only when all of the work is done and its required checks pass. A required check that you could not run is the one exception: say so in `notes`, and step 4 runs it. `unresolved` lists the open points: what the task still lacks, such as an acceptance criterion that is not met or a doubt about your own work. One entry there blocks the claim, so claim `partial` then. `notes` lists what else a person should know, such as an old failure somewhere else or a change that is not yours. Notes block nothing; `finish` and `resume` show them. A non-executable review may use `verificationSkipped` with a specific reason; it cannot override failed checks.
4. Native agents call `oma agent finish <run-id> <claim-file>`. It records the claim, then runs the pinned checks that are missing or out of date (see Recheck), so it can take as long as they do. They run where `finish` runs. When a sandbox kept you from running a check, `finish` in the same sandbox cannot run it either: add `--no-recheck`, and `oma agent resume <session-id> --no-agents` outside of the sandbox runs it and decides. If a time limit stops it, the claim stays on record and the next `oma agent resume` goes on from there. It refuses a file that was written before the run began, or at the claim path of another run, and leaves the run open. Spawned processes leave finalization to the parent. The parent captures the actual exit code.

Example claim:

```json
{"status":"completed","changedFiles":["src/parser.ts"],"unresolved":[],"notes":["test/cli.test.ts fails without this change too"],"artifacts":[".agents/results/result-qa-s1.md",".agents/results/plan-s1.json",".agents/state/memories/session-ultrawork.md"]}
```

Receipts and claim files live in the project's runtime state directory, outside the repository; `oma agent begin` prints the claim path as `claimPath`. They contain session/task/run IDs, vendor, workspace, timestamps, actual command argv and exit codes, working tree hashes, the hash of each changed file and of each artifact, unresolved work, notes, and final status. Beside them lies a copy of each delivered file (`artifacts`) up to 10 MB, for the owner alone. `oma memory gc` removes these copies and the snapshots with the sessions that it removes; the records stay. These records prevent accidental reuse of stale evidence; they are local files, not a security boundary against an agent that intentionally edits receipts. Human-readable workflow reports are supplemental files at `.agents/results/result-{agentId}-{taskId}-{runId}-{sessionId}.md` for every dispatch path; the injected claim path and receipt schema remain unchanged. Preserve report filenames. Existing reports under configured coordination memory, `.agents/state/memories/`, or `.serena/memories/` remain read fallback until migration; write new reports only to `.agents/results/`.

Checks cover the Git working tree (HEAD, tracked contents/modes and nonignored untracked files). Generated `.agents/state`, `.agents/results`, and `.serena/memories`, and generated `.opencode/agents/oma-spawn-*.md` / `.kilo/agents/oma-spawn-*.md` wrappers are excluded from the tree hash and artifacts are hashed separately. In an unversioned directory, all files except those generated directories, `.git`, and `node_modules` are covered. External services, ignored files such as installed dependencies, repositories inside this one that are not its submodules, and malicious receipt tampering require separate controls.

Each receipt also names two snapshots of the working tree, from before and after the check: the tree of the commit, and what `git status` finds different from it. They cost no more in a large repository. With them, `finish` and `resume` know and name the files that changed since a check ran, among the declared inputs and around them.

## Artifact storage

- `docs/decisions/`: retained approach proposals, architecture decisions, and ADRs intended for version control; update `docs/decisions/index.md`. `design` names UI work. Read `docs/plans/designs/` and `docs/design-docs/` only as legacy fallback until migration.
- `docs/plans/work/`: execution plans and technical debt; `docs/plans/contracts/`: adopted API contracts. Keep their existing lifecycle and promotion rules.
- `.agents/results/`: run-specific reports, research, explanations, and draft contracts. When promoting a selected document into `docs/`, leave its destination in the source report.
- `.agents/state/`: coordination, resumption, and verification records. State notes link reports instead of holding duplicate report bodies.

If a report is already bound to a verification receipt, preserve its original path and bytes. Create a maintained copy and link it from the documentation index instead of editing or moving the bound report. Migration reports these files as deferred and never rewrites receipts, claims, or frozen plans.

Preview existing files with `oma docs migrate --dry-run --json`; apply the migration with `oma docs migrate`. The report lists moved and rewritten paths, skips, and conflicts.

## Coordination notes

Use native file tools and `memoryConfig.basePath` (default `.agents/state/memories/`) at the project root for optional coordination notes. Read an assigned task board and report progress for long tasks. Use the unique progress names from [Memory Protocol](memory-protocol.md); keep the injected claim path unchanged. Write all `result-*.md` reports in the project-root `.agents/results/`, independently of `memoryConfig.basePath`. Their presence alone does not prove completion. Include unresolved work in the claim even after failure.

Read-only dispatch returns `OMA_RESULT_JSON: {claim}` as one final stdout line. The parent persists that inspection. A `verificationSkipped` inspection remains distinguishable from executable checks and does not satisfy a completion criterion.

Repository check: `cli/state/agent-results.test.ts`.

## Acceptance and recovery

Each executable task declares `acceptance_criteria: [{id, description}]` and `required_checks: [{id, criteria: [criterionId], command: [executable, ...args], cwd: "."}]`. Every criterion needs a check. Check IDs and executable/argv/cwd selectors must be unique. The run snapshots this contract. Another command/directory, a removed requirement or an uncovered criterion cannot count as acceptance evidence. Legacy plans without required checks remain readable but need a new contract/run to pass executable completion.

`oma agent verify RUN_ID --affected PATH...` executes tests selected from actual graph references and records outcomes. They count toward acceptance only when matching pinned checks. Use `--required` for all declared checks. Unmatched paths and empty graph test selections fail explicitly.

Optional `inputs` narrows hashing to declared project-relative files/directories and must include all relevant source, tests, configuration and dependency inputs. Missing/deleted inputs change the hash. What Git ignores in a declared directory does not count, such as `__pycache__`, unless Git ignores everything in it. So declare an ignored file or directory itself when a check depends on it. No globs or symlink traversal are supported. Omit it for whole-tree hashing. The contract is checked independently of scope. Task dependency IDs use the existing `dependencies` array.

`oma agent resume SESSION_ID` decides about every task of the plan, parents first. It reuses a claim whose evidence is current, runs checks that are missing or out of date itself (see Recheck), and starts an agent only for a task that this does not settle. At the end it checks once more what the work of these agents has put in doubt. A task whose files still change after that is `blocked`, for example when the checks of two tasks undo the work of each other. With `--dry-run` it runs nothing and changes nothing: `due` says whether a `ready` task waits for a `recheck` or for an `agent`. With `--no-agents` it runs the checks and decides, but starts no agent, also when the time of the session is over. Live managed processes and native attempts without liveness evidence are not duplicated.

Automatic replay requires `retry_policy: "safe"` and a prompt/agent in the plan or saved dispatch. The default is `manual`. `--max-attempts` defaults to 3 including the original attempt. A session lease prevents duplicate coordinators and permits recovery after the local owner dies. Mark interrupted native attempts partial/failed through their result contract before resuming. Keep the JSON plan fixed while recovery runs; record progress separately. This resumes tasks, not the model's interrupted conversation.

## Recheck

Often nothing is wrong with a claim except its evidence. OMA then gets the evidence itself: it runs the pinned checks on the files as they are, and an agent works again only when one of them fails. `oma agent finish` and the parent of a spawned agent do this for their own run, `oma agent resume` for every task. The first line that fits decides:

| A finished run | What happens |
|---|---|
| The contract or the required decisions have changed, a decision is missing, the agent ended with an error, or its claim is not `completed` | No check runs. An agent has to work again |
| The claim has an open point, which is an entry in `unresolved` | No check runs. An agent has to work again, or a person decides |
| A check failed, and nothing has changed since | No check runs. An agent has to work again |
| A pinned check has not run, or something has changed since it ran | These checks run. If one fails, an agent has to work again. If they pass, the next lines decide |
| A delivered file is not what was claimed, and no later claim stands for it as it is now | The task is `blocked`, and no agent starts for it. Two ways out are named below |
| Every pinned check passed, and nothing has changed since | The claim holds |

Three things count as a change: a declared input, any other file of the working tree, and a new result of a task that this one depends on. Files that OMA itself writes do not count, nor does what the checks of the session write anew in every run, such as a report. When a check changes a delivered file before the claim is accepted, as a formatter does, its version is the delivered one. When nobody can tell, the checks run: a claim of an older release that declared `inputs` is checked once. While another run is open in the same folder, `finish` leaves changes around the inputs to the next `resume`, because they can be half done.

Several tasks can write one file, such as a changelog. So a delivered file does not count as changed when OMA has accepted a later claim that names it as it is now, in `artifacts` or in `changedFiles`. The reason and the record name that run, and the reason says how many lines of the older version are gone. Whether the later claim still holds is a matter of its own task. A report in `.agents/results/` belongs to its run alone, so a change there always needs a decision.

The record keeps apart what the agent proved and what OMA checked later. Such a receipt says `"recheck": true`, and `recheck` in the run says when the claim was accepted, why it was in doubt, which files had changed, and which later runs stand for delivered ones (`claimedBy`). `finish` and `resume` print `checksRun` and `changed` for each task.

Without a recheck, a decision costs one hash of the inputs and one `git status`. A recheck takes as long as its checks; one that several tasks have in common runs once. These checks run with the rights of whoever decides, on code that an agent wrote. The parent of a spawned agent decides outside of the sandbox of that agent. A native agent that calls `finish` itself decides inside of its own. They can run many times, so pin only checks that are safe to repeat. `--no-recheck` for `finish`, `resume` and `spawn` runs none of them: the declared inputs and the delivered files alone decide, and the reason names the files that nobody has checked.

## Plan lineage and evidence failures

The plan's optional `lineage_id` defaults to its session ID. Keep it stable for the same workflow goal across resumed sessions. A task's optional `goal_id` defaults to its task ID; predeclared alternative task IDs for the same logical work must share it. Plan `max_attempts` defaults to 3 including the original attempt. Direct begin/spawn and resume count all runs for that lineage/goal, including runs without `resumedFrom`. `resume --max-attempts` can lower, but cannot raise, the frozen plan's bound.

First dispatch pins the full plan in `agent-plans/`, in the same runtime state directory as the receipts. Task IDs, prompts, dependencies, checks, scope, and retry limits are immutable. JSON formatting/key order and transport `session_id`/`created` metadata do not change the contract. Progress belongs in coordination notes. Unknown task IDs and dependency cycles fail before dispatch. Contract changes require an explicitly separated new session and lineage; record why the scope changed and preserve the prior run's outcome. Never use a new lineage to evade a retry limit or repair metadata for the same goal. Do not insert tasks that recursively regenerate/review the executing plan.

- `PRODUCT_FAILURE`: a pinned check fails on the files as they are, or product work remains unresolved. Retry only within the shared goal budget.
- `WORKFLOW_EVIDENCE_FAILURE`: the checks hold, but a delivered file or the claim itself does not. `resume` starts no agent for it, so nobody writes over what a person has changed. Its reason names each delivered file that changed, with its SHA-256 at the claim and now, or says what is wrong with the claim. There are two ways out. Bring the claimed content of the file back, byte for byte, and the claim holds again: `oma agent restore RUN_ID [FILE...]` does it from the copy of the claim and keeps a copy of what it replaces, and `--dry-run` only shows what changed. OMA never does this unasked. When several tasks have claimed the file, the reason names the last accepted version, because the earlier claims hold with it too. `restore` leaves a file as it is when another accepted claim needs what is there now, unless you name the file. Or claim the right content: one direct begin/spawn for that task, marked `evidenceRepair`, runs the pinned checks again and names each of these files in its claim: in `artifacts`, or in `changedFiles` when it is gone. A claim that leaves one out ends `partial`. That run may write these files again, and leaves all other product inputs and the plan as they are. It counts as an attempt, and dispatches no planners or reviewers. A second evidence repair is rejected until a claim of the task has been accepted again. Compare a file with the work that it belongs to before you claim it.

Keep mutable task boards, phase logs, receipts, and repair notes under `.agents/state/`, `.agents/results/`, or `.serena/memories/`, which are excluded from product hashes. They may be bound as separate artifacts only after their final update; a later metadata edit invalidates that binding without making it a product failure. Do not narrow product `inputs` to hide relevant source changes.
