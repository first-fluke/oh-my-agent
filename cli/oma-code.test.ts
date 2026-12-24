import { spawnSync } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { OMA_CODE_TOOLS } from "./vendors/oma-code.js";

const COMMAND = join(import.meta.dirname, "oma-code.ts");

describe("the command oma-code", () => {
  let home: string;

  beforeEach(() => {
    home = mkdtempSync(join(tmpdir(), "oma-code-"));
  });
  afterEach(() => {
    rmSync(home, { recursive: true, force: true });
  });

  function run(args: string[], input = "", program = "") {
    return spawnSync(process.execPath, [COMMAND, ...args], {
      encoding: "utf8",
      input,
      env: { ...process.env, OMA_HOME: home, OMA_CODE_BIN: program },
    });
  }

  it("lets the program take over", () => {
    const script =
      "process.stdin.on('data', (text) => { console.log(text + process.argv[1]); process.exit(7) })";
    // Node itself is a program that every system has.
    const { stdout, status } = run(
      ["-e", script, "an argument"],
      "asked ",
      process.execPath,
    );
    expect({ stdout, status }).toEqual({
      stdout: "asked an argument\n",
      status: 7,
    });
  });

  it("says where it looked and what to do", () => {
    const { stderr, status } = run(["--version"]);
    expect(stderr).toContain(join(home, "tools", "oma-code"));
    expect(stderr).toContain("Run `oma code install`");
    expect(status).toBe(1);
  });

  it("names a program of the user that is gone", () => {
    const gone = join(home, "gone");
    expect(run(["ask"], "", gone).stderr).toContain(
      `OMA_CODE_BIN names ${gone}`,
    );
  });

  it("gives a host a server that says the same", () => {
    const params = { protocolVersion: "2025-11-25", name: "code_search" };
    const requests = ["initialize", "tools/list", "tools/call", "prompts/list"];
    const { stdout, status } = run(
      ["mcp"],
      [
        JSON.stringify({ method: "notifications/initialized" }),
        ...requests.map((method, id) => JSON.stringify({ id, method, params })),
      ].join("\n"),
    );
    const answers = stdout
      .trim()
      .split("\n")
      .map((line) => JSON.parse(line));
    const hint = expect.stringContaining("Run `oma code install`");
    expect(answers).toMatchObject([
      {
        id: 0,
        result: {
          protocolVersion: "2025-11-25",
          capabilities: { tools: {} },
          serverInfo: { name: "oma-code" },
        },
      },
      { id: 1, result: { tools: OMA_CODE_TOOLS.map((name) => ({ name })) } },
      {
        id: 2,
        result: { content: [{ type: "text", text: hint }], isError: true },
      },
      { id: 3, error: { code: -32601 } },
    ]);
    expect(status).toBe(0);
  });
});
