import { homedir } from "node:os";
import { controlAgentMemoryDaemon } from "../../io/agentmemory/daemon.js";
import {
  portFromEndpointConfig,
  readEndpointConfig,
} from "../../io/agentmemory/endpoint-config.js";
import {
  DEFAULT_AGENTMEMORY_PORT,
  parsePositivePort,
} from "../../platform/agentmemory-service.js";
import { defaultServiceCommandRunner } from "../../platform/os-service.js";
import type {
  MemoryDaemonResult,
  MemoryMaintainResult,
  MemoryUpgradeOptions,
  MemoryUpgradeResult,
} from "../../types/memory.js";
import { maintainAgentMemory } from "./maintain.js";

export const AGENTMEMORY_UPGRADE_COMMAND =
  "bun update -g @agentmemory/agentmemory";

export async function upgradeAgentMemory(
  args: MemoryUpgradeOptions = {},
): Promise<MemoryUpgradeResult> {
  const homeDir = args.homeDir ?? homedir();
  const env = args.env ?? process.env;
  // A package install can take minutes: no time limit.
  const runner =
    args.runner ?? ((command) => defaultServiceCommandRunner(command, 0));
  const configuredPort =
    parsePositivePort(args.port) ??
    portFromEndpointConfig(readEndpointConfig(homeDir)) ??
    DEFAULT_AGENTMEMORY_PORT;
  const dryRun = args.dryRun === true;

  const stop = await controlAgentMemoryDaemon({
    action: "stop",
    homeDir,
    env,
    bin: args.bin,
    dryRun,
  });
  const startDaemon = () =>
    controlAgentMemoryDaemon({
      action: "start",
      homeDir,
      env,
      bin: args.bin,
      port: configuredPort,
    });
  let backup: MemoryMaintainResult;
  try {
    backup = maintainAgentMemory({ action: "backup", homeDir, env, dryRun });
  } catch (error) {
    // No backup, no upgrade: bring the stopped daemon back and report.
    if (!dryRun) await startDaemon().catch(() => undefined);
    throw error;
  }

  let upgradeExitCode: number | null | undefined;
  let upgradeError: string | undefined;
  let start: MemoryDaemonResult | undefined;
  let status = stop.status;
  let message = dryRun
    ? "AgentMemory upgrade would stop, backup, update, start, and health-check"
    : "AgentMemory upgrade completed";

  if (!dryRun) {
    const upgrade = runner({
      bin: "bun",
      args: ["update", "-g", "@agentmemory/agentmemory"],
    });
    upgradeExitCode = upgrade.status;
    upgradeError = upgrade.error;

    start = await startDaemon();
    status = start.status;

    if (upgrade.status === 0) {
      message = status.reachable
        ? "AgentMemory upgrade completed"
        : "AgentMemory upgraded but health check failed";
    } else {
      message = status.reachable
        ? "AgentMemory upgrade failed; restarted existing installation"
        : "AgentMemory upgrade failed and restart health check failed";
    }
  }

  return {
    homeDir,
    dryRun,
    stop,
    backup,
    upgradeCommand: AGENTMEMORY_UPGRADE_COMMAND,
    upgradeExitCode,
    upgradeError,
    start,
    status,
    message,
  };
}
