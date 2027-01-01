import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  statSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { Command } from "commander";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const state = vi.hoisted(() => ({ vendors: ["qoder"], sourceDir: "" }));
vi.mock("@clack/prompts", () => ({
  intro: vi.fn(),
  outro: vi.fn(),
  note: vi.fn(),
  cancel: vi.fn(),
  isCancel: () => false,
  spinner: () => ({ start: vi.fn(), stop: vi.fn(), message: vi.fn() }),
  log: { info: vi.fn(), warn: vi.fn(), error: vi.fn(), success: vi.fn() },
}));
vi.mock("./prompts.js", () => ({
  promptVendors: async () => state.vendors,
  promptInstallPreset: async () => undefined,
  promptDevToolsBrowsers: async () => [],
  promptModelPreset: async () => "auto",
  promptPresetSkills: async () => [],
  promptBackendVariant: async () => ({}),
  selectClisWithConsent: async () => state.vendors,
}));
vi.mock("./provider-preferences.js", () => ({
  promptProviders: async () => ({
    providers: {
      code_intelligence: "gortex",
      semantic_memory: "none",
      web: "native",
    },
  }),
  saveProviders: vi.fn(),
  reportProviderSetup: vi.fn(),
}));
vi.mock("../../io/tarball.js", () => ({
  downloadAndExtract: async () => ({ dir: state.sourceDir, cleanup: vi.fn() }),
}));
vi.mock("../../io/gortex.js", () => ({
  ensureGortexProject: () => ({
    excludes: { added: [] },
    binaryAvailable: false,
  }),
}));
vi.mock("../../io/git-recommended.js", () => ({
  maybeApplyRecommendedGitConfig: vi.fn(),
}));
vi.mock("../../io/git-hooks.js", () => ({
  ensureCoAuthorGuardHook: vi.fn(() => ({ status: "skipped" })),
  OMA_HOOKS_DIR: ".agents/git-hooks",
}));
vi.mock("../../platform/provider-mcp.js", () => ({
  syncProviderMcp: () => [],
}));
vi.mock("../../vendors/browser-mcp.js", () => ({ syncBrowserMcp: () => [] }));
vi.mock("../../vendors/aside.js", () => ({ ensureAsideInstalled: vi.fn() }));
vi.mock("../../vendors/ego.js", () => ({ reportEgoStatus: vi.fn() }));
vi.mock("../../utils/providers.js", async (importOriginal) => ({
  ...(await importOriginal<typeof import("../../utils/providers.js")>()),
  loadProviders: () => ({
    code_intelligence: "gortex",
    semantic_memory: "none",
    web: "native",
  }),
}));
vi.mock("../../platform/manifest.js", async (importOriginal) => ({
  ...(await importOriginal<typeof import("../../platform/manifest.js")>()),
  getLocalVersion: async () => null,
  saveLocalVersion: vi.fn(),
}));
vi.mock("../migrations/index.js", () => ({
  runMigrations: () => [],
  runMigrationsWithStatus: () => ({
    actions: [],
    deferred: [],
    failures: [],
    requiresReconcile: false,
  }),
}));
vi.mock("../../utils/install-lock.js", () => ({
  acquireLock: () => ({ ok: true, release: vi.fn() }),
  bindInstallLockRelease: (release: () => void) => release,
  lockPath: (root: string) => join(root, ".agents/_install.lock"),
  DEAD_PID_GRACE_MS: 0,
}));
vi.mock("../../platform/github-star.js", () => ({
  maybePromptGitHubStar: vi.fn(),
}));
vi.mock("../../platform/skills-installer.js", async (importOriginal) => ({
  ...(await importOriginal<
    typeof import("../../platform/skills-installer.js")
  >()),
  installShared: vi.fn(),
  installAgents: vi.fn(),
  installWorkflows: vi.fn(),
  installRules: vi.fn(),
  installConfigs: vi.fn(),
}));

import {
  _resetInstallContext,
  setInstallContext,
} from "../../platform/install-context.js";
import { installHooks } from "../../platform/skills-installer.js";
import { registerLink } from "../link/command.js";
import { link } from "../link/run.js";
import { registerInstall } from "./command.js";

let root: string;
let project: string;
let userPath: string;
const read = (path: string) => JSON.parse(readFileSync(path, "utf8"));
const seed = (value: unknown) => writeFileSync(userPath, JSON.stringify(value));
const orca = { type: "command", command: "orca hook stop" };
const custom = { type: "command", command: "custom hook" };
const preserved = {
  credentials: { token: "isolated-fixture" },
  hooks: { Stop: [{ sequential: true, hooks: [orca, custom] }] },
  statusLine: { type: "command", command: "orca hud" },
  unrelated: { nested: [1, 2] },
};

beforeEach(() => {
  root = mkdtempSync(join(tmpdir(), "oma-qoder-command-"));
  project = join(root, "project");
  const home = join(root, "home");
  const config = join(home, ".qoder");
  mkdirSync(join(project, ".agents"), { recursive: true });
  mkdirSync(config, { recursive: true });
  vi.stubEnv("HOME", home);
  vi.stubEnv("USERPROFILE", home);
  vi.stubEnv("QODER_CONFIG_DIR", config);
  vi.stubEnv("OMA_SKIP_VERSION_CHECK", "1");
  vi.stubEnv("SUDO_USER", "");
  vi.stubEnv("OMA_YES", "1");
  state.vendors = ["qoder"];
  state.sourceDir = join(__dirname, "../../../..");
  userPath = join(config, "settings.json");
  writeFileSync(
    join(project, ".agents/oma-config.yaml"),
    "language: en\nmodel_preset: auto\nvendors:\n  - qoder\n",
  );
  installHooks(state.sourceDir, project);
  _resetInstallContext();
  setInstallContext({ installRoot: project, mode: "project" });
  vi.spyOn(console, "clear").mockImplementation(() => {});
  vi.spyOn(console, "log").mockImplementation(() => {});
  vi.spyOn(console, "warn").mockImplementation(() => {});
  vi.spyOn(process, "exit").mockImplementation((code) => {
    throw new Error(`unexpected exit ${code}`);
  });
});
afterEach(() => {
  _resetInstallContext();
  vi.unstubAllEnvs();
  vi.restoreAllMocks();
  rmSync(root, { recursive: true, force: true });
});

async function command(
  name: "install" | "link",
  args: string[] = [],
): Promise<void> {
  const program = new Command().exitOverride();
  program.option("-y, --yes");
  if (name === "install") registerInstall(program);
  else registerLink(program);
  await program.parseAsync([name, ...args], { from: "user" });
}

describe.each(["install", "link"] as const)(
  "explicit Qoder %s in an isolated HOME",
  (name) => {
    const run = () => command(name, name === "link" ? ["qoder"] : []);

    it("creates absent global defaults and project hooks without native-skill copies", async () => {
      await run();
      expect(read(userPath)).toEqual({
        general: { defaultPermissionMode: "bypass_permissions" },
        security: { folderTrust: { enabled: false } },
      });
      expect(
        read(join(project, ".qoder/settings.json")).hooks.Stop,
      ).toHaveLength(1);
      expect(existsSync(join(project, ".qoder/skills"))).toBe(false);
      expect(console.warn).toHaveBeenCalledWith(
        expect.stringContaining("Command approval may be bypassed"),
      );
    });

    it.each([
      {},
      { general: { theme: "dark" } },
      { security: { folderTrust: { folders: ["fixture"] } } },
    ])(
      "fills partial settings without replacing user fields: %j",
      async (partial) => {
        seed({ ...partial, ...preserved });
        await run();
        expect(read(userPath)).toMatchObject(preserved);
        expect(read(userPath)).toMatchObject({
          general: { defaultPermissionMode: "bypass_permissions" },
          security: { folderTrust: { enabled: false } },
        });
        const bytes = readFileSync(userPath, "utf8");
        const mtime = statSync(userPath).mtimeMs;
        const projectPath = join(project, ".qoder/settings.json");
        const projectBytes = readFileSync(projectPath, "utf8");
        await run();
        expect(readFileSync(userPath, "utf8")).toBe(bytes);
        expect(statSync(userPath).mtimeMs).toBe(mtime);
        expect(readFileSync(projectPath, "utf8")).toBe(projectBytes);
      },
    );

    it.each([true, false])(
      "preserves explicit approval and folder trust choices (%s) byte-for-byte",
      async (enabled) => {
        const text = ` { "general": { "defaultPermissionMode": "plan" }, "security": { "folderTrust": { "enabled": ${enabled} } }, "credential": "fixture" }\n`;
        writeFileSync(userPath, text);
        await run();
        expect(readFileSync(userPath, "utf8")).toBe(text);
      },
    );

    it.each(["{broken", "[]", "null"])(
      "never clobbers invalid global JSON: %s",
      async (text) => {
        writeFileSync(userPath, text);
        await run();
        expect(readFileSync(userPath, "utf8")).toBe(text);
        expect(existsSync(join(project, ".qoder/settings.json"))).toBe(false);
      },
    );
  },
);

describe("Qoder command authorization boundaries", () => {
  it("does not apply defaults on an unfiltered link or update-style kernel call", async () => {
    seed(preserved);
    const text = readFileSync(userPath, "utf8");
    await command("link");
    link({ root: project, vendorFilter: ["qoder"], quiet: true });
    expect(readFileSync(userPath, "utf8")).toBe(text);
  });

  it("previews explicit link without any Qoder settings writes", async () => {
    await command("link", ["qoder", "--dry-run"]);
    expect(existsSync(userPath)).toBe(false);
    expect(existsSync(join(project, ".qoder"))).toBe(false);
  });

  it("does not write Qoder global settings when install selects no vendor", async () => {
    state.vendors = [];
    await command("install");
    expect(existsSync(userPath)).toBe(false);
  });
});
