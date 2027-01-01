import { spawnSync } from "node:child_process";
import { mkdirSync } from "node:fs";
import { homedir } from "node:os";
import {
  DEFAULT_AGENTMEMORY_PORT,
  installAgentMemoryService,
  parsePositivePort,
} from "../../platform/agentmemory-service.js";
import {
  createAgentMemoryProvider,
  resolveAgentMemoryEndpoint,
} from "../../state/memory-provider.js";
import type {
  AgentMemoryEndpointConfig,
  MemoryCommandStatus,
  MemoryDaemonResult,
  MemoryServiceResult,
  MemorySetupOptions,
  MemorySetupResult,
} from "../../types/memory.js";
import { controlAgentMemoryDaemon } from "./daemon.js";
import {
  agentMemoryConfigDir,
  agentMemoryEndpointPath,
  endpointFromConfig,
  readEndpointConfig,
  writeEndpointConfig,
} from "./endpoint-config.js";
import { seedAgentMemoryEngineLogLevel } from "./engine-config.js";

const AGENTMEMORY_INSTALL_COMMAND = "bun install -g @agentmemory/agentmemory";
const AGENTMEMORY_START_COMMAND = "agentmemory";

export function defaultAgentMemoryInstaller(): Promise<MemoryCommandStatus> {
  const result = spawnSync(
    "bun",
    ["install", "-g", "@agentmemory/agentmemory"],
    {
      encoding: "utf-8",
      stdio: "inherit",
    },
  );
  return Promise.resolve({
    status: result.status,
    error: result.error?.message,
  });
}

export async function setupAgentMemory(
  args: MemorySetupOptions = {},
): Promise<MemorySetupResult> {
  const homeDir = args.homeDir ?? homedir();
  const configDir = agentMemoryConfigDir(homeDir);
  const endpointPath = agentMemoryEndpointPath(homeDir);
  const port = parsePositivePort(args.port);
  let wroteEndpoint = false;
  let installExitCode: number | null | undefined;
  let installSkipped: boolean | undefined;
  let installError: string | undefined;
  let service: MemoryServiceResult | undefined;
  let daemon: MemoryDaemonResult | undefined;

  const nextConfig: AgentMemoryEndpointConfig | null = args.endpoint
    ? { url: args.endpoint, source: "oma", updatedAt: new Date().toISOString() }
    : port
      ? { port, source: "oma", updatedAt: new Date().toISOString() }
      : null;

  if (!args.dryRun) {
    mkdirSync(configDir, { recursive: true, mode: 0o700 });
    if (nextConfig) {
      writeEndpointConfig(homeDir, nextConfig);
      wroteEndpoint = true;
    }
  }

  // A local engine is about to be installed or started: quiet its log first
  // (see engine-config.ts). A remote endpoint's engine is not ours to tune.
  if (!args.dryRun && !args.endpoint && (args.install || args.start)) {
    seedAgentMemoryEngineLogLevel({
      homeDir,
      env: args.env ?? process.env,
      platform: args.platform ?? process.platform,
    });
  }

  if (args.install) {
    if (args.dryRun) {
      installSkipped = true;
    } else {
      const installResult = await (
        args.installer ?? defaultAgentMemoryInstaller
      )();
      installExitCode = installResult.status;
      installError = installResult.error;
      if (installExitCode !== 0) {
        throw new Error(
          installError ??
            `AgentMemory install failed with exit code ${installExitCode}`,
        );
      }
    }
    if (args.dryRun || installExitCode === 0) {
      service = installAgentMemoryService({
        homeDir,
        platform: args.platform ?? process.platform,
        dryRun: args.dryRun,
        port: port ?? DEFAULT_AGENTMEMORY_PORT,
        runner: args.serviceRunner,
      });
    }
  }

  if (args.start) {
    const startDaemon = args.daemonController ?? controlAgentMemoryDaemon;
    daemon = await startDaemon({
      action: "start",
      homeDir,
      env: args.env,
      port: port ?? DEFAULT_AGENTMEMORY_PORT,
      dryRun: args.dryRun,
    });
  }

  const endpoint =
    endpointFromConfig(nextConfig ?? readEndpointConfig(homeDir) ?? {}) ??
    resolveAgentMemoryEndpoint({ env: args.env, homeDir });
  const provider = createAgentMemoryProvider({
    env: args.env,
    homeDir,
  });
  let status = await provider.status();
  if (args.start && !args.dryRun && !status.reachable) {
    const deadline =
      Date.now() +
      (args.healthTimeoutMs ??
        ((args.platform ?? process.platform) === "win32" ? 60_000 : 15_000));
    while (Date.now() < deadline && !status.reachable) {
      await new Promise((resolve) => setTimeout(resolve, 250));
      status = await provider.status();
    }
  }
  if (args.start && !args.dryRun && !status.reachable) {
    throw new Error(
      `AgentMemory did not become ready: ${status.reason ?? "health check failed"}. Run \`oma memory status\` and \`oma memory setup --start\` to retry.`,
    );
  }

  return {
    homeDir,
    configDir,
    endpointPath,
    endpoint,
    endpointConfigured: endpoint !== null,
    wroteEndpoint,
    dryRun: args.dryRun === true,
    installRequested: args.install === true,
    installExitCode,
    installSkipped,
    installError,
    service,
    startRequested: args.start === true,
    daemon,
    installCommand: AGENTMEMORY_INSTALL_COMMAND,
    startCommand: AGENTMEMORY_START_COMMAND,
    status,
  };
}
