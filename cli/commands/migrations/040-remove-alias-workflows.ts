/**
 * Migration 040: Remove the retired `/orchestrate` and `/ralph` workflows.
 *
 * Both were deprecated aliases with no steps of their own: `/orchestrate` ran
 * `/work` and `/ralph` ran `/oma-mode`. `oma update` overwrites shipped
 * workflows but never prunes one that stopped shipping, so the files are
 * removed here; the vendor commands linked to them are pruned by the link step
 * once the source is gone.
 *
 * Only shipped files are removed. Every released version of either file
 * carried one of the descriptions below, so a project's own workflow that
 * reuses the file name is recognized by a different description and is left
 * alone.
 */
import { existsSync, readFileSync, rmSync } from "node:fs";
import { join } from "node:path";
import type { Migration } from "./index.js";

const RETIRED: readonly {
  file: string;
  shipped: RegExp;
  replacement: string;
}[] = [
  {
    file: "orchestrate.md",
    shipped:
      /^description:.*(?:parallel agent execution|Deprecated alias of work\b)/m,
    replacement: "/work",
  },
  {
    file: "ralph.md",
    shipped:
      /^description:.*(?:Ralph - persistent self-referential execution loop|Deprecated alias of oma-mode\b)/m,
    replacement: "/oma-mode",
  },
];

export const migrateRemoveAliasWorkflows: Migration = {
  name: "040-remove-alias-workflows",
  up(cwd: string): string[] {
    const actions: string[] = [];
    for (const { file, shipped, replacement } of RETIRED) {
      const workflowPath = join(cwd, ".agents", "workflows", file);
      if (!existsSync(workflowPath)) continue;
      try {
        if (!shipped.test(readFileSync(workflowPath, "utf-8"))) continue;
        rmSync(workflowPath, { force: true });
        actions.push(
          `workflows/${file} (removed retired workflow; use ${replacement})`,
        );
      } catch {
        // Best-effort: leave an unreadable or protected file untouched.
      }
    }
    return actions;
  },
};
