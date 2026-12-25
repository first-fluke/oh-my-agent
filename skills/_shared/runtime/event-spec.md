# Recording a Decision

A workflow records its critical decisions as `decision.made` events, so they survive a change of vendor or session. `oma state emit` writes one and refuses one that is not usable, so no second command has to check it.

## Emitting Decisions

Call `oma state emit` **directly** at each required checkpoint — do not wrap it in a shell helper.

Do not depend on shell functions or helper state carrying across independent tool calls.

Name the session with `--session-id`. Without it the command uses the active session of the project: it fails when there is none, and with two chats it can be the other chat's.

| Workflow | `{sessionId}` |
|---|---|
| `/work`, `/ultrawork`, `/oma-mode` | The id of the run, which is the `sid` of the hook for a new run (`memory-protocol.md`, "The id of a run"). |
| Every other workflow | The id that the caller passed; otherwise one for this run, in `YYYYMMDD-HHmmss` format. |

Required decision example:

```bash
oma state emit "decision.made" '{"subject":"ultrawork.plan-approved","instanceId":"iteration-1:plan-v2","decision":"Use SQLite for the local append-only retry ledger.","rationale":"The approved scope requires cross-process serialization without a hosted service."}' --session-id {sessionId}
```

- `subject`: the fixed name that the workflow gives. Keep it unchanged.
- `instanceId`: what is decided. It changes when the reviewed item changes: iteration plus plan revision, a review round plus the reviewed revision, a finding ID plus patch or revalidation revision, or a target path plus patch revision. A single ID for the whole session would let an old decision satisfy later work. Never leave a literal angle-bracket placeholder. A decision that a workflow asks for is refused without it.
- `decision`, `rationale`: the actual choice and its cause. Blank values are rejected. Never write a password or a token.
- `alternatives`, `evidence`: optional.

At the end of `/work`, `/ultrawork` and `/oma-mode` the Stop hook asks once for the decisions that are missing. Inside Orca and on a host without hooks it does not; there `oma state verify --workflow <name> --session-id {sessionId}` names them. Read a session with `oma state get <sid>` or `oma state list`.

## Route Selection Decisions

When a skill chooses among alternative routes at runtime (an upstream supplier, vendor, engine, backend, or mode), record the choice and its reason as an optional `decision.made` with `--category routing`. Follow `route-selection.md` in this directory. These records are not verifier checkpoints.
