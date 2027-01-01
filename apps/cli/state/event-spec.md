# OMA L1 Event Spec

Developer reference for the event log. What agents read is
`.agents/skills/_shared/runtime/event-spec.md`: how to record and verify a decision.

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
- `handoff`: optional v1 sharing scope, frozen when the event is written.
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
    "handoff": {
      "type": "object",
      "additionalProperties": false,
      "required": ["version", "profile", "repo", "work", "branch", "writer"],
      "properties": {
        "version": { "const": 1 },
        "profile": { "type": "string", "pattern": "^(0|[1-9][0-9]{0,9})$" },
        "repo": { "$ref": "#/$defs/scopeKey" },
        "work": { "$ref": "#/$defs/scopeKey" },
        "branch": { "$ref": "#/$defs/scopeKey" },
        "writer": { "$ref": "#/$defs/scopeKey" }
      }
    },
    "payload": {
      "type": "object",
      "properties": {
        "instanceId": { "type": "string", "pattern": "\\S" }
      }
    }
  },
  "$defs": {
    "scopeKey": { "type": "string", "pattern": "^[a-f0-9]{32}$" },
    "text": { "type": "string", "pattern": "\\S" },
    "count": { "type": "integer", "minimum": 0, "maximum": 9007199254740991 }
  },
  "allOf": [
    {
      "if": { "properties": { "kind": { "const": "work.checkpoint" } } },
      "then": {
        "required": ["payload"],
        "properties": {
          "payload": {
            "required": ["fingerprint", "base", "verification", "next", "staged", "unstaged", "untracked"],
            "properties": {
              "closed": { "type": "boolean" },
              "fingerprint": { "$ref": "#/$defs/text" },
              "base": { "$ref": "#/$defs/text" },
              "verification": { "$ref": "#/$defs/text" },
              "next": { "$ref": "#/$defs/text" },
              "staged": { "$ref": "#/$defs/count" },
              "unstaged": { "$ref": "#/$defs/count" },
              "untracked": { "$ref": "#/$defs/count" }
            }
          }
        }
      }
    },
    {
      "if": { "properties": { "kind": { "const": "attempt.failed" } } },
      "then": {
        "required": ["payload"],
        "properties": {
          "payload": {
            "required": ["cause", "evidence", "resolution"],
            "properties": {
              "cause": { "$ref": "#/$defs/text" },
              "evidence": { "$ref": "#/$defs/text" },
              "resolution": { "$ref": "#/$defs/text" }
            }
          }
        }
      }
    },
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

## Cross-vendor handoff

Local project identity still owns storage, locks, active sessions and retries.
The profile's separate `handoff/v1/<repo>/<work>/` index contains session
references. Readers check the HOME session context and writer against L1.
`rebuildHandoffIndex()` can recreate references even after a worktree is
deleted. Old events without a scope remain local to their original project.

The repository key includes the profile UUID and a credential-free SSH or
HTTPS origin (host and full owner/repository path). The profile pins the
first Git common directory for each origin in `handoff/trust/<hash>.json`.
To trust another clone, add its absolute Git common directory to that JSON
array outside the checkout. Untrusted clones and local repositories use
their common directory. Outside Git the canonical project path applies.

Set `OMA_HANDOFF_WORK=issue:123` or `OMA_HANDOFF_WORK=pr:123` explicitly
to group related branches. Otherwise the exact branch identifies work.
Detached HEAD and ambiguous inputs stay isolated to one writer. The writer
identifies a worktree and OMA session. Exact matches rank first, then
the same explicit work on another branch, then decisions explicitly marked
with `payload.promoted: true` for the repository.

Only checkpoints, failed attempts, explicit decisions and blockers enter
the handoff view. A pending AgentMemory delivery contains allowlisted,
redacted fields and a digest of the source event. Recovery requires the
matching committed L1 event. A queued observation remains retryable until
the daemon confirms completion and durability. The existing
`oma memory retry drain` can resume interrupted background delivery.

At each chat boundary, recall reads local work heads without requiring a
prompt or active session. It checks the newest checkpoint per writer against
HEAD and excludes expired and future records. The default age limit is 30
days. `OMA_RECALL_MAX_AGE_DAYS` overrides it and zero disables expiration.
Optional AgentMemory search has a total budget of 200 ms and requests the
memory layer in the exact work and branch. `OMA_RECALL_MIN_SCORE` overrides
the automatic rank and keyword threshold.

The hook quotes untrusted evidence in a single card and keeps this chat's
workflow SID separate. It counts UTF-8 bytes as a conservative token bound
with a target of 500 and a ceiling of 800. After rendering, the project
index records the host, vendor session, work and compaction generation as
opaque keys and counters. Empty startup leaves the first prompt eligible.

The optional [private handoff gateway](../../../docs/memory-hub.md) adds a
separate user-approved binding for the exact work and branch. A detached
client replicates only bounded summaries of new committed events. Its cache
has no session IDs and never participates in workflow verification. The
local profile, event schema and semantic provider destination stay unchanged.

## Event Kinds

### `work.checkpoint`

Supported Stop hooks, gates and workflow termination coalesce changes per
writer. The checkpoint records the tree fingerprint, base commit, staged,
unstaged and untracked counts, verification and next step. Unverified or
unspecified values remain `unknown`. Diff bodies and transcripts are excluded.
An explicit `payload.closed: true` permanently closes that work across
writers even after the checkpoint expires. Ending a host session alone
keeps the work available to the next chat.
Outside workflows a dedicated session leaves the active index unchanged.

### `attempt.failed`

Capture records the failing gate's event ID as evidence, its cause
(`gate_failed`, `gate_timeout` or `code_changed_during_gate`) and resolution
(`unknown` until established). A changed tree cannot inherit a verification
result from an earlier fingerprint.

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
- `instanceId`: concrete finding, revision, or attempt identifier. Required when the event must satisfy a workflow checkpoint: `oma state emit` refuses such a decision without it.

> **Substitute real content.** Fill `decision` and `rationale` with the actual choice and cause. Preserve the fixed `subject`; use a concrete `instanceId`. Empty or whitespace-only decision fields are rejected. An optional decision without `instanceId` is retained but cannot satisfy a required checkpoint.

Use an instance that changes when the reviewed item changes: iteration plus plan revision, a review round plus the reviewed revision, a finding ID plus patch/revalidation revision, or a target path plus patch revision. A single session-wide constant allows old decisions to satisfy later work. Do not emit literal angle-bracket placeholders.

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

Records that a required `decision.made` event does not exist. `oma state verify` writes it, and so does the Stop hook when a persistent workflow ends without the decision although it has asked for it.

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
- `summary`: what ended the run, in the words of the agent.

Completion gates and explicit workflow completion end the session as `completed`. Exhausted budgets end it as `failed` with a reason. So does an end that the agent declares with `oma goal set --end`, with the reason `ended_partial` or `ended_failed`. A user message that stops a running workflow without calling it done, such as "stop" or "cancel", ends it as `failed` with the reason `stopped_by_user`. A failed retryable gate keeps the session active. Terminal events remove matching active-index entries. Persistent-mode termination also exports the coordination summary; other callers can use `oma state summary`. Unsupported terminal statuses are diagnosed and do not mark a session completed.

Core kinds above have stable contracts. Additional event kinds may be used by extensions; they do not satisfy core decision or terminal contracts.
