import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { collectCodexReports } from "./codex-reports.js";

let base: string;
let home: string;
let project: string;

beforeEach(() => {
  base = mkdtempSync(join(tmpdir(), "oma-codex-reports-"));
  home = join(base, "home");
  project = join(base, "project");
  write(join(project, ".agents", "oma-config.yaml"), "vendors: [codex]\n");
});
afterEach(() => {
  rmSync(base, { recursive: true, force: true });
});

function write(path: string, content: string): void {
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, content);
}
const user = (content: string): void =>
  write(join(home, ".codex", "config.toml"), content);
const collect = () => collectCodexReports(project, { env: {}, home });

const PROFILE = `
[permissions.oma]
extends = ":workspace"
[permissions.oma.filesystem.":workspace_roots"]
".agents/results" = "write"
".agents/state" = "write"
`;
const list = (roots: string[]) =>
  `[sandbox_workspace_write]\nwritable_roots = ${JSON.stringify(roots)}\n`;
const trust = () =>
  `[projects.${JSON.stringify(project)}]\ntrust_level = "trusted"\n`;

describe("collectCodexReports", () => {
  it("names the folders and the page when the user has set nothing", () => {
    user("");

    const hint = collect();

    expect(hint?.url).toBe(
      "https://firstfluke.com/oh-my-agent/docs/guide/codex-permissions/",
    );
    expect(hint?.message).toContain(".agents/results and .agents/state");
    expect(hint?.message).toContain(hint?.url);
    expect(hint?.message).not.toContain("\n");
  });

  it.each([
    [
      "the profile of the documentation",
      `default_permissions = "oma"${PROFILE}`,
    ],
    [
      "a profile that extends that one",
      `default_permissions = "mine"\n[permissions.mine]\nextends = "oma"${PROFILE}`,
    ],
    [
      "the profile beside an older mode in the same file",
      `sandbox_mode = "workspace-write"\ndefault_permissions = "oma"${PROFILE}`,
    ],
    ["no sandbox", 'sandbox_mode = "danger-full-access"\n'],
    [
      "no sandbox by a profile",
      'default_permissions = ":danger-full-access"\n',
    ],
  ])("says nothing with %s", (_name, settings) => {
    user(settings);

    expect(collect()).toBeNull();
  });

  it.each([
    ["in full", (dir: string) => join(project, ".agents", dir)],
    ["from the home folder", (dir: string) => `~/../project/.agents/${dir}`],
  ])("says nothing with the older list of both folders, %s", (_name, path) => {
    user(list(["results", "state"].map((dir) => path(dir))));

    expect(collect()).toBeNull();
  });

  it("reads the older list of a trusted project, which replaces the user's", () => {
    const relative = ["../.agents/results", "../.agents/state"];
    write(join(project, ".codex", "config.toml"), list(relative));
    user(`${list([])}${trust()}`);

    expect(collect()).toBeNull();
  });

  it.each([
    ["a profile that is not selected", PROFILE],
    ["another profile", `default_permissions = ":workspace"${PROFILE}`],
    [
      "a profile with one of the folders",
      `default_permissions = "oma"${PROFILE.replace('".agents/state" = "write"\n', "")}`,
    ],
    ["a read-only sandbox", 'sandbox_mode = "read-only"\n'],
  ])("speaks with %s", (_name, settings) => {
    user(settings);

    expect(collect()).not.toBeNull();
  });

  it("speaks when a trusted project goes back to the older setting", () => {
    write(
      join(project, ".codex", "config.toml"),
      'sandbox_mode = "workspace-write"\n',
    );
    user(`default_permissions = "oma"${PROFILE}`);
    expect(collect()).toBeNull();

    user(`default_permissions = "oma"${PROFILE}${trust()}`);
    expect(collect()).not.toBeNull();
  });

  it("says nothing in a project without Codex", () => {
    user("");
    write(join(project, ".agents", "oma-config.yaml"), "vendors: [claude]\n");

    expect(collect()).toBeNull();
  });

  it("says nothing on a computer that never ran Codex", () => {
    expect(collect()).toBeNull();
  });

  it("reads the folder that CODEX_HOME names", () => {
    const named = join(base, "named");
    write(join(named, "config.toml"), "");

    const hint = collectCodexReports(project, {
      env: { CODEX_HOME: named },
      home,
    });

    expect(hint?.message).toContain(".agents/results and .agents/state");
  });
});
