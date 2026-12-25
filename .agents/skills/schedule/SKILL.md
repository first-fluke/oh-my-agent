---
name: schedule
description: Register a scheduled agent job from a natural-language schedule request — parse the interval, resolve agent-id + prompt + workspace, call oma schedule create, then confirm with oma schedule list
disable-model-invocation: true
metadata:
  oma-kind: workflow
---

- Follow `.agents/skills/_shared/core/execution-policy.md` for authorization, clarification, verification, and completion. Execute required steps on the selected path in dependency order; apply documented branch and skip conditions.
- **This workflow is slash-invoked only** (`/schedule`). It is NOT triggered by broad keyword detection.

---

## Steps

1. Take the agent, the prompt and the time from the request. Ask only for what is missing. A phrase such as "twice a day" needs a cron expression that the user confirms.
2. Preview with `oma schedule create <agent-id> "<prompt>" --every "<phrase>" --dry-run`, or `--cron "<5-field expression>"`. Add only what the user asks for: `--vendor <vendor>`, `--workspace <path>` (default: current directory), `--once`, `--expires-after <duration>` such as `30d`, `--env <NAME,NAME>` (names, never values).
3. When the preview says that the interval was rounded, show it and ask. Register only after the user accepts, with `--accept-rounded`.
4. Run the same command without `--dry-run`, then show `oma schedule list`. The new job is `synced`; otherwise `oma schedule sync` repairs it, with `--prune` for `orphan-in-os` entries.
5. Report what `create` printed, and how to run the job once (`oma schedule run <id>`) or remove it (`oma schedule delete <id>`).
