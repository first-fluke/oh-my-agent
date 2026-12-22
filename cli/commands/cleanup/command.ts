import type { Command } from "commander";
import {
  addOutputOptions,
  resolveJsonMode,
  runAction,
} from "../../utils/cli-framework.js";
import { cleanup } from "./run.js";

export function registerCleanup(program: Command): void {
  addOutputOptions(
    program
      .command("cleanup")
      .description("Clean up orphaned subagent processes and temp files")
      .option("--dry-run", "Show what would be cleaned without making changes"),
  ).action(
    runAction(
      async (options) => {
        await cleanup(options.dryRun, resolveJsonMode(options));
      },
      { supportsJsonOutput: true },
    ),
  );
}
