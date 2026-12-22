import { existsSync, readdirSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import * as p from "@clack/prompts";
import pc from "picocolors";
import {
  ownedProcessHasLiveMembers,
  stopOwnedProcess,
} from "../../io/owned-process.js";
import { readRegistry, reclaimIdleDaemons } from "../../io/serena-daemon.js";
import {
  type ActivitySignal,
  discoverSerenaRoots,
  selectOrphanedSerenaRoots,
} from "../../io/serena-reaper.js";
import { runPs } from "../../io/serena-reaper-runtime.js";
import {
  forgetSubagentProcess,
  isOwnedOrphan,
  processIsAlive,
  readSubagentProcessRecord,
} from "../../io/subagent-process.js";
import type { CleanupResult } from "../../types/index.js";
import { resolveProjectRoot } from "../../utils/fs-utils.js";

export async function cleanup(dryRun = false, jsonMode = false): Promise<void> {
  const projectRoot = resolveProjectRoot(process.cwd());
  const tmpDir = tmpdir();

  const result: CleanupResult = {
    cleaned: 0,
    skipped: 0,
    details: [],
  };

  const logAction = (msg: string) => {
    result.details.push(dryRun ? `[DRY-RUN] ${msg}` : `[CLEAN] ${msg}`);
    result.cleaned++;
  };

  const logSkip = (msg: string) => {
    result.details.push(`[SKIP] ${msg}`);
    result.skipped++;
  };

  const safeRemove = (targetPath: string) => {
    if (dryRun) return;
    try {
      rmSync(targetPath, { force: true });
    } catch {}
  };

  const isProcessRunning = processIsAlive;

  const killProcess = async (pid: number, stillOwned?: () => boolean) => {
    if (dryRun) return;
    if (!Number.isSafeInteger(pid) || pid <= 1 || (stillOwned && !stillOwned()))
      return;
    try {
      process.kill(pid, "SIGTERM");
    } catch {}
    await new Promise((resolve) => setTimeout(resolve, 1000));
    try {
      if (isProcessRunning(pid) && (!stillOwned || stillOwned())) {
        process.kill(pid, "SIGKILL");
      }
    } catch {}
  };

  try {
    const pidFiles = readdirSync(tmpDir).filter(
      (f) => f.startsWith("subagent-") && f.endsWith(".pid"),
    );

    for (const pidFile of pidFiles) {
      const pidPath = join(tmpDir, pidFile);
      const pidContent = readFileSync(pidPath, "utf-8").trim();

      if (!pidContent) {
        logAction(`Removing empty PID file: ${pidPath}`);
        safeRemove(pidPath);
        continue;
      }

      const pid = /^\d+$/.test(pidContent) ? Number(pidContent) : NaN;
      if (!Number.isSafeInteger(pid) || pid <= 1) {
        logAction(`Removing invalid PID file: ${pidPath}`);
        safeRemove(pidPath);
        continue;
      }

      if (isProcessRunning(pid)) {
        if (!isOwnedOrphan(pidPath, pid, projectRoot)) {
          logSkip(
            `Preserving live process without verified orphan ownership: PID=${pid} (${pidPath})`,
          );
          continue;
        }
        logAction(`Killing orphaned process PID=${pid} (from ${pidPath})`);
        if (!dryRun) {
          const record = readSubagentProcessRecord(pidPath, projectRoot);
          if (!record) continue;
          const stopped = await stopOwnedProcess(record);
          if (!stopped.stopped || isProcessRunning(pid)) {
            logSkip(
              `Unverified termination; preserving ownership: ${stopped.survivingResources.join(", ")} ${stopped.limitations.join(" ")}`,
            );
            continue;
          }
        }
        safeRemove(pidPath);
        if (!dryRun) forgetSubagentProcess(pidPath);
      } else {
        const record = readSubagentProcessRecord(pidPath, projectRoot);
        if (record && ownedProcessHasLiveMembers(record) !== false) {
          logSkip(
            `Preserving process group ownership after leader exit: ${pidPath}`,
          );
          continue;
        }
        logAction(`Removing stale PID file (process gone): ${pidPath}`);
        safeRemove(pidPath);
        if (!dryRun) forgetSubagentProcess(pidPath);
      }
    }
  } catch {}

  try {
    const logFiles = readdirSync(tmpDir).filter(
      (f) => f.startsWith("subagent-") && f.endsWith(".log"),
    );

    for (const logFile of logFiles) {
      const logPath = join(tmpDir, logFile);
      const pidFile = logFile.replace(
        /(?:-failover-\d+)?(?:\.stderr)?\.log$/,
        ".pid",
      );
      const pidPath = join(tmpDir, pidFile);

      if (existsSync(pidPath)) {
        try {
          const pidContent = readFileSync(pidPath, "utf-8").trim();
          const pid = /^\d+$/.test(pidContent) ? Number(pidContent) : NaN;
          if (Number.isSafeInteger(pid) && pid > 1) {
            if (isProcessRunning(pid)) {
              logSkip(`Log file has active process: ${logPath}`);
              continue;
            }
          }
        } catch {}
      }

      logAction(`Removing stale log file: ${logPath}`);
      safeRemove(logPath);
    }
  } catch {}

  // Orphaned Serena language servers: when an MCP client (e.g. claude) exits,
  // its `serena start-mcp-server` reparents to init (ppid === 1) and its LSP
  // children (tsserver/pyright/…, hundreds of MB) keep running with no client.
  // These are pure waste and always safe to reap — the idle-but-live case is
  // handled separately by `oma serena reap` / the reaper scheduler.
  //
  // Bridge daemons are the exception: they are detached on purpose (ppid 1
  // while fully in use), so ppid alone cannot tell them apart. They belong to
  // the daemon registry, whose sweep re-adopts any that fell out of it and
  // stops the idle ones after their grace period; cleanup leaves them to it.
  try {
    if (!dryRun) reclaimIdleDaemons();
    const managed = new Set(
      Object.values(readRegistry()).map((record) => record.pid),
    );
    const noActivity = (): ActivitySignal => ({
      lastActivityMs: 0,
      signalSource: "mtime",
    });
    const roots = discoverSerenaRoots(runPs(), noActivity);
    const orphans = selectOrphanedSerenaRoots(roots).filter(
      (root) => !managed.has(root.pid),
    );
    for (const orphan of orphans) {
      for (const lsp of orphan.lspChildren) {
        logAction(
          `Killing orphaned Serena LSP PID=${lsp.pid} (${lsp.name}, ${lsp.rssMb.toFixed(0)}MB; ${orphan.project})`,
        );
        await killProcess(lsp.pid);
      }
      logAction(
        `Killing orphaned Serena root PID=${orphan.pid} (${orphan.project})`,
      );
      await killProcess(orphan.pid);
    }
  } catch {}

  if (jsonMode) {
    console.log(JSON.stringify(result, null, 2));
    return;
  }

  console.clear();
  p.intro(pc.bgMagenta(pc.white(" 🧹 oh-my-agent cleanup ")));

  if (dryRun) {
    p.note(pc.yellow("Dry-run mode — no changes will be made"), "Mode");
  }

  if (result.details.length > 0) {
    const detailsTable = [
      pc.bold("Cleanup Details"),
      ...result.details.map((d) => {
        if (d.startsWith("[DRY-RUN]")) return pc.yellow(d);
        if (d.startsWith("[CLEAN]")) return pc.green(d);
        return pc.cyan(d);
      }),
    ].join("\n");

    p.note(detailsTable, "Details");
  }

  const summaryTable = [
    pc.bold("Summary"),
    `┌─────────┬────────┐`,
    `│ ${pc.bold("Action")}  │ ${pc.bold("Count")}  │`,
    `├─────────┼────────┤`,
    `│ Cleaned │ ${String(result.cleaned).padEnd(6)} │`,
    `│ Skipped │ ${String(result.skipped).padEnd(6)} │`,
    `└─────────┴────────┘`,
  ].join("\n");

  p.note(summaryTable, "Results");

  if (dryRun) {
    p.outro(pc.yellow("Run without --dry-run to apply changes"));
  } else {
    p.outro(pc.green("Cleanup complete!"));
  }
}
