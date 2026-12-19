import { type Command, Option } from "commander";
import { INSTALL_PRESET_NAMES } from "../../platform/install-presets.js";
import { runAction } from "../../utils/cli-framework.js";
import { updateMcp } from "./mcp.js";
import { update } from "./run.js";

export { update } from "./run.js";

const PRESET_OPTION_DESC =
  "Install preset to re-apply and persist (all, engineer, researcher, marketing)";

export function registerUpdate(program: Command): void {
  const command = program
    .command("update")
    .description("Update skills to latest version from registry")
    .option("-f, --force", "Overwrite user-customized config files")
    .option(
      "--with-new-skills",
      "Also install skills that are new in this release (default: refresh only the skills already installed)",
    )
    .option("--ci", "Run in non-interactive CI mode (skip prompts)")
    .option("-y, --yes", "Skip prompts")
    .option(
      "--allow-downgrade",
      "Replace newer installed assets with this older CLI's release",
    )
    .option("--all", "Create/update all supported project-scoped vendors")
    .option(
      "--vendor <vendors>",
      "Create/update specific vendors (comma-separated, e.g. claude,qwen)",
    )
    .addOption(
      new Option("--preset <name>", PRESET_OPTION_DESC).choices(
        INSTALL_PRESET_NAMES,
      ),
    )
    .action(
      runAction(
        async (options: {
          force?: boolean;
          withNewSkills?: boolean;
          ci?: boolean;
          yes?: boolean;
          allowDowngrade?: boolean;
          all?: boolean;
          vendor?: string;
          preset?: string;
        }) => {
          const globalFlag = program.opts<{ global?: boolean }>().global;
          await update({
            force: options.force,
            withNewSkills: options.withNewSkills,
            ci: options.ci,
            yes: options.yes,
            allowDowngrade: options.allowDowngrade,
            global: globalFlag,
            all: options.all,
            vendor: options.vendor,
            preset: options.preset,
          });
        },
      ),
    );

  command
    .command("mcp")
    .description(
      "Choose browsers (Aside, Chrome DevTools, Firefox DevTools MCP; ego lite CLI)",
    )
    .option("-y, --yes", "Keep saved selection, or use Aside by default")
    .option("--ci", "Run without prompts")
    .option("--all", "Update all supported project-scoped vendors")
    .option("--vendor <vendors>", "Update specific vendors (comma-separated)")
    .addOption(
      new Option("--preset <name>", PRESET_OPTION_DESC).choices(
        INSTALL_PRESET_NAMES,
      ),
    )
    .action(
      runAction(async (_options, subcommand: Command) => {
        await updateMcp(subcommand.optsWithGlobals());
      }),
    );
}
