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
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
  installMiniMaxStatusline,
  isOmaHudCommand,
  MINIMAX_CONFIG_FILE,
  MINIMAX_CUSTOM_ITEM,
  miniMaxHudCommand,
  omaMiniMaxStatusLine,
  planMiniMaxCustomCommand,
  planMiniMaxStatusLine,
  removeInstalledMiniMaxStatusline,
} from "./statusline.js";

const REPO_ROOT = join(__dirname, "..", "..", "..", "..");

function readConfig(dataDir: string): string {
  return readFileSync(join(dataDir, MINIMAX_CONFIG_FILE), "utf-8");
}

describe("miniMaxHudCommand", () => {
  it("quotes the script path and escapes quotes", () => {
    expect(miniMaxHudCommand("/tmp/a b/hud-minimax.ts")).toBe(
      'bun "/tmp/a b/hud-minimax.ts"',
    );
    expect(isOmaHudCommand(miniMaxHudCommand("/x/hud-minimax.ts"))).toBe(true);
    expect(isOmaHudCommand("my-own-probe")).toBe(false);
  });
});

describe("planners", () => {
  it("seeds the host default order plus custom-command when absent", () => {
    const plan = planMiniMaxStatusLine(undefined, {
      action: "write",
      command: "c",
    });
    expect(plan).toEqual({ action: "seed", items: omaMiniMaxStatusLine() });
  });

  it("appends to an existing list without touching it", () => {
    const plan = planMiniMaxStatusLine(["model", "git-branch"], {
      action: "write",
      command: "c",
    });
    expect(plan).toEqual({
      action: "append",
      items: ["model", "git-branch", MINIMAX_CUSTOM_ITEM],
    });
  });

  it("never touches a build-mode list", () => {
    expect(
      planMiniMaxStatusLine(["build-mode"], { action: "write", command: "c" }),
    ).toEqual({ action: "kept", reason: "build-mode" });
  });

  it("leaves a list that already has the item (or its alias)", () => {
    expect(
      planMiniMaxStatusLine(["custom"], { action: "write", command: "c" }),
    ).toEqual({ action: "kept", reason: "already-listed" });
  });

  it("adds nothing when the user owns the custom command", () => {
    const commandPlan = planMiniMaxCustomCommand({ command: "my-probe" }, "c");
    expect(commandPlan).toEqual({ action: "kept-user" });
    expect(planMiniMaxStatusLine(undefined, commandPlan)).toEqual({
      action: "kept",
      reason: "user-command",
    });
  });

  it("updates only an oma-installed command", () => {
    expect(
      planMiniMaxCustomCommand({ command: 'bun "/x/hud-minimax.ts"' }, "new"),
    ).toEqual({ action: "update", command: "new" });
    expect(planMiniMaxCustomCommand({ display: "block" }, "new")).toEqual({
      action: "write",
      command: "new",
    });
  });
});

describe("installMiniMaxStatusline / removeInstalledMiniMaxStatusline", () => {
  let dataDir: string;

  beforeEach(() => {
    dataDir = mkdtempSync(join(tmpdir(), "oma-minimax-config-"));
  });

  afterEach(() => {
    rmSync(dataDir, { recursive: true, force: true });
  });

  it("skips when mcode was never initialized", () => {
    const missing = join(dataDir, "nope");
    const result = installMiniMaxStatusline(REPO_ROOT, missing);
    expect(result.action).toBe("skipped-no-host");
    expect(result.changed).toBe(false);
  });

  it("seeds the status line and the HUD command", () => {
    const result = installMiniMaxStatusline(REPO_ROOT, dataDir);
    expect(result.action).toBe("seeded");
    const text = readConfig(dataDir);
    expect(text).toContain("custom-command");
    expect(text).toContain("hud-minimax.ts");
    expect(text).toContain("colorMode: ansi");
  });

  it("preserves comments and unrelated keys", () => {
    writeFileSync(
      join(dataDir, MINIMAX_CONFIG_FILE),
      [
        "# my profile",
        "model: MiniMax-M3",
        "tui:",
        "  showTips: false # keep off",
        "",
      ].join("\n"),
    );
    installMiniMaxStatusline(REPO_ROOT, dataDir);
    const text = readConfig(dataDir);
    expect(text).toContain("# my profile");
    expect(text).toContain("model: MiniMax-M3");
    expect(text).toContain("showTips: false # keep off");
    expect(text).toContain("custom-command");
  });

  it("is idempotent", () => {
    installMiniMaxStatusline(REPO_ROOT, dataDir);
    const first = readConfig(dataDir);
    const second = installMiniMaxStatusline(REPO_ROOT, dataDir);
    expect(second.changed).toBe(false);
    expect(readConfig(dataDir)).toBe(first);
  });

  it("keeps a custom HUD of the user's own", () => {
    writeFileSync(
      join(dataDir, MINIMAX_CONFIG_FILE),
      [
        "tui:",
        "  statusLine:",
        "    - model",
        "  customStatusLine:",
        "    command: my-probe",
        "",
      ].join("\n"),
    );
    const result = installMiniMaxStatusline(REPO_ROOT, dataDir);
    expect(result.action).toBe("kept-user");
    expect(result.changed).toBe(false);
    const text = readConfig(dataDir);
    expect(text).toContain("command: my-probe");
    expect(text).not.toContain("hud-minimax.ts");
  });

  it("reverts only oma's own entries", () => {
    writeFileSync(
      join(dataDir, MINIMAX_CONFIG_FILE),
      ["tui:", "  statusLine:", "    - model", ""].join("\n"),
    );
    installMiniMaxStatusline(REPO_ROOT, dataDir);
    const removed = removeInstalledMiniMaxStatusline(dataDir);
    expect(removed.action).toBe("removed");
    const text = readConfig(dataDir);
    expect(text).toContain("- model");
    expect(text).not.toContain("custom-command");
    expect(text).not.toContain("hud-minimax.ts");
    expect(existsSync(join(dataDir, "oma"))).toBe(false);
  });

  it("leaves a build-mode status bar untouched", () => {
    writeFileSync(
      join(dataDir, MINIMAX_CONFIG_FILE),
      ["tui:", "  statusLine:", "    - build-mode", ""].join("\n"),
    );
    const result = installMiniMaxStatusline(REPO_ROOT, dataDir);
    expect(result.changed).toBe(false);
    expect(result.reason).toBe("build-mode");
    expect(readConfig(dataDir)).not.toContain("hud-minimax.ts");
  });

  it("drops the whole statusLine key when it is still the oma seed", () => {
    installMiniMaxStatusline(REPO_ROOT, dataDir);
    removeInstalledMiniMaxStatusline(dataDir);
    const text = readConfig(dataDir);
    expect(text).not.toContain("statusLine");
    expect(text).not.toContain("customStatusLine");
  });

  it("leaves a custom HUD alone on removal", () => {
    mkdirSync(dataDir, { recursive: true });
    writeFileSync(
      join(dataDir, MINIMAX_CONFIG_FILE),
      ["tui:", "  customStatusLine:", "    command: my-probe", ""].join("\n"),
    );
    const result = removeInstalledMiniMaxStatusline(dataDir);
    expect(result.action).toBe("kept-user");
    expect(readConfig(dataDir)).toContain("command: my-probe");
  });
});
