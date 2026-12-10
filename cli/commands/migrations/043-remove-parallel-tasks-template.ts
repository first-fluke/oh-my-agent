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
 * Match the complete released template, allowing checkout line-ending changes.
 * A project may edit the example while leaving its two header lines intact.
 */
import { createHash } from "node:crypto";
import { lstatSync, readFileSync, rmdirSync, rmSync } from "node:fs";
import { dirname, join } from "node:path";
import type { Migration } from "./index.js";

const TEMPLATE = join(
  "skills",
  "oma-orchestration",
  "templates",
  "tasks-example.yaml",
);

// All shipped copies use the same contents (historical Git blob 7436fe158).
const SHIPPED_SHA256 =
  "0d067f27fae2992d7b406c820f1aaf26f37ddb5cebf6fa0d780bf0036ab74736";

export const migrateRemoveParallelTasksTemplate: Migration = {
  name: "043-remove-parallel-tasks-template",
  // A skill resource: no vendor projection depends on it.
  requiresReconcile: false,
  up(cwd: string): string[] {
    const templatePath = join(cwd, ".agents", TEMPLATE);
    try {
      if (!lstatSync(templatePath).isFile()) return [];
      const content = readFileSync(templatePath, "utf-8").replace(
        /\r\n/g,
        "\n",
      );
      if (createHash("sha256").update(content).digest("hex") !== SHIPPED_SHA256)
        return [];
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
