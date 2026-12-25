/**
 * Migration 044: Repoint OMA background jobs at a stable Node and OMA entry.
 *
 * Jobs OMA registered with launchd (`dev.oma.*` schedules, agentmemory, the
 * Serena reaper / daemon GC) and systemd user units embedded the realpath of
 * the Node current at creation, e.g. `…/mise/installs/node/26.13.0/bin/node`,
 * both as the program and in `PATH`. Once that patch is removed the job can no
 * longer start. Rewrite those paths to the version manager's stable entry
 * (mise shims or major symlink, asdf/nodenv/volta shims, fnm default alias,
 * nvm `current`) and reload the job so launchd/systemd picks the change up.
 * The same applies to the CLI entry script (`…/lib/node_modules/oh-my-agent/…`,
 * mise npm backend `installs/npm-oh-my-agent/<ver>/…`): `node <entry>` becomes
 * the stable `oma` bin (shims) when one exists.
 *
 * Idempotent: a stable path never matches a versioned layout. Windows Task
 * Scheduler jobs are re-registered here (Serena reaper and daemon GC) or by the
 * schedule sync `oma update` runs after migrations (agent schedules). The
 * AgentMemory task only gets a start without a window.
 */
import { execFileSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { basename, join } from "node:path";
import { hideAgentMemoryTaskWindow } from "../../platform/agentmemory-service.js";
import {
  daemonGcServicePath,
  ensureSerenaDaemonGcService,
} from "../../platform/serena-daemon-gc-service.js";
import {
  renderSerenaReaperWindowsTaskXml,
  serenaReaperServicePath,
} from "../../platform/serena-reaper/service-files.js";
import { installSerenaReaperService } from "../../platform/serena-reaper-service.js";
import { foreignHomeReason } from "../../utils/account-home.js";
import {
  isVersionedOmaEntry,
  type StableNodeOptions,
  stableExecutable,
  stableOmaEntry,
  stablePathEntries,
} from "../../utils/stable-node.js";
import type { Migration } from "./index.js";

const PATH_TOKEN = /(?:\/[^\s"'<>:=;]+)+/g;
// `<string>node</string><string>script</string>` (launchd) and
// `"node" "script"` (systemd ExecStart): a launcher plus its entry script.
const PLIST_PAIR =
  /<string>(\/[^<]+)<\/string>(\s*)<string>(\/[^<]+)<\/string>/g;
const QUOTED_PAIR = /"(\/[^"]+)"(\s+)"(\/[^"]+)"/g;

/**
 * Rewrite every absolute path token that sits in a versioned Node or OMA
 * folder. A `node <entry>` launcher collapses to the stable `oma` bin when one
 * exists; otherwise Node and the entry are mapped to their stable paths.
 */
export function rewriteVersionedNodePaths(
  text: string,
  options: StableNodeOptions = {},
): string {
  const collapse = (
    whole: string,
    _node: string,
    _gap: string,
    entry: string,
    open: string,
    close: string,
  ) => {
    const { bin } = stableOmaEntry(entry, options);
    return bin ? `${open}${bin}${close}` : whole;
  };
  return text
    .replace(PLIST_PAIR, (whole, node, gap, entry) =>
      collapse(whole, node, gap, entry, "<string>", "</string>"),
    )
    .replace(QUOTED_PAIR, (whole, node, gap, entry) =>
      collapse(whole, node, gap, entry, '"', '"'),
    )
    .replace(PATH_TOKEN, (token) => {
      if (isVersionedOmaEntry(token)) {
        return stableOmaEntry(token, options).script ?? token;
      }
      const file = stableExecutable(token, options);
      if (file !== token) return file;
      const dirs = stablePathEntries(token, options);
      return dirs.length === 1 && dirs[0] === token ? token : dirs.join(":");
    });
}

export interface JobFileRewriteDeps {
  homeDir: string;
  platform: NodeJS.Platform;
  uid?: number;
  options?: StableNodeOptions;
  /** Reload one rewritten job; failures are best-effort. */
  reload?: (job: {
    kind: "launchd" | "systemd";
    label: string;
    file: string;
  }) => void;
  /** Windows: re-register Task Scheduler jobs OMA owns. Defaults to the real installers. */
  repairWindows?: (homeDir: string) => string[];
}

function listMatching(dir: string, test: (name: string) => boolean): string[] {
  try {
    return readdirSync(dir)
      .filter(test)
      .map((name) => join(dir, name));
  } catch {
    return [];
  }
}

function defaultReload(uid: number) {
  return (job: { kind: string; label: string; file: string }): void => {
    try {
      if (job.kind === "launchd") {
        const domain = `gui/${uid}`;
        const run = (args: string[]) =>
          execFileSync("launchctl", args, { stdio: "ignore" });
        // Only reload jobs that are currently loaded; never start a disabled one.
        run(["print", `${domain}/${job.label}`]);
        run(["bootout", `${domain}/${job.label}`]);
        run(["bootstrap", domain, job.file]);
      } else {
        execFileSync("systemctl", ["--user", "daemon-reload"], {
          stdio: "ignore",
        });
      }
    } catch {
      // Not loaded, or no launchctl/systemctl: the file is fixed regardless.
    }
  };
}

/**
 * Task Scheduler registrations cannot be patched as text (the agentmemory task
 * embeds an encoded PowerShell script), so the Serena services are
 * re-registered from the current invocation. Schedule jobs are renewed by the `oma update`
 * schedule sync that follows the migrations.
 */
function repairWindowsTasks(homeDir: string): string[] {
  const actions: string[] = [];
  const reaperFile = serenaReaperServicePath(homeDir, "win32");
  if (reaperFile && existsSync(reaperFile)) {
    const current = renderSerenaReaperWindowsTaskXml();
    if (readFileSync(reaperFile, "utf8") !== current) {
      const result = installSerenaReaperService({ homeDir, platform: "win32" });
      if (result.wroteFile)
        actions.push(`${reaperFile} (re-registered with a stable launcher)`);
    }
  }
  const gcFile = daemonGcServicePath(homeDir, "win32");
  if (gcFile && existsSync(gcFile)) {
    if (ensureSerenaDaemonGcService({ homeDir, platform: "win32" }))
      actions.push(
        `${gcFile} (verified or re-registered with a stable launcher)`,
      );
  }
  const memoryFile = hideAgentMemoryTaskWindow({ homeDir });
  if (memoryFile) actions.push(`${memoryFile} (starts without a window)`);
  return actions;
}

export function rewriteJobFiles(deps: JobFileRewriteDeps): string[] {
  const { homeDir, platform } = deps;
  const reload =
    deps.reload ??
    (foreignHomeReason(homeDir)
      ? () => {}
      : defaultReload(deps.uid ?? process.getuid?.() ?? 0));
  const jobs: Array<{
    kind: "launchd" | "systemd";
    label: string;
    file: string;
  }> = [];
  if (platform === "darwin") {
    for (const file of listMatching(
      join(homeDir, "Library", "LaunchAgents"),
      (n) => n.startsWith("dev.oma.") && n.endsWith(".plist"),
    ))
      jobs.push({ kind: "launchd", label: basename(file, ".plist"), file });
  } else if (platform === "linux") {
    for (const file of listMatching(
      join(homeDir, ".config", "systemd", "user"),
      (n) =>
        (n.startsWith("dev.oma.") || n.startsWith("oma-")) &&
        n.endsWith(".service"),
    ))
      jobs.push({ kind: "systemd", label: basename(file, ".service"), file });
  }
  const actions: string[] = [];
  if (platform === "win32") {
    try {
      actions.push(...(deps.repairWindows ?? repairWindowsTasks)(homeDir));
    } catch {
      // Best-effort; `oma schedule sync` and the next service start retry.
    }
  }
  for (const job of jobs) {
    try {
      const before = readFileSync(job.file, "utf8");
      const after = rewriteVersionedNodePaths(before, deps.options);
      if (after === before) continue;
      writeFileSync(job.file, after);
      reload(job);
      actions.push(
        `${job.file} (replaced per-patch Node path with a stable entry)`,
      );
    } catch {
      // Best-effort: leave unreadable or protected files untouched.
    }
  }
  return actions;
}

export const migrateStableNodeInJobs: Migration = {
  name: "044-stable-node-in-jobs",
  // Machine state under $HOME; no project asset depends on it.
  requiresReconcile: false,
  up(): string[] {
    const homeDir = homedir();
    if (!existsSync(homeDir)) return [];
    return rewriteJobFiles({ homeDir, platform: process.platform });
  },
};
