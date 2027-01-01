import type { Command } from "commander";
import {
  addOutputOptions,
  printResult,
  resolveJsonMode,
  runAction,
} from "../../utils/cli-framework.js";
import {
  explainTestSmells,
  formatTestSmellsReport,
  runTestSmells,
} from "./run.js";

export interface TestSmellsCommandOptions {
  base?: string;
  projectRoot?: string;
  options?: string;
  explain?: boolean | string[];
  json?: boolean;
  output?: string;
}

/** Register `oma test-smells`: symbol-aware test smell audit powered by oma-code. */
export function registerTestSmells(program: Command): void {
  addOutputOptions(
    program
      .command("test-smells [files...]")
      .description(
        "Find test smells in Vitest, pytest and Dart tests with oma-code",
      )
      .option("--base <ref>", "Only test files changed against this Git ref")
      .option(
        "--project-root <path>",
        "Checkout or package below the project root",
        ".",
      )
      .option("--options <json>", "Threshold overrides as JSON")
      .option(
        "--explain [smells...]",
        "Explain what these smells mean, what they miss and how to fix them (or `limits`)",
      ),
  ).action(
    runAction(
      async (files: string[], opts: TestSmellsCommandOptions) => {
        if (opts.explain !== undefined && opts.explain !== false) {
          const text = await explainTestSmells({ explain: opts.explain });
          if (resolveJsonMode(opts)) {
            console.log(JSON.stringify({ explanation: text }, null, 2));
          } else {
            console.log(text);
          }
          return;
        }
        const report = await runTestSmells({
          files,
          base: opts.base,
          root: opts.projectRoot,
          options: opts.options,
        });
        printResult(opts, report, formatTestSmellsReport);
      },
      { supportsJsonOutput: true },
    ),
  );
}
