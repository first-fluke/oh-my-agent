import * as p from "@clack/prompts";
import pc from "picocolors";
import { controlAgentMemoryDaemon } from "../../io/agentmemory/daemon.js";
import { setupAgentMemory } from "../../io/agentmemory/setup.js";
import { ensureMemorySchema } from "../../io/memory.js";
import {
  installAgentMemoryService,
  uninstallAgentMemoryService,
} from "../../platform/agentmemory-service.js";
import { createMemoryProvider } from "../../state/semantic-memory.js";
import type {
  MemoryDaemonResult,
  MemoryGcOptions,
  MemoryImportOptions,
  MemoryMaintainOptions,
  MemoryServiceOptions,
  MemorySetupOptions,
  MemoryUpgradeOptions,
} from "../../types/memory.js";
import { garbageCollectLocalState } from "./gc.js";
import { importAgentMemory } from "./import.js";
import { maintainAgentMemory } from "./maintain.js";
import { drainMemoryRetryQueue } from "./retry-drain.js";
import { upgradeAgentMemory } from "./upgrade.js";

/** Print the result as JSON, or a note with the lines that apply. */
function show(
  json: boolean,
  result: object,
  title: string,
  lines: unknown[],
): void {
  if (json) console.log(JSON.stringify(result, null, 2));
  else p.note(lines.filter(Boolean).join("\n"), title);
}

const yesNo = (value: boolean, no = "no") => (value ? pc.green("yes") : no);

const block = (title: string, items: string[]) =>
  items.length > 0 &&
  `${title}:\n${items.map((item) => `  ${item}`).join("\n")}`;

const endpointLine = (endpoint: string | null) =>
  `Endpoint: ${endpoint ? pc.cyan(endpoint) : pc.yellow("(not configured)")}`;

const DRY_RUN = pc.dim("Dry run: files unchanged");

export async function initMemory(
  json: boolean,
  { force }: { force?: boolean },
): Promise<void> {
  const cwd = process.cwd();
  const result = ensureMemorySchema(cwd, { force });

  if (json) {
    console.log(JSON.stringify(result, null, 2));
    return;
  }

  console.clear();
  p.intro(pc.bgMagenta(pc.white(" 🧠 oh-my-agent memory init ")));

  const summaryLines = [
    `Memories dir: ${pc.cyan(result.memoriesDir)}`,
    `Session ID: ${pc.cyan(result.sessionId)}`,
    "",
    pc.bold("Created:"),
    result.created.length > 0
      ? result.created.map((f) => `  + ${f}`).join("\n")
      : "  (none)",
    "",
    pc.bold("Updated:"),
    result.updated.length > 0
      ? result.updated.map((f) => `  ~ ${f}`).join("\n")
      : "  (none)",
    "",
    pc.bold("Skipped:"),
    result.skipped.length > 0
      ? result.skipped.map((f) => `  - ${f}`).join("\n")
      : "  (none)",
  ].join("\n");

  p.note(summaryLines, "Memory Schema");
  p.outro(pc.green("Memory schema ready!"));
}

export async function printAgentMemoryStatus(json: boolean): Promise<void> {
  const status = await createMemoryProvider().status();
  show(json, status, status.provider, [
    `Status: ${status.reachable ? pc.green("reachable") : pc.red("offline")}`,
    status.endpoint && `Endpoint: ${pc.cyan(status.endpoint)}`,
    status.version && `Version: ${pc.cyan(status.version)}`,
    status.reason && `Reason: ${status.reason}`,
  ]);
}

export async function printAgentMemorySetup(
  json: boolean,
  args: MemorySetupOptions,
): Promise<void> {
  const result = await setupAgentMemory(args);
  const { daemon, service } = result;
  const installState = result.installSkipped
    ? pc.yellow("skipped")
    : result.installExitCode === 0
      ? pc.green("ok")
      : pc.red(String(result.installExitCode ?? "unknown"));
  const serviceState = service?.wroteFile
    ? pc.green("installed")
    : pc.yellow(service?.dryRun ? "preview" : "not written");
  show(json, result, "AgentMemory setup", [
    `Config dir: ${pc.cyan(result.configDir)}`,
    `Endpoint file: ${pc.cyan(result.endpointPath)}`,
    endpointLine(result.endpoint),
    `Wrote endpoint: ${yesNo(result.wroteEndpoint)}`,
    result.dryRun && DRY_RUN,
    `Install: ${pc.cyan(result.installCommand)}`,
    result.installRequested && `Install result: ${installState}`,
    service?.servicePath && `Service: ${pc.cyan(service.servicePath)}`,
    service?.servicePath && `Service file: ${serviceState}`,
    `Start: ${pc.cyan(result.startCommand)}`,
    daemon?.startedPid && `Started PID: ${daemon.startedPid}`,
    daemon?.message,
    result.status.reason && `Status: ${result.status.reason}`,
  ]);
}

export async function printAgentMemoryDaemon(
  json: boolean,
  args: {
    action: MemoryDaemonResult["action"];
    port?: string;
    dryRun?: boolean;
  },
): Promise<void> {
  const result = await controlAgentMemoryDaemon(args);
  const owner = result.ownedProcessRunning ? "running" : "not running";
  show(json, result, `AgentMemory daemon: ${args.action}`, [
    endpointLine(result.endpoint),
    `Reachable: ${yesNo(result.status.reachable, pc.red("no"))}`,
    result.startedPid && `Started PID: ${result.startedPid}`,
    result.stoppedPid && `Stopped PID: ${result.stoppedPid}`,
    result.ownedPid && `OMA-owned PID: ${result.ownedPid} (${owner})`,
    result.attemptedFallbackStop &&
      `Fallback stop exit: ${result.fallbackStopCode ?? "unknown"}`,
    result.message,
    result.status.reason && `Reason: ${result.status.reason}`,
  ]);
}

export function printAgentMemoryService(
  json: boolean,
  action: "install" | "uninstall",
  args: MemoryServiceOptions,
): void {
  const install = action === "install";
  const result = install
    ? installAgentMemoryService(args)
    : uninstallAgentMemoryService(args);
  show(json, result, `AgentMemory service: ${action}`, [
    `Platform: ${result.platform}`,
    result.servicePath && `Path: ${pc.cyan(result.servicePath)}`,
    install
      ? `Wrote file: ${yesNo(result.wroteFile)}`
      : `Removed file: ${yesNo(result.removedFile)}`,
    install && `Activated: ${yesNo(result.activated)}`,
    block("Commands", result.commands),
    result.commandError && `Error: ${pc.red(result.commandError)}`,
    result.supported ? pc.yellow(result.message) : pc.red(result.message),
    install && result.content && `\n${result.content.trimEnd()}`,
  ]);
}

export function printAgentMemoryMaintain(
  json: boolean,
  args: MemoryMaintainOptions,
): void {
  const result = maintainAgentMemory(args);
  show(json, result, `AgentMemory maintain: ${args.action}`, [
    `Config dir: ${pc.cyan(result.configDir)}`,
    `Data dir: ${pc.cyan(result.dataDir)}`,
    `Backup dir: ${pc.cyan(result.backupDir)}`,
    result.backupPath && `Backup path: ${pc.cyan(result.backupPath)}`,
    result.copiedFiles && `Copied files: ${result.copiedFiles}`,
    block("Pruned backups", result.prunedBackups),
    block("SQLite files", result.vacuumTargets),
    block(
      "Commands",
      result.vacuumResults.map(
        ({ command, status, error }) =>
          `${command} -> ${status ?? "unknown"}${error ? ` (${error})` : ""}`,
      ),
    ),
    result.dryRun && DRY_RUN,
    result.message,
  ]);
  if (result.vacuumResults.some((item) => item.status !== 0))
    process.exitCode = 1;
}

export function printMemoryGc(json: boolean, args: MemoryGcOptions): void {
  const result = garbageCollectLocalState(args);
  show(json, result, "Memory GC: project-local stores", [
    `Scope: ${pc.cyan(result.scope)}`,
    `Sessions: pruned ${result.prunedSessions.length}, kept ${result.keptSessions} (keep ${result.keep})`,
    result.prunedOrphanSessions.length > 0 &&
      `Orphaned sessions (project removed): pruned ${result.prunedOrphanSessions.length}`,
    result.prunedRunFiles.length > 0 &&
      `Copies and snapshots of old agent runs: pruned ${result.prunedRunFiles.length}`,
    `Serena: pruned ${result.prunedSerena.length}, kept ${result.keptSerena} (max-age ${result.maxAgeDays}d)`,
    block("Pruned sessions", result.prunedSessions),
    block("Pruned Serena files", result.prunedSerena),
    result.dryRun && DRY_RUN,
    result.message,
  ]);
}

export async function printAgentMemoryUpgrade(
  json: boolean,
  args: MemoryUpgradeOptions,
): Promise<void> {
  const result = await upgradeAgentMemory(args);
  const { upgradeExitCode: exit, status } = result;
  show(json, result, "AgentMemory upgrade", [
    `Command: ${pc.cyan(result.upgradeCommand)}`,
    `Backup: ${result.backup.backupPath ? pc.cyan(result.backup.backupPath) : pc.yellow("(none)")}`,
    `Stop reachable: ${yesNo(result.stop.status.reachable, pc.yellow("no"))}`,
    exit !== undefined &&
      `Upgrade exit: ${exit === 0 ? pc.green("0") : pc.red(String(exit))}`,
    result.upgradeError && `Upgrade error: ${pc.red(result.upgradeError)}`,
    result.start?.startedPid && `Started PID: ${result.start.startedPid}`,
    `Health: ${status.reachable ? pc.green("reachable") : pc.red("offline")}`,
    status.version && `Version: ${pc.cyan(status.version)}`,
    status.reason && `Reason: ${status.reason}`,
    result.dryRun && DRY_RUN,
    result.message,
  ]);
  if (!result.dryRun && (exit !== 0 || !status.reachable)) process.exitCode = 1;
}

export async function printMemoryRetryDrain(
  json: boolean,
  args: { dryRun?: boolean },
): Promise<void> {
  const result = await drainMemoryRetryQueue(args);
  show(json, result, "Retry queue", [
    `Path: ${pc.cyan(result.retryPath)}`,
    `Total: ${result.total}`,
    `Drained: ${pc.green(String(result.drained))}`,
    `Retained: ${pc.yellow(String(result.retained))}`,
    result.invalid > 0 && `Invalid: ${pc.red(String(result.invalid))}`,
    result.dryRun && pc.dim("Dry run: retry file unchanged"),
  ]);
}

export async function printAgentMemoryImport(
  json: boolean,
  args: MemoryImportOptions,
): Promise<void> {
  const result = await importAgentMemory(args);
  const day = (time: number) => pc.cyan(new Date(time).toISOString());
  show(json, result, "AgentMemory import", [
    `Source: ${pc.cyan(result.source)}`,
    `Window: ${day(result.start)} - ${day(result.end)}`,
    `Total turns: ${result.total}`,
    `Imported: ${pc.green(String(result.imported))}`,
    `Other or unknown project: ${result.skipped}`,
    `Failed/retained: ${result.failed > 0 ? pc.yellow(String(result.failed)) : "0"}`,
    result.partial && pc.yellow("Partial coverage warning"),
    ...result.warnings.map((warning) => `Warning: ${warning}`),
    result.dryRun && pc.dim("Dry run: AgentMemory unchanged"),
  ]);
}
