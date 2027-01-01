/**
 * Where each host has its user folder. Only this file reads the variables that
 * name another folder than the one below HOME.
 */
import { lstatSync, readdirSync, readlinkSync, statSync } from "node:fs";
import { homedir } from "node:os";
import {
  basename,
  dirname,
  isAbsolute,
  join,
  relative,
  resolve,
  sep,
} from "node:path";
import type { CliVendor } from "../types/index.js";
import { canonicalPath } from "./persistent-path.js";

interface FolderRule {
  /** The folder below HOME that the host takes when no variable is set. */
  standard: string;
  /** Variables that name another folder; the first one that is set counts. */
  variables: readonly string[];
  /** The variable names the parent of the folder, which has this name. */
  child?: string;
  /** The host itself replaces a leading `~`. */
  tilde?: boolean;
  /** The host ignores a relative path, and HOME or a folder above it. */
  strict?: boolean;
}

/**
 * Hosts with such a variable that read hooks, agents or skills below the folder
 * it names. Checked in the program or its source: Codex 0.180, Grok 2.0.25,
 * OpenCode 2.6.7, Qwen Code 0.31, Pi, Kilo and Hermes; in the documentation:
 * Claude Code, Copilot, Kiro, Kimi, Qoder and MiniMax Code. Antigravity, Command
 * Code, Cursor and ZCode have none that is known to do so.
 */
const RULES = {
  claude: { standard: ".claude", variables: ["CLAUDE_CONFIG_DIR"] },
  codex: { standard: ".codex", variables: ["CODEX_HOME"] },
  copilot: { standard: ".copilot", variables: ["COPILOT_HOME"] },
  grok: { standard: ".grok", variables: ["GROK_HOME"] },
  hermes: { standard: ".hermes", variables: ["HERMES_HOME"] },
  kilo: {
    standard: ".config/kilo",
    variables: ["XDG_CONFIG_HOME"],
    child: "kilo",
  },
  kimi: { standard: ".kimi-code", variables: ["KIMI_CODE_HOME"] },
  kiro: { standard: ".kiro", variables: ["KIRO_HOME"], strict: true },
  minimax: {
    standard: ".minimax",
    variables: ["MINIMAX_DATA_DIR", "MAVIS_DATA_DIR"],
  },
  opencode: {
    standard: ".config/opencode",
    variables: ["XDG_CONFIG_HOME"],
    child: "opencode",
  },
  pi: {
    standard: ".pi/agent",
    variables: ["PI_CODING_AGENT_DIR"],
    tilde: true,
  },
  qoder: { standard: ".qoder", variables: ["QODER_CONFIG_DIR"] },
  qwen: { standard: ".qwen", variables: ["QWEN_HOME"], tilde: true },
} as const satisfies Partial<Record<CliVendor, FolderRule>>;

export type FolderHost = keyof typeof RULES;

export const FOLDER_HOSTS = Object.keys(RULES) as FolderHost[];

export function isFolderHost(vendor: string): vendor is FolderHost {
  return Object.hasOwn(RULES, vendor);
}

export interface HostFolder {
  /** Where a global installation of OMA goes. */
  install: string;
  /** What the host itself reads; only in a mirror another one than `install`. */
  read: string;
  /** The folder without a variable. */
  standard: string;
  /** A variable names the folder, even when it names the standard one. */
  named: boolean;
}

export interface HostFolderContext {
  env?: NodeJS.ProcessEnv;
  home?: string;
}

/** The folder of a host. A blank variable counts as not set. */
export function hostFolder(
  host: FolderHost,
  { env = process.env, home = homedir() }: HostFolderContext = {},
): HostFolder {
  const rule: FolderRule = RULES[host];
  const standard = join(home, rule.standard);
  const read = namedFolder(rule, env, home);
  if (read === undefined)
    return { install: standard, read: standard, standard, named: false };
  if (sameFolder(read, standard))
    return { install: standard, read: standard, standard, named: true };
  const install = isMirror(read, standard) ? standard : read;
  return { install, read, standard, named: true };
}

function namedFolder(
  rule: FolderRule,
  env: NodeJS.ProcessEnv,
  home: string,
): string | undefined {
  const value = rule.variables.map((name) => env[name]?.trim()).find(Boolean);
  if (!value) return undefined;
  if (rule.strict && (!isAbsolute(value) || inside(resolve(value), home)))
    return undefined;
  const folder =
    rule.tilde && /^~(?=[\\/]|$)/.test(value)
      ? join(home, value.slice(1))
      : resolve(value);
  return rule.child ? join(folder, rule.child) : folder;
}

/**
 * Some programs that start the hosts give each account a folder that mirrors
 * the standard one. What the accounts share is a link there, and the settings
 * are copies that the program writes again from the standard folder. What lies
 * in the standard folder reaches every account; what is written into the mirror
 * is seen by one account and can be overwritten.
 *
 * `skills` tells: a mirror has a link there. Claude Code keeps entries of its
 * own in that folder (`synced` and hidden ones), so such a program may link the
 * skills one by one instead. Then, and when there are no skills, another folder
 * has to be a link as well.
 */
export function isMirror(folder: string, standard: string): boolean {
  const skills = join(folder, "skills");
  if (isLink(skills)) return leadsInto(skills, standard);
  const own = names(skills).filter(
    (name) => name !== "synced" && !name.startsWith("."),
  );
  if (own.length > 0 && !own.some((n) => leadsInto(join(skills, n), standard)))
    return false;
  return names(folder).some((name) => {
    const entry = join(folder, name);
    return isFolder(entry) && leadsInto(entry, standard);
  });
}

/** Whether the link at `path`, followed one step at a time, leads into `folder`. */
function leadsInto(path: string, folder: string): boolean {
  const target = canonicalPath(folder);
  let entry = path;
  // More steps than any real chain has: links that lead in a circle.
  for (let step = 0; step < 40; step++) {
    let link: string;
    try {
      link = readlinkSync(entry).replace(/^\\\\\?\\/, "");
    } catch {
      return false;
    }
    const next = resolve(canonicalPath(dirname(entry)), link);
    // Only the parent is resolved: the entry can be a link that leads elsewhere.
    entry = join(canonicalPath(dirname(next)), basename(next));
    if (inside(target, entry)) return true;
  }
  return false;
}

function isLink(path: string): boolean {
  try {
    return lstatSync(path).isSymbolicLink();
  } catch {
    return false;
  }
}

function isFolder(path: string): boolean {
  try {
    return statSync(path).isDirectory();
  } catch {
    return false;
  }
}

function names(folder: string): string[] {
  try {
    return readdirSync(folder);
  } catch {
    return [];
  }
}

/** These systems do not tell upper case from lower case in a path. */
const fold = (path: string): string =>
  process.platform === "win32" || process.platform === "darwin"
    ? path.toLowerCase()
    : path;

/** One name for a folder, through whichever links a path leads to it. */
export const realFolder = (path: string): string => fold(canonicalPath(path));

export function sameFolder(a: string, b: string): boolean {
  return realFolder(a) === realFolder(b);
}

function inside(folder: string, path: string): boolean {
  const rel = relative(fold(folder), fold(path));
  return rel !== ".." && !rel.startsWith(`..${sep}`) && !isAbsolute(rel);
}

/**
 * Claude Code's own state, `.claude.json`. It lies beside the standard folder,
 * and inside any folder that the variable names, also when it names that one.
 */
export function claudeStateFile(
  folder: string,
  { env, home = homedir() }: HostFolderContext = {},
): string {
  const { read, standard, named } = hostFolder("claude", { env, home });
  const beside = folder === standard && !(named && read === standard);
  return join(beside ? home : folder, ".claude.json");
}

/** Gives every host its folder, in one installation. */
export type HostFolders = (host: FolderHost) => string;

/** The folders that the hosts themselves read. */
export const readFolders =
  (home = homedir()): HostFolders =>
  (host) =>
    hostFolder(host, { home }).read;

/**
 * The real place of a path that a layout names, such as `.claude/hooks`: below
 * the project `root`, or, for a global installation, below HOME (`root`) and in
 * the folder that the host really has.
 */
export function hostPath(
  root: string,
  path: string,
  global: boolean,
  folders: HostFolders = (host) => hostFolder(host, { home: root }).install,
): string {
  const host = global
    ? FOLDER_HOSTS.find((name) => `${path}/`.startsWith(`${place(name)}/`))
    : undefined;
  return host
    ? join(folders(host), path.slice(place(host).length))
    : join(root, path);
}

const place = (host: FolderHost): string => RULES[host].standard;
