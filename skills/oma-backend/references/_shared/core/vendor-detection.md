# Vendor Detection Protocol

When executing a workflow, determine your runtime environment using this priority order.
Then resolve the target vendor for each agent from `.agents/oma-config.cue` or `.agents/oma-config.yaml`. Apply project-local configuration overlays. With `model_preset: free`, use `oma agent spawn` so the FreeLLMAPI route is applied. Otherwise explicit `agents:` model overrides take priority. With `model_preset: auto` (the default for new installs), unconfigured agents follow the current runtime's native agent definitions and model settings; do not substitute a fixed vendor preset or inject a model/effort override. When the runtime cannot be detected, use `default_cli` (or `claude` when omitted). Fixed built-in and custom presets continue to resolve model slugs (`<owner>/<slug>`) to their owning vendors. See `web/docs/guide/per-agent-models.md` for details.

Important:
- Do **not** choose one spawn strategy for the entire workflow based only on the main runtime vendor.
- Decide per agent:
  - whether this session runs inside Orca
  - `current_runtime_vendor`
  - `target_vendor_for_agent`
  - whether that exact runtime can invoke that target vendor natively
- Outside Orca, if native invocation is not available for that agent, fall back to `oma agent spawn`.

## Identify the current runtime

Use explicit host identity and runtime configuration first. Inspect the native dispatch capability actually exposed in the session. Shared tool names such as `apply_patch`, an `@` syntax, or a skill-directory path do not uniquely identify a vendor.

If identity or native dispatch is unresolved, use the configured fallback; do not guess that the runtime is Codex or Antigravity from a generic tool. For OpenCode, an explicitly identified session with native `task` can dispatch through it even when `apply_patch` is also available.

## Vendor-Specific Spawn Methods

| Vendor | Spawn Method | Result Handling |
|:---|:---|:---|
| Claude Code | `Agent` tool with `.claude/agents/{name}.md` | Return value (foreground) or completion notification (`run_in_background=true`) |
| OpenCode | Same session: native `task` tool with `subagent_type: {agent-id}` (the only path that shows as a native child task in the active OpenCode GUI/TUI). External fallback: `oma agent spawn`, which creates a temporary primary wrapper that delegates to the `mode: subagent` agent — `opencode run --agent {subagent}` alone is rejected and falls back to the default agent. | Native task return / result file poll |
| Kilo Code | Same as OpenCode (Kilo is an OpenCode fork): native `task` tool with `subagent_type: {agent-id}` for `.kilo/agents/{name}.md`; external fallback `oma agent spawn` uses the same temporary primary wrapper (`kilo run --agent {subagent}` alone is rejected the same way). Kilo sets `KILO=1` in tool subprocesses. | Native task return / result file poll |
| Codex CLI | Current-session native dispatch with custom agents in `.codex/agents/{name}.toml` when available, otherwise `oma agent spawn`. A role file without `model` runs on the parent's model; spawn `docs-curator` and `research-explorer` with the fastest model the spawn tool lists as available, and leave `model` unset for other roles and for files that pin one. Never invent a model name. | JSON output |
| Antigravity | Same-vendor native dispatch via `invoke_subagent` (with `define_subagent` when needed) when the target uses the current session's model; use `oma agent spawn ... --vendor antigravity --model-id "<model>"` (driven over `agy acp`) when pinning a specific model or dispatching cross-vendor | Completion notification (native) / result file poll (`oma agent spawn`) |
| Orca (any vendor's session inside Orca) | `orca orchestration worker-start --agent <vendor> --model <model> --effort <effort>`, one worker per agent | Orca wakes the coordinator when a worker sends `worker_done` or asks a question; no polling |
| CLI Fallback | `oma agent spawn {agent} {prompt} {session} -w {workspace}` | Result file poll |

## Dispatch Rule

For each agent:

1. Resolve `target_vendor_for_agent` and its model from config
2. If this session runs inside Orca, dispatch the agent as an Orca worker: `orca orchestration worker-start --agent <vendor> --model <model> --effort <effort>`. This covers every agent, same vendor or not.
3. Otherwise, if `target_vendor_for_agent === current_runtime_vendor` and that runtime has a verified native role-subagent path for that vendor, use the vendor variant agent definition
4. Otherwise, use `oma agent spawn`

Example:
- Runtime: Claude Code, outside Orca
- Resolved models: `frontend` → `anthropic/…`, `backend` → `anthropic/…`, `qa` → `openai/…` (owning vendors: claude, claude, codex)
- Result:
  - `frontend` -> native Claude subagent
  - `backend` -> native Claude subagent
  - `qa` -> external Codex spawn via `oma agent spawn`
- The same plan inside Orca: three Orca workers, with `--agent claude` for `frontend` and `backend` and `--agent codex` for `qa`.

### Orca session

A session runs inside Orca when its environment has `ORCA_CLI_COMMAND` or `ORCA_TERMINAL_HANDLE`. Orca sets both; no oma config key selects this path.

- Read `orca skills get orchestration` once at run time and follow it for the procedure (Runs, Tasks, worker placement, messages, recovery). Do not work from a remembered copy; it changes between Orca versions.
- `--agent` takes an Orca agent id. Map the target vendor to the id `orca agent installed` lists; most match, and some differ (`qwen` is `qwen-code`). A vendor Orca does not list cannot run as a worker: use step 3 or 4 for that agent and say so.
- Pass `--model` and `--effort` only when config resolves an explicit model for the agent (an `agents:` override or a fixed preset); `--effort` needs `--model`. With `model_preset: auto` and no override, the target vendor is the current runtime's and both flags are omitted, so the worker starts on that vendor's own default.
- `model_preset: free` is the exception to step 2: FreeLLMAPI routing exists only in `oma agent spawn`, so those agents keep that path inside Orca.
- The worker's spec names the oma role (`.agents/agents/{role}.md`), the skill that role uses, and the receipt commands. The worker runs `oma agent begin`, `oma agent verify`, and `oma agent finish` itself, so the receipt names the vendor that did the work. Allow the claim file in the spec: `oma agent begin` prints its `claimPath`, which lies outside the repository.
- Git ignores the plan, so a worktree of the worker's own does not have it, and a run that begins without it knows no required checks. There the spec's first command is `mkdir -p .agents/results && cp {project root}/.agents/results/plan-{sessionId}.json .agents/results/`.
- The receipts belong to the folder the worker runs in. Read them with `oma agent status {sessionId} {agent-id} --project-root {worktree}`; asked in another folder, the command calls a finished worker `crashed`.
- A QA, review, or judge worker is read-only by instruction: write "do not edit files" in its spec. Orca workers take no `--read-only` flag.
- End the turn after starting workers. Orca wakes this session when a worker sends `worker_done` or asks a question. Do not poll with `oma agent status` or progress files for Orca workers.
- `session.quota_cap` and `session.execution` count `oma agent spawn` runs only; they do not limit Orca workers.
- `oma agent batch` keeps running through `oma agent spawn` inside Orca: its per-item check loop has no Orca equivalent.

### Native role names

A native call names the role's agent definition (`.claude/agents/{role}.md`, `.codex/agents/{role}.toml`, `.opencode/agents/{role}.md`, and so on). Issue one call per agent; calls issued together run in parallel.

| Domain | Role |
|:------|:-----|
| backend | `backend-engineer` |
| frontend | `frontend-engineer` |
| mobile | `mobile-engineer` |
| db | `db-engineer` |
| qa | `qa-reviewer` |
| debug | `debug-investigator` |
| refactor | `refactor-engineer` |
| pm | `pm-planner` |
| architecture | `architecture-reviewer` |
| tf-infra | `tf-infra-engineer` |
| docs | `docs-curator` |
| research | `research-explorer` |

On Claude Code the call is `Agent(subagent_type="{role}", prompt="…", run_in_background=true)`.

### OpenCode specifics

- If `current_runtime_vendor == opencode` and `target_vendor_for_agent == opencode` and the `task` tool exists, use native `task(subagent_type: "<agent-id>")`.
- Do **not** use `oma agent spawn` for same-session OpenCode subagents — it is an external fallback and will not appear as a native child task in the active OpenCode GUI/TUI.
- Before using the `oma agent spawn` fallback, confirm that native same-runtime dispatch is genuinely unavailable.
- Inside Orca, step 2 of the Dispatch Rule applies first and these agents run as Orca workers.
- Kilo Code follows the same rules with `kilo` in place of `opencode`.
