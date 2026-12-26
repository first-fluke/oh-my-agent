# Completion and recovery protocol (OMA 27.6.1)

This page describes what happens to a task with a contract in `oh-my-agent@27.6.1`, the release that the [study](study/README.md) evaluated. The rules were read in the source at the tag `cli-v27.6.1` (commit `e1663f29c6744f7e57ae32e2834183162afcf753`): in `cli/state/agent-results.ts`, `agent-resume.ts`, `task-contract.ts` and `agent-decisions.ts`, in `cli/io/session-execution.ts`, and in the commands under `cli/commands/agent/`. The page is a description of the implementation. It is not a formal proof, and the protocol does not defend against an adversary. Later releases may differ. The last section says [what changed since 20.10.3](#what-changed-since-20103), the release that this page described before.

## Contract and claim schemas

The session plan contains `max_attempts` (positive integer, default 3), optional `lineage_id`, and tasks. Task IDs are unique; dependencies must exist and form an acyclic graph. Each contracted task has:

| Field | Validation |
|---|---|
| `id`, optional `goal_id` | Nonblank strings. Goal and lineage identify a shared retry budget. |
| `acceptance_criteria` | Nonempty array of unique `{id, description}` nonblank strings. |
| `required_checks` | Nonempty array of `{id, criteria, command, cwd}`. IDs and command/cwd pairs are unique. Every criterion is covered; referenced criteria exist. `command` is a nonempty argv array with a nonblank executable. `cwd` defaults to `.`. |
| `inputs` | Optional nonempty array of project-relative literal files/directories. Traversal, absolute paths, NUL and glob metacharacters are rejected. |
| `dependencies` | Unique task IDs, excluding self. Default empty. |
| `retry_policy` | `safe` or `manual`; default `manual`. |
| `required_decisions` | Optional array of `{subject, description}` with nonblank text and unique subjects. |

The claim is `{status, changedFiles, unresolved, artifacts, decisions?, verificationSkipped?}`. Status is `completed`, `partial`, `blocked` or `failed`. The three required collections are arrays of strings; artifact paths must resolve to regular files within the artifact root. `unresolved` is a list of reported remaining issues, not an executable predicate. Decisions contain nonblank `{subject, decision, rationale}` and optional string arrays `alternatives` and `evidence`. The CLI records each decision with the agent/task/run/session identity and requires matching subjects for declared decisions. It checks schema, identity and event hashes, not the semantic quality of a rationale.

## Plan pin and fingerprints

The complete parsed plan is pinned at execution start, including prompts and retry settings. Object keys are recursively sorted, array order retained, and `session_id`, `created` and `lineage_id` excluded from the identity payload. SHA-256 of the serialized payload is stored against both session and lineage; lineage identity is separately checked. Changing acceptance conditions requires an explicit new session and lineage. `verify` rejects a changed plan. A valid completed claim at `finish` becomes failed if the pinned contract no longer matches. Initial `resume` plan loading rejects a divergent/missing pinned plan with an error; it does not synthesize a ready/blocked task report. A change during an already active resume blocks remaining dispatches and invalidates retained successful results.

For explicit inputs, OMA normalizes each path relative to the root, replaces backslashes with slashes, deduplicates, and sorts. It walks directories recursively in sorted entry order. A SHA-256 stream includes path plus NUL, file mode plus NUL when present, content SHA-256 for regular files (or the literal `missing` marker), and a trailing NUL. Directories contribute their own name/mode and their children's records. File creation, deletion, content and mode changes are detected within this scope. Symlinks in the path or beneath a declared directory are rejected. A missing explicitly named path remains represented. Globs are not expanded because the schema forbids them. Two consequences matter in practice:

- **Contents are hashed byte for byte.** A change of line endings is a change.
- **`.gitignore` has no effect inside a declared directory.** If a check writes a cache there, for example `__pycache__/`, the check has changed its own inputs, and its receipt does not count.

Generated `.agents/state/` and `.agents/results/`, `.serena/memories/`, matching generated spawn files of OpenCode and Kilo (`.opencode/agents/oma-spawn-*.md`, `.kilo/agents/oma-spawn-*.md`) and `.git/` are excluded. Without explicit inputs, the fallback includes Git HEAD and sorted tracked/unignored untracked files, or a recursive non-Git walk excluding `.git` and `node_modules`. In this fallback a symlink counts by the path that it points to. Every contract of the study declares its inputs. Environment variables, executable versions, remote services and undeclared paths are not automatically hashed. Overlapping input paths are not collapsed beyond exact duplicates. These bytes and filesystem modes make the fingerprint a local consistency key, not a portable cross-platform build key.

Dependency invalidation is structural. A child's local fingerprint does not automatically include its parent's artifacts. The scheduler propagates non-reusable parent status along declared edges even when the child's own input fingerprint is unchanged.

## Current checks and completion precedence

`verify` runs each check without a shell, one after another, and hashes the inputs before and after it. The receipt goes into the run record under the lock of the runtime state, after the record has been read again. On Linux and macOS a check has a process group of its own. What a check prints goes to the same standard output as the JSON of `verify`, before it.

Let `F` be the input fingerprint captured at finish. Let `L` retain only the last receipt for each exact `(argv, resolved cwd)` pair. Current checks require all of:

1. A nonempty declared check set and an unchanged contract.
2. Every declared check has a recorded receipt matching its ID, argv and resolved cwd.
3. `L` is nonempty, and **every** retained receipt has `exitCode == 0` and `before == after == F`.

Both fingerprint endpoints are checked. A command that mutates declared inputs while returning zero cannot supply current evidence. A successful rerun supersedes only the same argv/cwd pair. The explicit `verify RUN_ID -- COMMAND ...` path can record additional checks; unsuperseded failures or stale receipts from those commands also fail condition 3. So an exploratory command that an agent sends through `verify` before its last edit makes the run fail, even if all declared checks pass afterwards. To clear such a command, or a mistyped one, rerun that same pair successfully without changing scoped inputs, or begin a new run and record the correct checks. A receipt cannot be appended to a finished run.

For a well-formed claim requesting `completed` with readable artifacts, apply these rules in order:

| Priority | Predicate | Status |
|---|---|---|
| 1 | Contract or required-decision declarations changed | `failed` |
| 2 | At least one receipt exists, but current-check predicate is false | `failed` |
| 3 | `unresolved` is nonempty | `partial` |
| 4 | Required current checks are absent | `partial` |
| 5 | Required decision evidence is missing/invalid | `partial` |
| 6 | All above checks pass | `completed` |

Thus zero receipts yields partial, but one recorded check with another required check missing yields failed. Stale or failed receipts yield failed even when another check is absent. An invalid/missing structured claim, invalid decision payload, or unreadable artifact is caught as partial with a diagnostic; this handler is separate from the table's well-formed-claim path. Three rules come last and override all of this:

- A nonzero/null runner exit changes the result to failed.
- An execution that was cancelled or reached its deadline gives failed, with `Execution cancelled` or `Execution timed_out` among the unresolved issues.
- A metadata-repair run that changes product inputs gives failed.

Explicit non-completed claim statuses are retained except for these error/exit rules. The optional skipped-verification explanation does not exempt a contracted task from executable checks.

`finish` prints the run record and exits with 0 only for `completed`. It refuses a run that `oma agent spawn` manages, because the spawning process finishes that one.

## Recovery, dependency propagation and active execution

`resultEvidenceValid` requires completed status, zero runner exit, no unresolved issues, unchanged inputs and contract/decision requirements, current checks, valid bound decision events and unchanged recorded artifact hashes.

Initial task classification follows this order:

1. A running attempt whose PID is alive, or whose PID is absent, remains `running`.
2. Valid completed evidence is `reused`.
3. A latest logical-goal run with current successful product checks, zero runner exit, unchanged inputs and only supported workflow-evidence diagnostics is `blocked` for evidence repair.
4. Other work is `ready` only with `retry_policy=safe`, a replayable prompt and agent, and remaining attempts. Otherwise it is `blocked`.

A task initially marked reused becomes ready (or blocked if retry requirements fail) when any dependency is not reused. A ready task with a blocked/running dependency becomes blocked. A ready parent and ready child can both appear in a dry-run plan. `resume --dry-run` prints this plan. It runs no check, starts no agent and writes nothing.

An active `resume` takes the ready tasks one after another. A child is dispatched only after each parent is reused or newly completed. For each task, OMA starts `oma agent spawn` with the task's agent, prompt, workspace, vendor and model, and passes on the read-only or edit-only mode of the earlier run. The task is `completed` only if this process exits with 0 and leaves a new run whose evidence is valid. Otherwise it is `failed`, and its children are blocked. The scheduler rechecks all reused/completed evidence at the end because a later task could have changed earlier inputs.

An artifact-only edit on otherwise current passing evidence is classified as workflow evidence failure, if the artifact is not a declared input too. If it is one, the edit also makes the checks outdated, and rule 4 applies. In the first case the automatic scheduler stops product replay. A manual new run can perform one metadata-repair attempt for that logical goal, preserving product inputs and the frozen plan, correcting claim/report bindings and reexecuting existing checks. It must stop on unresolved evidence rather than recursively replanning. This is not a generic automatic repair algorithm: it binds the claim to the file as it is now, and neither restores the earlier file nor judges the new one.

The active coordinator acquires a per-session JSON lease under `runtimeStateDir(root, 'agent-resume')` using the state-index lock. It records PID, host and a random ownership token. A live/unknown PID or foreign host prevents acquisition. A dead same-host PID can be replaced; release removes only the matching token. There is no time-based expiry. The default runtime state is in the OMA home profile's project scope; the plan and reported artifacts remain project files. `maxAttempts` is capped by the plan's limit and counts runs across the logical goal/lineage. `begin` refuses a run beyond that limit too.

## Session execution budget

The commands `begin`, `verify`, `finish`, `spawn` and an active `resume` of one session share a ledger, `<project>/.agents/state/executions/<session>.jsonl`. No fingerprint covers it. A session has no time limit unless someone sets one:

- `begin`, `verify`, `spawn` and `resume` accept `--timeout-seconds` or `--deadline`, and `session.execution` in OMA's configuration can set either.
- The earliest deadline holds. A later command cannot extend it, and the processes that OMA starts for the session inherit it.
- When the deadline passes, or a signal such as Ctrl+C arrives, OMA stops the process that it is running and writes the stop into the ledger. After that it refuses every command of this session that uses the ledger. A stopped session stays stopped, and work goes on in a new one.

## Host and trust boundaries

A runner begins a run, gives its ID and contract to the host, and calls finish with the host's structured claim. The host or developer invokes the verification command. The direct CLI can also be used without runtime hooks. A read-only or edit-only run returns a claim without receipts, and its `verificationSkipped` explanation does not take the place of the checks of a contract. A natural-language “done” message creates no receipt or verified completion. Work that does not go through these commands gets none of these guarantees, and the study does not show that agents always use them.

SHA-256 is cryptographic, but these local receipts and pins are unsigned and not protected from an actor able to rewrite code and evidence. They do not implement in-toto's signed supply-chain attestations or ExoFlow's exactly-once guarantee. Developers must choose adequate tests, declare the relevant inputs/dependencies and provide an appropriate execution trust boundary.

## What changed since 20.10.3

This page described `oh-my-agent@20.10.3` (commit `6df65bc42db756f2e7dd73c8f3d48fc474cb3ae7`) before. The earlier material in this folder still uses that release. [study/cli-drift.md](study/cli-drift.md) compares the two in detail.

- **The same in both:** the contract and claim schemas, the plan pin, the fingerprint of declared inputs, the rule for current checks, the six rows of the table, the validity of evidence, the order of the classification, the propagation along dependencies, the one attempt at evidence repair, and the lease. `task-contract.ts` and `agent-decisions.ts` are the same files byte for byte.
- **New rule:** a cancelled execution, or one that reached its deadline, gives `failed`.
- **New around the rules:** the session execution budget, the process group of a check, and edit-only runs. An active `resume` passes on the mode and the model of the earlier run.
- **One more excluded path:** the generated spawn files of Kilo.
