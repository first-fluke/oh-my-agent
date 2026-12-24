import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { runLast30days } from "./command.js";

const fixture = vi.hoisted(() => ({
  saveDir: "",
  spawn: vi.fn((_command: string, _args: string[]) => ({ status: 0 })),
}));
vi.mock("node:child_process", async (original) => ({
  ...(await original<typeof import("node:child_process")>()),
  spawnSync: fixture.spawn,
}));
vi.mock("./resolve.js", () => ({
  LAST30DAYS_ENV_PYTHON: "LAST30DAYS_PYTHON",
  updateMarketEngine: vi.fn(),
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
