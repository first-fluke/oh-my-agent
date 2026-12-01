/**
 * Migration 019: restore the legacy Serena language key.
 *
 * Serena 1.6.1 requires `languages`. Serena 1.6.2 rewrites it as
 * `language_servers`. Both versions accept both keys, so restoring
 * `languages` lets them share the same project configuration.
 */
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import {
  parseProjectYmlLanguages,
  reconcileSerenaLanguages,
} from "../../io/serena.js";
import type { Migration } from "./index.js";

/**
 * Give a `language_servers:`-only project.yml a `languages:` mirror.
 *
 * Delegates to the reconcile path, which reads whichever key is authoritative
 * and keeps every present key in sync. Passing the file's own current list as
 * the derived set makes this a pure repair: no language is added or removed,
 * only the missing legacy key materializes.
 */
function migrateProjectYml(path: string): boolean {
  if (!existsSync(path)) return false;

  const existing = readFileSync(path, "utf-8");
  const current = parseProjectYmlLanguages(existing);
  if (current.length === 0) return false;

  const updated = reconcileSerenaLanguages(existing, current);
  if (updated === null) return false;

  writeFileSync(path, updated);
  return true;
}

export const migrateMcpProcessCost: Migration = {
  name: "019-mcp-process-cost",
  up(cwd: string): string[] {
    if (!migrateProjectYml(join(cwd, ".serena", "project.yml"))) return [];
    return [
      ".serena/project.yml (restored languages: key — serena 1.6.1 cannot start without it)",
    ];
  },
};
