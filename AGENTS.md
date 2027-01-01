# oh-my-agent

Repository instructions for developing `oh-my-agent` itself.

## Workspace layout

Run repository commands from the root. The CLI lives in `apps/cli/`, the documentation site in `apps/web/`, and the update action in `apps/update-action/`. `packages/hook-core/` owns hook adapters and handler loading. `packages/config/` owns domain presets, `packages/providers/` owns provider selector choices, and `packages/vendors/` owns OpenCode family metadata. Use `apps/cli/install.sh` and `apps/cli/install.ps1` for public installer URLs. Maintain `apps/update-action/action.yml` here. Consumers use `first-fluke/oma-update-action@v1`. Keep plugin discovery files at their existing locations. Workspace paths do not change installed `.agents/` paths.

## Source of Truth & Emitted Artifacts

- `.agents/` is the canonical source of truth for shipped skills, workflows, roles, rules, hooks, and config. Edit `.agents/` or the emitters under `apps/cli/platform/emit/` and re-run `bun apps/cli/cli.ts emit --target all` — never hand-edit committed emitted outputs (`skills/`, `plugin.json`, `mcp.json`, `.claude-plugin/`, `.grok-plugin/`, `.zcode-plugin/`, `.kimi-plugin/`, `com.github.copilot/`, `apps/cli/AGENTS.md`).
- Do not edit gitignored per-vendor copies (`.claude/`, `.codex/`, `.cursor/`, etc.) as sources.
- Deleting or renaming a file under `.agents/` also retires it from older projects: run `bun apps/cli/scripts/generate-retired-files.ts`, commit the list beside migration 043, or the pre-push hook fails.
- Code that a skill copies from a project in `examples/` changes there: `examples/README.md` says how.
- `oma-security` runs Cloudflare's `security-audit` skill at one reviewed commit. To move it forward, first read everything that changed between the two commits, scripts included (`git diff <old> <new> -- skills/security-audit`); then change the commit in `.agents/skills/oma-security/resources/cloudflare-audit.md`, the only place that names it.
- The other outside skills also run at one commit that a maintainer has read. `apps/cli/constants/external-sources.ts` lists them and says how to move one forward. Only HyperFrames follows its newest release.

## Migrations & Vendor Changes

- Changes to a vendor's config/settings layout usually need both an `apps/cli/vendors/<vendor>/` update and a numbered, idempotent, vendor-gated migration in `apps/cli/commands/migrations/` (`allowsVendor(ctx, vendor)`).

## Testing & Releases

- Colocate unit tests next to the unit under test (`<slice>/<name>.test.ts`); cross-cutting infrastructure tests live in `apps/cli/__tests__/`.
- Add new Windows-specific (`win32`) test files to the `Test win32-only code paths` step in `.github/workflows/test.yml` (full vitest is skipped on Windows).
- Do not run `build` unless explicitly requested. Do not bump versions by hand; release-please owns releases.
- Write code, comments, commit messages, and PRs in English.

## Rust

- `crates/` is the Cargo workspace of `oma-code`; `crates/README.md` has its rules and commands. Only `.github/workflows/code-tool.yml`, `.github/workflows/examples.yml` and the hk steps for `crates/` may need cargo: every other change has to work without it.

See `apps/cli/ARCHITECTURE.md` for CLI slice ownership and concurrency conventions.
