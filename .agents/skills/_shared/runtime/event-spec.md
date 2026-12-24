# Recording a Decision

A workflow records its critical decisions as `decision.made` events, so they survive a change of vendor or session. `oma state emit` writes one, and `oma state verify` checks the ones that the workflow requires.

## Emitting Decisions

Call `oma state emit` **directly** at each required checkpoint — do not wrap it in a shell helper.

Do not depend on shell functions or helper state carrying across independent tool calls.

Name the session in both commands with `--session-id`. Without it they use the active session of the project: they fail when there is none, and with two chats it can be the other chat's.

| Workflow | Session |
|---|---|
| `/work`, `/ultrawork`, `/oma-mode` | `{sid}`: the session that the hook opened for this chat. It is the `sid` of the `[OMA STATE SNAPSHOT]` with the reason `workflow of this chat`; without such a snapshot, use `{sessionId}`. |
| Every other workflow | `{sessionId}`: the ID that the caller passed; otherwise generate one for this run, in `YYYYMMDD-HHmmss` format. |

Required decision example:

```bash
oma state emit "decision.made" '{"subject":"ultrawork.plan-approved","instanceId":"iteration-1:plan-v2","decision":"Use SQLite for the local append-only retry ledger.","rationale":"The approved scope requires cross-process serialization without a hosted service."}' --session-id {sid}
oma state verify --workflow ultrawork --checkpoint plan-approved --instance "iteration-1:plan-v2" --session-id {sid}
```

- `subject`: the fixed name that the workflow gives. Keep it unchanged.
- `instanceId`: what is decided. It changes when the reviewed item changes: iteration plus plan revision, a review round plus the reviewed revision, a finding ID plus patch or revalidation revision, or a target path plus patch revision. A single ID for the whole session would let an old decision satisfy later work. Use the same ID for emit and verify, never a literal angle-bracket placeholder. A decision without it is kept but satisfies no checkpoint.
- `decision`, `rationale`: the actual choice and its cause. Blank values are rejected. Never write a password or a token.
- `alternatives`, `evidence`: optional.

Verification matches both `subject` and `instanceId`, so a decision for an earlier iteration, patch or finding does not satisfy the current checkpoint. Read a session with `oma state get <sid>` or `oma state list`.

## Route Selection Decisions

When a skill chooses among alternative routes at runtime (an upstream supplier, vendor, engine, backend, or mode), record the choice and its reason as an optional `decision.made` with `--category routing`. Follow `route-selection.md` in this directory. These records are not verifier checkpoints.
