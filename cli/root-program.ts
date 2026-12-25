import { Command, Option } from "commander";
import pkg from "./package.json";
import {
  resolveInstallContext,
  setInstallContext,
} from "./platform/install-context.js";
import {
  type CommandSurface,
  createCommandSurface,
} from "./utils/command-surface.js";
import { installPipeSafeConsole } from "./utils/pipe-safe-console.js";

export const VERSION = pkg.version;

/**
 * The root of `oma`: name, version, global options and help. Both entries, the
 * full CLI (cli.ts) and the one of the hooks (cli-hook.ts), build it here and
 * register their commands on it.
 */
export function createRootProgram(): Command {
  installPipeSafeConsole();

  const program = new Command();

  program
    .name("oh-my-agent")
    .description("Multi-Agent Orchestrator for AI IDEs")
    .version(VERSION)
    .option(
      "-g, --global",
      "operate on the OMA global install ($OMA_HOME/.agents, default ~/.oma/.agents)",
    )
    .addOption(
      new Option(
        "--oma-home <path>",
        "Global storage root for OS executors",
      ).hideHelp(),
    )
    .addOption(
      new Option(
        "--oma-state-home <path>",
        "Explicit profile root for OS executors",
      ).hideHelp(),
    )
    .showSuggestionAfterError()
    // The parser still has the names from before the option standard, so its own
    // help would show options that are refused. `--help` shows the valid ones.
    .showHelpAfterError("Run the same command with --help to see its options.")
    .addHelpText(
      "after",
      "\nAliases:\n  oma  Alias for oh-my-agent after global installation.\n",
    );

  program.hook("preAction", () => {
    const opts = program.opts<{
      global?: boolean;
      omaHome?: string;
      omaStateHome?: string;
    }>();
    if (opts.omaHome !== undefined) process.env.OMA_HOME = opts.omaHome;
    if (opts.omaStateHome !== undefined)
      process.env.OMA_STATE_HOME = opts.omaStateHome;
    const ctx = resolveInstallContext({ global: opts.global === true });
    setInstallContext(ctx);
  });

  return program;
}

/**
 * Parse the command line against the commands that are registered on `program`.
 * `onSurface` gets the command surface before a command runs.
 */
export async function runProgram(
  program: Command,
  onSurface?: (surface: CommandSurface) => void,
): Promise<void> {
  const surface = createCommandSurface(program);
  onSurface?.(surface);
  try {
    const argv = process.argv.slice(2);
    if (!surface.showHelp(argv))
      await program.parseAsync(surface.normalize(argv), { from: "user" });
  } catch (error) {
    console.error(error instanceof Error ? error.message : String(error));
    process.exitCode = 1;
  }
}
