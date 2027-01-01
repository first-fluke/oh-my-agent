import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("@clack/prompts", () => ({
  intro: vi.fn(),
  outro: vi.fn(),
  note: vi.fn(),
  cancel: vi.fn(),
  log: { info: vi.fn(), warn: vi.fn() },
}));
vi.mock("../../vendors/commandcode/statusline.js", () => ({
  removeInstalledCommandCodeStatusline: () => ({ changed: false }),
}));
vi.mock("../../vendors/minimax/hooks.js", () => ({
  removeMiniMaxHooks: () => ({ changed: false }),
}));
vi.mock("../../vendors/minimax/statusline.js", () => ({
  removeInstalledMiniMaxStatusline: () => ({ changed: false }),
}));

import {
  _resetInstallContext,
  setInstallContext,
} from "../../platform/install-context.js";
import { installHooks } from "../../platform/skills-installer.js";
import { installQoderHooks } from "../../vendors/qoder/hooks.js";
import { uninstall } from "./run.js";

let root: string;
let userDir: string;
const sourceDir = join(__dirname, "../../../..");
const custom = { type: "command", command: "orca hook stop" };
const preserved = {
  hooks: { Stop: [{ hooks: [custom] }] },
  statusLine: { type: "command", command: "orca hud" },
  credential: "test-fixture",
};
const read = (path: string) => JSON.parse(readFileSync(path, "utf8"));
beforeEach(() => {
  root = mkdtempSync(join(tmpdir(), "oma-qoder-uninstall-"));
  userDir = join(root, "home/.qoder");
  mkdirSync(userDir, { recursive: true });
  vi.stubEnv("HOME", join(root, "home"));
  vi.stubEnv("USERPROFILE", join(root, "home"));
  vi.stubEnv("QODER_CONFIG_DIR", userDir);
  _resetInstallContext();
  setInstallContext({ installRoot: root, mode: "project" });
  vi.spyOn(console, "log").mockImplementation(() => {});
});
afterEach(() => {
  _resetInstallContext();
  vi.unstubAllEnvs();
  vi.restoreAllMocks();
  rmSync(root, { recursive: true, force: true });
});

describe("Qoder uninstall lifecycle", () => {
  it("cleans Qoder-only stale wiring in project/local scope and preserves global settings", async () => {
    mkdirSync(join(root, ".qoder"));
    const projectPath = join(root, ".qoder/settings.json");
    const localPath = join(root, ".qoder/settings.local.json");
    const globalPath = join(userDir, "settings.json");
    writeFileSync(projectPath, JSON.stringify(preserved));
    writeFileSync(localPath, JSON.stringify(preserved));
    writeFileSync(globalPath, JSON.stringify(preserved));
    installQoderHooks(sourceDir, root, false);
    const globalBytes = readFileSync(globalPath, "utf8");
    await uninstall({ yes: true });
    expect(read(projectPath)).toEqual(preserved);
    expect(read(localPath)).toEqual(preserved);
    expect(readFileSync(globalPath, "utf8")).toBe(globalBytes);
    expect(existsSync(join(root, ".qoder/hooks/oma-hook.sh"))).toBe(false);
  });

  it("does not remove wiring during dry-run", async () => {
    installQoderHooks(sourceDir, root, false);
    const path = join(root, ".qoder/settings.json");
    const bytes = readFileSync(path, "utf8");
    await uninstall({ dryRun: true });
    expect(readFileSync(path, "utf8")).toBe(bytes);
    expect(existsSync(join(root, ".qoder/hooks/oma-hook.sh"))).toBe(true);
  });

  it("removes only global OMA entries and retains global defaults and user choices", async () => {
    _resetInstallContext();
    setInstallContext({ installRoot: root, mode: "global" });
    const path = join(userDir, "settings.json");
    const original = {
      ...preserved,
      general: { defaultPermissionMode: "bypass_permissions" },
      security: { folderTrust: { enabled: false } },
    };
    writeFileSync(path, JSON.stringify(original));
    installHooks(sourceDir, root);
    installQoderHooks(root, root, true);
    await uninstall({ yes: true });
    expect(read(path)).toEqual(original);
    expect(existsSync(join(userDir, "hooks/oma-hook.sh"))).toBe(false);
    expect(existsSync(join(userDir, "hooks/oma"))).toBe(false);
  });
});
