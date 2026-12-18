import { existsSync } from "node:fs";

/**
 * Stable Node resolution for persisted background jobs (launchd plists,
 * systemd units, Task Scheduler tasks, cron lines).
 *
 * `process.execPath` is a realpath into the version manager's per-patch install
 * folder (`…/installs/node/26.13.0/bin/node`). Once that patch is removed, a
 * job that embedded the path can no longer start. This module maps such a path
 * to the manager's stable entry (shims, major symlink, `current`, default
 * alias) and never calls realpath.
 *
 * Pure string logic plus an injectable `exists` probe, so every layout —
 * including Windows paths — is testable on any host.
 */

export interface StableNodeOptions {
  exists?: (path: string) => boolean;
}

export interface StableNode {
  /** Path to run: a stable entry, or the input unchanged. */
  command: string;
  /** Directories to list first in the job PATH (stable entries only). */
  pathDirs: string[];
}

interface Candidate {
  dir: string;
  file: string;
}

interface LayoutContext {
  base: string;
  version: string;
  binSub: string;
}

const VERSION = String.raw`(v?\d+\.\d+[^/]*)`;

type StableDirs = (ctx: LayoutContext) => Array<{ dir: string }>;

const MANAGERS: Array<{ pattern: RegExp; stable: StableDirs }> = [
  {
    // mise: <root>/installs/node/<x.y.z>[/bin/node]
    pattern: new RegExp(String.raw`^(.*)/installs/node/${VERSION}(/.*)?$`, "i"),
    stable: ({ base, version, binSub }) => [
      { dir: `${base}/shims` },
      {
        // Major symlink (`installs/node/26`) that mise maintains.
        dir: `${base}/installs/node/${version.replace(/^v/, "").split(".")[0]}${binSub}`,
      },
    ],
  },
  {
    // asdf: <root>/installs/nodejs/<x.y.z>[/bin/node]
    pattern: new RegExp(
      String.raw`^(.*)/installs/nodejs/${VERSION}(/.*)?$`,
      "i",
    ),
    stable: ({ base }) => [{ dir: `${base}/shims` }],
  },
  {
    // nodenv: <root>/.nodenv/versions/<x.y.z>[/bin/node]
    pattern: new RegExp(
      String.raw`^(.*/\.?nodenv)/versions/${VERSION}(/.*)?$`,
      "i",
    ),
    stable: ({ base }) => [{ dir: `${base}/shims` }],
  },
  {
    // nvm (unix): <root>/versions/node/v<x.y.z>[/bin/node]
    pattern: new RegExp(
      String.raw`^(.*/\.?nvm)/versions/node/${VERSION}(/.*)?$`,
      "i",
    ),
    stable: ({ base, binSub }) => [{ dir: `${base}/current${binSub}` }],
  },
  {
    // nvm-windows: <root>/nvm/v<x.y.z>/node.exe; NVM_SYMLINK is the stable dir.
    pattern: new RegExp(String.raw`^(.*/nvm)/${VERSION}(/.*)?$`, "i"),
    stable: () => [{ dir: "C:/Program Files/nodejs" }],
  },
  {
    // fnm: <root>/node-versions/v<x.y.z>/installation[/bin/node]
    pattern: new RegExp(
      String.raw`^(.*)/node-versions/${VERSION}/installation(/.*)?$`,
      "i",
    ),
    stable: ({ base, binSub }) => [{ dir: `${base}/aliases/default${binSub}` }],
  },
  {
    // volta: <root>/tools/image/node/<x.y.z>[/bin/node]
    pattern: new RegExp(
      String.raw`^(.*)/tools/image/node/${VERSION}(/.*)?$`,
      "i",
    ),
    stable: ({ base }) => [{ dir: `${base}/bin` }],
  },
  {
    // scoop: <root>/apps/nodejs[-lts…]/<x.y.z>[/node.exe]; `current` is a junction.
    pattern: new RegExp(
      String.raw`^(.*/apps/nodejs[^/]*)/${VERSION}(/.*)?$`,
      "i",
    ),
    stable: ({ base, binSub }) => [{ dir: `${base}/current${binSub}` }],
  },
];

const POSIX_SYSTEM_NODES = [
  "/opt/homebrew/bin",
  "/usr/local/bin",
  "/usr/bin",
] as const;
const WINDOWS_SYSTEM_NODE_DIRS = ["C:/Program Files/nodejs"] as const;

function isWindowsPath(value: string): boolean {
  return /^[A-Za-z]:[\\/]/.test(value) || value.includes("\\");
}

function parse(value: string): {
  match: RegExpExecArray;
  stable: StableDirs;
  win: boolean;
  fileName: string | undefined;
  binSub: string;
} | null {
  const win = isWindowsPath(value);
  const normalized = value.replace(/\\/g, "/").replace(/\/+$/, "");
  for (const manager of MANAGERS) {
    const match = manager.pattern.exec(normalized);
    if (!match) continue;
    const rest = match[3] ?? "";
    const last = rest.split("/").pop() ?? "";
    // A trailing segment with an extension or the bare tool name is a file;
    // anything else (`/bin`, ``) is a directory.
    const isFile = rest !== "" && last !== "bin";
    const dirRest = isFile
      ? rest.slice(0, rest.length - last.length - 1)
      : rest;
    return {
      match,
      stable: manager.stable,
      win,
      fileName: isFile ? last : undefined,
      binSub: dirRest,
    };
  }
  return null;
}

function render(path: string, win: boolean): string {
  return win ? path.replace(/\//g, "\\") : path;
}

function nodeFileNames(win: boolean, fileName: string | undefined): string[] {
  if (fileName) return [fileName];
  return win ? ["node.exe", "node.cmd"] : ["node"];
}

function candidates(
  value: string,
  exists: (path: string) => boolean,
  explicitFile?: string,
): { found: Candidate[]; matched: boolean } {
  const parsed = parse(value);
  if (!parsed) return { found: [], matched: false };
  const { match, win, binSub } = parsed;
  const base = match[1] ?? "";
  const version = match[2] ?? "";
  const names = nodeFileNames(win, explicitFile ?? parsed.fileName);
  const found: Candidate[] = [];
  const seen = new Set<string>();
  for (const { dir } of parsed.stable({ base, version, binSub })) {
    for (const name of names) {
      const file = render(`${dir}/${name}`, win);
      if (seen.has(file) || !exists(file)) continue;
      seen.add(file);
      found.push({ dir: render(dir, win), file });
      break;
    }
  }
  return { found, matched: true };
}

/**
 * Stable replacement for a Node executable path.
 *
 * Preference: the manager's stable entry (mise shims or major symlink, asdf /
 * nodenv / volta shims, scoop `current`, fnm default alias, nvm `current`);
 * then a system Node (`/opt/homebrew/bin`, `/usr/local/bin`, `/usr/bin`);
 * otherwise the input unchanged. A Node that is not under a versioned manager
 * folder (e.g. `/usr/local/bin/node`) is always returned unchanged.
 */
export function resolveStableNode(
  execPath: string,
  options: StableNodeOptions = {},
): StableNode {
  const exists = options.exists ?? existsSync;
  const { found, matched } = candidates(execPath, exists);
  if (!matched) return { command: execPath, pathDirs: [] };
  const first = found[0];
  if (first) {
    return { command: first.file, pathDirs: found.map((c) => c.dir) };
  }
  const win = isWindowsPath(execPath);
  const systemDirs = win ? WINDOWS_SYSTEM_NODE_DIRS : POSIX_SYSTEM_NODES;
  for (const dir of systemDirs) {
    const file = render(`${dir}/${win ? "node.exe" : "node"}`, win);
    if (exists(file)) return { command: file, pathDirs: [render(dir, win)] };
  }
  return { command: execPath, pathDirs: [] };
}

/**
 * Stable replacement for any executable that lives in a versioned Node folder
 * (e.g. a globally installed npm binary), by file name. Unchanged when no
 * stable entry exists for that name.
 */
export function stableExecutable(
  file: string,
  options: StableNodeOptions = {},
): string {
  const exists = options.exists ?? existsSync;
  const name = file.replace(/\\/g, "/").split("/").pop() ?? "";
  const { found } = candidates(file, exists, name);
  return found[0]?.file ?? file;
}

/**
 * Map one PATH entry. A versioned install `bin` folder becomes the manager's
 * stable folders (shims first, then the major/default/current bin folder so
 * global binaries stay reachable); any other entry is returned as-is.
 */
export function stablePathEntries(
  dir: string,
  options: StableNodeOptions = {},
): string[] {
  const exists = options.exists ?? existsSync;
  const { found, matched } = candidates(dir, exists);
  if (!matched || found.length === 0) return [dir];
  return found.map((c) => c.dir);
}

/** Map every entry of a PATH-style list and drop duplicates. */
export function stablePathList(
  entries: readonly string[],
  options: StableNodeOptions = {},
): string[] {
  return [...new Set(entries.flatMap((e) => stablePathEntries(e, options)))];
}
