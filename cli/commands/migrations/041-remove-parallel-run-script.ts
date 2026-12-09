/**
 * Migration 041: Remove the retired `parallel-run.sh` orchestration script.
 *
 * The script was a one-line wrapper around `oma agent parallel`, which no
 * longer exists: parallel fan-out goes through Orca workers, native subagents,
 * or one `oma agent spawn` per agent. `oma update` overwrites shipped skill
 * files but never prunes one that stopped shipping, so an installed copy would
 * keep calling a command that is gone.
 *
 * Only the shipped file is removed. Every released version carried one of the
 * header comments below, so a project's own script that reuses the file name
 * is recognized by a different header and is left alone.
 */
import { existsSync, readFileSync, rmSync } from "node:fs";
import { join } from "node:path";
import type { Migration } from "./index.js";

const SCRIPT = join(
  "skills",
  "oma-orchestration",
  "scripts",
  "parallel-run.sh",
);

const SHIPPED =
  /^# parallel-run\.sh - (?:Wrapper for oma agent[: ]parallel|Run multiple sub-agents in parallel)\s*$/m;

export const migrateRemoveParallelRunScript: Migration = {
  name: "041-remove-parallel-run-script",
  up(cwd: string): string[] {
    const scriptPath = join(cwd, ".agents", SCRIPT);
    if (!existsSync(scriptPath)) return [];
    try {
      if (!SHIPPED.test(readFileSync(scriptPath, "utf-8"))) return [];
      rmSync(scriptPath, { force: true });
      return [
        "skills/oma-orchestration/scripts/parallel-run.sh (removed retired script; `oma agent parallel` is gone, use `oma agent spawn`)",
      ];
    } catch {
      // Best-effort: leave an unreadable or protected file untouched.
      return [];
    }
  },
};
