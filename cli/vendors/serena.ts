import { isDeepStrictEqual } from "node:util";
import { isRecord } from "../utils/type-guards.js";

/**
 * The host starts this separately installed server over stdio. Without the last
 * option Serena opens its dashboard page in the browser at every start.
 */
export const SERENA_MCP = {
  command: "serena",
  args: [
    "start-mcp-server",
    "--context",
    "ide",
    "--project-from-cwd",
    "--open-web-dashboard",
    "false",
  ],
};

/** What v29.17.0 to v29.21.1 wrote. Provider sync replaces it. */
export const FORMER_SERENA_MCP = {
  command: "serena",
  args: ["start-mcp-server", "--context", "ide", "--project-from-cwd"],
};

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
  "--agent-interface": () => true,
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
 * live in another project's global settings. Only provider sync owns their
 * removal.
 */
export function isOmaSerenaEntry(entry: Record<string, unknown>): boolean {
  // The opencode family keeps the whole command line in `command`.
  const argv = [entry.command, entry.args ?? []].flat();
  const starts = ({ command, args }: typeof SERENA_MCP) =>
    isDeepStrictEqual(argv, [command, ...args]);
  if (starts(FORMER_SERENA_MCP)) return false;
  // From v10.5 to v10.25 Cursor, Kimi and Qwen Code got today's command, too,
  // with a variable that Serena does not read. OMA has written none since v29.
  if (starts(SERENA_MCP))
    return isRecord(entry.env) && entry.env.SERENA_LOG_LEVEL === "info";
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
