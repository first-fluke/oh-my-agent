---
title: Project Structure
description: Reader-oriented map of an oh-my-agent installation, covering the SSOT under .agents/, representative skill resources, workflows, checked-in agent definitions, runtime state, vendor integration layers, and the source repository layout.
---

# Project Structure

After installing oh-my-agent, your project gains two core directory trees: `.agents/` (the single source of truth, including the `.agents/state/memories/` coordination store) and runtime integration layers (e.g. `.claude/`, `.cursor/`, `.codex/`).

---

## Representative directory tree

The tree below shows the shared resources and representative domain skills in detail. Omitted skills follow the same `SKILL.md` plus optional `resources/`, `stack/`, or skill-specific directory pattern. Treat the live `.agents/` tree as authoritative when a generated or optional file is absent.

```text
your-project/
├── .agents/                          ← Single Source of Truth (SSOT)
│   ├── oma-config.yaml           ← Language, model_preset, providers, agent overrides
│   │
│   ├── skills/
│   │   ├── _shared/                  ← Resources used by ALL agents
│   │   │   ├── README.md
│   │   │   ├── core/
│   │   │   │   ├── execution-policy.md
│   │   │   │   ├── code-intelligence.md
│   │   │   │   ├── skill-routing.md
│   │   │   │   ├── context-loading.md
│   │   │   │   ├── clarification-protocol.md
│   │   │   │   ├── dispatch.md
│   │   │   │   ├── runtime-errors.md
│   │   │   │   ├── test-approach.md
│   │   │   │   ├── anti-ai-prose.md
│   │   │   │   ├── git-signals.md
│   │   │   │   └── api-contracts/
│   │   │   │       ├── README.md
│   │   │   │       └── template.md
│   │   │   ├── runtime/
│   │   │   │   ├── memory-protocol.md
│   │   │   │   ├── result-contract.md
│   │   │   │   └── event-spec.md
│   │   │   └── conditional/
│   │   │       ├── experiments.md
│   │   │       └── diagram-engine.md
│   │   │
│   │   ├── oma-frontend/
│   │   │   ├── SKILL.md
│   │   │   └── resources/              ← execution, stack, Angular, snippets, checks
│   │   │
│   │   ├── oma-backend/
│   │   │   ├── SKILL.md
│   │   │   ├── resources/              ← execution, ORM, checklist, recovery
│   │   │   └── stack/                  ← chosen backend variant (python, node, or rust) or /stack-set output
│   │   │
│   │   ├── oma-mobile/
│   │   │   ├── SKILL.md
│   │   │   ├── resources/              ← execution, tech stack index, checks
│   │   │   ├── variants/               ← platform references (Flutter, React Native, Swift, Kotlin): stack.yaml, tech-stack.md, snippets.md
│   │   │   └── stack/                  ← created by /stack-set from the detected project
│   │   │
│   │   ├── oma-db/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── execution-protocol.md
│   │   │       ├── document-templates.md
│   │   │       ├── anti-patterns.md
│   │   │       ├── vector-db.md
│   │   │       ├── migration-playbook.md
│   │   │       ├── query-tuning.md
│   │   │       ├── iso-controls.md
│   │   │       ├── checklist.md
│   │   │       ├── error-playbook.md
│   │   │       └── examples.md
│   │   │
│   │   ├── oma-design/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── execution-protocol.md
│   │   │       ├── external-design-skills.md
│   │   │       ├── product-interface-review.md
│   │   │       ├── redesign-protocol.md
│   │   │       ├── design-md-spec.md
│   │   │       ├── design-tokens.md
│   │   │       ├── data-grid.md
│   │   │       ├── asset-strategy.md
│   │   │       ├── getdesign-fetcher.md
│   │   │       ├── stitch-integration.md
│   │   │       ├── checklist.md
│   │   │       └── error-playbook.md
│   │   │
│   │   ├── oma-pm/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── execution-protocol.md
│   │   │       ├── examples.md
│   │   │       ├── iso-planning.md
│   │   │       ├── task-template.json
│   │   │       ├── tracker-template.md
│   │   │       └── error-playbook.md
│   │   │
│   │   ├── oma-qa/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── execution-protocol.md
│   │   │       ├── iso-quality.md
│   │   │       ├── checklist.md
│   │   │       ├── error-playbook.md
│   │   │       ├── test-smell-audit.md
│   │   │       └── test-smell-audit.py
│   │   │
│   │   ├── oma-debug/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── execution-protocol.md
│   │   │       ├── bug-report-template.md
│   │   │       └── error-playbook.md
│   │   │
│   │   ├── oma-tf-infra/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── execution-protocol.md
│   │   │       ├── multi-cloud-examples.md
│   │   │       ├── cost-optimization.md
│   │   │       ├── policy-testing-examples.md
│   │   │       ├── iso-42001-infra.md
│   │   │       ├── checklist.md
│   │   │       ├── error-playbook.md
│   │   │       └── examples.md
│   │   │
│   │   ├── oma-dev-workflow/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── mise-basics.md
│   │   │       ├── validation-pipeline.md
│   │   │       ├── example-task-wiring.md
│   │   │       ├── release-coordination.md
│   │   │       ├── tooling-profiles.md
│   │   │       ├── affected-checks.py
│   │   │       └── troubleshooting.md
│   │   │
│   │   ├── oma-translation/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── translation-rubric.md
│   │   │       ├── anti-ai-patterns.md
│   │   │       ├── style-skills.md
│   │   │       └── lang/
│   │   │           ├── _template.md
│   │   │           ├── en.md
│   │   │           ├── ja.md
│   │   │           ├── ko.md
│   │   │           └── zh.md
│   │   │
│   │   ├── oma-orchestration/
│   │   │   ├── SKILL.md
│   │   │   ├── resources/
│   │   │   │   └── subagent-prompt-template.md
│   │   │   └── config/
│   │   │       └── cli-config.yaml
│   │   │
│   │   ├── oma-brainstorm/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       └── triz-lite.md
│   │   │
│   │   ├── oma-scm/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── conventional-commits.md
│   │   │       ├── merge-risk.md
│   │   │       ├── merge-invariants.md
│   │   │       └── ...
│   │   │
│   │   └── work/                      ← One such folder for each workflow
│   │   ├── work/                      ← Workflow folder (`metadata.oma-kind: workflow`)
│   │   │   └── SKILL.md
│   │   ├── oma-mode/                  ← Persistent: autonomous mode with a judge
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   ├── ultrawork/                 ← Persistent: 5-phase quality workflow
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   └── plan/ / brainstorm/ / architecture/ / deepinit/ / review/ / ...
│   │
│   ├── workflows/                    ← Optional: user-created custom workflows (`*.md`)
│   │
│   ├── agents/                        ← Checked-in subagent definitions
│   │   ├── architecture-reviewer.md / backend-engineer.md
│   │   ├── db-engineer.md / debug-investigator.md / design-reviewer.md / docs-curator.md
│   │   ├── engineer.md / frontend-engineer.md / judge.md / mobile-engineer.md / pm-planner.md
│   │   ├── qa-reviewer.md / refactor-engineer.md
│   │   ├── research-explorer.md / tf-infra-engineer.md
│   │   └── variants/                  ← per-vendor generation settings (destination, model, tools)
│   │
│   ├── results/                       ← Plans, claims, reports, and generated artifacts
│   ├── state/                         ← Active workflow state files
│   │   ├── work-state-{sessionId}.json    ← (exists only while the workflow is active)
│   │   ├── ultrawork-state-{sessionId}.json
│   │   └── memories/                  ← Coordination memory store (canonical path)
│   │       ├── task-board-{sessionId}.md          ← Task assignments and status
│   │       ├── progress-{agentId}-{taskId}-{runId}-{sessionId}.md ← Run-scoped progress updates
│   │       ├── session-metrics.md         ← Session evidence and experiment results
│   │       ├── experiment-ledger-{sessionId}.md ← Experiment tracking (conditional)
│   │       ├── lessons-{sessionId}.md     ← Lessons from actual experiments (conditional)
│   │       ├── session-work-{sessionId}.md ← Work workflow session state
│   │       ├── session-ultrawork-{sessionId}.md ← Ultrawork workflow session state
│   │       ├── session-oma-mode-{sessionId}.md ← oma-mode session state
│   │       ├── session-cost-{sessionId}.md ← Per-session spawn cost telemetry
│   │       └── archive/
│   │           └── metrics-{date}.md      ← Archived session metrics
│   └── mcp.json                       ← MCP server configuration
│
├── .claude/                           ← IDE Integration Layer
│   ├── settings.json                  ← Hooks registration and permissions
│   ├── hooks/                         ← Only the variant's runtime-required files (see below)
│   │   └── oma-hook.sh                ← Generated wrapper: resolves oma binary, exec oma hook "$@"
│   ├── skills/                        ← Symlinks → .agents/skills/
│   │   ├── oma-frontend -> ../../.agents/skills/oma-frontend
│   │   ├── oma-backend -> ../../.agents/skills/oma-backend
│   │   └── ...
│   └── agents/                        ← Subagent definitions for Claude Code
│       ├── backend-engineer.md
│       ├── frontend-engineer.md
│       └── ...
│
└── .serena/                           ← Older projects only: the former coordination store, still read
```

---

## .agents/: the Source of Truth

This is the core directory. Everything agents need lives here. It is the only directory that matters for agent behavior. All other directories are derived from it.

### oma-config.yaml {#oma-configcue-and-oma-configyaml}

**`oma-config.yaml`**: Central configuration file with:
- `language`: Response language code (en, ko, ja, zh, es, fr, de, pt, ru, nl, pl)
- `date_format`: Timestamp format string (`ISO`, `US`, or `EU`; default `ISO`)
- `timezone`: IANA timezone identifier; omitted values use the system timezone
- `model_preset`: Active model preset key (`auto` by default, or a fixed built-in preset)
- `providers`: Capability providers for docs, web, code intelligence, and semantic memory
- `auto_update_cli`: Background update check (default `true`, opt out with `false`)
- `telemetry`: Vendor telemetry opt-in (default `false`)
- `mcp.devtools_browsers`: Optional browser list; unset preserves existing entries
- `agents`: Optional per-agent overrides (object-only `AgentSpec`)
- `models`: Optional user-defined model slugs

This list covers the most common keys. See the [configuration reference](../guide/configuration-reference.md) for the supported keys, their types, and defaults, and [oma-config semantics](../guide/oma-config-semantics.md) for how the `oma-config.yaml` and its local overlay files combine.

### skills/

Where skill expertise lives. It holds the skill directories plus `_shared` resources; the `all` preset derives from this live tree.

**`_shared/`**: Resources used by all agents:
- `core/`: Execution policy, code-intelligence rules, routing, context loading, clarification protocol, test approach, API contract templates
- `runtime/`: Memory protocol, event spec, and result contract
- `conditional/`: Experiments and lessons, diagram engine (loaded only when triggered)

**`oma-{skill}/`**: Per-skill directories. Each contains:
- `SKILL.md`: Layer 1, loaded when the skill is routed. Identity, routing, core rules.
- `resources/`: Layer 2, on-demand. Execution protocols, examples, checklists, error playbooks, tech stacks, snippets, templates.
- Some skills have additional subdirectories: `stack/` (the backend variant chosen at install, or references generated by `/stack-set`), `variants/` (the shipped stack references; a skill installed without a chosen variant keeps its `variants/` directory and reads the matching one), and skill-specific scripts/config.

**`{workflow}/`**: One folder per OMA workflow (`SKILL.md` with `disable-model-invocation: true` and `metadata.oma-kind: workflow`, plus optional `resources/` for `oma-mode` and `ultrawork`). Because `SKILL.md` is a real file, every host—including Codex and Antigravity—lists the workflow natively without duplicates. OMA does not count workflow folders as skills.

### workflows/ (optional, custom workflows)

OMA ships its built-in workflows under `.agents/skills/{workflow}/SKILL.md`. If you keep custom project workflows as standalone Markdown files in `.agents/workflows/{name}.md`, `oma link` still links them into `.agents/skills/{name}/SKILL.md` and preserves them across updates and uninstalls.

Persistent workflows: `oma-mode`, `work`, and `ultrawork`.
Non-persistent workflows include `plan`, `brainstorm`, `architecture`, `deepinit`, `review`, `security`, `debug`, `design`, `scm`, `stack-set`, `convert`, `docs`, `explain`, `recap`, `schedule`, `unslop`, and `video`.

### agents/

Subagent definition files used when spawning agents via the Agent tool (Claude Code) or CLI, plus per-vendor settings in `variants/`. Each file defines:
- Frontmatter: `name`, `description`, `skills` (which skill to load)
- Execution protocol reference (result contract and run-scoped result file)
- Architecture summary
- Numbered domain-specific rules
- Statement: "Never modify `.agents/` files"

### plan-\{sessionId\}.json

Generated by the `/plan` workflow. Contains the structured task breakdown with agent assignments, priorities, dependencies, and acceptance criteria. Consumed by `/work`. The companion human-readable tracker lives at `docs/plans/work/{NNN}-{name}.md` (lifecycle via the `Status` field). Retained approach proposals and decisions live under `docs/decisions/{NNN}-{name}.md`.

### state/

Active workflow state files for persistent workflows. These JSON files exist only while a persistent workflow is running. Deleting them (or saying "workflow done") deactivates the workflow.

The `state/memories/` subdirectory is the canonical coordination memory store: orchestrator session state, task board, per-agent progress and result files, session metrics, and cost telemetry. It is the path the CLI resolves first (older projects fall back to the legacy `.serena/memories/` location). See [.agents/state/memories/: runtime state](#agentsstatememories-runtime-state) below.

### results/

Agent result files. Created by completed agents with status (completed/failed), summary, files changed, and acceptance criteria checklist. Read by the orchestrator during collection.

### mcp.json

MCP server configuration including:
- Server definitions (`oma-code`, etc.)
- Memory configuration: `memoryConfig.provider`, `memoryConfig.basePath`, `memoryConfig.tools` (read/write/edit tool names)

---

## .claude/: IDE integration

This directory connects oh-my-agent to Claude Code and other IDEs.

### settings.json

Registers hooks and permissions for Claude Code. Each event hook entry now uses the `oma hook run` canonical ABI:

```json
{
  "hooks": {
    "UserPromptSubmit": [
      {
        "hooks": [{
          "name": "oma-hook-UserPromptSubmit",
          "type": "command",
          "command": "\"$CLAUDE_PROJECT_DIR/.claude/hooks/oma-hook.sh\" --vendor 'claude' --event 'UserPromptSubmit'",
          "timeout": 15
        }]
      }
    ]
  }
}
```

The `statusLine` entry stays on a direct `bun` path (hot-path display, not routed through `oma hook run`).

### hooks/

A vendor's `hooks/` directory contains **only the files that something executes or reads from that directory at runtime**. The handler chain itself (keyword detection, persistent mode, skill injection, …) runs in-process inside the `oma` binary via `oma hook run` — handler `.ts` files are bundled into the CLI at build time and are NOT materialized into vendor directories.

**`oma-hook.sh`**: Generated wrapper script written by `oma link`/`oma install`/`oma update`. Every vendor hook event routes through this file. Resolution order at runtime: `$OMA_BIN` (explicit override) → `command -v oma` (PATH) → well-known install dirs such as `$HOME/.bun/bin` and `$HOME/.local/share/mise/shims` (GUI-launched agents inherit a minimal PATH) → `exit 0` (fail-open, never blocks the agent). Nothing machine-specific is written into the script, so the file is byte-identical for every developer and safe to commit. Passes `"$@"` verbatim so `--vendor`, `--event`, and `--matcher` args reach `oma hook run` unchanged.

**`hud.ts`**: Renders the `[OMA]` indicator in the status bar showing model name, context usage (color-coded: green/yellow/red), and active workflow state. Registered directly under `statusLine` (not routed through `oma hook run`) to preserve hot-path render latency.

**`filter-test-output.sh`**: Shell filter that trims noisy test-runner output. The in-process test-filter handler rewrites detected Bash test commands to pipe through the copy in `.agents/hooks/core/` of the project, or of the global install (`~/.oma`) when the project has none. The opencode npm package and the Command Code mod use the copy they ship.

#### Where the handler logic actually lives

The handlers run in-process via `oma hook run`:

**`keyword-detector.ts`**: Pure handler (`run(input, ctx): HandlerResult | null`) for keyword detection. Logic:
1. Sanitizes input (strips code blocks, quoted strings, pasted system-echo blocks)
2. Scans cleaned input against trigger `keywords`
3. Checks for informational patterns in a 60-character window around each match, and whether the sentence calls the workflow (`workflow-call.ts`)
4. Returns a `context` result injecting `[OMA WORKFLOW: ...]`

**`persistent-mode.ts`**: Pure handler (`run()`) that checks for active state files in `.agents/state/` and reinforces persistent workflow execution. Called in-process via `oma hook run` on `Stop` events.

**`scm-guard.ts`**: Pure handler (`run()`) on `PreToolUse` (Bash/shell tools) that denies `git add`, `git stage`, and `git commit -a` when they would stage a likely-secret file. Enforces `scm.forbidden_patterns` minus `scm.allowed_exceptions` from `.agents/oma-config.yaml` (embedded defaults when they are absent); `*.env.schema` (Varlock) is always allowed. Runs before `test-filter` in the chain for claude, codex, cursor, grok, kimi, kiro, and qwen, and in the opencode bridge (`tool.execute.before` throws to block) and pi bridge (`tool_call` returns `{ block: true, reason }`); a command prefixed with `OMA_SCM_ALLOW_SECRETS=1` bypasses the guard after explicit user approval. Broad staging (`git add -A`, `git add .`, `git add <folder>`) is not blocked for being broad — that rule depends on user consent the hook cannot observe. The guard asks git which new or changed files it would stage and blocks only when one of them matches. A search, an `echo` or a commit message that only quotes such a command is left alone. The same handler denies `git commit` while a subagent of the session is still running, because a pre-commit hook that stashes unstaged changes can discard the edits the subagent is writing. Open subagents come from the host's `SubagentStart` / `SubagentStop` hooks (Claude Code, Codex, Copilot), recorded one file each under `.agents/state/open-subagents/`; a start without a stop expires after two hours, and two kinds of agents are ignored: the built-in read-only `Explore` and `Plan`, and on Claude Code a subagent of the session whose definition takes `Write`, `Edit`, `NotebookEdit` and `Agent` away (the reviewers). A commit prefixed with `OMA_SCM_ALLOW_BUSY=1` bypasses the check after the user confirms the agents are not editing the tree.

**`code-intelligence-guard.ts`**: Pure handler (`run()`) on `PreToolUse` that enforces the "Code Search" rule mechanically. While `providers.code_intelligence` resolves to `oma-code`, `gortex`, or `serena` and `providers.code_intelligence_guard` is not `off`, it denies the native search tools (`Grep`, `Glob` on Claude Code) and shell commands that only search the project (`rg`, `ag`, `ack`, `fd`, `grep -r`, `find -name`/`-path`, `git grep`), and the deny reason names the provider tool to use instead (for `oma-code`: `code_search`, `code_files` or `code_symbols`). When a command does other work too, as in `npm test && grep -rn total src`, a refusal would cost that work. So the command runs, and the agent gets a short hint that names the tool for the next search. Reading a file counts as other work; `cd`, `echo` or `| head` do not. The guard reads the whole command line, with its loops, groups, `$(…)` and `bash -c '…'`. Non-recursive `grep` (pipe filters, single files), `rg` filtering a pipe, a search of named files only, a search whose answer goes to another program or into a file (`| xargs sed -i`, `> list.txt`), `find` without a name predicate, and reads are never touched. Registered right after `scm-guard` for claude, codex, cursor, grok, kimi, kiro, and qwen; the installer unions the chain's matchers, so Claude's `PreToolUse` entry becomes `Bash|Grep|Glob|Edit|Write|NotebookEdit|MultiEdit|PowerShell`.

**`role-guard.ts`**: Pure handler (`run()`) on `PreToolUse` that keeps a subagent within the limits of its role, on the hosts that name the role in the event (Claude Code and Codex). It denies edits of the project by `qa-reviewer`, `design-reviewer`, `judge` and `research-explorer`, and edits of `.agents/` by any role that the installation defines. `.agents/results/`, `.agents/state/`, the notes folder that `.agents/mcp.json` sets, and files outside the project stay allowed. `.agents/` is open for edits where it is the source and nothing installed it (`_version.json` has no `mode`). The guard reads the paths of the edit tools and of `apply_patch`; a file that a shell command writes is not seen. `role_guard.enabled: false` turns it off.

**`triggers.json`**: The keyword-to-workflow mapping, statically inlined into the `oma` binary at build time (source: `.agents/hooks/core/triggers.json`). Defines:
- `workflows`: Map of workflow name to `{ persistent: boolean, keywords: { language: [...] } }`. `keywords` lists the names that start the workflow.
- `informationalPatterns`: Phrases that indicate questions (filtered out from auto-detection)

Language sections in `keywords` and `informationalPatterns` follow this convention:
- `*`: Universal/English.
- `en`: Functionally equivalent to `*`.
- `ko`/`ja`/`zh`/etc.: Language-specific phrasing.

Every section is always loaded; the `language` setting in `.agents/oma-config.yaml` controls only the response language. Word boundaries depend on the keyword itself: ASCII keywords match whole words, keywords containing non-ASCII text match as substrings.

#### Debugging a handler chain in isolation

You can run any handler chain against a real payload without triggering the live agent session:

```bash
# Inspect what keyword-detector injects for a given prompt
echo '{"prompt":"ultrawork the auth feature","cwd":"/path/to/project"}' \
  | oma hook run --vendor claude --event UserPromptSubmit

# Test a pre_tool block (Bash tool)
echo '{"tool_name":"Bash","tool_input":{"command":"rm -rf /"},"cwd":"/path/to/project"}' \
  | oma hook run --vendor claude --event PreToolUse --matcher Bash

# Test persistent-mode Stop enforcement
echo '{"cwd":"/path/to/project"}' \
  | oma hook run --vendor claude --event Stop
```

`oma hook run` always exits 0 (fail-open). Empty stdout means the chain produced no-op for that event. The vendor-dialect JSON (or plain text for kiro prompts) is written to stdout when a handler fires.

#### Upgrading installs older than oma 8.43.0 {#migration-from-pre-019-installs}

Installs older than oma 8.43.0 that have the old `bun "$CLAUDE_PROJECT_DIR/.claude/hooks/keyword-detector.ts"` entries are automatically migrated the next time you run `oma install`, `oma update`, or `oma link`. The installer uses marker-based replacement: only OMA-managed hook groups (identified by their `name`/`command` patterns) are replaced; any hook groups you added yourself are preserved in their original order. The `statusLine`/hud path is not changed. The pi in-process bridge is not affected. See `apps/cli/commands/hook/command.ts` for the router implementation and `apps/cli/platform/hooks-composer/` for the per-vendor materialization logic.

### skills/

Symlinks to each skill and available workflow in `.agents/skills/`. Claude Code reads only this folder; `.agents/` stays the single source of truth. Most other tools read `.agents/skills/` themselves and need no such folder.

### agents/

Subagent definitions formatted for Claude Code's Agent tool, generated from `.agents/agents/`. These reference the skill files.

---

## .agents/state/memories/: runtime state

Where agents write their progress during orchestration sessions. This is the canonical coordination memory store; the CLI resolves it first and falls back to the legacy `.serena/memories/` path for projects created before the move. Session and task-board files include the session ID; progress and result files include the agent, task, run, and session IDs.

| File | Owner | Purpose |
|------|-------|---------|
| `task-board-{sessionId}.md` | Orchestrator | Task assignments: agent, task, priority, status, dependencies |
| `progress-{agentId}-{taskId}-{runId}-{sessionId}.md` | That run | An entry when something changed: a finished part, a blocker, another approach |
| `.agents/results/result-{agentId}-{taskId}-{runId}-{sessionId}.md` | That run | Final output: completion status, summary, files changed, acceptance criteria |
| `session-metrics.md` | Orchestrator | Material corrections and experiment evidence |
| `experiment-ledger-{sessionId}.md` | Orchestrator/QA | Evidence rows for actual experiments |
| `lessons-{sessionId}.md` | Orchestrator | Lessons backed by experiment evidence (conditional) |
| `session-work-{sessionId}.md` | Work workflow | Work-specific session state |
| `session-ultrawork-{sessionId}.md` | Ultrawork workflow | Ultrawork-specific phase tracking |
| `session-oma-mode-{sessionId}.md` | oma-mode workflow | Criteria, iteration records, and judge results for one run |
| `session-cost-{sessionId}.md` | System | Per-session spawn cost telemetry |
| `archive/metrics-{date}.md` | System | Archived session metrics (30-day retention) |

Memory file paths and tool names are configurable in `.agents/mcp.json` via `memoryConfig`.

---

## oh-my-agent source repository structure

If you are working on oh-my-agent itself (not just using it), the repository is a monorepo:

```text
oh-my-agent/
├── .agents/              ← EDITABLE in source repo (this IS the source)
├── apps/cli/             ← CLI tool source (TypeScript, run with bun)
│   ├── cli.ts / bin/     ← CLI entry points
│   ├── commands/         ← User-facing command families
│   ├── platform/         ← Agent, vendor, skill, hook, and emit adapters
│   ├── state/ / io/      ← Run receipts, sessions, runtime dispatch
│   ├── vendors/ / utils/ / types/ / dashboard/
│   └── package.json
├── cli/                  ← Public installer URLs
│   ├── install.sh        ← Bootstrap installer (macOS, Linux)
│   └── install.ps1       ← Bootstrap installer (Windows)
├── apps/web/             ← Documentation site (Docusaurus)
│   ├── docs/             ← English documentation pages (base locale)
│   └── i18n/             ← Translated documentation pages
├── apps/update-action/   ← GitHub Action for automated skill updates
├── packages/hook-core/   ← Hook adapters and handler loading
├── packages/config/      ← Domain presets
├── packages/providers/   ← Provider selector choices
├── packages/vendors/     ← OpenCode family metadata
├── action/action.yml     ← Public GitHub Action entry point
├── benchmarks/           ← Benchmark harness and results
├── integrations/         ← dsh, grok-bot, and orca integrations
├── docs/                 ← Translated READMEs and specifications
├── plugin.json / skills/ / mcp.json / com.firstfluke.oma/
│                         ← Agent Plugins package generated from .agents/ by `oma emit` (do not edit)
├── generated/            ← `oma emit` output: agent-skills/, agents-md/ (do not edit)
├── .claude-plugin/       ← Claude Code plugin marketplace generated by `oma emit`
├── .claude/              ← IDE integration
├── AGENTS.md / CLAUDE.md ← Project instructions for agents
└── package.json          ← Root workspace config
```

In the source repo, `.agents/` modifications are allowed (this is the SSOT exception for the source repo itself). The `.agents/` rules about not modifying this directory apply to consumer projects, not the oh-my-agent repository.

Development commands (run from the repository root):
- `bun run test`: CLI tests (vitest)
- `bun run lint`: Lint CLI and web workspaces
- `bun run build`: CLI build
- `bun run typecheck`: Type-check CLI and web
- Commits must follow conventional commit format (commitlint enforced)

---

## See also

- [Workflows](./workflows.md): what each workflow under `.agents/skills/` does
- [Parallel execution](./parallel-execution.md): how run-scoped memory files are produced
- [Global install](../guide/global-install.md): project mode and global mode
- [Configuration reference](../guide/configuration-reference.md)
- [oma-config semantics](../guide/oma-config-semantics.md)
- [Troubleshooting](../guide/troubleshooting.md)
- [Glossary](../getting-started/glossary.md)
