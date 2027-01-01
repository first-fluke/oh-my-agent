import { type Command, Option } from "commander";
import { PROVIDER_CHOICES } from "../../../../packages/providers/choices.js";
import { PRESETS } from "../../constants/index.js";
import { INSTALL_PRESET_NAMES } from "../../platform/install-presets.js";
import { createSearchProviderRegistry } from "../../platform/search-providers.js";
import { runAction } from "../../utils/cli-framework.js";
import type { InstallOptions } from "./environment.js";
import { install } from "./run.js";

export { install } from "./run.js";

const YES_FLAG_DESC =
  "Skip prompts and use defaults (also honors OMA_YES=1 and CI=true)";

/** Role bundles first; legacy skill-only presets stay accepted. */
const PRESET_CHOICES = [
  ...INSTALL_PRESET_NAMES,
  ...Object.keys(PRESETS).filter(
    (name) => !(INSTALL_PRESET_NAMES as readonly string[]).includes(name),
  ),
];

/** Root-level `-y/--yes` is defined once on `program`; read it for subcommands too. */
export function resolveInstallYesFlag(
  program: Command,
  actionOpts?: { yes?: boolean },
): boolean {
  return Boolean(actionOpts?.yes ?? program.opts<{ yes?: boolean }>().yes);
}

export function registerInstall(program: Command): void {
  program
    .command("install")
    .description("Install oh-my-agent skills and configurations")
    .addOption(
      new Option(
        "--target <name>",
        "Installation target (default: project; grok-bot installs shared Bot skills only)",
      ).choices(["project", "grok-bot"]),
    )
    .option(
      "--workflows-dir <path>",
      "Grok Bot skill library (default: ~/agent-data/workflows; requires --target grok-bot)",
    )
    .addOption(
      new Option(
        "--preset <name>",
        "Skill preset; default: all with --yes/CI. Role bundles all, engineer, researcher, marketing, plus legacy skill presets; overrides the interactive prompts",
      ).choices(PRESET_CHOICES),
    )
    .addOption(
      new Option(
        "--web-search <provider>",
        "Web search provider (default: native; retains saved choice)",
      ).choices(
        createSearchProviderRegistry()
          .list("web")
          .map((provider) => provider.id),
      ),
    )
    .addOption(
      new Option(
        "--code-intelligence <provider>",
        "Code intelligence defaults to oma-code in every preset and retains saved choices. Install Serena or Gortex (experimental) separately on PATH.",
      ).choices(PROVIDER_CHOICES.code_intelligence),
    )
    .addOption(
      new Option(
        "--semantic-memory <provider>",
        "Semantic memory provider (default: Agent Memory; retains saved choice)",
      ).choices(["agentmemory", "honcho", "none"]),
    )
    .option(
      "--honcho-url <url>",
      "Honcho API origin (new connection: http://127.0.0.1:8000)",
    )
    .option(
      "--honcho-workspace <id>",
      "Honcho workspace ID (new connection: oma)",
    )
    .action(
      runAction(async (opts: InstallOptions) => {
        await install({ ...opts, yes: resolveInstallYesFlag(program, opts) });
      }),
    );
}

export function registerDefaultInstallAction(program: Command): void {
  program.option("-y, --yes", YES_FLAG_DESC).action(
    runAction(async (opts: { yes?: boolean }) => {
      await install({ yes: resolveInstallYesFlag(program, opts) });
    }),
  );
}
