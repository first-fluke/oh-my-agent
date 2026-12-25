# Experiments and Lessons

Read this to compare another way with a baseline, when the same failure comes back, to keep or look up a lesson, or for a retrospective. Routine work, an ordinary failed check and an expected failing test need none of it.

## Try another way

Start when the user asks for alternatives, or when the same issue persists after recovery and another mechanism is worth testing. Not for an obvious fix or a noisy metric.

1. Before you change code, state the causal hypothesis, the smallest experiment that tells it apart from the others, what you measure (unit, direction, scope), the baseline revision, when it counts as better, who owns which files, the required checks and where the evidence goes. Include the tests and related files that the mechanism touches.
2. Stay inside the task's attempt and cost budget. Each hypothesis uses an attempt and exploring gives none back. Reserve every attempt of a comparison round before it starts; a workflow that needs two candidates does not start with less than two attempts left. Try only as many as the doubt justifies.
3. Keep the ways apart: agents that are authorized to run in parallel get separate workspaces and put the plan task ID and their own run ID in each result; one after another, keep the baseline and apply only the experiment's own diff. No blanket stash, reset, checkout or cleanup where other work lies.
4. Measure both with the same command, data, environment and method. Reuse evidence that is still current; otherwise keep the exit status, the structured output and the artifact path with its revision. Do not read totals from cut console text, mark what is missing and why, and keep estimates out of the comparison. One timing sample proves no regression. After a change, measure again only what it touched.
5. Tests, authorization, security and acceptance criteria stand on their own: a candidate that fails one loses, whatever the other numbers say. OMA computes no score, and no grade rolls anything back; record a project's own scoring command with its formula and inputs, and let it waive no check.
6. Keep, repair, drop or call it inconclusive, and say why; missing or noisy data is not a loss. Record a tradeoff that you accept. Check the chosen change again after it is integrated. When you drop one, read the diff and remove only what it owns: the user's edits, others' work and the failure evidence stay. If none solves it, report what is left and go on only inside budget and scope.

Write one line per way to `experiment-ledger-{sessionId}.md` (`../runtime/memory-protocol.md`): run, hypothesis, baseline and candidate evidence, required checks, decision and reason, changed paths. The coordinator writes it from the agents' results; an artifact that already holds this is enough. The ledger grants no retries, spending, commits or removal of workspaces. `/work` and `/ultrawork` keep their own limits and reviews; this document starts no workflow or agent.

## Keep a lesson

Write one when a failure came back or cost a lot, or for a requested retrospective, and only when cause and prevention are understood; a lower score alone is no lesson, and an unknown cause is called unknown. Put it in `lessons-{sessionId}.md`, or link the artifact that has it: run and evidence paths, what happened and its impact (facts apart from suspicion), version and configuration, the fix and its checks, the prevention and when it applies. When the user says not to repeat a mistake, apply that at once and record it afterwards.

Before you apply a lesson, check that it fits the installed version and configuration. Confirm a defect on the failing path before you prescribe a fix, review a generated migration against the intended change, and compare both sides of an integration (field names, types, authentication, timestamps, errors). A disagreement is not proof of an error.

A recurring cause may change a skill, checklist or rule only in a task that maintains them, after you compare the rule on cases that worked and that failed; elsewhere leave a proposal. No numeric threshold creates a lesson. Keep past lessons and logs unless the retention policy or the user says otherwise.

## Retrospective

For a retrospective, a substantive correction or a review finding worth keeping, record run, evidence path, impact, cause and action in the result or progress artifact, or in `session-metrics-{sessionId}.md`. Give no points: a question is no failure, a changed scope no agent error, and a disputed finding stays open until code or tests settle it. Judge severity by impact, keep real catches, false alarms and misses apart, claim no accuracy rate without a labeled set and rank no agents by average score. No counter stops a session, starts an agent or calls for a root-cause report.

Prefer observed outcomes, check results, retries, time and recorded usage, and say where a number comes from; progress updates count no turns and checkpoints no resets. `oma stats` shows recorded usage and estimated cost, not a bill. `oma retro` turns gate failures, blockers and missing decisions into suggestions that still need a cause. Compare models or prompts as `resources/prompt-evaluation.md` of the `oma-skill-creation` skill says.
