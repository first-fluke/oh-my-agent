# Migrations

Idempotent, ordered migrations that run during `oma install` and `oma update`.

## Adding a new migration

1. Create `NNN-descriptive-name.ts` (zero-padded, next sequential number)
2. Export a `Migration` object with `name` and `up(cwd, ctx)` returning `string[]` of action logs
3. Register it in `index.ts`

```ts
// 004-example.ts
import type { Migration } from "./index.js";
import { allowsVendor, type MigrationContext } from "./vendor-scope.js";

export const migrateExample: Migration = {
  name: "004-example",
  up(cwd: string, ctx?: MigrationContext): string[] {
    const actions: string[] = [];
    if (allowsVendor(ctx, "codex")) {
      // writes under .codex/ go here
    }
    // idempotent logic here
    return actions;
  },
};
```

## Rules

- **Idempotent** — safe to run multiple times, skip if already applied
- **No down** — migrations are forward-only
- **Return actions** — every meaningful change should be logged as a string for UI display
- **Best-effort** — wrap risky operations in try/catch, don't crash the install/update flow
- **Gate vendor writes** — anything written under a vendor-owned path (`.codex/`,
  `.qwen/`, `.cursor/`, `.mcp.json`, `~/.claude.json`, …) must be guarded by
  `allowsVendor(ctx, vendor)`. Those files exist whenever the user installed
  that CLI, with or without oma, so file existence is not consent to write —
  only the run's vendor selection is. Paths oma owns (`.agents/**`,
  `.serena/project.yml`) need no gate.

## Current migrations

<!-- oma-docs:ignore-start -->
| # | File | Description |
|---|------|-------------|
| 000 | `000-legacy-epoch.ts` | Compressed pre-v22 epoch: `.agent/` → `.agents/`, legacy `_shared/context-loading.md` backup/cleanup, `.agents/config/user-preferences.yaml` → `.agents/oma-config.yaml`, global `~/.claude/CLAUDE.md` OMA block cleanup, legacy `*-only` `model_preset` normalization, `.agents/memories/` → `.agents/state/memories/`, and unintended `.agents/eval/` removal in user projects (with self-repo protection) |
| 007 | `007-codex-qwen-serena.ts` | Registers Serena MCP in `.codex/config.toml` and `.qwen/settings.json` (vendor-gated) |
| 009 | `009-serena-uv-tool.ts` | Updates Serena MCP commands to `uv tool` invocation (vendor-gated) |
| 011 | `011-unify-workflow-skills.ts` | Unifies legacy workflow skill layout across vendors (vendor-gated) |
| 015 | `015-serena-project-from-cwd.ts` | Ensures Serena MCP uses `--project-from-cwd` (vendor-gated) |
| 022 | `022-unify-skill-configs.ts` | Moves modified per-skill YAML overrides into `.agents/oma-config.yaml` |
| 028 | `028-profile-sessions.ts` | Verified copy of inactive legacy sessions and archives to home profile 0; removes verified originals without backups and defers active sessions |
| 031 | `031-claude-md-agents.ts` | Once `claude --version` is ≥ 2.1.277 (Claude Code reads `AGENTS.md` natively), strips the legacy OMA block from `./CLAUDE.md`: deletes the file when the block was its sole content, otherwise appends an `@AGENTS.md` import so the surviving `CLAUDE.md` does not shadow `AGENTS.md` |
| 033 | `033-consolidate-config-keys.ts` | In `.agents/oma-config.yaml` and the local YAML: `free:` → `providers.free` (`model` → `default_model`), `brave:` / `exa:` / `honcho:` → `providers.<name>`, `default_cli` → `agents.default.cli`; drops the ignored `diagram.archify.*` and `market.*` managed-copy keys. Comment-preserving; the runtime still reads the legacy spellings |
| 034 | `034-remove-tools-workflow.ts` | Removes the shipped `.agents/workflows/tools.md`; a project workflow that only reuses the file name is left alone |
| 035 | `035-remove-mcp-tool-groups.ts` | Drops the unused `toolGroups` key from `.agents/mcp.json`; every other key is kept |
| 036 | `036-remove-unscoped-rules.ts` | Removes the seven shipped rules that had no `globs` or `alwaysApply` (`backend`, `commit`, `debug`, `design`, `dev-workflow`, `market`, `quality`) and their generated `.claude/rules` and `.cursor/rules` copies, in the project and the home directory; a rule with another `description` is left alone |
| 037 | `037-remove-coordination-skill.ts` | Removes the shipped `.agents/skills/oma-coordination/`; its rules live in `_shared/core/collaboration-policy.md` and its manual mode in `oma-orchestration`. A skill with another frontmatter `name` is left alone |
| 038 | `038-remove-ralph-judge-protocol.ts` | Removes the legacy `.agents/workflows/ralph/resources/judge-protocol.md` copy |
| 039 | `039-remove-cue-config.ts` | Migrates legacy `.agents/oma-config*.cue` files to YAML and removes unmodified CUE templates |
<!-- oma-docs:ignore-end -->
