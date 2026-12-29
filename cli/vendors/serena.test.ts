import { describe, expect, it } from "vitest";
import { isOmaSerenaEntry, SERENA_MCP } from "./serena.js";

const BRIDGE = ["bridge", "--context", "oma"];
const START = ["start-mcp-server", "--context", "ide", "--project", "."];
/** What a project that chose Serena got from v29.17.0 and from v29.21.2. */
const OPT_IN = ["start-mcp-server", "--context", "ide", "--project-from-cwd"];
const CLOSED = [...OPT_IN, "--open-web-dashboard", "false"];

describe("isOmaSerenaEntry", () => {
  // Every form that link has met is in link-replaces-serena.test.ts.
  it.each([
    ["oma", ...BRIDGE],
    ["oma", ...BRIDGE, "--oma-home", "/data/oma", "--oma-state-home", "/data"],
    ["oma", "bridge", "http://127.0.0.1:12389/mcp", "--context", "oma"],
    ["oma", "bridge", "https://localhost:12389/mcp", "--context", "oma-codex"],
    ["oma", "bridge", "http://[::1]:12389/mcp/", "--context", "ide"],
    ["/opt/node/bin/node", "/opt/oma/cli.js", ...BRIDGE],
    ["npx", "-y", "oh-my-agent@latest", "bridge", "http://localhost:12341/mcp"],
    ["/usr/bin/npx", "oh-my-agent@15.2.0", ...BRIDGE],
    ["uvx", "serena"],
    ["serena", ...START, "--agent-interface=repl"],
  ])("knows %s %s %s %s %s %s", (command, ...args) => {
    expect(isOmaSerenaEntry({ command, args })).toBe(true);
    // OpenCode keeps the whole command line in one list.
    expect(isOmaSerenaEntry({ command: [command, ...args] })).toBe(true);
  });

  it.each([
    // Another project can have chosen these. Its settings are not ours.
    ["serena", ...OPT_IN],
    ["serena", ...CLOSED],
    [SERENA_MCP.command, ...SERENA_MCP.args],
    // And here a user added an option.
    ["serena", ...OPT_IN, "--open-web-dashboard", "true"],
    ["serena", ...OPT_IN, "--agent-interface", "tools"],
    ["serena", ...CLOSED, "--agent-interface", "repl"],
    ["serena", ...START, "--agent-interface", "tools"],
    ["/opt/custom/serena-wrapper", "--listen", "9000"],
    ["my-wrapper", "http://127.0.0.1:12389/mcp"],
    ["uvx", "--from", "git+https://example.com/me", "serena"],
    ["serena", ...START, "--log-level", "DEBUG"],
    ["serena", "start-mcp-server", "--context", "my-team"],
    ["serena", "start-mcp-server", "--context"],
    ["serena", "project", "index"],
    ["oma", "bridge", "https://serena.example.com/mcp", "--context", "oma"],
    ["oma", "bridge", "http://127.example.com/mcp", "--context", "oma"],
    ["oma", "bridge", "http://127.0.0.1:12389/custom", "--context", "oma"],
    ["oma", "bridge", "http://127.0.0.1:12389/mcp", "--context", "my-team"],
    ["oma", "bridge", "http://127.0.0.1:12389/mcp"],
    ["npx", "-y", "another@1", "bridge", "http://localhost:12341/mcp"],
    ["npx", "-y", "oh-my-agent@latest", "bridge"],
  ])("leaves %s %s %s %s %s %s to the user", (command, ...args) => {
    expect(isOmaSerenaEntry({ command, args })).toBe(false);
  });

  it.each([[OPT_IN], [CLOSED]])(
    "knows by its variable that v10.5 to v12.7 wrote %j",
    (args) => {
      const env = { SERENA_LOG_LEVEL: "info" };
      const entry = { command: "serena", args, env };
      expect(isOmaSerenaEntry(entry)).toBe(true);
      expect(isOmaSerenaEntry({ ...entry, env: { MINE: "1" } })).toBe(false);
      // A user added an option to it.
      const changed = [...args, "--log-level", "DEBUG"];
      expect(isOmaSerenaEntry({ ...entry, args: changed })).toBe(false);
    },
  );

  it("leaves an entry without a command to the user", () => {
    expect(isOmaSerenaEntry({ url: "https://serena.example.com/mcp" })).toBe(
      false,
    );
    expect(isOmaSerenaEntry({ command: "serena", args: [1] })).toBe(false);
  });
});
