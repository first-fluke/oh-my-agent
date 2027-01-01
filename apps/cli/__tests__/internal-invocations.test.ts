import { spawnSync } from "node:child_process";
import { resolve } from "node:path";
import { describe, expect, it } from "vitest";

const CLI = resolve(import.meta.dirname, "..", "cli.ts");

// Commands oma runs on itself (spawned supervisors, OS timers).
// The colon spellings stopped routing when command paths were standardized,
// and nothing failed until the timer or the spawned process ran. An unknown
// option proves the command resolved without executing its action.
const PROBE = "--oma-route-probe";
const internal: Array<[string, string[]]> = [
  // Files of older releases still run these (commands/code/older-names.ts).
  ["cleanup timer of Serena", ["serena", "daemon", "gc"]],
  // Before the canonical spelling, in 15.x.
  ["cleanup timer of Serena, 15.x", ["serena", "daemon:gc"]],
  ["reaper task of Serena", ["serena", "reap", "--quiet"]],
  ["child of an older update", ["serena", "handshake"]],
  ["Dart check in a Git hook", ["serena", "check"]],
  ["MCP entry for Serena", ["bridge", "--context", "oma"]],
  // The detached child of the version gate.
  ["background CLI update", ["hook", "cli-update"]],
  // The wrapper every vendor hook event runs.
  ["installed hook wrapper", ["hook", "run"]],
  // The bridges of the extension hosts.
  ["standalone hook bridge", ["hook", "script"]],
  ["oma-code install child", ["code", "install"]],
  ["scheduled job", ["schedule", "run", "probe"]],
  // Jobs registered before the canonical spelling.
  ["legacy scheduled job", ["schedule:run", "probe"]],
  ["retired scheduled job", ["schedule", "delete", "probe"]],
  [
    "scheduled agent spawn",
    ["agent", "spawn", "agent", "prompt", "session", "--workspace", "."],
  ],
];

describe("internal oma invocations", () => {
  it.each(internal)("%s resolves to a command", (_label, args) => {
    const result = spawnSync("bun", [CLI, ...args, PROBE], {
      encoding: "utf-8",
      env: { ...process.env, OMA_SKIP_VERSION_CHECK: "1" },
    });

    expect(result.stderr).not.toMatch(/Unknown command|Unexpected argument/);
    expect(result.stderr).toMatch(/unknown option|required option/);
  });
});
