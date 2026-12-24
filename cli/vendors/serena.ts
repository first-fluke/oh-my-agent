import { isDeepStrictEqual } from "node:util";
import { safeGetInstallMode } from "../platform/install-context.js";
import { omaHome } from "../utils/oma-home.js";
import { isRecord } from "../utils/type-guards.js";

export const RECOMMENDED_CHROME_DEVTOOLS_MCP = {
  command: "npx",
  args: [
    "-y",
    "chrome-devtools-mcp@latest",
    "--no-usage-statistics",
    "--isolated",
  ] as string[],
} as const;

export const RECOMMENDED_FIREFOX_DEVTOOLS_MCP = {
  command: "npx",
  args: [
    "-y",
    "@mozilla/firefox-devtools-mcp@latest",
    "--autoProfile",
  ] as string[],
} as const;

export const RECOMMENDED_ASIDE_MCP = {
  command: "aside",
  args: ["mcp"] as string[],
} as const;

/** `ego` (ego lite) is CLI + skill based: it writes no MCP entry. */
export type DevToolsBrowser = "aside" | "chrome" | "ego" | "firefox";

const DISABLE_DASHBOARD_OPEN_ARGS = ["--open-web-dashboard", "false"] as const;
export const SERENA_NO_MEMORY_MODE_ARGS = [
  "--add-mode",
  "no-memories",
] as const;

/** Built-in client contexts that OMA maps to its shared Serena context. */
export const OMA_SERENA_BASE_CONTEXTS = [
  "codex",
  "ide",
  "claude-code",
  "antigravity",
] as const;

const OMA_SERENA_BASE_CONTEXT_SET = new Set<string>(OMA_SERENA_BASE_CONTEXTS);
export const OMA_SERENA_CONTEXT = "oma" as const;

/** MCP entry points for Serena v2. */
export const OMA_SERENA_TOOLS = [
  "initial_instructions",
  "serena_repl",
] as const;

const OMA_SERENA_LEGACY_CONTEXT_SET = new Set<string>(
  OMA_SERENA_BASE_CONTEXTS.map((context) => `oma-${context}`),
);

const USAGE_REPORTING = "SERENA_USAGE_REPORTING";

/**
 * Serena sends a usage ping at every start unless this variable is "false".
 * What to add to the environment of a Serena oma starts, or configures a host
 * to start. Nothing when the user has set the variable, so their value applies.
 */
export function serenaUsageEnv(): Record<string, string> {
  return process.env[USAGE_REPORTING] === undefined
    ? { [USAGE_REPORTING]: "false" }
    : {};
}

/** Resolve every OMA-managed client context to the shared OMA context. */
export function omaSerenaContext(context: string): string {
  if (
    context === OMA_SERENA_CONTEXT ||
    OMA_SERENA_BASE_CONTEXT_SET.has(context) ||
    OMA_SERENA_LEGACY_CONTEXT_SET.has(context)
  ) {
    return OMA_SERENA_CONTEXT;
  }
  return context;
}

export function serenaStartMcpArgs(context: string): string[] {
  return [
    "start-mcp-server",
    "--context",
    omaSerenaContext(context),
    "--project-from-cwd",
    "--agent-interface",
    "repl",
    ...SERENA_NO_MEMORY_MODE_ARGS,
    ...DISABLE_DASHBOARD_OPEN_ARGS,
  ];
}

export function serenaDaemonMcpArgs(
  context: string,
  root: string,
  port: number,
  agentInterface?: SerenaAgentInterface,
): string[] {
  return [
    "start-mcp-server",
    "--transport",
    "streamable-http",
    "--host",
    "127.0.0.1",
    "--port",
    String(port),
    "--project",
    root,
    "--context",
    omaSerenaContext(context),
    ...(agentInterface ? ["--agent-interface", agentInterface] : []),
    ...SERENA_NO_MEMORY_MODE_ARGS,
    ...DISABLE_DASHBOARD_OPEN_ARGS,
  ];
}

export type SerenaAgentInterface = "tools" | "repl";

export interface SerenaMcpEntry {
  command: string;
  args: string[];
  env?: Record<string, string>;
  /** Vendor configs carry extra per-server keys; keep the shape assignable. */
  [key: string]: unknown;
}

/**
 * The serena entry oma writes into a vendor's MCP config.
 *
 * Default is `bridge`: a small stdio proxy that connects the session to one
 * shared, project-pinned serena HTTP server, starting it on first use. Sessions
 * on the same project then share a single language-server stack instead of each
 * paying for its own, which is what makes several concurrent agents affordable.
 * If the daemon cannot be reached, the proxy reports an error. Spawning a
 * private stack on timeout would amplify memory pressure in a busy project.
 *
 * `stdio` restores the unshared form for anyone who wants it
 * (`serena.mode: stdio` in oma-config.yaml).
 */
export function serenaMcpEntry(
  context: string,
  mode: "bridge" | "stdio" = "bridge",
): SerenaMcpEntry {
  if (mode === "stdio") {
    return {
      command: "serena",
      args: serenaStartMcpArgs(context),
      env: { SERENA_LOG_LEVEL: "info", ...serenaUsageEnv() },
    };
  }

  // Always the bare `oma` binary, never an absolute path. An earlier version
  // baked `process.execPath` + the script path in — but several of these
  // configs are COMMITTED files (Claude's `.mcp.json`, often
  // `.codex/config.toml`), so a machine-specific `/Users/<name>/...mise...`
  // path broke every other checkout of the repo and churned with every node
  // version bump. Bare `oma` carries exactly the same PATH assumption as the
  // bare `serena` these entries have always shipped with.
  return {
    command: "oma",
    args: [
      "bridge",
      "--context",
      omaSerenaContext(context),
      ...(safeGetInstallMode() === "global"
        ? [
            "--oma-home",
            omaHome(),
            ...(process.env.OMA_STATE_HOME === undefined
              ? []
              : ["--oma-state-home", process.env.OMA_STATE_HOME]),
          ]
        : []),
    ],
    env: { SERENA_LOG_LEVEL: "info" },
  };
}

/** Loopback URL of a daemon an old bridge entry was pinned to. */
function isLocalDaemonUrl(arg: string): boolean {
  try {
    const { protocol, hostname, pathname } = new URL(arg);
    return (
      /^https?:$/.test(protocol) &&
      /^(localhost|\[::1\]|127\.\d+\.\d+\.\d+)$/.test(hostname) &&
      /^\/mcp\/?$/.test(pathname)
    );
  } catch {
    return false;
  }
}

/** Options oma's launchers have carried, with the values it gave them. */
const LAUNCHER_OPTIONS: Record<string, (value: string) => boolean> = {
  // `agent` was written for Qwen before it got the `ide` context.
  "--context": (value) =>
    value === "agent" || omaSerenaContext(value) === OMA_SERENA_CONTEXT,
  "--project": () => true,
  "--agent-interface": () => true,
  "--add-mode": (value) => value === "no-memories",
  "--open-web-dashboard": () => true,
  "--oma-home": () => true,
  "--oma-state-home": () => true,
};

/**
 * True for a launcher in a form oma has written: the `oma bridge` proxy, also
 * by absolute script path or pinned to a local daemon; the `serena` binary; or
 * `uvx` running the upstream package. One argument of the user's own, a wrapper
 * script or a remote URL makes the entry theirs.
 */
function isOmaSerenaLauncher(argv: readonly string[]): boolean {
  const [command = ""] = argv;
  const bridge = argv.indexOf("bridge");
  let rest: readonly string[];
  if (command === "oma" ? bridge === 1 : bridge === 2) {
    rest = argv.slice(bridge + 1);
    if (!rest.includes("--context")) return false;
    if (isLocalDaemonUrl(rest[0] ?? "")) rest = rest.slice(1);
  } else if (/^(serena|uvx?)$/.test(command)) {
    const serena = argv.lastIndexOf("serena");
    if (serena === -1) return false;
    const source = argv.slice(1, serena);
    if (
      !source.every((arg) => arg === "--from" || arg.includes("oraios/serena"))
    )
      return false;
    rest = argv.slice(serena + 1);
    if (rest.length > 0 && rest[0] !== "start-mcp-server") return false;
    rest = rest.slice(1);
  } else return false;

  for (let i = 0; i < rest.length; i++) {
    const [option = "", inline] = (rest[i] ?? "").split("=", 2);
    if (option === "--project-from-cwd") continue;
    const value = inline ?? rest[++i];
    if (value === undefined || !LAUNCHER_OPTIONS[option]?.(value)) return false;
  }
  return true;
}

// The opencode family keeps the whole argv in `command`.
const argvOf = ({ command, args }: Record<string, unknown>): unknown[] =>
  [command, args ?? []].flat();

/** True when `entry` starts Serena in a form oma has written. */
export function isOmaSerenaEntry(entry: Record<string, unknown>): boolean {
  const argv = argvOf(entry);
  return (
    argv.every((part) => typeof part === "string") && isOmaSerenaLauncher(argv)
  );
}

/**
 * Replace a launcher oma wrote with `current`, the one it writes now. Every
 * other key (env, timeouts, `enabled`) stays; an env without the usage setting
 * of `current` gets it. Returns `entry` itself when it is current or not oma's.
 */
export function refreshSerenaEntry(
  entry: Record<string, unknown>,
  current: Record<string, unknown>,
): Record<string, unknown> {
  if (!isOmaSerenaEntry(entry)) return entry;
  const usage = missingUsageEnv(entry, current);
  if (isDeepStrictEqual(argvOf(entry), argvOf(current)))
    return usage ? { ...entry, ...usage } : entry;
  // Codex refuses to start when a `required` server is down.
  const { required: _required, ...rest } = entry;
  return {
    ...rest,
    command: current.command,
    ...(current.args === undefined ? {} : { args: current.args }),
    ...usage,
  };
}

/**
 * The env block `entry` needs to carry the usage setting of `current`; the
 * opencode family names it `environment`. A value already there stays.
 */
function missingUsageEnv(
  entry: Record<string, unknown>,
  current: Record<string, unknown>,
): Record<string, unknown> | undefined {
  for (const key of ["env", "environment"]) {
    const wanted = current[key];
    if (!isRecord(wanted) || !(USAGE_REPORTING in wanted)) continue;
    const env = entry[key];
    if (env !== undefined && !isRecord(env)) return undefined;
    if (env && USAGE_REPORTING in env) return undefined;
    return { [key]: { ...env, [USAGE_REPORTING]: wanted[USAGE_REPORTING] } };
  }
  return undefined;
}
