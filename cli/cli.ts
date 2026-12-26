#!/usr/bin/env node
import { createRootProgram, runProgram, VERSION } from "./root-program.js";
import type { CommandSurface } from "./utils/command-surface.js";

const program = createRootProgram();
let commandSurface: CommandSurface | undefined;

/**
 * Register the full command tree. Every command module is imported lazily so
 * the `oma hook run` fast path below never pays their module-evaluation cost.
 * `Promise.all` order determines `--help` listing order.
 */
async function registerFullCli(): Promise<void> {
  const { printDescribe, runAction } = await import("./utils/cli-framework.js");
  const { registerDefaultInstallAction, registerInstall } = await import(
    "./commands/install/command.js"
  );

  registerDefaultInstallAction(program);
  registerInstall(program);

  program
    .command("describe [command-path]")
    .description("Describe CLI commands as JSON for runtime introspection")
    // Accepted like on every other command that prints JSON. It changes
    // nothing, because the answer is always JSON.
    .option("--json", "Output as JSON (the answer is always JSON)")
    .action(
      runAction(
        (commandPath) => {
          printDescribe(
            commandSurface?.help ?? program,
            commandSurface?.describePath(commandPath) ?? commandPath,
          );
        },
        { supportsJsonOutput: true },
      ),
    );

  const registrars = await Promise.all([
    import("./commands/auth-status/command.js").then(
      (m) => m.registerAuthStatus,
    ),
    import("./commands/uninstall/command.js").then((m) => m.registerUninstall),
    import("./commands/update/command.js").then((m) => m.registerUpdate),
    import("./commands/link/command.js").then((m) => m.registerLink),
    import("./commands/intel/command.js").then((m) => m.registerIntelCommand),
    import("./commands/market/index.js").then((m) => m.registerMarketCommand),
    import("./commands/doctor/command.js").then((m) => m.registerDoctor),
    import("./commands/hook/command.js").then((m) => m.registerHook),
    import("./commands/state/emit.js").then((m) => m.registerEmit),
    import("./commands/state/command.js").then((m) => m.registerState),
    import("./commands/profile/command.js").then((m) => m.registerProfile),
    import("./commands/home/command.js").then((m) => m.registerHome),
    import("./commands/goal/command.js").then((m) => m.registerGoal),
    import("./commands/run/command.js").then((m) => m.registerRun),
    import("./commands/stats/command.js").then((m) => m.registerStats),
    import("./commands/retro/command.js").then((m) => m.registerRetro),
    import("./commands/recap/command.js").then((m) => m.registerRecap),
    import("./commands/docs/command.js").then((m) => m.registerDocsCommands),
    import("./commands/emit/command.js").then((m) => m.registerEmitCommand),
    import("./commands/cleanup/command.js").then((m) => m.registerCleanup),
    import("./commands/agent/command.js").then((m) => m.registerAgentCommands),
    import("./commands/model/command.js").then((m) => m.registerModelCommands),
    import("./commands/memory/command.js").then((m) => m.registerMemory),
    import("./commands/verify/command.js").then((m) => m.registerVerify),
    import("./commands/stack/command.js").then((m) => m.registerStack),
    import("./commands/vault/command.js").then((m) => m.registerVault),
    import("./commands/star/command.js").then((m) => m.registerStar),
    import("./commands/visualize/command.js").then((m) => m.registerVisualize),
    import("./commands/search/index.js").then((m) => m.registerSearchCommand),
    import("./commands/skills/command.js").then((m) => m.registerSkillsCommand),
    import("./commands/slide/index.js").then((m) => m.registerSlideCommand),
    import("./commands/scholar/index.js").then((m) => m.registerScholarCommand),
    import("./commands/image/index.js").then((m) => m.registerImageCommand),
    import("./commands/video/index.js").then((m) => m.registerVideoCommand),
    import("./commands/voice/index.js").then((m) => m.registerVoiceCommand),
    import("./commands/code/command.js").then((m) => m.registerCodeCommands),
    import("./commands/code/older-names.js").then((m) => m.registerOlderNames),
    import("./commands/test-smells/command.js").then(
      (m) => m.registerTestSmells,
    ),
    import("./commands/schedule/command.js").then((m) => m.registerSchedule),
    import("./commands/explain/command.js").then(
      (m) => m.registerExplainCommand,
    ),
  ]);
  for (const register of registrars) {
    register(program);
  }

  program
    .command("help")
    .description("Show help information")
    .action(
      runAction(() => {
        program.help();
      }),
    );

  program
    .command("version")
    .description("Show version number")
    .action(
      runAction(() => {
        console.log(VERSION);
      }),
    );
}

// Fast path: `oma hook …` runs on every event of an agent, so only the hook
// slice is registered; any other argv shape (including `oma -g hook`) falls
// through to the full CLI. The published bin entry goes further and loads the
// bundle of cli-hook.ts for it (scripts/write-bin-entry.mjs); this branch is
// for a run of the sources.
// `oma bridge` gets the same treatment for memory rather than latency: it is a
// long-lived stdio proxy that every MCP client session keeps (codex keeps
// several), so the full tree would stay resident in each one all session.
// `oma agent:acp` is the internal ACP driver every agy subagent runs under
// (io/runtime-dispatch/agy-acp.ts). Its argv is agy's own flag set, passed
// verbatim, so it bypasses Commander instead of being registered as a command.
if (process.argv[2] === "agent:acp") {
  const { runAgyAcp } = await import("./io/runtime-dispatch/agy-acp.js");
  process.exitCode = await runAgyAcp(process.argv.slice(3));
} else {
  if (process.argv[2] === "hook" && process.argv[3] !== "probe") {
    const { registerHook } = await import("./commands/hook/command.js");
    registerHook(program);
  } else if (process.argv[2] === "bridge") {
    const { registerOlderNames } = await import(
      "./commands/code/older-names.js"
    );
    registerOlderNames(program);
  } else {
    await registerFullCli();
  }

  await runProgram(program, (surface) => {
    commandSurface = surface;
  });
}
