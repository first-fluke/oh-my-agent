/**
 * Migration 044: Repoint OMA background jobs at a stable Node.
 *
 * Jobs OMA registered with launchd (`dev.oma.*` schedules, agentmemory, the
 * Serena reaper / daemon GC) and systemd user units embedded the realpath of
 * the Node current at creation, e.g. `…/mise/installs/node/26.13.0/bin/node`,
 * both as the program and in `PATH`. Once that patch is removed the job can no
 * longer start. Rewrite those paths to the version manager's stable entry
 * (mise shims or major symlink, asdf/nodenv/volta shims, fnm default alias,
 * nvm `current`) and reload the job so launchd/systemd picks the change up.
 *
 * Idempotent: a stable path never matches a versioned layout. Windows Task
 * Scheduler registrations are rewritten by `oma schedule sync` (stale launcher
 * detection) and the service installers, not here.
 */
import { execFileSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { basename, join } from "node:path";
import {
  type StableNodeOptions,
  stableExecutable,
  stablePathEntries,
} from "../../utils/stable-node.js";
import type { Migration } from "./index.js";

const PATH_TOKEN = /(?:\/[^\s"'<>:=;]+)+/g;

/** Rewrite every absolute path token that sits in a versioned Node folder. */
export function rewriteVersionedNodePaths(
  text: string,
  options: StableNodeOptions = {},
): string {
  return text.replace(PATH_TOKEN, (token) => {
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

export function rewriteJobFiles(deps: JobFileRewriteDeps): string[] {
  const { homeDir, platform } = deps;
  const reload =
    deps.reload ?? defaultReload(deps.uid ?? process.getuid?.() ?? 0);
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
