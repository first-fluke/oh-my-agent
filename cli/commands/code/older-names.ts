import type { Command } from "commander";
import { runAction } from "../../utils/cli-framework.js";
import { registerCheck } from "./command.js";

/**
 * Commands from the time when Serena answered questions about code. Older
 * releases have written them into MCP entries, timers and Git hooks, so they
 * stay. No help names them (INTERNAL_COMMAND_PATHS).
 */
export function registerOlderNames(program: Command): void {
  program
    .command("bridge")
    .description("Start oma-code for an MCP entry that was made for Serena")
    .option("--context <name>", "No longer used")
    .action(
      runAction(async () => {
        const { runOmaCode } = await import("../../io/oma-code-command.js");
        await runOmaCode(["mcp"]);
      }),
    );

  const serena = program
    .command("serena")
    .description("Names from the time before oma-code");

  // Git hooks of projects call this, also as `oma-dart-check`.
  registerCheck(serena);

  // Two timers. This takes them away, and Serena's servers when none is used.
  for (const name of ["daemon:gc", "reap"])
    serena
      .command(name)
      .description("Take away what OMA has set up for Serena")
      .option("--quiet", "Print nothing")
      .option("--watch", "Wait until no server is used any more")
      .action(
        runAction(async (options: { quiet?: boolean; watch?: boolean }) => {
          if (options.watch) {
            const { runSerenaDaemonGcWatch } = await import(
              "../../io/serena-daemon.js"
            );
            await runSerenaDaemonGcWatch();
          }
          const { retireSerena } = await import(
            "../../platform/serena-retirement.js"
          );
          const done = retireSerena();
          if (!options.quiet) for (const line of done) console.log(line);
        }),
      );

  // An older OMA that has just updated itself.
  serena
    .command("handshake")
    .description("Fetch oma-code")
    .action(
      runAction(async () => {
        const { installOmaCode } = await import("../../io/oma-code-install.js");
        await installOmaCode();
      }),
    );
}
