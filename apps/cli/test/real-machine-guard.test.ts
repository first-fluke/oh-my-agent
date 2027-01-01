import childProcess, { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, writeFileSync } from "node:fs";
import { rm, writeFile } from "node:fs/promises";
import { homedir } from "node:os";
import { join } from "node:path";
import { promisify } from "node:util";
import { describe, expect, it } from "vitest";
import { SCHEDULER_COMMANDS } from "./isolated-home.js";
import { takeViolations } from "./setup-real-machine-guard.js";

const REAL_HOME = process.env.OMA_TEST_REAL_HOME as string;
const PROBE = join(REAL_HOME, `oma-guard-probe-${process.pid}`);
const BLOCKED = /^Test guard: blocked/;

describe("the test guard", () => {
  it("gives this process and its children another home", () => {
    expect(homedir()).toBe(process.env.OMA_TEST_HOME);
    expect(homedir()).not.toBe(REAL_HOME);
    const child = spawnSync(
      process.execPath,
      ["-p", "require('node:os').homedir()"],
      { encoding: "utf8" },
    );
    expect(child.stdout.trim()).toBe(homedir());
  });

  it("blocks writes below the real home and reports them", async () => {
    expect(() => writeFileSync(PROBE, "")).toThrow(BLOCKED);
    expect(() => mkdirSync(PROBE)).toThrow(BLOCKED);
    expect(() => writeFile(PROBE, "")).toThrow(BLOCKED);
    expect(() => rm(PROBE, { force: true })).toThrow(BLOCKED);
    expect(existsSync(PROBE)).toBe(false);
    expect(takeViolations()).toHaveLength(4);
  });

  it("blocks the scheduler and reports it", () => {
    // Harmless should the guard fail: these only print something.
    for (const name of SCHEDULER_COMMANDS)
      expect(() => spawnSync(name, ["/?"])).toThrow(BLOCKED);
    expect(() => childProcess.execSync("schtasks /?")).toThrow(BLOCKED);
    expect(() => promisify(childProcess.exec)("schtasks /?")).toThrow(BLOCKED);
    expect(takeViolations()).toHaveLength(SCHEDULER_COMMANDS.length + 2);
  });

  it("blocks a child that would find the real home", () => {
    const env = { ...process.env, HOME: undefined, USERPROFILE: undefined };
    expect(() => spawnSync(process.execPath, ["-v"], { env })).toThrow(BLOCKED);
    expect(takeViolations()).toHaveLength(1);
  });

  it("gives children a scheduler that does nothing", () => {
    const script = `const { status } = require("node:child_process").spawnSync("schtasks", ["/Query"]);
      process.exit(status === 0 ? 0 : 7)`;
    expect(spawnSync(process.execPath, ["-e", script]).status).toBe(7);
    // The Windows stand-in is a copied program, which cannot report the call.
    expect(takeViolations()).toEqual(
      process.platform === "win32" ? [] : ["schtasks /Query"],
    );
  });
});
