import type { Command } from "commander";
import {
  addOutputOptions,
  resolveJsonMode,
  runAction,
} from "../../utils/cli-framework.js";
import { retro } from "./run.js";

export function registerRetro(program: Command): void {
  addOutputOptions(
    program
      .command("retro [window]")
      .description("Engineering retrospective with metrics & trends")
      .option(
        "--compare",
        "Compare current window vs prior same-length window",
      ),
  ).action(
    runAction(
      async (window, options) => {
        await retro(window, {
          json: resolveJsonMode(options),
          compare: options.compare,
        });
      },
      { supportsJsonOutput: true },
    ),
  );
}
