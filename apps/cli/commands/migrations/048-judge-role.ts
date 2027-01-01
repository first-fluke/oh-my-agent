/**
 * Migration 048: the new `judge` role takes the settings of `agents.qa`.
 *
 * A `qa-reviewer` judged `/oma-mode`, so a model or effort set under
 * `agents.qa` applied to the judge. Without an entry of its own the judge
 * would run on another model after the update. This runs only while the role
 * is not installed, so an `agents.judge` that the user removes later stays
 * removed.
 */
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { isMap, parseDocument } from "yaml";
import { safeWriteFile } from "../../utils/safe-write.js";
import { isRecord } from "../../utils/type-guards.js";
import type { Migration } from "./index.js";

const CONFIG_FILES = [
  ".agents/oma-config.yaml",
  ".agents/oma-config.local.yaml",
];
const ROLE_DEFINITION = ".agents/agents/judge.md";

export const migrateJudgeRole: Migration = {
  name: "048-judge-role",
  requiresReconcile: false,
  up(cwd: string): string[] {
    if (existsSync(join(cwd, ROLE_DEFINITION))) return [];
    const actions: string[] = [];
    for (const rel of CONFIG_FILES) {
      const path = join(cwd, rel);
      if (!existsSync(path)) continue;
      const doc = parseDocument(readFileSync(path, "utf-8"));
      // A file that cannot be parsed is reported by the commands that read it.
      if (doc.errors.length > 0 || !isMap(doc.contents)) continue;
      const qa: unknown = doc.toJS()?.agents?.qa;
      if (!isRecord(qa) || doc.hasIn(["agents", "judge"])) continue;
      doc.setIn(["agents", "judge"], doc.createNode(qa));
      // lineWidth 0: a long value that the user wrote stays on its line.
      safeWriteFile(path, doc.toString({ lineWidth: 0 }));
      actions.push(
        `${rel}: agents.judge takes the settings of agents.qa (the judge is now a role of its own)`,
      );
    }
    return actions;
  },
};
