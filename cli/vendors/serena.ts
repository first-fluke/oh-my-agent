import { isDeepStrictEqual } from "node:util";
import { isRecord } from "../utils/type-guards.js";

/** How each command begins that OMA has written since v29.17.0. */
const START = ["start-mcp-server", "--context", "ide", "--project-from-cwd"];
const PAGE_CLOSED = [...START, "--open-web-dashboard", "false"];

/**
 * The host starts this separately installed server over stdio. Without
 * `--open-web-dashboard false` Serena opens its page in the browser at every
 * start. Without `--agent-interface tools` a new installation of it offers
 * `serena_repl`, which runs Python code, and none of the tools that OMA names.
 */
export const SERENA_MCP = {
  command: "serena",
  args: [...PAGE_CLOSED, "--agent-interface", "tools"],
};

/** An older Serena does not know `--agent-interface` and does not start. */
export const SERENA_MIN_VERSION = "2.0.0";

/** What OMA wrote from v29.17.0 and from v29.21.2. Provider sync replaces it. */
export const FORMER_SERENA_MCPS = [START, PAGE_CLOSED].map((args) => ({
  command: "serena",
  args,
}));

/** Limit automatic approvals to discovery. Serena also offers editing tools. */
export const SERENA_SEARCH_TOOLS = [
  "search_for_pattern",
  "find_file",
  "list_dir",
  "get_symbols_overview",
  "find_symbol",
  "find_referencing_symbols",
] as const;

/** The contexts it named. Another one is the user's. */
const CONTEXT =
  /^(?:agent|oma|(?:oma-)?(?:codex|ide|claude-code|antigravity))$/;

/** The options it gave, each with a test for the value. */
const OPTIONS: Record<string, (value: string) => boolean> = {
  "--context": (value) => CONTEXT.test(value),
  "--project": () => true,
  "--agent-interface": (value) => value === "repl",
  "--add-mode": (value) => value === "no-memories",
  "--open-web-dashboard": (value) => value === "false",
  "--oma-home": () => true,
  "--oma-state-home": () => true,
};

/** The address of a server on this computer. Old entries were pinned to one. */
function isLocalServer(arg = ""): boolean {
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

/**
 * What follows the program: `oma bridge`, also started by the path of its
 * script or by npx; `serena`; or `uvx` with Serena's repository. Undefined for
 * every other program, such as a script of the user's own.
 */
function launcherOptions(argv: string[]): string[] | undefined {
  const [command = ""] = argv;
  const bridge = argv.indexOf("bridge");
  const npx = /(?:^|[\\/])npx$/.test(command);
  if (
    npx
      ? /^oh-my-agent(?:@|$)/.test(argv[bridge - 1] ?? "")
      : bridge === (command === "oma" ? 1 : 2)
  ) {
    const options = argv.slice(bridge + 1);
    const pinned = isLocalServer(options[0]);
    // Antigravity got one with npx that names nothing but the server.
    if (!options.includes("--context") && !(npx && pinned)) return undefined;
    return pinned ? options.slice(1) : options;
  }
  if (!/^(?:serena|uvx?)$/.test(command)) return undefined;
  const serena = argv.lastIndexOf("serena");
  const source = argv.slice(1, Math.max(serena, 0));
  const [start, ...rest] = argv.slice(serena + 1);
  return serena >= 0 &&
    source.every((arg) => arg === "--from" || arg.includes("oraios/serena")) &&
    (start === undefined || start === "start-mcp-server")
    ? rest
    : undefined;
}

/**
 * Match launchers from before v29. The stdio commands since v29.17 can also
 * live in another project's global settings, and a user can have added options
 * to them. Only provider sync owns their removal.
 */
export function isOmaSerenaEntry(entry: Record<string, unknown>): boolean {
  // The opencode family keeps the whole command line in `command`.
  const argv = [entry.command, entry.args ?? []].flat();
  // Launchers of v10.5 to v12.7 can begin like those, but have a variable that
  // Serena does not read. OMA has written none since v29.
  if (
    isDeepStrictEqual(argv.slice(0, START.length + 1), ["serena", ...START]) &&
    !(isRecord(entry.env) && entry.env.SERENA_LOG_LEVEL === "info")
  )
    return false;
  if (!argv.every((arg) => typeof arg === "string")) return false;
  const options = launcherOptions(argv);
  if (!options) return false;
  for (let i = 0; i < options.length; i++) {
    const [name = "", inline] = (options[i] ?? "").split("=", 2);
    if (name === "--project-from-cwd") continue;
    const value = inline ?? options[++i];
    if (value === undefined || !OPTIONS[name]?.(value)) return false;
  }
  return true;
}
