/**
 * Migration 047: Claude Code asks again before `bun run` and `bunx tsx`.
 *
 * OMA allowed both in `.claude/settings.json`, and both run any script. It
 * always added the two together, so one alone is the user's own and stays.
 */
import { homedir } from "node:os";
import { join } from "node:path";
import { safeGetInstallMode } from "../../platform/install-context.js";
import { mergeBase, readJsonForMerge } from "../../utils/merge-read.js";
import { safeWriteJson } from "../../utils/safe-write.js";
import { isRecord } from "../../utils/type-guards.js";
import type { Migration } from "./index.js";
import { allowsVendor, type MigrationContext } from "./vendor-scope.js";

const SETTINGS = ".claude/settings.json";
const SCRIPT_RUNNERS = ["Bash(bun run:*)", "Bash(bunx tsx:*)"];

export const migrateAskBeforeScripts: Migration = {
  name: "047-ask-before-scripts",
  requiresReconcile: false,
  up(cwd: string, ctx?: MigrationContext): string[] {
    if (!allowsVendor(ctx, "claude")) return [];
    const root = safeGetInstallMode() === "global" ? homedir() : cwd;
    const path = join(root, SETTINGS);
    // The link step warns about a file that cannot be read.
    const settings = mergeBase(readJsonForMerge(path));
    const permissions = settings?.permissions;
    if (!isRecord(permissions) || !Array.isArray(permissions.allow)) return [];
    const allowed: unknown[] = permissions.allow;
    if (!SCRIPT_RUNNERS.every((rule) => allowed.includes(rule))) return [];
    permissions.allow = allowed.filter(
      (rule) => !SCRIPT_RUNNERS.some((runner) => runner === rule),
    );
    safeWriteJson(path, settings);
    return [
      `${SETTINGS} (Claude Code asks again before \`bun run\` and \`bunx tsx\`)`,
    ];
  },
};
