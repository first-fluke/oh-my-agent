import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { isIP } from "node:net";
import { join } from "node:path";
import { safeGetInstallMode } from "../platform/install-context.js";
import { omaHome } from "../utils/oma-home.js";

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

export function syncDevToolsMcp(
  installRoot: string,
  browsers: DevToolsBrowser[],
): void {
  const mcpFiles = [
    join(installRoot, ".agents", "mcp.json"),
    join(installRoot, ".agents", "mcp_config.json"),
    join(installRoot, ".mcp.json"),
  ];

  const browserList = Array.isArray(browsers) ? browsers : [];

  for (const file of mcpFiles) {
    if (!existsSync(file)) continue;
    try {
      const data = JSON.parse(readFileSync(file, "utf-8"));
      if (!data || typeof data !== "object" || !data.mcpServers) continue;

      const mcpServers = data.mcpServers as Record<string, unknown>;

      if (browserList.includes("aside")) {
        mcpServers.aside = { ...RECOMMENDED_ASIDE_MCP };
      } else {
        delete mcpServers.aside;
      }

      if (browserList.includes("chrome")) {
        mcpServers["chrome-devtools"] = { ...RECOMMENDED_CHROME_DEVTOOLS_MCP };
      } else {
        delete mcpServers["chrome-devtools"];
      }

      if (browserList.includes("firefox")) {
        mcpServers["firefox-devtools"] = {
          ...RECOMMENDED_FIREFOX_DEVTOOLS_MCP,
        };
      } else {
        delete mcpServers["firefox-devtools"];
      }

      writeFileSync(file, `${JSON.stringify(data, null, 2)}\n`);
    } catch {
      // ignore parse errors
    }
  }
}

export type SerenaMcpServerLike = {
  command?: unknown;
  args?: unknown;
};

export function isLegacyUvxSerena(
  server: SerenaMcpServerLike | undefined,
): boolean {
  if (server?.command !== "uvx") return false;
  if (!Array.isArray(server.args)) return false;
  return server.args.some(
    (arg) =>
      typeof arg === "string" &&
      arg.includes("git+https://github.com/oraios/serena"),
  );
}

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

/** Upgrade a managed direct launcher while keeping its other settings. */
export function withSerenaRepl<T extends SerenaMcpServerLike>(entry: T): T {
  const { command } = entry;
  const commandArray = Array.isArray(command);
  const binary = commandArray ? command[0] : command;
  const argv = commandArray ? command.slice(1) : entry.args;
  if (
    binary !== "serena" ||
    !Array.isArray(argv) ||
    argv[0] !== "start-mcp-server" ||
    serenaContext({ args: argv }) !== OMA_SERENA_CONTEXT
  )
    return entry;
  const args = [...argv];
  const index = args.findIndex(
    (arg) => typeof arg === "string" && /^--agent-interface(?:=|$)/.test(arg),
  );
  if (index === -1) args.push("--agent-interface", "repl");
  else if (args[index] === "--agent-interface=repl") return entry;
  else if (args[index] !== "--agent-interface") {
    args.splice(index, 1, "--agent-interface", "repl");
  } else if (args[index + 1] !== "repl") {
    const value = args[index + 1];
    args.splice(
      index + 1,
      typeof value === "string" && !value.startsWith("--") ? 1 : 0,
      "repl",
    );
  } else return entry;
  return commandArray
    ? { ...entry, command: [binary, ...args] }
    : { ...entry, args };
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
      env: { SERENA_LOG_LEVEL: "info" },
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

/** True for an oma-managed serena entry in bridge form. */
export function isBridgeSerenaEntry(
  server: SerenaMcpServerLike | undefined,
): boolean {
  if (!server || !Array.isArray(server.args)) return false;
  return server.args.includes("bridge") && server.args.includes("--context");
}

/** A fixed local daemon URL bypasses OMA's project lookup and cold start. */
export function hasPinnedLocalSerenaBridge(
  server: SerenaMcpServerLike | undefined,
): boolean {
  if (server?.command !== "oma" || !isBridgeSerenaEntry(server)) return false;
  const args: unknown[] = Array.isArray(server.args) ? server.args : [];
  const context = args[args.indexOf("--context") + 1];
  if (
    typeof context !== "string" ||
    !(
      context === OMA_SERENA_CONTEXT ||
      OMA_SERENA_BASE_CONTEXT_SET.has(context) ||
      OMA_SERENA_LEGACY_CONTEXT_SET.has(context)
    )
  )
    return false;
  return args.slice(args.indexOf("bridge") + 1).some((arg) => {
    if (typeof arg !== "string") return false;
    try {
      const url = new URL(arg);
      return (
        (url.protocol === "http:" || url.protocol === "https:") &&
        (url.pathname === "/mcp" || url.pathname === "/mcp/") &&
        (url.hostname === "localhost" ||
          url.hostname === "[::1]" ||
          (isIP(url.hostname) === 4 && url.hostname.startsWith("127.")))
      );
    } catch {
      return false;
    }
  });
}

/**
 * True for an entry that launches serena in any form oma recognizes:
 * the `oma bridge` proxy, the `serena` binary, or a `uv`/`uvx` invocation of the
 * package.
 *
 * All of these are the same server reached by a different route, so oma owns
 * their transport — leaving one behind would silently keep that install paying
 * for a full serena stack per session while every other install shares one.
 *
 * What this deliberately does NOT match is an entry oma cannot recognize: a
 * fork, a wrapper script with bespoke env, or a remote `url` entry. Those are
 * genuine customization and are left exactly as the user wrote them.
 */
export function isSerenaLauncherEntry(
  server: SerenaMcpServerLike | undefined,
): boolean {
  if (!server) return false;
  if (isBridgeSerenaEntry(server)) return true;
  if (server.command === "serena") return true;
  if (server.command === "uvx" || server.command === "uv") {
    return (
      Array.isArray(server.args) &&
      server.args.some(
        (arg) => typeof arg === "string" && arg.includes("serena"),
      )
    );
  }
  return false;
}

/**
 * True when an oma-written entry disagrees with what oma would write now:
 * wrong transport for the configured mode, or a bridge entry that still
 * launches oma by absolute path or pins a local daemon URL.
 *
 * Every vendor's "does this config need rewriting?" check has to consult this.
 * The entries left behind by earlier oma versions are otherwise perfectly
 * valid, so without it the switch to (or away from) the shared daemon — and
 * the repair of 11.0.0's machine-specific-path entries — would never reach an
 * install that already has serena working.
 */
export function hasStaleSerenaTransport(
  server: SerenaMcpServerLike | undefined,
  mode: "bridge" | "stdio",
): boolean {
  if (!isSerenaLauncherEntry(server)) return false;
  if ((mode === "bridge") !== isBridgeSerenaEntry(server)) return true;
  if (isLegacyUvxSerena(server)) return true;
  if (hasPinnedLocalSerenaBridge(server)) return true;
  if (!hasOmaSerenaContext(server)) return true;
  if (mode === "stdio") {
    if (!hasSerenaNoMemories(server)) return true;
    const args = Array.isArray(server?.args) ? server.args : [];
    const index = args.indexOf("--agent-interface");
    if (
      serenaContext(server) === OMA_SERENA_CONTEXT &&
      !args.includes("--agent-interface=repl") &&
      (index < 0 || args[index + 1] !== "repl")
    )
      return true;
  }
  if (mode === "bridge" && safeGetInstallMode() === "global") {
    const args: unknown[] = Array.isArray(server?.args) ? server.args : [];
    const rootIndex = args.indexOf("--oma-home");
    if (rootIndex < 0 || args[rootIndex + 1] !== omaHome()) return true;
    const stateIndex = args.indexOf("--oma-state-home");
    if (
      process.env.OMA_STATE_HOME !== undefined &&
      (stateIndex < 0 || args[stateIndex + 1] !== process.env.OMA_STATE_HOME)
    )
      return true;
    if (process.env.OMA_STATE_HOME === undefined && stateIndex >= 0)
      return true;
  }
  // 11.0.0 briefly wrote bridge entries as `<abs node> <abs script> bridge …`.
  // Those are machine-specific (and committed, for Claude's .mcp.json), so any
  // bridge entry not invoking the bare `oma` binary is due for a rewrite.
  return isBridgeSerenaEntry(server) && server?.command !== "oma";
}

/**
 * Replace a launcher oma wrote in an earlier release with `current`, the one
 * it writes now. Every other key (env, timeouts, `enabled`) stays. Returns
 * `entry` itself when there is nothing to change or the launcher is not oma's.
 */
export function refreshSerenaEntry(
  entry: Record<string, unknown>,
  current: Record<string, unknown>,
  mode: "bridge" | "stdio",
): Record<string, unknown> {
  // The opencode family keeps the whole argv in `command`.
  const argv: unknown = entry.command;
  const launcher = Array.isArray(argv)
    ? { command: argv[0], args: argv.slice(1) }
    : entry;
  if (!hasStaleSerenaTransport(launcher, mode)) return withSerenaRepl(entry);
  return {
    ...entry,
    command: current.command,
    ...(current.args === undefined ? {} : { args: current.args }),
  };
}

function serenaContext(
  server: SerenaMcpServerLike | undefined,
): string | undefined {
  if (!Array.isArray(server?.args)) return undefined;
  const index = server.args.indexOf("--context");
  const context: unknown = index === -1 ? undefined : server.args[index + 1];
  return typeof context === "string" ? context : undefined;
}

/** True when the launcher selects the shared context or a custom context. */
export function hasOmaSerenaContext(
  server: SerenaMcpServerLike | undefined,
): boolean {
  const context = serenaContext(server);
  if (context === undefined) return false;
  // Unknown custom contexts remain user-owned. Built-ins and OMA's superseded
  // per-client contexts are stale; only the shared `oma` context is current.
  return (
    context === OMA_SERENA_CONTEXT ||
    (!OMA_SERENA_BASE_CONTEXT_SET.has(context) &&
      !OMA_SERENA_LEGACY_CONTEXT_SET.has(context))
  );
}

export function hasSerenaDashboardOpenDisabled(
  server: SerenaMcpServerLike | undefined,
): boolean {
  if (server?.command !== "serena" || !Array.isArray(server.args)) {
    return true;
  }
  const idx = server.args.indexOf("--open-web-dashboard");
  return idx !== -1 && String(server.args[idx + 1]).toLowerCase() === "false";
}

export function hasSerenaNoMemories(
  server: SerenaMcpServerLike | undefined,
): boolean {
  if (server?.command !== "serena" || !Array.isArray(server.args)) {
    return true;
  }
  const args = server.args;
  return args.some(
    (arg, index) =>
      (arg === "--add-mode" || arg === "--mode") &&
      args[index + 1] === "no-memories",
  );
}

export function withSerenaDashboardOpenDisabled<T extends SerenaMcpServerLike>(
  server: T,
): T {
  if (server.command !== "serena" || !Array.isArray(server.args)) return server;
  if (hasSerenaDashboardOpenDisabled(server)) return server;

  const idx = server.args.indexOf("--open-web-dashboard");
  if (idx !== -1) {
    const nextArgs = [...server.args];
    nextArgs[idx + 1] = "false";
    return { ...server, args: nextArgs } as T;
  }

  return {
    ...server,
    args: [...server.args, ...DISABLE_DASHBOARD_OPEN_ARGS],
  } as T;
}

/**
 * Resolve and stamp a managed Serena entry's `--context`, inserting the flag
 * when absent. OMA's known client and legacy contexts converge on `oma`;
 * unknown custom contexts remain unchanged.
 */
export function withSerenaContext<T extends SerenaMcpServerLike>(
  server: T,
  context: string,
): T {
  // Applies to both entry shapes: `serena … --context X` and the bridge's
  // `oma bridge --context X`.
  const isManaged =
    server.command === "serena" ||
    (server.command === "oma" &&
      Array.isArray(server.args) &&
      server.args.includes("bridge"));
  if (!isManaged || !Array.isArray(server.args)) return server;

  const resolvedContext = omaSerenaContext(context);
  const idx = server.args.indexOf("--context");
  if (idx === -1) {
    return {
      ...server,
      args: [...server.args, "--context", resolvedContext],
    } as T;
  }
  if (server.args[idx + 1] === resolvedContext) return server;

  const nextArgs = [...server.args];
  nextArgs[idx + 1] = resolvedContext;
  return { ...server, args: nextArgs } as T;
}

/**
 * Force a serena entry to resolve its project from the working directory.
 *
 * `--project .` pins the literal cwd as the project (no walk-up), whereas
 * `--project-from-cwd` searches upward for `.serena/project.yml` or `.git`
 * (graceful CWD fallback) — the form serena's own `client_setup` ships for
 * Claude Code / Codex. The two flags are mutually exclusive (serena raises a
 * UsageError when both are present), so this strips any `--project <value>`
 * before inserting `--project-from-cwd`. No-op for non-serena entries or when
 * `--project-from-cwd` is already set.
 */
export function withSerenaProjectFromCwd<T extends SerenaMcpServerLike>(
  server: T,
): T {
  if (server.command !== "serena" || !Array.isArray(server.args)) return server;
  if (server.args.includes("--project-from-cwd")) return server;

  const idx = server.args.indexOf("--project");
  if (idx === -1) {
    return { ...server, args: [...server.args, "--project-from-cwd"] } as T;
  }

  const nextArgs = [...server.args];
  // Drop `--project` plus its value when the next token is a value (not a flag).
  const hasValue =
    idx + 1 < nextArgs.length && !String(nextArgs[idx + 1]).startsWith("--");
  nextArgs.splice(idx, hasValue ? 2 : 1, "--project-from-cwd");
  return { ...server, args: nextArgs } as T;
}
