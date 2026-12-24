---
name: plan
description: PM planning workflow that gathers requirements, decomposes them into prioritized tasks, defines API contracts, and produces both a machine-readable plan and a human-readable tracker in docs/plans/
disable-model-invocation: true
---

# /plan

Turn a request into tasks that `/work` can execute. This session does it alone and starts no agents.

Read `.agents/skills/oma-pm/SKILL.md` and its `resources/execution-protocol.md` first. They say how to find the requirements, divide the work and check the plan. This page says how much plan a request needs, where it goes and what to record. `.agents/skills/_shared/core/execution-policy.md` says what needs an authorization.

`{sessionId}` is the ID that the caller passed; otherwise make one in the form `YYYYMMDD-HHmmss`.

## 1. Requirements

Take them from the request and the project. Ask only for what would change the plan: who uses it, what has to be in it and what would only be nice, what it must fit to, and where it runs.

## 2. What is there

Look at the structure of the project, at code that can be used again and at what has to be built. Read earlier plans in `docs/plans/work/` (`Status: Active` is still open) and decisions in `docs/decisions/`, and keep to the decisions that still hold. Older projects have some in `docs/plans/designs/` or `docs/design-docs/`: read them there, but write new ones only to `docs/decisions/`.

## 3. How much plan

Judge the size of the work as the skill says, then say which row applies:

| The work | Make |
|---|---|
| Simple, and only a plan was asked for | No file. Name the direct way and the skill that fits. When the work itself is authorized, go on with that skill |
| Simple, and the caller needs a plan, as `/work` does | The JSON plan |
| Medium | The JSON plan and a short tracker |
| Complex | The JSON plan and the tracker with every part that applies |

## 4. Contracts

Only when a boundary changes: between frontend and backend, or between two services. Keep to the contract of the project when it settles the boundary. Otherwise write one from `.agents/skills/_shared/core/api-contracts/template.md` to `.agents/results/api-contracts/{contract-name}.md`, with method, path, request, response, authentication and errors of each endpoint. The tracker names the file.

Record what was chosen. The authorization for the work covers it, but do not call a contract approved while the user still has choices open in it.

```bash
oma state emit "decision.made" '{"subject":"plan.api-contract","instanceId":"<plan and contract revision>","decision":"<chosen endpoint/schema/auth/error behavior and contract path>","rationale":"<caller requirements, tradeoffs, and actual decision authority>","evidence":["<contract and requirement artifact paths>"]}' --session-id {sessionId}
oma state verify --workflow plan --checkpoint api-contract --instance "<plan and contract revision>" --session-id {sessionId}
```

More about these commands: `.agents/skills/_shared/runtime/event-spec.md`.

## 5. Tasks

Divide the work as the skill says. Prefer one task that removes a cause to several that patch its symptoms. When a workaround is wanted, write the reason into the Decision Log.

Show the user the tasks with agent, tier and dependencies, and what has to be true at the end. Then go on. Ask only for a decision that is missing or for rights that the request does not give.

## 6. Save

**The JSON plan** is `.agents/results/plan-{sessionId}.json`, in the form of `.agents/skills/oma-pm/resources/task-template.json`:

- `required_checks` has no build unless the user asked for one.
- No task plans, reviews the plan or repairs evidence.
- `lineage_id` names the goal and stays the same when a later session goes on with it. Tasks that are alternatives for the same work share a `goal_id`. `max_attempts` replaces the usual number of attempts.
- The first start of a task freezes the plan. After that, progress goes into the tracker, and another contract, task or limit needs a new session with a new `lineage_id` (`.agents/skills/_shared/runtime/result-contract.md`, "Plan lineage and evidence failures").

**The tracker**, for medium and complex work, is `docs/plans/work/{NNN}-{name}.md`. Its form and number are in `.agents/skills/oma-pm/resources/tracker-template.md`.

`docs/plans/` is local and stays out of Git, so a fresh clone does not have it. A committed document may name a file from it only after you have put that file under version control with `git add -f`. A contract that has to last goes to `docs/plans/contracts/{contract-name}.md` first, and the run's copy names the new place.

The plan is now ready for `/work`, which updates the tracker when it is done.
