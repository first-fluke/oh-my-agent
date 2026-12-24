# OMA L1 Event Spec

This file defines the minimum durable event contract for cross-runtime workflow state.
Events are appended under the selected home profile:
`${OMA_STATE_HOME:-~/.oma}/u/{OMA_PROFILE:-0}/sessions/{sid}/events.jsonl`.
Use `oma state get <sid>` or `oma state list` for inspection rather than assuming
a project-local path. `.agents/state/sessions/` is the legacy migration source;
coordination memories and agent-run receipts retain their separate project paths.

## Common Fields

Every event MUST be a single JSON object on one JSONL line:

```json
{
  "eventId": "01HXZK...",
  "ts": "2026-05-25T00:00:00.000Z",
  "sid": "oma-...",
  "kind": "decision.made",
  "writerPid": 12345,
  "vendor": "codex",
  "vendorSid": "runtime-session-id",
  "parentEventId": "01HXZJ...",
  "causalityKey": "workflow-gate",
  "payload": {}
}
```

Required fields:

- `eventId`: unique sortable id generated before append.
- `ts`: ISO timestamp.
- `sid`: OMA session id.
- `kind`: event kind.
- `writerPid`: process id or runtime equivalent.

Optional fields:

- `vendor`: runtime/vendor name.
- `vendorSid`: runtime/vendor session id.
- `parentEventId`: prior event id for causal interpretation.
- `causalityKey`: stable grouping key for related events.
- `payload`: event-specific JSON object.

Readers MUST derive state by sorting valid events by `(ts, eventId)`. Raw file order is an implementation detail only.

## JSON Schema

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "https://oh-my-agent.dev/schemas/l1-event.schema.json",
  "title": "OMA L1 Event",
  "type": "object",
  "required": ["eventId", "ts", "sid", "kind", "writerPid"],
  "additionalProperties": false,
  "properties": {
    "eventId": { "type": "string", "minLength": 1 },
    "ts": { "type": "string", "format": "date-time" },
    "sid": { "type": "string", "minLength": 1 },
    "kind": { "type": "string", "minLength": 1 },
    "writerPid": { "type": "integer" },
    "vendor": { "type": "string" },
    "vendorSid": { "type": "string" },
    "parentEventId": { "type": "string" },
    "causalityKey": { "type": "string" },
    "payload": {
      "type": "object",
      "properties": {
        "instanceId": { "type": "string", "pattern": "\\S" }
      }
    }
  },
  "allOf": [
    {
      "if": { "properties": { "kind": { "const": "decision.made" } } },
      "then": {
        "required": ["payload"],
        "properties": {
          "payload": {
            "type": "object",
            "required": ["subject", "decision", "rationale"],
            "properties": {
              "subject": { "type": "string", "pattern": "\\S" },
              "decision": { "type": "string", "pattern": "\\S" },
              "rationale": { "type": "string", "pattern": "\\S" }
            }
          }
        }
      }
    },
    {
      "if": { "properties": { "kind": { "const": "session.ended" } } },
      "then": {
        "required": ["payload"],
        "properties": {
          "payload": {
            "type": "object",
            "required": ["status"],
            "properties": {
              "status": { "enum": ["completed", "failed"] }
            }
          }
        }
      }
    },
    {
      "if": { "properties": { "kind": { "const": "skill.routed" } } },
      "then": {
        "required": ["payload"],
        "properties": {
          "payload": {
            "type": "object",
            "required": ["skill", "source", "stage"],
            "properties": {
              "skill": { "type": "string", "pattern": "\\S" },
              "source": { "enum": ["user-explicit", "hook-trigger", "model-description"] },
              "stage": { "enum": ["suggested", "loaded"] }
            }
          }
        }
      }
    },
    {
      "if": { "properties": { "kind": { "const": "blocker.raised" } } },
      "then": {
        "required": ["payload"],
        "properties": {
          "payload": {
            "required": ["summary"],
            "properties": { "summary": { "type": "string", "pattern": "\\S" } }
          }
        }
      }
    }
  ]
}
```

## Event Kinds

### `boundary`

Durable vendor/session transition mapping.

Required payload fields:

- `reason`
- `toVendor`
- `toVendorSid`

Optional payload fields:

- `fromVendor`
- `fromVendorSid`
- `previousSid`

### `session.created`

Starts an OMA L1 workflow session.

Required payload fields:

- `workflow`
- `category`

Optional payload fields:

- `trigger`: why the workflow was routed — `{ "source": "keyword", "matchedKeyword": "..." }` or `{ "source": "user-explicit", ... }`. Never the prompt text.

A `skill-routing` session (category `routing`) is created on demand to hold routing records when no workflow session owns the work; see `skill.routed`. It is ended as `completed` (reason `routing session idle`) once it has had no non-boundary event for two hours and is either replaced in the `routing` slot or its vendor session's route memory expires (12 hours), so `oma state archive` can collect it.

### `workflow.phase`

Records a phase transition.

Required payload fields:

- `phase`

### `gate.passed`

Records a passed gate.

Required payload fields:

- `gate`

Optional payload fields:

- `by`
- `evidence`

### `gate.failed`

Records a failed gate.

Required payload fields:

- `gate`
- `reason`

### `blocker.raised`

Records a workflow blocker.

Required payload fields:

- `summary`

Optional payload fields:

- `severity`
- `remediation`

### `decision.made`

Records a critical decision that must survive vendor/session boundaries without AgentMemory.

Required payload fields:

- `subject`: stable verifier key, such as `ultrawork.plan-approved`.
- `decision`: concise decision summary.
- `rationale`: why this decision was made.

Optional payload fields:

- `alternatives`
- `evidence`
- `instanceId`: concrete finding, revision, or attempt identifier. Required when the event must satisfy a workflow checkpoint.

> **Substitute real content.** Fill `decision` and `rationale` with the actual choice and cause. Preserve the fixed `subject`; use the same concrete `instanceId` in the emitted payload and verifier. Empty or whitespace-only decision fields are rejected. An optional decision without `instanceId` is retained but cannot satisfy a required checkpoint.

Use an instance that changes when the reviewed item changes: iteration plus plan revision, a review round plus the reviewed revision, a finding ID plus patch/revalidation revision, or a target path plus patch revision. A single session-wide constant allows old decisions to satisfy later work. Keep IDs identical for emit and verify; do not emit literal angle-bracket placeholders.

### `skill.routed`

Records which OMA skill was routed and why. Written by hooks; agents do not emit it.

Required payload fields:

- `skill`: skill directory name under `.agents/skills/`.
- `source`: `user-explicit` (the user named `/<skill>` or `$<skill>`), `hook-trigger` (a `triggers.json` keyword matched), or `model-description` (the model loaded a skill the hook never suggested, routing from the skill description).
- `stage`: `suggested` (hook injected the suggestion) or `loaded` (the skill was actually loaded: a native skill tool, or a SKILL.md read through a file-read tool or a file-reading shell command).

Optional payload fields:

- `matchedTriggers`: matched trigger keywords (hook-trigger). The prompt text is never recorded.
- `score`
- `via`: tool that loaded the skill.

Loads are detected by a post-tool hook on each vendor's skill, file-read, and shell tools: Claude `Skill`/`Read`; Codex shell; Qwen `skill`/`read_file`/`run_shell_command`; Kimi `Skill`/`Read`/`Bash`; Copilot `skill`/`view`/`bash`; Cursor `Read`/`Shell`; Grok `read_file`/`hashline_read`/`run_terminal_command`; Antigravity `read_file`/`run_command`; Kiro `fs_read`/`read_file`/`execute_bash`/`disclose_context`; pi `read`/`bash`; Command Code `activate_skill`/`read_file`/`shell_command`; opencode and Kilo `skill`/`read`/`bash` (`shell`, `skill://<id>` on opencode 2.x). A skill injected without a tool call (a user-typed slash command on Cursor, Grok, Kimi, Antigravity, pi, or Command Code, or an Antigravity preloaded skill) has no load record; its `user-explicit` record comes from the prompt hook where the vendor has one.

Records go to the active main workflow session when it was created by the same vendor session or has non-boundary activity within two hours; otherwise to a per-vendor-session `skill-routing` session. Each skill is recorded once per stage per vendor session.

### `decision.missing`

Records deterministic verifier failure for a required `decision.made` event.

Required payload fields:

- `workflow`
- `checkpoint`
- `instanceId`
- `missing`
- `remediation`

### `session.ended`

Records terminal workflow state.

Required payload fields:

- `status`: `completed` or `failed`.

Optional payload fields:

- `reason`: completion cause or failure reason.

Completion gates and explicit workflow completion end the session as `completed`. Exhausted budgets end it as `failed` with a reason. A failed retryable gate keeps the session active. Terminal events remove matching active-index entries. Persistent-mode termination also exports the coordination summary; other callers can use `oma state summary`. Unsupported terminal statuses are diagnosed and do not mark a session completed.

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

Required verification matches both `subject` and `instanceId` and checks nonblank decision content, including historical records. A decision for an earlier iteration, patch, or finding cannot satisfy the current checkpoint. `oma doctor` reports malformed event envelopes and payloads without rewriting the authoritative log.

## Route Selection Decisions

When a skill chooses among alternative routes at runtime (an upstream supplier, vendor, engine, backend, or mode), record the choice and its reason as an optional `decision.made` with `--category routing`. Follow `route-selection.md` in this directory. These records are not verifier checkpoints.

Core kinds above have stable contracts. Additional event kinds may be used by extensions; they do not satisfy core decision or terminal contracts.
