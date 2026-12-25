/** The MCP entries that OMA up to version 28 wrote for Serena. */

/** The contexts it named. Another one is the user's. */
const CONTEXT =
  /^(?:agent|oma|(?:oma-)?(?:codex|ide|claude-code|antigravity))$/;

/** The options it gave, each with a test for the value. */
const OPTIONS: Record<string, (value: string) => boolean> = {
  "--context": (value) => CONTEXT.test(value),
  "--project": () => true,
  "--agent-interface": () => true,
  "--add-mode": (value) => value === "no-memories",
  "--open-web-dashboard": () => true,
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
 * True when `entry` starts Serena in a form that OMA has written. One argument
 * of the user's own makes the entry theirs.
 */
export function isOmaSerenaEntry(entry: Record<string, unknown>): boolean {
  // The opencode family keeps the whole command line in `command`.
  const argv = [entry.command, entry.args ?? []].flat();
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
