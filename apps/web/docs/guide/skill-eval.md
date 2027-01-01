---
title: "Skill Utility Eval"
sidebar_label: Skill Evaluation
description: How to write eval task fixtures for oma skill eval, the .agents/eval/ directory convention, checker types, the mock/live execution modes, and fixes for common errors.
---

# Skill Utility Eval

`oma skill eval` compares task outcomes with and without one skill. `oma skill audit` checks whether two skill descriptions are redundant.

The design follows a finding of SkillLens (arXiv:2605.23899): skill utility is independent of description distinctiveness. A distinct skill can still be useless, and an overlapping skill can still be helpful.

---

## How it works

For each task fixture, the command runs two arms:

1. **Baseline arm** — the task prompt is dispatched to an agent with the skill withheld.
2. **Treatment arm** — `SKILL.md` is prepended to the prompt, then the same task is dispatched. The files of the skill lie in a folder that the prompt names.

Both arms can open the files of their own folder. [`--against`](#compare-two-texts) adds a third arm with another text of the skill.

Each arm is scored (0 = fail, 1 = pass) by the task's checker. The primary metric is:

```text
utilityLift = weighted_mean(treatment scores) − weighted_mean(baseline scores)
```

A skill passes when `utilityLift ≥ 5%`, every arm ran at least twice (`--trials`), and the 95% interval of the lift stays above zero. A lift that misses one of these gets a warning, and no lift is a failure. At least 5 scoreable tasks are required for a verdict.

---

## Quick start {#a-minimal-working-fixture-set}

Five fixtures are required for a verdict (`MIN_TASKS = 5`). The example below is a minimal fixture set for an imaginary `oma-scholar` skill. Four use the default judge; `structured-output` uses a deterministic `assert` checker.

```yaml
# .agents/eval/oma-scholar/claims-only.yaml
id: claims-only
skill: oma-scholar
domain: research
prompt: "Fetch claims-only for knows:generated/reconvla/1.0.0"
rubric: "Does the answer fetch ONLY the claims via the section=statements partial fetch?"
weight: 1
```

```yaml
# .agents/eval/oma-scholar/entity-lookup.yaml
id: entity-lookup
skill: oma-scholar
domain: research
prompt: "Look up the entity knows:concept/attention-mechanism"
rubric: "Does the answer return the entity name, description, and at least one related concept?"
weight: 1
```

```yaml
# .agents/eval/oma-scholar/partial-fetch.yaml
id: partial-fetch
skill: oma-scholar
domain: research
prompt: "Fetch only the methods section of knows:generated/reconvla/1.0.0"
rubric: "Does the answer request only the methods section instead of the full paper?"
weight: 1
```

```yaml
# .agents/eval/oma-scholar/structured-output.yaml
id: structured-output
skill: oma-scholar
domain: research
prompt: "List the claims of knows:generated/reconvla/1.0.0 as JSON objects with id and statement fields"
checker:
  type: assert
  expect_contains:
    - "statement"
weight: 1
```

```yaml
# .agents/eval/oma-scholar/edge-empty-response.yaml
id: edge-empty-response
skill: oma-scholar
domain: research
prompt: "Fetch the claims of knows:generated/does-not-exist/0.0.0"
rubric: "Does the answer report that no record exists instead of inventing claims?"
weight: 1
```

Then run:

```bash
# Seed rollouts (local only — re-run after any SKILL.md edit)
oma skill eval --skill oma-scholar --live --record --yes

# Offline replay
oma skill eval --skill oma-scholar --json
```

The live run prints a preview before dispatching. With these five fixtures it shows two arms per task plus two judge calls per judge task (the vendor depends on your configuration):

```text
Skill eval live run preview:
  skill: oma-scholar
  tasks: 5  trials: 1  spawns: 10 arm + 8 judge = 18 dispatches
  vendor/model: claude / claude-sonnet-5-6
  read-only: enforced (all spawns use readOnly: true)
  record: rollouts will be written to <project>/.agents/eval/oma-scholar/_rollouts/
```

One run per task is at most a `[WARN]`. Add `--trials 3` for a verdict that can pass.

Next, read the result as described in [Reading the report](#reading-the-report).

---

## The `.agents/eval/<skill>/` convention

Place task fixtures under `.agents/eval/<skill>/`. This path is inside `.agents/` but outside the skill directory itself, so it survives `oma update` without overwriting user-authored evals.

```text
.agents/eval/
└── oma-scholar/
    ├── claims-only.yaml        ← task fixture
    ├── entity-lookup.yaml
    ├── partial-fetch.yaml
    ├── structured-output.yaml
    ├── edge-empty-response.yaml
    └── _rollouts/
        └── a3f1b2c4d5e6f7a8.json   ← recorded arm outputs + judge verdicts
```

Files that start with `_` are skipped when loading task fixtures. The `_rollouts/` subdirectory holds recorded outputs from previous `--live --record` runs.

---

## Task fixture schema

Each fixture is a YAML file with the following fields:

```yaml
id: claims-only
skill: oma-scholar
domain: research
prompt: "Fetch claims-only for knows:generated/reconvla/1.0.0"
checker:
  type: judge
  rubric: "Does the answer fetch ONLY the claims via the section=statements partial fetch?"
weight: 1
```

| Field | Required | Description |
|:------|:---------|:-----------|
| `id` | Yes | Unique identifier for this task (used in rollout filenames and reports) |
| `skill` | Yes | Skill being evaluated (matches the parent directory name) |
| `domain` | Yes | Domain label used for grouping and selecting negative-transfer neighbor tasks |
| `prompt` | Yes | The task prompt dispatched to both arms |
| `project` | No | Folder with a small project that both arms change (see [command](#command)) |
| `replace_in_skill` | No | Words of the skill, each with a made-up one that takes its place during the run. For names that models know by heart from a public repository: only an agent that has read the skill can give the made-up name. |
| `checker` | No | How to score arm output. Defaults to `{ type: judge }` when omitted. |
| `weight` | Yes | Relative weight for the weighted mean score (use `1` unless tasks have different importance) |

### Checker types

#### judge (default)

An LLM [judge](../getting-started/glossary.md#judge) evaluates the arm output against a rubric and returns PASS or FAIL. This is the default when `checker` is omitted or when `checker.type` is absent.

```yaml
checker:
  type: judge
  rubric: "Does the answer correctly cite the source and avoid hallucination?"
```

The `rubric` field is optional; if omitted the default rubric is used: "Does the answer correctly and completely satisfy the task prompt?"

You can also write the rubric at the top level for brevity:

```yaml
id: minimal-fixture
skill: oma-scholar
domain: research
prompt: "What are the main claims in paper X?"
rubric: "Does the answer enumerate the main claims without adding fabricated ones?"
weight: 1
```

**Important:** In `--mock` mode, judge tasks require a previously recorded verdict in `_rollouts/`. If no recorded verdict exists for a task, that task is excluded from the report with a warning. Run `--live --record` to populate the rollouts first.

The same holds for any checker type when an arm is missing entirely: the task is excluded rather than scored 0. Absent data is not a failed answer — scoring it would make both arms 0, and a zero lift reads as `decision: "fail"`. Exclusions that drop the scored count below `MIN_TASKS` surface as `coverage: "insufficient"`.

#### assert (opt-in)

Deterministic substring check. Use for contract / format / tool-call verification where the expected output is exact.

```yaml
checker:
  type: assert
  expect_contains:
    - "section=statements"
    - "partial_fetch=true"
```

Passes when every string in `expect_contains` is present in the arm output.

#### regex (opt-in)

Deterministic regex match. Use when a pattern rather than an exact string is needed.

```yaml
checker:
  type: regex
  pattern: "section=\\w+"
```

Patterns longer than 200 characters are scored 0 (ReDoS stop-gap). Output is truncated to 10,000 characters before matching.

#### command (tasks with a project) {#command}

Scores work instead of an answer. The agent changes a copy of a small project, then a command checks the result. Exit code 0 passes.

```yaml
# .agents/eval/oma-scholar/export-claims.yaml
id: export-claims
skill: oma-scholar
domain: research
project: projects/export-claims
prompt: "The export drops claims without evidence. Fix it."
checker:
  type: command
  run: node --test hidden/
weight: 1
```

```text
.agents/eval/oma-scholar/projects/export-claims/
├── repo/       ← copied for every run and committed once
├── hidden/     ← added to the copy for the check, after the agent has finished
└── setup.sh    ← optional, runs in the copy before the agent starts
```

The agent may edit files and run commands in its copy. Claude runs the commands in its [sandbox](https://code.claude.com/docs/en/sandboxing) (macOS, Linux, and WSL2), Codex in `workspace-write`. Other CLIs cannot run these tasks. The check runs afterwards on your computer without a sandbox, so it executes code that the agent wrote. It finds the agent's answer in `hidden/answer.md`.

A `judge` checker works with a project too. The judge then also sees the changes.

---

## Execution modes

### --mock (default)

Replays recorded rollouts from `_rollouts/`. Fully deterministic and offline — no LLM is called.

- For `assert`/`regex` checkers: scores are computed from the recorded output strings.
- For `judge` checkers: replays the `score` field recorded by `--live --record`.

If a judge task has no recorded score in `_rollouts/`, it is excluded from the report (with a console warning). This keeps mock mode strictly offline.

Recordings are also checked for staleness before use. Changed skill files, prompts, task/checker contracts, effective judge rubrics, and evaluator protocol revisions invalidate the affected entries. Missing provenance is also discarded with a warning naming the file and count. When that leaves fewer than `MIN_TASKS` scoreable tasks the run reports `coverage: "insufficient"` instead of a verdict.

Safe for CI.

```bash
oma skill eval --skill oma-scholar
```

### --live

Dispatches each arm read-only to the CLI of the `eval` agent role (see [Choose the evaluation model](#choose-the-evaluation-model)). In a [project](#command), an arm may also change files. Each task arm runs in its own temporary workspace, so files produced by one arm do not affect another. Process failures, API error envelopes, and judge failures exclude that trial of the task from scoring and recording, for every arm; partial output is diagnostic data.

Before dispatching, the command prints a cost preview listing the number of tasks, arm dispatches, judge dispatches, and the resolved vendor and model. Confirm with `y` or skip with `--yes`.

The other controls are useful in CI and coverage investigations:

| Option | Effect |
| --- | --- |
| `--against <path>` | Also run another text of the skill and compare it with the installed one (see [Compare two texts](#compare-two-texts)). |
| `--task-dir <path>` | Evaluate fixtures from a directory other than `.agents/eval/<skill>`. |
| `--max-tasks <n>` | Cap the number of fixtures for a bounded live run. |
| `--trials <n>` | Repeat every arm `n` times (1-10). The arm started first alternates between trials, per-task scores are averaged, and the report gains within-task variance. Neighbor tasks from `--neg-transfer` run once. A `pass` needs at least 2. |
| `--neg-transfer` | Measure the candidate skill on same-domain tasks belonging to other skills; off by default. |
| `--routing` | Measure activation: for each task, ask which installed skill would be loaded given every skill's `description`. Live measures (one extra dispatch per task); mock replays a routing recording made under the same catalog. |
| `--require-coverage` | Exit non-zero when fewer than five scoreable paired tasks remain, or a requested negative-transfer check is incomplete. |

```bash
# Preview and confirm
oma skill eval --skill oma-scholar --live

# Skip confirmation
oma skill eval --skill oma-scholar --live --yes
```

#### Choose the evaluation model

Task arms, judges, and routing probes resolve the `eval` agent role. Pin it in `.agents/oma-config.yaml`:

```yaml
agents:
  eval:
    model: anthropic/claude-sonnet-5-6   # task arms, judges, routing probes
```

Without `agents.eval`, the `eval` role follows the active `model_preset`, or `agents.default.cli` under `model_preset: auto`. Only the protected Claude profile provides `isolation: enforced` (see [Skill isolation](#skill-isolation-keeping-the-baseline-honest)).

#### Compare two texts {#compare-two-texts}

`--against <path>` runs every task a third time with another text of the skill: a file in place of `SKILL.md`, or a folder with its own `SKILL.md` and files. It needs `--live` and `--skill`. The report then shows what each text reached and what it cost:

```text
  text     passed  tokens  cost/run  time/run
  none      10/21       0   $0.0551      31 s
  draft     15/21     512   $0.0557      30 s
  current   16/21   2,104   $0.0609      34 s
  draft - current: -4.8%  95% CI: [-16.4%, 6.9%]  text 75.7% shorter  (drafts/oma-scholar/SKILL.md)
```

Tasks from several domains get one column per domain. The report does not choose a text: an interval that contains zero means that these tasks show no difference. `No room left` means that every task passes with the skill. A better text cannot show there, so add harder tasks.

#### Measure a workflow {#measure-a-workflow}

`--skill` also takes the name of a workflow, such as `review`. Its tasks lie in `.agents/eval/<workflow>/`. The treatment arm gets the text of the workflow and a copy of all installed skills, workflows, and roles. The baseline arm is a single agent without them.

In a [project](#command), the workflow can also start the roles from `.agents/agents/`, all on the model that you measure. This needs a Claude model, and `oma` on your `PATH`.

`--against` takes a file here, not a folder. `--routing` does not apply, because a workflow is started by its name.

#### Negative-transfer measurement

With `--neg-transfer`, each selected neighbor task runs twice: a fresh baseline without the candidate, then a treatment with the exact candidate body injected. Neighbors are the tasks of other skills in the same `domain`, without those that need a `project` or `replace_in_skill`. When no other skill shares the domain, a bounded cross-domain sample (up to six tasks, spread across the other skills) is used instead and `negativeTransferCoverage.scope` reports `cross-domain`; interference by an injected body is not confined to its own domain, and a unique domain must not make the check impossible. Both arms use the same evaluator and separate workspaces. The delta is treatment score minus baseline score; a negative value means the candidate harmed that neighbor task. The live preview includes these extra arm and judge dispatches. `--max-tasks` also caps the neighbor sample, with a warning when tasks are omitted.

Use `--live --neg-transfer --record` to save candidate-specific comparisons under `.agents/eval/<candidate>/_negative-transfer/<neighbor>/<body-hash>/_rollouts/`. Mock replay requires matching candidate identity, body hash, full task/checker hash, and a shared comparison ID for both arms. A neighbor's ordinary evaluation recordings cannot substitute for this measurement.

Each `negativeTransfer` entry carries `trials` (paired comparisons behind `delta`). `oma skill eval --neg-transfer` reports the single comparison. The report includes `negativeTransferCoverage` with `status`, `expected`, and `scored`. Status is `not-requested` when the flag is absent, `measured` when every selected neighbor has a valid paired result and the sample is nonempty, and `insufficient` for zero neighbors or any missing comparison. An empty `negativeTransfer` array therefore does not establish absence of regressions. JSON `ok` is false when requested negative-transfer coverage is insufficient.

#### Skill isolation (keeping the baseline honest)

`utilityLift` is only meaningful if the **baseline arm runs without the target skill**. The catch: a dispatched
agent auto-loads every skill installed in its runtime, so a naive baseline would still pick up the skill it is
supposed to be measured *without* — contaminating the comparison (baseline ≈ treatment, lift ≈ 0).

To prevent this, `--live` runs **both arms in separate temporary workspaces**. The protected Claude profile disables automatic skill/instruction discovery, and its file tools open nothing outside the folder of the run. The treatment receives the target **only** through the injected `SKILL.md` and the files copied beside it. Exploratory profiles use a filtered skills directory without the target, but that alone does not prove isolation.

A clean working directory hides project-local skill discovery, but runtime isolation also depends on the vendor profile. The report declares the verified level through `isolation`:

| Status | Meaning |
|---|---|
| `enforced` | Protected Claude with a valid target ID and no HOME copy. |
| `best-effort` | A runtime without a protected text profile, invalid target ID, or a Claude HOME copy; isolation is not verified. |
| `unavailable` | **hermes**, which reads its skills in HOME (`~/.hermes/skills/oma`); a clean cwd cannot hide them. A warning is printed and the result is flagged low-confidence. |
| n/a | mock mode — no live dispatch. |

Other runtime profiles remain available for exploratory evaluation. The eval vendor follows the `eval` agent role. Codex runs as `codex exec` in its read-only sandbox with your login, model, and provider. It still loads HOME instructions and skills, so its status is `best-effort`.

Judges run in fresh temporary directories with AgentMemory disabled. They use the same transport as the evaluation arms. The judge vendor configuration is fixed for the run.

### --live --record

Runs live arms and writes the captured outputs (including judge verdicts for judge-checker tasks) to `_rollouts/<hash>.json`. The filename is a deterministic SHA-256 hash of the task ID set — not date or random-based.

Use this to seed `--mock` runs on your own machine so repeat runs stay offline.

Each entry carries provenance so a later replay can tell whether it still applies:

| Field | Recorded on | Compared against |
|---|---|---|
| `skillBodyHash` | `treatment`, `draft` | SKILL.md and the files beside it |
| `promptHash` | both arms | the fixture's current `prompt` |
| `taskHash` | both arms | full task, effective checker/default judge rubric, and `SKILL_EVAL_PROTOCOL_REVISION` |
| `runner` | both arms | the CLI and model of the `eval` role; a difference is reported, but the entry stays valid |
| `trial` | both arms (`--trials` > 1) | pairs the baseline and treatment of one repetition; absent for a single trial |
| `judgeResponse` | judge tasks | the judge's unwrapped verdict text (bounded), kept so a stored `score` can be audited |

Arm outputs are recorded as the answer text. When a vendor CLI returns a JSON result envelope, the `result` field is stored and scored; envelope bookkeeping is never matched by `assert`/`regex` checkers or read by the judge parser.

The baseline arm withholds the skill, so editing SKILL.md alone does not invalidate its recording. Changes to the task or evaluator contract invalidate both arms. Live recording runs both arms again.

Recordings from before full task/evaluator provenance must be regenerated with `--live --record` (and `--neg-transfer` for neighbor comparisons); adding new hashes to old scores cannot verify them. Maintain `SKILL_EVAL_PROTOCOL_REVISION` by bumping it when scorer behavior, judge prompts/verdict parsing, or other implicit evaluator behavior changes.

:::caution `_rollouts/` is local-only — do not commit it
A recording replays only for the exact skill files it was made from. Edit a
skill and its treatment recordings are discarded on the next `--mock` run, so a
committed recording would go stale on the next SKILL.md change and emit warnings
for everyone who pulls. The directory is gitignored; record locally instead.
:::

```bash
oma skill eval --skill oma-scholar --live --record --yes
```

After a successful live run, the report includes baseline and treatment counts, `utilityLift`, `coverage: "ok"`, the isolation status, and a pass/warn/fail decision. A later mock run reuses only recordings whose task prompts and treatment skill files still match.

---

### Concurrency and dispatch timeouts

Live arms, neighbor arms, judge calls, and routing probes share one pool of `OMA_SKILL_EVAL_CONCURRENCY` subprocesses (default 4, at most 16). The two arms of a trial start right after each other in separate directories, with the arm started first alternating between trials, and results keep task order, so recordings and scores are the same as a serial run. Set the variable to 1 to serialize.


Each live arm and judge call is killed after `OMA_SKILL_EVAL_TIMEOUT_MS` (default 180000). A timed-out dispatch is retried once before the trial is excluded from the report, because one slow response is a transport failure rather than an answer; a second timeout excludes the trial. Raise the limit for fixtures that legitimately need long answers. A run in a project gets 900000, with a workflow 3600000, and no second try, because the first one has already changed the project.

## Routing: does the skill get selected?

Utility lift measures what the body does once it is loaded. Vendors decide whether to load a skill from its frontmatter `description`, so a better body that is never selected is not an improvement. `--routing` sends each task prompt, together with the name and description of every installed skill, to the same protected model and asks for the single skill it would load (or `NONE`). The target being chosen is an activation; another skill is a misroute; `NONE` is a miss.

```text
  routing: measured  activated 5/6 (83%)  misrouted 1 [oma-docs×1]  none 0  unparsed 0  catalog 33
```

The JSON report carries `routing` with `status`, counts, `activationRate`, `misroutedTo`, and `catalogSize`; each finding carries `routing: target | other | none | unparsed`. With `--record`, the choices are saved to `_rollouts/<hash>.routing.json` together with a hash of the catalog. A later `--mock --routing` replays them only while every description and task is unchanged; otherwise `status` is `stale` and nothing is counted.

This measures the description against the catalog through the protected transport. It does not exercise the vendor's own discovery mechanism, which the protected profile deliberately disables, and it does not measure whether the loaded skill's procedure is followed; that remains the utility measurement.

---

## Reading the report

**Text output:**

```text
Skill utility eval  (skill: oma-scholar)
  tasks: 7
  model: claude / claude-sonnet-5-6
  isolation: enforced [claude]

  baseline: 47.6%  treatment: 76.2%
  utilityLift: 28.6%  (stddev: 21.3%)
  repeatability: stable  trials: 3  lift 95% CI: [7.3%, 49.8%]  within-task stddev: 41.2%
  usage: arms 42 dispatches, 183708 in / 29610 out, $2.4360; judge 18 dispatches, $0.4194

  text     passed  tokens  cost/run  time/run
  none      10/21       0   $0.0551      31 s
  current   16/21   2,104   $0.0609      34 s

  [PASS]
  Skill shows positive utility lift ≥ 5%.

  Per-task findings:
    claims-only: baseline=0 treatment=0.667 lift=+0.667
    entity-lookup: baseline=1 treatment=1 lift=+0.000
    ...

  Thresholds: fail ≤ 0%, warn < 5%
```

**JSON output** (via `--json`):

```json
{
  "ok": true,
  "skill": "oma-scholar",
  "taskCount": 7,
  "coverage": "ok",
  "decision": "pass",
  "baselineScore": 0.4762,
  "treatmentScore": 0.7619,
  "utilityLift": 0.2857,
  "utilityStdDev": 0.213,
  "repeatability": {
    "trials": 3,
    "liftCi95": { "lower": 0.073, "upper": 0.4985 },
    "withinTaskStdDev": 0.4124,
    "status": "stable"
  },
  "findings": [
    { "taskId": "claims-only", "baseline": 0, "treatment": 0.6667, "lift": 0.6667, "trials": 3, "liftStdDev": 0.5774, "routing": "target" }
  ],
  "texts": [
    { "text": "none", "tokens": 0, "passed": 10, "runs": 21, "domains": { "research": { "passed": 10, "runs": 21 } }, "costUsd": 0.0551, "seconds": 31 },
    { "text": "current", "tokens": 2104, "passed": 16, "runs": 21, "domains": { "research": { "passed": 16, "runs": 21 } }, "costUsd": 0.0609, "seconds": 34 }
  ],
  "models": ["claude / claude-sonnet-5-6"],
  "usage": { "status": "actual", "dispatches": 42, "inputTokens": 183708, "outputTokens": 29610, "costUsd": 2.436, "judge": { "status": "actual", "dispatches": 18, "inputTokens": 36000, "outputTokens": 90, "costUsd": 0.4194 } },
  "routing": { "status": "measured", "measured": 7, "activated": 6, "misrouted": 1, "none": 0, "unparsed": 0, "activationRate": 0.8571, "misroutedTo": { "oma-search": 1 }, "catalogSize": 33 },
  "negativeTransfer": [],
  "negativeTransferCoverage": { "status": "not-requested", "expected": 0, "scored": 0 },
  "isolation": "enforced",
  "isolationVendor": "claude"
}
```

`texts` lists every text with its passes and runs (also per domain), its size in tokens (four bytes each), and the mean cost and time of a run. With `--against`, `draft` holds the weighted difference to the installed text with its 95% interval.

`models` names the CLI and model behind the scored arms: the model that the vendor reported, else the configured one.

`usage` sums what the vendor reported for the scored arms and, separately, for their judge calls: dispatch count, input and output tokens (including cache reads and writes), and cost in USD. `status` is `actual` when every dispatch reported usage, `partial` when some did not, and `unknown` when none did (a text-only transport such as Codex reports nothing). Recorded rollouts carry `usage` and `judgeUsage` per entry, so a mock replay reports the cost of the recording it reuses rather than zero.

`repeatability` separates task-level variation from rerun variation. `liftCi95` is a paired 95% t-interval over the per-task lifts, weighted like the lift itself (null below two scored tasks). With `--trials` of two or more, `withinTaskStdDev` is the mean per-task standard deviation of the per-trial lift, and `status` is `stable` only when the interval excludes zero on the lift's side; otherwise it is `unstable`. A single-trial run reports `single-trial`: it can show lift, but it cannot show that the lift repeats. Only a `stable` lift can `pass`; any other is at most a `warn`.

`ok` is `true` only when `coverage === "ok"`, `decision === "pass"`, and any requested negative-transfer check has sufficient coverage. The `isolation` field reports whether the
baseline arm was genuinely run without the target skill (see [Skill isolation](#skill-isolation-keeping-the-baseline-honest));
`isolation` is `"n/a"` in `--mock` mode.

---

## CI integration

```bash
# Fail the build if the skill regresses or has insufficient coverage
oma skill eval --skill oma-scholar --json --require-coverage
```

Exit codes:
- `0` — pass or warn
- `1` — fail, or insufficient task/negative-transfer coverage with `--require-coverage`

---

## Choosing live or mock

Use `--live` with judge checkers to measure actual utility on open-ended tasks. Use `--mock` to replay previously recorded judge verdicts offline or to run deterministic `assert`/`regex` contract checks.

Mock determinism is preserved by recording the judge's binary verdict (PASS/FAIL) into the rollout entry during `--live --record`, then replaying that recorded score in subsequent `--mock` runs — no re-calling the LLM.

**Data egress:** During `--live`, the judge dispatches candidate arm output to the configured vendor for grading. A one-time warning is printed at the start of each live run.

If a mock run reports insufficient coverage, inspect the warning for discarded or missing `_rollouts` entries, then run a live recording pass after fixing the fixture or skill.

---

## Shipping eval tasks with a skill

Skills can include an eval task set by placing fixtures at `.agents/eval/<skill>/`. These are user-authored files outside the skill directory, so they survive `oma update`. When creating a new skill with `oma-skill-creation`, add a matching `eval/` fixture set to give future authors a way to verify the skill's effect. See `.agents/skills/oma-skill-creation/SKILL.md` for the skill authoring workflow.

---

## Troubleshooting

These messages come from `oma skill eval`.

| Message or symptom | Cause | Fix |
|---|---|---|
| `[oma skill eval] skipped <file>: does not match TaskFixture schema` | A fixture lacks `id`, `skill`, `domain`, `prompt`, or a numeric `weight`. Or `checker.type` is not `judge`, `assert`, `regex`, or `command`, or its `expect_contains` or `pattern` is missing. | Add or correct the field, for example `weight: 1`. |
| `Task <id> replaces "<words>", which <skill> does not contain` | The skill no longer says these words. | Correct `replace_in_skill`. |
| `Task <id> changes a project. Set agents.eval to a Claude or Codex model; <vendor> is not kept in its folder.` | The `eval` role resolves to a CLI that does not keep an agent in its folder. | Set `agents.eval` to a Claude or Codex model. |
| `[oma skill eval] trial <n> of task <id> could not be measured: <reason>. Excluding it for every arm.` | A process, an API call, a judge, or a check failed. | Read the reason. The other trials of the task still count. |
| `[oma skill eval] discarded N stale rollout entries from _rollouts/<file>: <reason>. Re-run --live --record to refresh.` | The skill body, prompt, checker, or evaluator protocol changed since recording. | Run `--live --record` again. |
| `INSUFFICIENT COVERAGE — fewer than 5 tasks found.` | Fewer than five tasks were scored after skips and exclusions. | Fix the warnings printed above it, then record again. |
| `[oma skill eval] isolation: <status> for vendor <vendor> — baseline may be contaminated; result is low-confidence.` | The `eval` role resolves to a vendor without a protected profile. | Set `agents.eval` to a Claude model (see [Choose the evaluation model](#choose-the-evaluation-model)). |
| `[oma skill eval] dispatch timed out after <N>s.` | An arm or judge call exceeded `OMA_SKILL_EVAL_TIMEOUT_MS`. | Raise `OMA_SKILL_EVAL_TIMEOUT_MS` for fixtures that need long answers. |
| `[oma skill eval] recorded with <model>; the eval role now runs <model>.` | `agents.eval` or the preset changed after the recording. | Run `--live --record` again before you compare scores. |
| `Choose either --live or --mock` | Both flags were passed. | Pass one of them. |
