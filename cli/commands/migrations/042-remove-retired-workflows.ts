/**
 * Migration 042: Remove workflows that stopped shipping before migration 040.
 *
 * `oma update` overwrites shipped workflows but never prunes one that stopped
 * shipping, and none of these had a removal migration, so a project installed
 * before the removal still carries the file. Two of them (`setup.md`,
 * `exec-plan.md`) tell the reader to run `/orchestrate` or `/ralph`, which
 * migration 040 has since removed. The vendor commands linked to a removed
 * workflow are pruned by the link step once the source is gone.
 *
 * Only shipped files are removed. Every released version of each file carried
 * the description below, so a project's own workflow that reuses the file
 * name is recognized by a different description and is left alone.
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
    file: "setup.md",
    shipped:
      /^description:\s*Initial setup workflow\b.*verify CLI installations/m,
    replacement: "`oma install` / `oma doctor`",
  },
  {
    file: "exec-plan.md",
    shipped:
      /^description:\s*Create, manage, and track execution plans as first-class repository artifacts/m,
    replacement: "/plan",
  },
  {
    file: "coordinate.md",
    shipped:
      /^description:\s*Coordinate multiple agents for a complex multi-domain project using PM planning/m,
    replacement: "/work",
  },
  {
    file: "coordinate-pro.md",
    shipped: /^description:\s*Thorough version of coordinate\b/m,
    replacement: "/ultrawork",
  },
  {
    file: "pdf.md",
    shipped:
      /^description:\s*Convert PDF to Markdown using opendataloader-pdf\b/m,
    replacement: "/convert",
  },
  {
    file: "deepsec.md",
    shipped: /^description:\s*Drive the `oma-deepsec` skill end-to-end\b/m,
    replacement: "/security",
  },
];

export const migrateRemoveRetiredWorkflows: Migration = {
  name: "042-remove-retired-workflows",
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
