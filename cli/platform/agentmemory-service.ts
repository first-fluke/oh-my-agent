import type {
  MemoryServiceOptions,
  MemoryServicePresence,
  MemoryServiceResult,
  MemoryServiceUninstallOptions,
} from "../types/memory.js";
import { stableExecutable } from "../utils/stable-node.js";
import {
  AGENTMEMORY_SERVICE,
  renderLaunchdService,
  renderSystemdService,
  renderWindowsTaskXml,
  windowsTaskUserId,
} from "./agentmemory/service-files.js";
import {
  installOsService,
  osServicePresence,
  uninstallOsService,
} from "./os-service.js";

export const DEFAULT_AGENTMEMORY_PORT = 3111;

export function parsePositivePort(
  value: number | string | undefined,
): number | null {
  if (value === undefined) return null;
  const port = typeof value === "number" ? value : Number(value);
  if (!Number.isInteger(port) || port < 1 || port > 65535) {
    throw new Error(`invalid AgentMemory port: ${value}`);
  }
  return port;
}

export function getAgentMemoryServicePresence(
  args: { homeDir?: string; platform?: NodeJS.Platform } = {},
): MemoryServicePresence {
  return osServicePresence(AGENTMEMORY_SERVICE, args);
}

export function installAgentMemoryService(
  args: MemoryServiceOptions = {},
): MemoryServiceResult {
  const port = parsePositivePort(args.port) ?? DEFAULT_AGENTMEMORY_PORT;
  const executable = args.executable
    ? stableExecutable(args.executable)
    : undefined;
  return installOsService(
    AGENTMEMORY_SERVICE,
    (homeDir, platform) => {
      const spec = {
        homeDir,
        port,
        executable,
        runtimePath: args.runtimePath,
      };
      if (platform === "darwin") return [renderLaunchdService(spec)];
      if (platform === "linux") return [renderSystemdService(spec)];
      return [renderWindowsTaskXml({ ...spec, userId: windowsTaskUserId() })];
    },
    args,
  );
}

export function uninstallAgentMemoryService(
  args: MemoryServiceUninstallOptions = {},
): MemoryServiceResult {
  return uninstallOsService(AGENTMEMORY_SERVICE, args);
}
