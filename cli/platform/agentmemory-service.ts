import { spawnSync } from "node:child_process";
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import type {
  MemoryServiceOptions,
  MemoryServicePresence,
  MemoryServiceResult,
  MemoryServiceUninstallOptions,
} from "../types/memory.js";
import { foreignHomeReason } from "../utils/account-home.js";
import { stableExecutable } from "../utils/stable-node.js";
import {
  AGENTMEMORY_SERVICE,
  agentMemoryServicePath,
  renderLaunchdService,
  renderSystemdService,
  renderWindowsTaskXml,
  windowsTaskUserId,
} from "./agentmemory/service-files.js";
import { WINDOWS_NO_CONSOLE } from "./oma-invocation.js";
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

export type SchtasksRunner = (args: string[]) => {
  status: number | null;
  stdout: string;
};

const runSchtasks: SchtasksRunner = (args) => {
  const { status, stdout } = spawnSync("schtasks", args, {
    encoding: "utf-8",
    timeout: 10_000,
    windowsHide: true,
  });
  return { status, stdout: stdout ?? "" };
};

/**
 * Make an installed Windows task start AgentMemory without a window. Only the
 * definition changes: a running server keeps running, and none is started.
 * Returns the task file when it was updated.
 */
export function hideAgentMemoryTaskWindow(
  args: { homeDir?: string; run?: SchtasksRunner } = {},
): string | undefined {
  const run = args.run ?? runSchtasks;
  const homeDir = args.homeDir ?? homedir();
  const file = agentMemoryServicePath(homeDir, "win32");
  if (!file || !existsSync(file)) return undefined;
  if (!args.run && foreignHomeReason(homeDir)) return undefined;
  const before = readFileSync(file, "utf8");
  const [conhost, ...options] = WINDOWS_NO_CONSOLE;
  // The two commands earlier versions registered. The rest of the task stays:
  // its PATH and port are the ones chosen at installation.
  const after = before.replace(
    /<Command>(cmd|powershell\.exe)<\/Command>(\s*)<Arguments>/,
    (_, command: string, gap: string) =>
      `<Command>${conhost}</Command>${gap}<Arguments>${[...options, command].join(" ")} `,
  );
  if (after === before) return undefined;

  // Registering would bring back a task the user removed or switched off.
  const name = ["/tn", AGENTMEMORY_SERVICE.task];
  const current = run(["/query", ...name, "/xml"]);
  if (current.status !== 0 || /<Enabled>false</.test(current.stdout))
    return undefined;

  writeFileSync(file, after);
  if (run(["/create", ...name, "/xml", file, "/f"]).status === 0) return file;
  // The next update tries again.
  writeFileSync(file, before);
  return undefined;
}
