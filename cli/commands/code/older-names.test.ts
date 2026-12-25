import { Command } from "commander";
import { afterEach, describe, expect, it, vi } from "vitest";
import { runOmaCode } from "../../io/oma-code-command.js";
import { installOmaCode } from "../../io/oma-code-install.js";
import { runSerenaDaemonGcWatch } from "../../io/serena-daemon.js";
import { retireSerena } from "../../platform/serena-retirement.js";
import { createCommandSurface } from "../../utils/command-surface.js";
import { checkDart } from "./check.js";
import { registerCodeCommands } from "./command.js";
import { registerOlderNames } from "./older-names.js";

vi.mock("../../io/oma-code-command.js", () => ({ runOmaCode: vi.fn() }));
vi.mock("../../io/oma-code-install.js", () => ({ installOmaCode: vi.fn() }));
vi.mock("../../io/serena-daemon.js", () => ({
  runSerenaDaemonGcWatch: vi.fn(),
}));
vi.mock("../../platform/serena-retirement.js", () => ({
  retireSerena: vi.fn(() => ["removed a timer"]),
}));
vi.mock("./check.js", () => ({ checkDart: vi.fn(async () => 1) }));

const printed = vi.spyOn(console, "log").mockImplementation(() => {});

/** As cli.ts does it: older files hold spellings that no command has now. */
async function oma(...args: string[]): Promise<void> {
  const program = new Command("oma").exitOverride();
  registerCodeCommands(program);
  registerOlderNames(program);
  const { normalize } = createCommandSurface(program);
  await program.parseAsync(normalize(args), { from: "user" });
}

afterEach(() => {
  vi.clearAllMocks();
  process.exitCode = undefined;
});

describe("names that files of older releases hold", () => {
  it("starts oma-code for an MCP entry", async () => {
    await oma("bridge", "--context", "ide");

    expect(runOmaCode).toHaveBeenCalledExactlyOnceWith(["mcp"]);
  });

  it.each(["code", "serena"])(
    "checks Dart as `oma %s check`",
    async (group) => {
      await oma(
        group,
        "check",
        "--project",
        "app",
        "--timeout",
        "9",
        "--staged",
      );

      expect(checkDart).toHaveBeenCalledExactlyOnceWith({
        project: "app",
        timeout: "9",
        staged: true,
      });
      expect(process.exitCode).toBe(1);
    },
  );

  it.each([
    ["the timer for servers", ["daemon", "gc"]],
    ["the same timer from 15.x", ["daemon:gc"]],
    ["the timer for language servers", ["reap"]],
  ])("takes Serena away when %s fires", async (_, name) => {
    await oma("serena", ...name, "--quiet");

    expect(retireSerena).toHaveBeenCalledOnce();
    expect(runSerenaDaemonGcWatch).not.toHaveBeenCalled();
    expect(printed).not.toHaveBeenCalled();

    await oma("serena", ...name);
    expect(printed).toHaveBeenCalledWith("removed a timer");
  });

  it("waits for the last server where no timer can", async () => {
    await oma("serena", "daemon", "gc", "--quiet", "--watch");

    expect(retireSerena).toHaveBeenCalledAfter(
      vi.mocked(runSerenaDaemonGcWatch),
    );
  });

  it("fetches oma-code for an OMA that has just updated itself", async () => {
    await oma("serena", "handshake");

    expect(installOmaCode).toHaveBeenCalledOnce();
  });
});
