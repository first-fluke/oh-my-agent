import type { Command } from "commander";
import { runAction } from "../../utils/cli-framework.js";

/** Register `oma code *`, the commands about the program oma-code. */
export function registerCodeCommands(program: Command): void {
  const code = program
    .command("code")
    .description("Set up oma-code, which answers questions about code");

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
}
