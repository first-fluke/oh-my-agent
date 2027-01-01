import { join, resolve } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { files } from "../test/files-in-memory.js";
import { syncHostSettings } from "./host-settings.js";

vi.mock(
  "node:fs",
  async () => (await import("../test/files-in-memory.js")).fsInMemory,
);
vi.mock("../utils/safe-write.js", async () => {
  const { files } = await import("../test/files-in-memory.js");
  const write = (path: string, text: string) => files.set(path, text);
  return { atomicWriteFileSync: write, safeWriteFile: write };
});

const root = resolve("/project");
const home = resolve("/user");
const project = join(root, ".claude", "settings.json");
const user = join(home, ".claude", "settings.json");
const EMPTY = { commit: "", pr: "" };
const OMA = {
  commit: expect.stringContaining("Generated with oh-my-agent"),
  pr: expect.stringContaining("Generated with [oh-my-agent]"),
};

/** Sync with oma's text on or off. Returns the files that changed. */
function sync(enabled: boolean, global = false): string[] {
  files.set(
    join(root, ".agents", "oma-config.yaml"),
    `scm:\n  co_author:\n    enabled: ${enabled}\n`,
  );
  return syncHostSettings(root, ["claude"], { global, home, quiet: true });
}
const put = (path: string, attribution: unknown) =>
  files.set(path, JSON.stringify({ attribution }));
const attribution = (path: string): unknown =>
  JSON.parse(files.get(path) ?? "{}").attribution;

afterEach(() => files.clear());

// Unset, Claude Code adds its own lines to commits and pull requests.
describe("Claude Code's attribution with oma's text off", () => {
  it("is empty when nothing was set, and the next run changes nothing", () => {
    expect(sync(false)).toEqual([project]);
    expect(attribution(project)).toEqual(EMPTY);
    expect(sync(false)).toEqual([]);
  });

  it("is empty after oma's text", () => {
    sync(true);
    expect(attribution(project)).toEqual(OMA);
    sync(false);
    expect(attribution(project)).toEqual(EMPTY);
  });

  it("keeps a text of the user, and only fills the other key", () => {
    put(project, { pr: "Mine", sessionUrl: true });
    sync(false);
    expect(attribution(project)).toEqual({
      commit: "",
      pr: "Mine",
      sessionUrl: true,
    });
  });

  it("is empty in the user's file of a global install", () => {
    sync(true, true);
    expect(attribution(user)).toEqual(OMA);
    expect(sync(false, true)).toEqual([user]);
    expect(attribution(user)).toEqual(EMPTY);
  });

  it("is empty in a project below a global install with oma's text", () => {
    sync(true, true);
    sync(false);
    expect(attribution(project)).toEqual(EMPTY);
  });

  // The project's file would win over the user's.
  it.each([
    ["a text", { commit: "Mine" }, { pr: "" }],
    ["false", false, undefined],
    ["an empty text", { commit: "" }, EMPTY],
  ])("leaves %s in the user's own file in force", (_, own, expected) => {
    sync(true);
    put(user, own);
    sync(false);
    expect(attribution(project)).toEqual(expected);
    expect(attribution(user)).toEqual(own);
  });
});

it("keeps an empty text of the user when oma's text is on", () => {
  put(project, { commit: "" });
  sync(true);
  expect(attribution(project)).toEqual({ commit: "", pr: OMA.pr });
});
