import {
  cpSync,
  type Dirent,
  existsSync,
  mkdirSync,
  readdirSync,
  rmSync,
  statSync,
} from "node:fs";
import { homedir } from "node:os";
import { isAbsolute, join, relative } from "node:path";
import {
  agentMemoryBackupDir,
  agentMemoryConfigDir,
  OMA_AGENTMEMORY_BACKUPS_DIR,
  OMA_AGENTMEMORY_PID_FILE,
} from "../../io/agentmemory/endpoint-config.js";
import { agentMemoryDataDir } from "../../io/agentmemory/engine-config.js";
import { defaultServiceCommandRunner } from "../../platform/os-service.js";
import type {
  MemoryMaintainCommandResult,
  MemoryMaintainOptions,
  MemoryMaintainResult,
  MemoryServiceCommandRunner,
} from "../../types/memory.js";

const DEFAULT_BACKUP_KEEP = 5;
const OMA_AGENTMEMORY_BACKUP_PREFIX = "oma-agentmemory-";
const BACKUP_DATA_DIR = "data-dir";

function parseNonNegativeInteger(
  value: number | string | undefined,
  fallback: number,
): number {
  if (value === undefined) return fallback;
  const parsed = typeof value === "number" ? value : Number(value);
  if (!Number.isInteger(parsed) || parsed < 0) {
    throw new Error(`invalid keep count: ${value}`);
  }
  return parsed;
}

function timestampSlug(now = new Date()): string {
  return now.toISOString().replace(/[:.]/g, "-");
}

function isInsidePath(path: string, parent: string): boolean {
  const child = relative(parent, path);
  return child === "" || (!child.startsWith("..") && !isAbsolute(child));
}

/**
 * Folders that hold AgentMemory state: the config folder, and the data folder
 * when AgentMemory keeps its store elsewhere. `to` is the place in the backup.
 */
function storageFolders(
  configDir: string,
  dataDir: string,
): Array<{ from: string; to: string }> {
  const folders = [{ from: configDir, to: "." }];
  if (!isInsidePath(dataDir, configDir))
    folders.push({ from: dataDir, to: BACKUP_DATA_DIR });
  return folders.filter(({ from }) => existsSync(from));
}

function backupEntries(dir: string, configDir: string): Dirent[] {
  const skipped = [OMA_AGENTMEMORY_BACKUPS_DIR, OMA_AGENTMEMORY_PID_FILE].map(
    (name) => join(configDir, name),
  );
  return readdirSync(dir, { withFileTypes: true }).filter(
    (entry) => !skipped.includes(join(dir, entry.name)),
  );
}

function listFiles(dir: string, configDir: string): string[] {
  return backupEntries(dir, configDir).flatMap((entry) => {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) return listFiles(path, configDir);
    return entry.isFile() ? [path] : [];
  });
}

function listBackups(
  backupDir: string,
): Array<{ path: string; mtimeMs: number }> {
  if (!existsSync(backupDir)) return [];
  return readdirSync(backupDir)
    .filter((name) => name.startsWith(OMA_AGENTMEMORY_BACKUP_PREFIX))
    .map((name) => {
      const path = join(backupDir, name);
      return { path, mtimeMs: statSync(path).mtimeMs };
    })
    .sort((a, b) => b.mtimeMs - a.mtimeMs || b.path.localeCompare(a.path));
}

function runCommand(
  runner: MemoryServiceCommandRunner,
  bin: string,
  args: string[],
): MemoryMaintainCommandResult {
  const result = runner({ bin, args });
  return {
    command: [bin, ...args].join(" "),
    status: result.status,
    error: result.error,
  };
}

export function maintainAgentMemory(
  args: MemoryMaintainOptions,
): MemoryMaintainResult {
  const homeDir = args.homeDir ?? homedir();
  const configDir = agentMemoryConfigDir(homeDir);
  const dataDir = agentMemoryDataDir({
    homeDir,
    env: args.env ?? process.env,
    platform: args.platform ?? process.platform,
  });
  const folders = storageFolders(configDir, dataDir);
  const backupDir = agentMemoryBackupDir(homeDir);
  const keep = parseNonNegativeInteger(args.keep, DEFAULT_BACKUP_KEEP);
  const dryRun = args.dryRun === true;
  const runner =
    args.runner ?? ((command) => defaultServiceCommandRunner(command, 0));
  let backupPath: string | undefined;
  let copiedFiles = 0;
  let prunedBackups: string[] = [];
  let vacuumTargets: string[] = [];
  let vacuumResults: MemoryMaintainCommandResult[] = [];
  let message: string;

  if (args.action === "backup") {
    copiedFiles = folders.flatMap(({ from }) =>
      listFiles(from, configDir),
    ).length;
    backupPath = join(
      backupDir,
      `${OMA_AGENTMEMORY_BACKUP_PREFIX}${timestampSlug()}`,
    );
    if (folders.length === 0) {
      message = "AgentMemory storage does not exist; nothing to backup";
    } else if (dryRun) {
      message = "AgentMemory backup would be created";
    } else {
      for (const { from, to } of folders) {
        const target = join(backupPath, to);
        mkdirSync(target, { recursive: true, mode: 0o700 });
        for (const { name } of backupEntries(from, configDir))
          cpSync(join(from, name), join(target, name), { recursive: true });
      }
      message = "AgentMemory backup created";
    }
  } else if (args.action === "prune") {
    const backups = listBackups(backupDir);
    prunedBackups = backups.slice(keep).map((backup) => backup.path);
    if (!dryRun) {
      for (const path of prunedBackups)
        rmSync(path, { recursive: true, force: true });
    }
    message =
      prunedBackups.length === 0
        ? "No AgentMemory backups to prune"
        : dryRun
          ? "AgentMemory backups would be pruned"
          : "AgentMemory backups pruned";
  } else if (args.action === "vacuum") {
    vacuumTargets = folders
      .flatMap(({ from }) => listFiles(from, configDir))
      .filter((path) => /\.(db|sqlite|sqlite3)$/i.test(path))
      .sort();
    if (!dryRun) {
      vacuumResults = vacuumTargets.map((target) =>
        runCommand(runner, "sqlite3", [target, "VACUUM;"]),
      );
    }
    message =
      vacuumTargets.length === 0
        ? "No SQLite files found; the current AgentMemory store needs no vacuum"
        : dryRun
          ? "AgentMemory SQLite files would be vacuumed"
          : "AgentMemory SQLite vacuum completed";
  } else {
    throw new Error(`invalid AgentMemory maintain action: ${args.action}`);
  }

  return {
    action: args.action,
    homeDir,
    configDir,
    dataDir,
    backupDir,
    backupPath,
    copiedFiles,
    prunedBackups,
    vacuumTargets,
    vacuumResults,
    keep,
    dryRun,
    message,
  };
}
