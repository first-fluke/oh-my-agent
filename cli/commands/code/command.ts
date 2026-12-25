import type { Command } from "commander";
import {
  addOutputOptions,
  printResult,
  runAction,
} from "../../utils/cli-framework.js";
import { integerOption } from "../../utils/option-parsers.js";

/** Register `oma code *`: what OMA says about code, and the program oma-code. */
export function registerCodeCommands(program: Command): void {
  const code = program
    .command("code")
    .description(
      "Find the code to refactor first, and set up oma-code, which answers questions about code",
    );

  addOutputOptions(
    code
      .command("hotspots [path]")
      .description("Rank the code files that change often and are complex")
      .option("--limit <n>", "Number of files to print", integerOption, 30),
  ).action(
    runAction(
      async (path, options) => {
        const { findHotspots, formatHotspots } = await import("./hotspots.js");
        const hotspots = await findHotspots(path ?? ".", options.limit);
        printResult(options, hotspots, formatHotspots);
      },
      { supportsJsonOutput: true },
    ),
  );

  code
    .command("install")
    .description("Fetch the oma-code of this OMA version and its compilers")
    .action(
      runAction(async () => {
        const { installOmaCode } = await import("../../io/oma-code-install.js");
        await installOmaCode((message) => console.log(message));
        console.log("oma-code is installed.");
      }),
    );

  registerCheck(code);
}

export function registerCheck(group: Command): void {
  group
    .command("check")
    .description("Analyze a Dart package with the project's Dart SDK")
    .option(
      "--project <path>",
      "Package relative to the repository root",
      "apps/mobile",
    )
    .option("--dart-sdk <path>", "Take this Dart executable")
    .option("--timeout <seconds>", "Limit for each question", "60")
    .option("--staged", "Reject analysis inputs that differ from the Git index")
    .action(async (options) => {
      const { checkDart } = await import("./check.js");
      process.exitCode = await checkDart(options);
    });
}
