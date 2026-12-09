/**
 * Migration 043: Remove the retired `tasks-example.yaml` orchestration template.
 *
 * The template was the sample input of `parallel-run.sh`, the wrapper around
 * `oma agent parallel` that migration 041 removes. It stopped shipping with
 * the rest of `oma-orchestration/templates/`, but `oma update` overwrites
 * shipped skill files and never prunes one that stopped shipping, so an
 * installed copy still opens with "Usage: ./parallel-run.sh" and points the
 * reader at a script and a command that are gone.
 *
 * Only the shipped file is removed. Every released version opened with the
 * two comment lines below, so a project's own file that reuses the name is
 * recognized by a different header and is left alone.
 */
import { existsSync, readFileSync, rmdirSync, rmSync } from "node:fs";
import { dirname, join } from "node:path";
import type { Migration } from "./index.js";

const TEMPLATE = join(
  "skills",
  "oma-orchestration",
  "templates",
  "tasks-example.yaml",
);

const SHIPPED =
  /^# Example parallel tasks file\r?\n# Usage: \.\/parallel-run\.sh tasks-example\.yaml\r?\n/;

export const migrateRemoveParallelTasksTemplate: Migration = {
  name: "043-remove-parallel-tasks-template",
  // A skill resource: no vendor projection depends on it.
  requiresReconcile: false,
  up(cwd: string): string[] {
    const templatePath = join(cwd, ".agents", TEMPLATE);
    if (!existsSync(templatePath)) return [];
    try {
      if (!SHIPPED.test(readFileSync(templatePath, "utf-8"))) return [];
      rmSync(templatePath, { force: true });
      try {
        // Fails while other templates remain; those stay.
        rmdirSync(dirname(templatePath));
      } catch {}
      return [
        "skills/oma-orchestration/templates/tasks-example.yaml (removed retired template; `parallel-run.sh` and `oma agent parallel` are gone, use `oma agent spawn`)",
      ];
    } catch {
      // Best-effort: leave an unreadable or protected file untouched.
      return [];
    }
  },
};
