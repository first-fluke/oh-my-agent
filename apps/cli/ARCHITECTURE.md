# apps/cli/ Architecture

Layering boundaries (`commands/<x> -> commands/<y>`, shared layers -> `commands/`, UI imports in `command.ts` or pure `<slice>.ts`, and dependency-free `.agents/hooks/core/`) are enforced by `apps/cli/scripts/check-boundaries.mjs`.

## Ownership & Placement Judgment Calls

Shared hook adapters and handler loading live in `packages/hook-core/`. The hook sources under `.agents/hooks/core/` retain their existing paths.

- Never expand `ALLOWED_EDGES` in `apps/cli/scripts/check-boundaries.mjs` to silence a boundary failure — move shared code into the right lower layer instead:
  - `vendors/<vendor>/`: vendor-specific settings, auth, and MCP adapters (iterated via `vendors/index.ts` and `vendors/descriptors.ts`).
  - `platform/`: the sole writer of generated vendor files from `.agents/` SSOT.
  - `io/`: external I/O (git, HTTP, `oma-code`, OS schedulers, AgentMemory, conversation/transcript parsers, runtime dispatch).
  - `state/`: execution evidence, coordination projections, and session migration.
  - `utils/`: pure shared helpers and `OMA_HOME` resolution (`utils/oma-home.ts`).
- Prefer `@cli/*` imports over `../` traversal across sibling slices.
- Project-scoped session consumers must use `listSessionIds()` and `sessionDir()` instead of scanning `sessionsDir()` directly (which mixes projects).
- Acquire the state index lock (`withStateIndexLock`) before a per-session write lock (`withSessionWriteLock`) whenever both are needed.
