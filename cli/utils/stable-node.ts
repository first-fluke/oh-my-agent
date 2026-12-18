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
}

const VERSION = String.raw`(v?\d+\.\d+[^/]*)`;

interface Manager {
  pattern: RegExp;
  /** Dir of launcher binaries that survive upgrades (shims). */
  shims?: (ctx: LayoutContext) => string;
  /** Stable stand-in for the version folder (major symlink, `current`, …). */
  root?: (ctx: LayoutContext) => string;
}

const majorOf = (version: string): string =>
  version.replace(/^v/, "").split(".")[0] ?? version;

const MANAGERS: Manager[] = [
  {
    // mise: <root>/installs/node/<x.y.z>[/bin/node]
    pattern: new RegExp(String.raw`^(.*)/installs/node/${VERSION}(/.*)?$`, "i"),
    shims: ({ base }) => `${base}/shims`,
    // Major symlink (`installs/node/26`) that mise maintains.
    root: ({ base, version }) => `${base}/installs/node/${majorOf(version)}`,
  },
  {
    // mise npm backend: <root>/installs/npm-oh-my-agent/<x.y.z>/…
    pattern: new RegExp(
      String.raw`^(.*)/installs/npm-oh-my-agent/${VERSION}(/.*)?$`,
      "i",
    ),
    shims: ({ base }) => `${base}/shims`,
  },
  {
    // asdf: <root>/installs/nodejs/<x.y.z>[/bin/node]
    pattern: new RegExp(
      String.raw`^(.*)/installs/nodejs/${VERSION}(/.*)?$`,
      "i",
    ),
    shims: ({ base }) => `${base}/shims`,
  },
  {
    // nodenv: <root>/.nodenv/versions/<x.y.z>[/bin/node]
    pattern: new RegExp(
      String.raw`^(.*/\.?nodenv)/versions/${VERSION}(/.*)?$`,
      "i",
    ),
    shims: ({ base }) => `${base}/shims`,
  },
  {
    // nvm (unix): <root>/versions/node/v<x.y.z>[/bin/node]
    pattern: new RegExp(
      String.raw`^(.*/\.?nvm)/versions/node/${VERSION}(/.*)?$`,
      "i",
    ),
    root: ({ base }) => `${base}/current`,
  },
  {
    // nvm-windows: <root>/nvm/v<x.y.z>/node.exe; NVM_SYMLINK is the stable dir.
    pattern: new RegExp(String.raw`^(.*/nvm)/${VERSION}(/.*)?$`, "i"),
    root: () => "C:/Program Files/nodejs",
  },
  {
    // fnm: <root>/node-versions/v<x.y.z>/installation[/bin/node]
    pattern: new RegExp(
      String.raw`^(.*)/node-versions/${VERSION}/installation(/.*)?$`,
      "i",
    ),
    root: ({ base }) => `${base}/aliases/default`,
  },
  {
    // volta: <root>/tools/image/node/<x.y.z>[/bin/node]
    pattern: new RegExp(
      String.raw`^(.*)/tools/image/node/${VERSION}(/.*)?$`,
      "i",
    ),
    shims: ({ base }) => `${base}/bin`,
  },
  {
    // volta package image: <root>/tools/image/packages/oh-my-agent/…
    pattern: /^(.*)\/tools\/image\/packages\/(oh-my-agent)(\/.*)?$/i,
    shims: ({ base }) => `${base}/bin`,
  },
  {
    // scoop: <root>/apps/nodejs[-lts…]/<x.y.z>[/node.exe]; `current` is a junction.
    pattern: new RegExp(
      String.raw`^(.*/apps/nodejs[^/]*)/${VERSION}(/.*)?$`,
      "i",
    ),
    root: ({ base }) => `${base}/current`,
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

interface Parsed {
  manager: Manager;
  ctx: LayoutContext;
  win: boolean;
  /** Text after the version folder: `/bin/node`, `/lib/node_modules/…`, ``. */
  rest: string;
  fileName: string | undefined;
  /** `rest` without a trailing file name (`/bin`, ``). */
  binSub: string;
}

function parse(value: string): Parsed | null {
  const win = isWindowsPath(value);
  const normalized = value.replace(/\\/g, "/").replace(/\/+$/, "");
  for (const manager of MANAGERS) {
    const match = manager.pattern.exec(normalized);
    if (!match) continue;
    const rest = match[3] ?? "";
    const last = rest.split("/").pop() ?? "";
    // A trailing segment other than `bin` is a file; `/bin` and `` are dirs.
    const isFile = rest !== "" && last !== "bin";
    return {
      manager,
      ctx: { base: match[1] ?? "", version: match[2] ?? "" },
      win,
      rest,
      fileName: isFile ? last : undefined,
      binSub: isFile ? rest.slice(0, rest.length - last.length - 1) : rest,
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
  const { manager, ctx, win, binSub } = parsed;
  const names = nodeFileNames(win, explicitFile ?? parsed.fileName);
  const dirs = [
    manager.shims?.(ctx),
    manager.root ? `${manager.root(ctx)}${binSub}` : undefined,
  ];
  const found: Candidate[] = [];
  const seen = new Set<string>();
  for (const dir of dirs) {
    if (!dir) continue;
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

const OMA_ENTRY =
  /\/(?:node_modules\/oh-my-agent|installs\/npm-oh-my-agent|tools\/image\/packages\/oh-my-agent)\//;

/** True when `entry` is an oh-my-agent script inside a per-version folder. */
export function isVersionedOmaEntry(entry: string): boolean {
  return (
    OMA_ENTRY.test(`${entry.replace(/\\/g, "/")}/`) && parse(entry) !== null
  );
}

/**
 * Windows npm global install: `<prefix>\\node_modules\\oh-my-agent\\…`. The
 * prefix holds the `oma.cmd` shim, which finds Node through PATH, so a task
 * need not hard-code a Node install (e.g. `C:\\Program Files\\nodejs`).
 */
function windowsNpmGlobalBin(
  entry: string,
  exists: (path: string) => boolean,
): { bin?: string } {
  if (!isWindowsPath(entry)) return {};
  const match = /^(.*)\/node_modules\/oh-my-agent(?:\/.*)?$/i.exec(
    entry.replace(/\\/g, "/"),
  );
  if (!match) return {};
  for (const name of ["oma.cmd", "oma.exe"]) {
    const bin = render(`${match[1]}/${name}`, true);
    if (exists(bin)) return { bin };
  }
  return {};
}

/**
 * Stable way to start the oma CLI whose entry script is `entry`.
 *
 * `bin` is a launcher that survives Node and OMA upgrades (mise / asdf /
 * nodenv shims, volta bin); prefer it and drop the script argument.
 * `script` is the same script reached through the manager's stable root
 * (mise major symlink, nvm `current`, fnm default, scoop `current`); run it
 * with Node. Both are undefined when the entry is not under a versioned
 * folder or no stable counterpart exists.
 */
export function stableOmaEntry(
  entry: string,
  options: StableNodeOptions = {},
): { bin?: string; script?: string } {
  const exists = options.exists ?? existsSync;
  const parsed = parse(entry);
  if (!parsed) return windowsNpmGlobalBin(entry, exists);
  if (!isVersionedOmaEntry(entry)) return {};
  const { manager, ctx, win, rest } = parsed;
  const names = win ? ["oma.exe", "oma.cmd", "oma"] : ["oma"];
  const shimDir = manager.shims?.(ctx);
  if (shimDir) {
    for (const name of names) {
      const bin = render(`${shimDir}/${name}`, win);
      if (exists(bin)) return { bin };
    }
  }
  if (manager.root && rest) {
    const script = render(`${manager.root(ctx)}${rest}`, win);
    if (exists(script)) return { script };
  }
  return {};
}

export interface Launch {
  command: string;
  prefixArgs: string[];
}

/**
 * Persistable form of a Node launch (`node <entry>`): the stable `oma` bin when
 * one exists, else Node and the entry reached through stable paths. Input that
 * is already stable, or not an `oma`/Node launch, is returned unchanged.
 */
export function stabilizeLaunch(
  launch: Launch,
  options: StableNodeOptions = {},
): Launch {
  const entry =
    launch.prefixArgs.length === 1 ? launch.prefixArgs[0] : undefined;
  const found = entry ? stableOmaEntry(entry, options) : {};
  if (found.bin) return { command: found.bin, prefixArgs: [] };
  const command =
    launch.command === "oma"
      ? launch.command
      : resolveStableNode(launch.command, options).command;
  return {
    command,
    prefixArgs: found.script ? [found.script] : launch.prefixArgs,
  };
}

/**
 * Same as `stabilizeLaunch` for a registered argv whose launcher is
 * everything before the first of `markers` (or just argv[0]).
 */
export function stabilizeArgv(
  argv: readonly string[],
  markers: readonly string[] = ["schedule", "schedule:run"],
  options: StableNodeOptions = {},
): string[] {
  const index = argv.findIndex((arg) => markers.includes(arg));
  const split = index > 0 ? index : 1;
  const [command = "", ...prefixArgs] = argv.slice(0, split);
  if (!command) return [...argv];
  const launch = stabilizeLaunch({ command, prefixArgs }, options);
  return [launch.command, ...launch.prefixArgs, ...argv.slice(split)];
}
