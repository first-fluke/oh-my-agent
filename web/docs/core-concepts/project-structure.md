---
title: Project Structure
description: Reader-oriented map of an oh-my-agent installation, covering the SSOT under .agents/, representative skill resources, workflows, checked-in agent definitions, runtime state, vendor integration layers, and the source repository layout.
---

# Project Structure

After installing oh-my-agent, your project gains two core directory trees: `.agents/` (the single source of truth, including the `.agents/state/memories/` coordination store) and runtime integration layers (e.g. `.claude/`, `.cursor/`, `.codex/`). If Serena is the code-intelligence provider, an optional `.serena/` directory may contain Serena onboarding memories.

---

## Representative directory tree

The tree below shows the shared resources and representative domain skills in detail. The current catalog has 32 skill directories; omitted skills follow the same `SKILL.md` plus optional `resources/`, `stack/`, or skill-specific directory pattern. Treat the live `.agents/` tree as authoritative when a generated or optional file is absent.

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
│   │   │   │   ├── prompt-structure.md
│   │   │   │   ├── clarification-protocol.md
│   │   │   │   ├── context-budget.md
│   │   │   │   ├── difficulty-guide.md
│   │   │   │   ├── quality-principles.md
│   │   │   │   ├── vendor-detection.md
│   │   │   │   ├── session-metrics.md
│   │   │   │   ├── common-checklist.md
│   │   │   │   ├── lessons-learned.md
│   │   │   │   ├── test-approach.md
│   │   │   │   ├── anti-ai-prose.md
│   │   │   │   └── api-contracts/
│   │   │   │       ├── README.md
│   │   │   │       └── template.md
│   │   │   ├── runtime/
│   │   │   │   ├── memory-protocol.md
│   │   │   │   ├── result-contract.md
│   │   │   │   ├── event-spec.md
│   │   │   │   └── execution-protocols/
│   │   │   │       ├── claude.md
│   │   │   │       ├── antigravity.md
│   │   │   │       ├── codex.md
│   │   │   │       ├── commandcode.md / grok.md / kimi.md / kiro.md
│   │   │   │       ├── opencode.md / pi.md
│   │   │   │       └── qwen.md
│   │   │   └── conditional/
│   │   │       ├── quality-score.md
│   │   │       ├── experiment-ledger.md
│   │   │       ├── exploration-loop.md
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
│   │   │       └── error-playbook.md
│   │   │
│   │   ├── oma-qa/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── execution-protocol.md
│   │   │       ├── iso-quality.md
│   │   │       ├── checklist.md
│   │   │       └── error-playbook.md
│   │   │
│   │   ├── oma-debug/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── execution-protocol.md
│   │   │       ├── debugging-checklist.md
│   │   │       ├── bug-report-template.md
│   │   │       ├── checklist.md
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
│   │   │   │   ├── subagent-prompt-template.md
│   │   │   │   └── memory-schema.md
│   │   │   ├── scripts/
│   │   │   │   ├── spawn-agent.sh
│   │   │   │   ├── parallel-run.sh
│   │   │   │   └── verify.sh
│   │   │   └── config/
│   │   │       └── cli-config.yaml
│   │   │
│   │   ├── oma-brainstorm/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       └── triz-lite.md
│   │   │
│   │   └── oma-scm/
│   │       ├── SKILL.md
│   │       └── resources/
│   │           ├── conventional-commits.md
│   │           ├── merge-risk.md
│   │           └── ...
│   │
│   ├── workflows/                    ← 20 process definitions
│   │   ├── oma-mode.md                ← Persistent: autonomous mode with a judge
│   │   ├── orchestrate.md             ← Persistent: automated parallel execution
│   │   ├── work.md                    ← Persistent: step-by-step coordination
│   │   ├── ultrawork.md               ← Persistent: 5-phase quality workflow
│   │   ├── ralph.md                   ← Deprecated alias of oma-mode
│   │   ├── plan.md / brainstorm.md / architecture.md
│   │   ├── deepinit.md / review.md / security.md / debug.md / design.md
│   │   ├── scm.md / stack-set.md / convert.md
│   │   ├── docs.md / explain.md / recap.md / schedule.md / video.md
│   │   └── ...                         ← Keep this list aligned with `.agents/workflows/`
│   │
│   ├── agents/                        ← 12 checked-in subagent definitions
│   │   ├── architecture-reviewer.md / backend-engineer.md
│   │   ├── db-engineer.md / debug-investigator.md / docs-curator.md
│   │   ├── frontend-engineer.md / mobile-engineer.md / pm-planner.md
│   │   ├── qa-reviewer.md / refactor-engineer.md
│   │   ├── research-explorer.md / tf-infra-engineer.md
│   │   └── variants/                  ← per-vendor generation settings (destination, model, tools)
│   │
│   ├── results/                       ← Plans, claims, reports, and generated artifacts
│   ├── state/                         ← Active workflow state files
│   │   ├── orchestrate-state-{sessionId}.json ← (exists only while the workflow is active)
│   │   ├── work-state-{sessionId}.json
│   │   ├── ultrawork-state-{sessionId}.json
│   │   ├── ralph-state-{sessionId}.json
│   │   ├── keyword-detector-state.json    ← Keyword re-trigger guard
│   │   └── memories/                  ← Coordination memory store (canonical path)
│   │       ├── orchestrator-session-{sessionId}.md ← Session ID, status, phase tracking
│   │       ├── task-board-{sessionId}.md          ← Task assignments and status
│   │       ├── progress-{agentId}-{taskId}-{runId}-{sessionId}.md ← Run-scoped progress updates
│   │       ├── result-{agentId}-{taskId}-{runId}-{sessionId}.md   ← Run-scoped final outputs
│   │       ├── session-metrics.md         ← Session evidence and experiment results
│   │       ├── experiment-ledger-{sessionId}.md ← Experiment tracking (conditional)
│   │       ├── lessons-{sessionId}.md     ← Lessons from actual experiments (conditional)
│   │       ├── session-work.md            ← Work workflow session state
│   │       ├── session-ultrawork.md       ← Ultrawork workflow session state
│   │       ├── session-oma-mode-{sessionId}.md ← oma-mode session state
│   │       ├── session-cost-{sessionId}.md ← Per-session spawn cost telemetry
│   │       └── archive/
│   │           └── metrics-{date}.md      ← Archived session metrics
│   └── mcp.json                       ← MCP server configuration
│
├── .claude/                           ← IDE Integration Layer
│   ├── settings.json                  ← Hooks registration and permissions
│   ├── hooks/                         ← Only the variant's runtime-required files (see below)
│   │   ├── oma-hook.sh                ← Generated wrapper: resolves oma binary, exec oma hook "$@"
│   │   └── oma/                       ← OMA-owned scripts this vendor needs at runtime
│   │       ├── hud.ts                 ← [OMA] statusline indicator (bun path, not routed via oma hook)
│   │       └── filter-test-output.sh  ← Test-output filter; in-process test-filter pipes Bash test commands through it
│   ├── skills/                        ← Symlinks → .agents/skills/
│   │   ├── oma-frontend -> ../../.agents/skills/oma-frontend
│   │   ├── oma-backend -> ../../.agents/skills/oma-backend
│   │   └── ...
│   └── agents/                        ← Subagent definitions for Claude Code
│       ├── backend-engineer.md
│       ├── frontend-engineer.md
│       └── ...
│
└── .serena/                           ← Optional: Serena MCP (only created if Serena is used)
    └── memories/                       ← Serena's own onboarding knowledge (code_style.md,
        │                                 project_purpose.md, ...); legacy coordination
        │                                 fallback for older projects
        └── ...
```

---

## .agents/: the Source of Truth

This is the core directory. Everything agents need lives here. It is the only directory that matters for agent behavior. All other directories are derived from it.

### oma-config.yaml {#oma-configcue-and-oma-configyaml}

**`oma-config.yaml`**: Central configuration file with:
- `language`: Response language code (en, ko, ja, zh, es, fr, de, pt, ru, nl, pl)
- `date_format`: Timestamp format string (`ISO`, `US`, or `EU`; default `ISO`)
- `timezone`: IANA timezone identifier; omitted values use the system timezone
- `model_preset`: Active model preset key (`auto` by default, or a fixed/custom preset)
- `providers`: Capability providers for docs, web, code intelligence, and semantic memory
- `auto_update_cli`: Background update check (default `true`, opt out with `false`)
- `telemetry`: Vendor telemetry opt-in (default `false`)
- `mcp.devtools_browsers`: Optional browser list; unset preserves existing entries
- `agents`: Optional per-agent overrides (object-only `AgentSpec`)
- `models`: Optional user-defined model slugs
- `custom_presets`: Optional user-defined presets with optional `extends:`

This list covers the most common keys. See the [configuration reference](../guide/configuration-reference.md) for the supported keys, their types, and defaults, and [oma-config semantics](../guide/oma-config-semantics.md) for how the `oma-config.yaml` and its local overlay files combine.

### skills/

Where skill expertise lives. There are 32 skill directories plus `_shared` resources in the current catalog; the `all` preset derives from this live tree.

**`_shared/`**: Resources used by all agents:
- `core/`: Execution policy, code-intelligence rules, routing, context loading, prompt structure, clarification protocol, context budget, difficulty assessment, quality principles, test approach, vendor detection, session metrics, common checklist, lessons learned, API contract templates
- `runtime/`: Memory protocol, event spec, result contract, and vendor-specific execution protocols
- `conditional/`: Quality score measurement, experiment ledger tracking, exploration loop protocol, diagram engine (loaded only when triggered)

**`oma-{skill}/`**: Per-skill directories. Each contains:
- `SKILL.md`: Layer 1, loaded when the skill is routed. Identity, routing, core rules.
- `resources/`: Layer 2, on-demand. Execution protocols, examples, checklists, error playbooks, tech stacks, snippets, templates.
- Some skills have additional subdirectories: `stack/` (the backend variant chosen at install, or references generated by `/stack-set`), `variants/` (the shipped stack references; a skill installed without a chosen variant keeps its `variants/` directory and reads the matching one), and skill-specific scripts/config.

### workflows/

20 Markdown files defining slash command behavior. Each file contains:
- YAML frontmatter with `description`
- Mandatory rules section (response language, step ordering, MCP tool requirements)
- Vendor detection instructions
- Step-by-step execution protocol
- Gate definitions (for persistent workflows)

Persistent workflows: `oma-mode.md`, `orchestrate.md`, `work.md`, `ultrawork.md`, and `ralph.md`.
Non-persistent workflows include `plan.md`, `brainstorm.md`, `architecture.md`, `deepinit.md`, `review.md`, `security.md`, `debug.md`, `design.md`, `scm.md`, `stack-set.md`, `convert.md`, `docs.md`, `explain.md`, `recap.md`, `schedule.md`, and `video.md`.

### agents/

12 subagent definition files used when spawning agents via the Agent tool (Claude Code) or CLI, plus per-vendor settings in `variants/`. Each file defines:
- Frontmatter: `name`, `description`, `skills` (which skill to load)
- Execution protocol reference (result contract and run-scoped result file)
- Architecture summary
- Numbered domain-specific rules
- Statement: "Never modify `.agents/` files"

### plan-\{sessionId\}.json

Generated by the `/plan` workflow. Contains the structured task breakdown with agent assignments, priorities, dependencies, and acceptance criteria. Consumed by `/orchestrate` and `/work`. The companion human-readable tracker lives at `docs/plans/work/{NNN}-{name}.md` (lifecycle via the `Status` field). Retained approach proposals and decisions live under `docs/decisions/{NNN}-{name}.md`.

### state/

Active workflow state files for persistent workflows. These JSON files exist only while a persistent workflow is running. Deleting them (or saying "workflow done") deactivates the workflow.

The `state/memories/` subdirectory is the canonical coordination memory store: orchestrator session state, task board, per-agent progress and result files, session metrics, and cost telemetry. It is the path the dashboards watch and the CLI resolves first (older projects fall back to the legacy `.serena/memories/` location). See [.agents/state/memories/: runtime state](#agentsstatememories-runtime-state) below.

### results/

Agent result files. Created by completed agents with status (completed/failed), summary, files changed, and acceptance criteria checklist. Read by the orchestrator during collection and by dashboards for monitoring.

### mcp.json

MCP server configuration including:
- Server definitions (Serena, etc.)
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

**`oma-hook.sh`**: Generated wrapper script written by `oma link`/`oma install`/`oma update`. Every vendor hook event routes through this file. Resolution order at runtime: `$OMA_BIN` (explicit override) → `command -v oma` (PATH) → well-known install dirs such as `$HOME/.bun/bin` and `$HOME/.local/share/mise/shims` (GUI-launched agents inherit a minimal PATH) → `exit 0` (fail-open, never blocks the agent). Nothing machine-specific is written into the script, so the file is byte-identical for every developer and safe to commit. Passes `"$@"` verbatim so `--vendor`, `--event`, and `--matcher` args reach `oma hook run` unchanged. Includes the self-dedup preamble that suppresses double-fire when both a project and a global install register the same event.

**`hud.ts`**: Renders the `[OMA]` indicator in the status bar showing model name, context usage (color-coded: green/yellow/red), and active workflow state. Registered directly under `statusLine` (not routed through `oma hook run`) to preserve hot-path render latency. Materialized only for vendors whose variant registers a `statusLine` or hud-only event (for example, claude, antigravity, and qwen). It infers its vendor dialect from its own installed path, so the per-vendor copy is load-bearing.

**`filter-test-output.sh`**: Shell filter that trims noisy test-runner output. The in-process test-filter handler rewrites detected Bash test commands to pipe through `<hookDir>/oma/filter-test-output.sh`, so this file is materialized for every vendor whose variant registers `test-filter.ts` (all except cursor).

#### Where the handler logic actually lives

The handler sources are the SSOT at `.agents/hooks/core/` and run in-process via `oma hook run`:

**`keyword-detector.ts`**: Pure handler (`run(input, ctx): HandlerResult | null`) for keyword detection. Logic:
1. Sanitizes input (strips code blocks, quoted strings, pasted system-echo blocks)
2. Scans cleaned input against trigger `keywords` (literal) and `patterns` (regex)
3. Checks for informational patterns in a 60-character window around each match
4. Applies reinforcement guard (suppresses if same workflow triggered 2+ times in 60s)
5. Returns a `context` result injecting `[OMA WORKFLOW: ...]` or `[OMA PERSISTENT MODE: ...]`

**`persistent-mode.ts`**: Pure handler (`run()`) that checks for active state files in `.agents/state/` and reinforces persistent workflow execution. Called in-process via `oma hook run` on `Stop` events.

**`scm-guard.ts`**: Pure handler (`run()`) on `PreToolUse` (Bash/shell tools) that denies `git add` of likely-secret files. Enforces `forbidden_patterns` minus `allowed_exceptions` from `.agents/skills/oma-scm/config/commit-config.yaml` (embedded defaults when the config is absent). Runs before `test-filter` in the chain for claude, codex, cursor, grok, kimi, kiro, and qwen, and in the opencode bridge (`tool.execute.before` throws to block) and pi bridge (`tool_call` returns `{ block: true, reason }`); a command prefixed with `OMA_SCM_ALLOW_SECRETS=1` bypasses the guard after explicit user approval. Broad staging (`git add -A` / `git add .`) is intentionally not blocked — that rule depends on user consent the hook cannot observe. The same handler denies `git commit` while a subagent of the session is still running, because a pre-commit hook that stashes unstaged changes can discard the edits the subagent is writing. Open subagents come from the host's `SubagentStart` / `SubagentStop` hooks (Claude Code, Codex, Copilot), recorded one file each under `.agents/state/open-subagents/`; a start without a stop expires after two hours, and the built-in read-only `Explore` and `Plan` agents are ignored. A commit prefixed with `OMA_SCM_ALLOW_BUSY=1` bypasses the check after the user confirms the agents are not editing the tree.

**`code-intelligence-guard.ts`**: Pure handler (`run()`) on `PreToolUse` that enforces the "Code Search" rule mechanically. While `providers.code_intelligence` resolves to `serena` (or `gortex`) and `providers.code_intelligence_guard` is not `off`, it denies the native search tools (`Grep`, `Glob` on Claude Code) and shell commands whose leading binary is a recursive code search (`rg`, `ag`, `ack`, `fd`, `grep -r`, `find -name`/`-path`, `git grep`), and the deny reason names the provider tool to use instead (`search_for_pattern`, `find_file`, `find_symbol`). Non-recursive `grep` (pipe filters, single files), `find` without a name predicate, and reads are never touched. Registered right after `scm-guard` for claude, codex, cursor, grok, kimi, kiro, and qwen; the installer unions the chain's matchers, so Claude's `PreToolUse` entry becomes `Bash|Grep|Glob`. A shell command containing `OMA_CI_ALLOW_NATIVE=1` still bypasses the guard, but only as an operator hatch for searches of resources outside the project or ignored paths the guard did not recognize. The deny reason does not name that prefix, and it is not a fallback for project source.

**`triggers.json`**: The keyword-to-workflow mapping, statically inlined into the `oma` binary at build time (source: `.agents/hooks/core/triggers.json`). Defines:
- `workflows`: Map of workflow name to `{ persistent: boolean, keywords: { language: [...] }, patterns?: { language: [...] }, explicit?: [...] }`. `keywords` are literal phrases; `patterns` are raw regex strings (compiled with `iu` flags). `explicit` (persistent workflows only) lists the keywords that count as an explicit invocation — only those activate persistent mode; every other match is injected as a suggestion.
- `informationalPatterns`: Phrases that indicate questions (filtered out from auto-detection)
- `excludedWorkflows`: Workflows that require explicit `/command` invocation

Language sections in `keywords`, `patterns`, and `informationalPatterns` follow this convention:
- `*`: Universal/English.
- `en`: Functionally equivalent to `*`.
- `ko`/`ja`/`zh`/etc.: Language-specific phrasing.

Every section is always loaded; the `language` setting in `.agents/oma-config.yaml` controls only the response language. Word boundaries depend on the keyword itself: ASCII keywords match whole words, keywords containing non-ASCII text match as substrings.

#### Per-vendor materialization: before → after

Older installs copied the **entire** `.agents/hooks/core/` set (~20 files) into every vendor's hook directory, even though the in-process dispatch made most of them dead files:

```text
# BEFORE — every vendor hookDir (.claude/hooks, .codex/hooks, .cursor/hooks, …)
hooks/
├── oma-hook.sh            ← executed (event dispatch)
├── hud.ts                 ← executed (statusLine)
├── filter-test-output.sh  ← read (test-filter pipe target)
├── keyword-detector.ts    ← dead copy (runs in-process via oma hook)
├── persistent-mode.ts     ← dead copy
├── skill-injector.ts      ← dead copy
├── state-boundary.ts      ← dead copy
├── test-filter.ts         ← dead copy
├── code-intelligence-primer.ts ← dead copy
├── triggers.json          ← dead copy (inlined into the oma binary)
├── types.ts, constants.ts, fs-utils.ts, hook-output.ts,
│   agentmemory-client.ts, agy-input.ts,
│   inject-log.ts, state-emit.ts, state-marker.ts,
│   vendor-renderer.ts     ← dead copies (handler-chain internals)
└── …
```

Now the installer derives a whitelist from the vendor's variant JSON (`requiredVariantScripts` in `cli/platform/hooks-composer.ts`) and materializes only what that vendor executes or reads. `oma-hook.sh` stays at the root of the hook directory; the other scripts go into its `oma/` subdirectory:

<!-- oma-docs:ignore-start -->

| Vendor | Materialized files | Why |
|---|---|---|
| claude, qwen | `oma-hook.sh`, `oma/hud.ts`, `oma/filter-test-output.sh` | statusLine + test-filter |
| codex, grok, kiro | `oma-hook.sh`, `oma/filter-test-output.sh` | test-filter, no statusLine |
| cursor | `oma-hook.sh` | no statusLine, no test-filter |
| commandcode | `oma-hook.sh` | Stop only — Command Code has no prompt event and PreToolUse cannot rewrite input ([hooks reference](https://commandcode.ai/docs/hooks/reference)) |
| antigravity | none (project) — `hud.ts` + core hooks copied to `~/.gemini/antigravity-cli/hooks/` | agy reads settings only from HOME and workspace hooks from `.agents/hooks.json`, which runs handlers straight from `.agents/hooks/core/`; a project `.gemini/antigravity-cli/` is never loaded (`homeOnly` variant flag) |
| pi | full `.agents/hooks/core/` set under `.pi/extensions/oma/` | the pi bridge spawns handlers as subprocesses instead of using settings hooks |

<!-- oma-docs:ignore-end -->

The destination directory is cleared before copying, so re-running `oma install`/`oma update`/`oma link` on an older install automatically sweeps the stale full-copy files.

#### Debugging a handler chain in isolation

You can run any handler chain against a real payload without triggering the live agent session:

```bash
# Inspect what keyword-detector injects for a given prompt
echo '{"prompt":"orchestrate the auth feature","cwd":"/path/to/project"}' \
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

Installs older than oma 8.43.0 that have the old `bun "$CLAUDE_PROJECT_DIR/.claude/hooks/keyword-detector.ts"` entries are automatically migrated the next time you run `oma install`, `oma update`, or `oma link`. The installer uses marker-based replacement: only OMA-managed hook groups (identified by their `name`/`command` patterns) are replaced; any hook groups you added yourself are preserved in their original order. The `statusLine`/hud path is not changed. The pi in-process bridge is not affected. See `cli/commands/hook/command.ts` for the router implementation and `cli/platform/hooks-composer/` for the per-vendor materialization logic.

### skills/

Symlinks pointing to `.agents/skills/`. This makes skills visible to IDEs that read from `.claude/skills/` while keeping `.agents/` as the single source of truth.

### agents/

Subagent definitions formatted for Claude Code's Agent tool, generated from `.agents/agents/`. These reference the skill files.

---

## .agents/state/memories/: runtime state

Where agents write their progress during orchestration sessions. This is the canonical coordination memory store; the CLI resolves it first and falls back to the legacy `.serena/memories/` path for projects created before the move. Session and task-board files include the session ID; progress and result files include the agent, task, run, and session IDs. This directory is watched by dashboards for real-time updates.

| File | Owner | Purpose |
|------|-------|---------|
| `orchestrator-session-{sessionId}.md` | Orchestrator | Session metadata: ID, status, start time, current phase |
| `task-board-{sessionId}.md` | Orchestrator | Task assignments: agent, task, priority, status, dependencies |
| `progress-{agentId}-{taskId}-{runId}-{sessionId}.md` | That run | Turn-by-turn updates: actions taken, files read/modified, current status |
| `result-{agentId}-{taskId}-{runId}-{sessionId}.md` | That run | Final output: completion status, summary, files changed, acceptance criteria |
| `session-metrics.md` | Orchestrator | Material corrections and experiment evidence |
| `experiment-ledger-{sessionId}.md` | Orchestrator/QA | Evidence rows for actual experiments |
| `lessons-{sessionId}.md` | Orchestrator | Lessons backed by experiment evidence (conditional) |
| `session-work.md` | Work workflow | Work-specific session state |
| `session-ultrawork.md` | Ultrawork workflow | Ultrawork-specific phase tracking |
| `session-oma-mode-{sessionId}.md` | oma-mode workflow | Criteria, iteration records, and judge results for one run |
| `session-cost-{sessionId}.md` | System | Per-session spawn cost telemetry |
| `archive/metrics-{date}.md` | System | Archived session metrics (30-day retention) |

Memory file paths and tool names are configurable in `.agents/mcp.json` via `memoryConfig`.

Serena's own onboarding memories (`code_style.md`, `project_purpose.md`, and similar knowledge files) remain in `.serena/memories/` and are separate from these coordination artifacts.

---

## oh-my-agent source repository structure

If you are working on oh-my-agent itself (not just using it), the repository is a monorepo:

```text
oh-my-agent/
├── .agents/              ← EDITABLE in source repo (this IS the source)
├── cli/                  ← CLI tool source (TypeScript, run with bun)
│   ├── cli.ts / bin/     ← CLI entry points
│   ├── commands/         ← User-facing command families
│   ├── platform/         ← Agent, vendor, skill, hook, and emit adapters
│   ├── state/ / io/      ← Run receipts, sessions, runtime dispatch
│   ├── vendors/ / utils/ / types/ / dashboard/
│   ├── package.json
│   ├── install.sh        ← Bootstrap installer (macOS, Linux)
│   └── install.ps1       ← Bootstrap installer (Windows)
├── web/                  ← Documentation site (Docusaurus)
│   ├── docs/             ← English documentation pages (base locale)
│   └── i18n/             ← Translated documentation pages
├── action/               ← GitHub Action for automated skill updates
├── benchmarks/           ← Benchmark harness and results
├── integrations/         ← dsh, orca, and serena integrations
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

- [Workflows](./workflows.md): what each file under `.agents/workflows/` does
- [Parallel execution](./parallel-execution.md): how run-scoped memory files are produced
- [Global install](../guide/global-install.md): project mode and global mode
- [Configuration reference](../guide/configuration-reference.md)
- [oma-config semantics](../guide/oma-config-semantics.md)
- [Troubleshooting](../guide/troubleshooting.md)
- [Glossary](../getting-started/glossary.md)
