import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { Command } from "commander";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { registerMarketCommand, runLast30days } from "./command.js";

const fixture = vi.hoisted(() => ({
  saveDir: "",
  spawn: vi.fn((_command: string, _args: string[]) => ({ status: 0 })),
  confirm: vi.fn(),
  isUnattended: vi.fn(),
}));
vi.mock("node:child_process", async (original) => ({
  ...(await original<typeof import("node:child_process")>()),
  spawnSync: fixture.spawn,
}));
vi.mock("@clack/prompts", () => ({ confirm: fixture.confirm }));
vi.mock("../../utils/unattended.js", () => ({
  isUnattended: fixture.isUnattended,
}));
vi.mock("./resolve.js", async (original) => ({
  ...(await original<typeof import("./resolve.js")>()),
  resolveMarketEngine: async () => ({
    ok: true,
    engine: { script: "last30days.py" },
    python: { path: "python3" },
    saveDir: fixture.saveDir,
    reason: "",
  }),
}));

const engineArgs = async (args: string[]) => {
  await runLast30days(args);
  return fixture.spawn.mock.lastCall?.[1];
};

beforeEach(() => {
  fixture.saveDir = mkdtempSync(join(tmpdir(), "oma-market-run-"));
});
afterEach(() => {
  rmSync(fixture.saveDir, { recursive: true, force: true });
});

describe("oma market run", () => {
  it.each([
    [["VS Code pain points", "--emit=compact"]],
    [["--discover", "--nominate-only"]],
    [["--discover", "--judgments", "-"]],
    [["--discover", "--finalize", "--angles", "-"]],
  ])("adds the configured save dir to %j", async (args) => {
    expect(await engineArgs(args)).toEqual([
      "last30days.py",
      ...args,
      `--save-dir=${fixture.saveDir}`,
    ]);
  });

  it.each([
    [["--diagnose"]],
    [["--discover", "--nominate-only", "--save-dir=/elsewhere"]],
  ])("passes %j through as it is", async (args) => {
    expect(await engineArgs(args)).toEqual(["last30days.py", ...args]);
  });
});

describe("oma market update", () => {
  let home: string;
  let previousExitCode: typeof process.exitCode;
  let printed: string[];

  beforeEach(() => {
    home = mkdtempSync(join(tmpdir(), "oma-market-home-"));
    vi.stubEnv("HOME", home);
    vi.stubEnv("USERPROFILE", home);
    vi.stubEnv("LAST30DAYS_HOME", "");
    previousExitCode = process.exitCode;
    process.exitCode = 0;
    printed = [];
    const print = (line: string) => {
      printed.push(line);
    };
    vi.spyOn(console, "log").mockImplementation(print);
    vi.spyOn(console, "error").mockImplementation(print);
    fixture.spawn.mockClear();
    fixture.confirm.mockReset().mockResolvedValue(false);
    fixture.isUnattended.mockReturnValue(false);
  });
  afterEach(() => {
    process.exitCode = previousExitCode;
    vi.restoreAllMocks();
    vi.unstubAllEnvs();
    rmSync(home, { recursive: true, force: true });
  });

  const run = async (args: string[]) => {
    // The root program has the same option and takes it first.
    const program = new Command().option("-y, --yes");
    registerMarketCommand(program);
    await program.parseAsync(args, { from: "user" });
  };
  const startedPrograms = () => fixture.spawn.mock.calls.map(([name]) => name);

  it.each([
    ["nobody is at the terminal", ["market", "update"], true],
    ["the output is JSON", ["market", "update", "--json"], false],
  ])("installs nothing and names --yes when %s", async (_when, args, alone) => {
    fixture.isUnattended.mockReturnValue(alone);
    await run(args);
    expect(startedPrograms()).toEqual([]);
    expect(fixture.confirm).not.toHaveBeenCalled();
    expect(printed.join("\n")).toContain("oma market update --yes");
    expect(process.exitCode).toBe(1);
  });

  it.each([
    ["a yes", true, ["bunx"]],
    ["a no", false, []],
    ["Ctrl+C", Symbol("cancel"), []],
  ])("follows %s in the terminal", async (_name, answer, programs) => {
    fixture.confirm.mockResolvedValue(answer);
    await run(["market", "update"]);
    expect(startedPrograms()).toEqual(programs);
  });

  it.each([
    [["market", "update", "--yes"]],
    [["market", "update", "-y", "--json"]],
    [["--yes", "market", "update"]],
  ])("installs without a question for %j", async (args) => {
    fixture.isUnattended.mockReturnValue(true);
    await run(args);
    expect(fixture.confirm).not.toHaveBeenCalled();
    expect(startedPrograms()).toEqual(["bunx"]);
  });

  it("says which copy it would replace", async () => {
    const copy = join(home, ".agents", "skills", "last30days");
    mkdirSync(join(copy, "scripts"), { recursive: true });
    writeFileSync(join(copy, "scripts", "last30days.py"), "");
    writeFileSync(join(copy, "SKILL.md"), "---\nversion: 3.21.1\n---\n");
    await run(["market", "update"]);
    expect(fixture.confirm).toHaveBeenCalledWith({
      message: expect.stringContaining(`Replace 3.21.1 in ${copy}?`),
      initialValue: false,
    });
  });
});
