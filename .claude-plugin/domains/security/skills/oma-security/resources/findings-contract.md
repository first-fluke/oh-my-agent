# Security evidence and result contract

Load when retaining, normalizing, deduplicating, or reporting scanner results. This is OMA's output format, not a scanner's.

## L1 decisions

In an active OMA L1 session, follow the shared event spec and emit actual decisions. They record existing authorization and evidence and ask for no new approval.
Before the first consequential paid or runtime action, or a change of engine, backend, scope, or budget, record the plan: target and run, engine and model, scope, permitted effects, numeric limits, estimated spend, and where the authorization came from. One record covers an unchanged plan; free scan work without such a choice needs none.

```bash
oma state emit "decision.made" '{"subject":"security.execution-scope","instanceId":"<run ID>:<plan revision>","decision":"<approved|limited|declined>: <engine/model, scope, effects, limits and estimate>","rationale":"<existing authorization source or actual limitation>","evidence":["<scope/calibration artifact>"]}' --session-id {sessionId}
oma state verify --workflow security --checkpoint execution-scope --instance "<run ID>:<plan revision>" --session-id {sessionId}
```

Record every reviewed finding before you filter or export, rejected claims and open leads included. A changed target or verdict is a new instance, so an earlier proof never covers it.

```bash
oma state emit "decision.made" '{"subject":"security.triage-outcome","instanceId":"<run ID>:<finding ID>@<target/verdict revision>:<review attempt>","findingId":"<finding ID>","decision":"<confirmed|needs_validation|rejected>: <actual claim and disposition>","rationale":"<independent evidence, counterevidence or exact missing fact>","evidence":["<current finding/evidence artifact>"]}' --session-id {sessionId}
oma state verify --workflow security --checkpoint triage-outcome --instance "<run ID>:<finding ID>@<target/verdict revision>:<review attempt>" --session-id {sessionId}
```

Emit no placeholders, no decision for a pass without candidates, and no invented checkpoint. The verifier sees only subject, instance, and non-empty text; checking the rest is yours.

## Files

One directory per run, `.agents/results/security/<run-id>/`; a file from another run does not count. Besides `report.md`:

| File | What it holds |
|---|---|
| `run.json` | `status`; targets (ID, type, reference, identity, scope, baseline); per engine and target its mode, version, backend, model, config and prompt digests, command, exit, `status`, raw artifacts, units planned, reviewed, unreviewed and excluded, and gaps; budget and spend; authorization source; artifacts (path, SHA-256, size, restricted) |
| `findings.json` | `findings`: ID, target, claim, file and line, CWE, `status`, `severity`, `validation`, `reproduction`, `proof_context`, rationale, discoverer, verifier, evidence, expected and observed result, runtime receipt, gaps, next check, and each engine's native ID, run revision, severity, confidence, and verdict. `pending_candidates`: claims not reviewed yet |
| `runtime.json` (web runtime only) | URL, task ID, manual or adapter, reviewed snapshot (repository, commit, dependency, tool and image digests, review artifacts), deployment, allowlist, accounts, effects, budget, model egress, `status`, stop reason, coverage, traffic, replays (finding, session, time, verifier, expected, observed, evidence, outcome) |
| `gate.json` (CI only) | the fields in `ci.md` |

- Source identity: the commit and a digest of the scoped files themselves, untracked ones included. `HEAD` is not the working tree.
- Package or MCP identity: a digest of input and configuration, plus server, tool, and image identity. Without a runtime version the claim covers only the observed session.
- Runtime identity: URL, environment, deployed revision or image, and session or task. Never equate a local commit with deployed code without evidence.
- Commands are argument arrays without secrets; credentials appear by name only. What is unknown is null and listed as a gap: never invent a task ID or a digest.

## States

Write `planned` entries before execution, update them from what happened, and keep the earlier ones when you resume or the target changes.

- `planned` and `running` are interim: never a finished scan or a passed gate. A planned entry authorizes nothing and is not a review.
- At handoff every engine and runtime entry is `completed`, `partial`, `failed`, or `skipped`. Required work that never ran is `skipped` with its blocker. Interrupted work is `partial` with its last native state in the raw evidence; a platform task that still runs keeps its own status, and the entry says that completion is unknown and links what was seen.
- `run.status` ends as `completed`, `partial`, or `failed`. A required entry that is skipped or partial, or a pending required review, rules out `completed`.
- An engine error, refusal, timeout, or budget stop is a failed or partial entry, never an empty successful scan.
- A running or completed runtime task has its task ID, reviewed snapshot, and every image digest used. Any other end has a stop reason, listed among the gaps too, and keeps the identities already seen.

## Finding records

`validation.md` decides `status` (`confirmed`, `needs_validation`, `rejected`), `severity`, and `reproduction`.

- `validation` is `supported`, `refuted`, or `inconclusive`; `reproduction` is `not_attempted`, `reproduced`, `not_reproduced`, or `blocked`; `proof_context` is `local_sandbox`, `authorized_runtime`, or null.
- `confirmed` has `validation: supported`, a severity (`info`, `low`, `medium`, `high`, `critical`), evidence, and the impact explained. Proof context and expected and observed result belong to a run; without one they are null, and a blocked run is a gap, not an observation. A runtime proof also names its `runtime.json`.
- `needs_validation` has no severity of its own: show the engine's, the missing fact, and the next check. `rejected` has `validation: refuted` and keeps the counterevidence.
- A native verdict or severity (Deepsec `true-positive`, Cisco confidence, an ARTEX label) confirms nothing.
- Keep with a local proof the command or fixture, sandbox controls, copied files, timestamps, exit, and observed result; with a runtime proof the deployment and session, scope, requests and responses, the independent replay, the boundary crossed, and the verifier.

## Before handoff

Check that the JSON parses and holds what the table says; do not write or install a validator. A well-formed file proves no authenticity, coverage, review, exploitability, or safety. Then check:

- one run ID in every file; target references resolve; IDs are unique
- completed engine entries name the version, backend, model, and digests where they apply
- evidence and raw references resolve to kept content with that hash and size; restricted originals and redacted copies are told apart
- artifact paths stay in the run directory or a recorded native workspace, with no `..` escape and no symlink
- reviewed and unreviewed units are separate parts of the planned ones, skips and exclusions stay visible, and a failed engine never becomes zero findings
- replay finding IDs and session match `runtime.json`; without a deployed revision the claim covers that session only, never the checked-out source
- a required runtime task had a bounded allowlist and budget and shows that it completed; model egress does not widen the attack scope
- when a required review cannot run, the candidate stays pending, the run is partial, and no gate passes

## Deduplication and report

- A candidate ID comes from target, location or interface, root cause, and the path to the boundary; keep every native ID mapped to it.
- Group only after comparing root causes: a shared title, CWE, nearby line, or severity is not enough. A group keeps every origin, verdict, raw artifact, suppression, and decision, contradictions included.
- Different source or deployment revisions are linked, not merged. When the target changes, keep the old proof and mark the new state unverified until the checks run again.
- Keep rejected leads. A suppression needs a reason and current evidence; never delete the raw finding.
- Report from the current records: confirmed findings with severity and "reproduced" or "not executed", `needs_validation` leads with the engine's severity, pending candidates, rejections where relevant, coverage, failures, and next checks.
- Raw traffic and logs stay in restricted local storage; share redacted copies. No credentials or private user data in records or reports.
