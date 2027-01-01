/**
 * Regression — antigravity is a homeOnly vendor: agy never reads a
 * project-scoped `.gemini/antigravity-cli/` (settings live in HOME, workspace
 * hooks in `.agents/hooks.json`), so installVendorAdaptations must NOT
 * materialize one.
 */

import { spawnSync } from "node:child_process";
import {
  chmodSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { shellQuote } from "./hooks-composer/hook-command.js";
import { _resetInstallContext, setInstallContext } from "./install-context.js";

const fakeHome = { dir: "" };
const slash = (text: string): string => text.replace(/\\/g, "/");

vi.mock("node:os", async (importOriginal) => {
  const actual = await importOriginal<typeof import("node:os")>();
  return { ...actual, homedir: () => fakeHome.dir || actual.homedir() };
});

import { installVendorAdaptations } from "./vendor-adapter.js";

const repoRoot = join(
  dirname(fileURLToPath(import.meta.url)),
  "..",
  "..",
  "..",
);
const AGY_PROJECT_REL = join(".gemini", "antigravity-cli");

describe("installVendorAdaptations — antigravity homeOnly", () => {
  let installRoot: string;

  beforeEach(() => {
    installRoot = mkdtempSync(join(tmpdir(), "oma-vendor-adapter-"));
    fakeHome.dir = mkdtempSync(join(tmpdir(), "oma-fake-home-"));
  });

  afterEach(() => {
    rmSync(installRoot, { recursive: true, force: true });
    rmSync(fakeHome.dir, { recursive: true, force: true });
    fakeHome.dir = "";
  });

  it("does not create a project .gemini/antigravity-cli/ install", () => {
    installVendorAdaptations(repoRoot, installRoot, ["antigravity"]);
    expect(existsSync(join(installRoot, AGY_PROJECT_REL))).toBe(false);
  });
});

describe("installVendorAdaptations — Qwen native agents", () => {
  let installRoot: string;

  beforeEach(() => {
    installRoot = mkdtempSync(join(tmpdir(), "oma-qwen-vendor-adapter-"));
  });

  afterEach(() => {
    rmSync(installRoot, { recursive: true, force: true });
  });

  it("installs Qwen Code project subagents during vendor reconciliation", () => {
    installVendorAdaptations(repoRoot, installRoot, ["qwen"]);

    const backendAgent = join(
      installRoot,
      ".qwen",
      "agents",
      "backend-engineer.md",
    );
    expect(existsSync(backendAgent)).toBe(true);
  });
});

/** Host, its variable, its folder below HOME, and where its hooks are listed. */
const FOLDERS = [
  ["claude", "CLAUDE_CONFIG_DIR", ".claude", "settings.json"],
  ["codex", "CODEX_HOME", ".codex", "hooks.json"],
  ["copilot", "COPILOT_HOME", ".copilot", "hooks/oma.json"],
  ["grok", "GROK_HOME", ".grok", "hooks/oma-hooks.json"],
  ["qwen", "QWEN_HOME", ".qwen", "settings.json"],
] as const;

describe.each(FOLDERS)("a global installation for %s", (...spec) => {
  const [vendor, variable, path, settings] = spec;
  let root: string;
  let omaHome: string;
  let standard: string;
  let named: string;

  beforeEach(() => {
    root = mkdtempSync(join(tmpdir(), "oma-host-folder-"));
    fakeHome.dir = join(root, "home");
    omaHome = join(root, "it's oma home");
    mkdirSync(omaHome, { recursive: true });
    symlinkSync(
      join(repoRoot, ".agents"),
      join(omaHome, ".agents"),
      "junction",
    );
    standard = join(fakeHome.dir, path);
    named = join(root, "it's an other folder");
    setInstallContext({ mode: "global", installRoot: omaHome });
  });

  afterEach(() => {
    _resetInstallContext();
    vi.unstubAllEnvs();
    rmSync(root, { recursive: true, force: true });
    fakeHome.dir = "";
  });

  /** Install, and say what lies in `folder` afterwards. */
  function install(folder: string) {
    installVendorAdaptations(omaHome, fakeHome.dir, [vendor]);
    const commands: string[] = [];
    JSON.parse(
      readFileSync(join(folder, settings), "utf8"),
      (key, value: unknown) => {
        if (["command", "bash"].includes(key) && typeof value === "string")
          commands.push(value);
        return value;
      },
    );
    const sharedWrapper = join(omaHome, "hooks", "oma-hook.sh");
    const vendorWrapper = join(folder, "hooks", "oma-hook.sh");
    const hooks = commands.filter((command) => command.includes("oma-hook.sh"));
    return {
      hooks,
      // Generated commands join with "/", also on Windows.
      foreign: hooks.filter(
        (command) => !slash(command).includes(slash(shellQuote(sharedWrapper))),
      ),
      sharedWrapper: existsSync(sharedWrapper),
      vendorWrapper: existsSync(vendorWrapper),
      agents: existsSync(join(folder, "agents")),
      rules: existsSync(join(folder, "rules")),
    };
  }

  const complete = {
    hooks: expect.arrayContaining([expect.any(String)]),
    foreign: [],
    sharedWrapper: true,
    vendorWrapper: false,
    agents: true,
    rules: vendor === "claude",
  };

  it("goes into the standard folder while the variable is blank", () => {
    vi.stubEnv(variable, " ");
    expect(install(standard)).toEqual(complete);
  });

  it("goes into the folder that the variable names, and nowhere else", () => {
    vi.stubEnv(variable, named);
    expect(install(named)).toEqual(complete);
    expect(existsSync(standard)).toBe(false);
  });

  it("goes into the standard folder for a mirror, and not into that", () => {
    mkdirSync(join(standard, "skills"), { recursive: true });
    mkdirSync(named);
    symlinkSync(join(standard, "skills"), join(named, "skills"), "junction");
    vi.stubEnv(variable, named);
    expect(install(standard)).toEqual(complete);
    expect(readdirSync(named)).toEqual(["skills"]);
  });

  it("starts its hooks from a folder with a space and a quote", {
    skip: process.platform === "win32",
  }, () => {
    vi.stubEnv(variable, named);
    const [command = ""] = install(named).hooks;
    const oma = join(root, "fake-oma");
    writeFileSync(oma, "#!/bin/sh\nprintf '%s ' \"$@\"\n");
    chmodSync(oma, 0o755);
    const { stdout } = spawnSync("sh", ["-c", command], {
      env: { ...process.env, OMA_BIN: oma },
      encoding: "utf8",
      input: "",
    });
    expect(stdout).toContain(`--vendor ${vendor} --event `);
  });
});
