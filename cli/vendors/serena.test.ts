import { describe, expect, it } from "vitest";
import { isOmaSerenaEntry } from "./serena.js";

const BRIDGE = ["bridge", "--context", "oma"];
const START = ["start-mcp-server", "--context", "ide", "--project", "."];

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
    ["serena", ...START, "--agent-interface=tools"],
  ])("knows %s %s %s %s %s %s", (command, ...args) => {
    expect(isOmaSerenaEntry({ command, args })).toBe(true);
    // OpenCode keeps the whole command line in one list.
    expect(isOmaSerenaEntry({ command: [command, ...args] })).toBe(true);
  });

  it.each([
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

  it("leaves an entry without a command to the user", () => {
    expect(isOmaSerenaEntry({ url: "https://serena.example.com/mcp" })).toBe(
      false,
    );
    expect(isOmaSerenaEntry({ command: "serena", args: [1] })).toBe(false);
  });
});
