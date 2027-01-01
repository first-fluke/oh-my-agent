import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { cursorCommand } from "./command.js";

describe("cursorCommand", () => {
  let bin: string;
  beforeEach(() => {
    bin = mkdtempSync(join(tmpdir(), "oma-cursor-command-"));
    vi.stubEnv("PATH", bin);
  });
  afterEach(() => {
    vi.unstubAllEnvs();
    rmSync(bin, { recursive: true, force: true });
  });

  const install = (name: string) =>
    writeFileSync(
      join(bin, process.platform === "win32" ? `${name}.cmd` : name),
      "",
      { mode: 0o755 },
    );

  it("starts `cursor agent` when the editor's command is there", () => {
    install("cursor");
    install("cursor-agent");
    expect(cursorCommand()).toEqual({ command: "cursor", args: ["agent"] });
  });

  it("starts `cursor-agent` without the word `agent` when only the CLI is there", () => {
    install("cursor-agent");
    expect(cursorCommand("cursor")).toEqual({
      command: "cursor-agent",
      args: [],
    });
  });

  it("names `cursor` when neither is there", () => {
    expect(cursorCommand()).toEqual({ command: "cursor", args: ["agent"] });
  });

  it.each([
    ["cursor-agent", []],
    ["/opt/bin/agent", []],
    ["C:\\bin\\cursor-agent.exe", []],
    ["/opt/bin/cursor", ["agent"]],
    ["my-wrapper", ["agent"]],
  ])("keeps the configured %s", (command, args) => {
    install("cursor-agent");
    expect(cursorCommand(command)).toEqual({ command, args });
  });
});
