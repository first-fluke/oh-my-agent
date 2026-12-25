import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { agentMemoryServicePath } from "../../platform/agentmemory/service-files.js";
import {
  _resetInstallContext,
  setInstallContext,
} from "../../platform/install-context.js";
import { recordManagedSkills } from "../../platform/managed-skill-ownership.js";
import { moveToSharedFolder } from "../../platform/old-host-entries.js";
import { serenaTimers } from "../../platform/serena-retirement.js";
import { stampWorkflowWrapper } from "../../test/workflow-wrapper.js";
import { buildRemovalPlan, uninstall } from "./run.js";

// buildRemovalPlan resolves home-consent vendor dirs (hermes, antigravity,
// kimi) via homedir(); tests must NEVER scan or mutate the real HOME.
// `mock.home` defaults to a nonexistent sentinel and is pointed at a fresh
// tmp dir per test that needs it.
// Hoisted: some modules resolve paths under homedir() while they load.
const mock = vi.hoisted(() => ({
  home: "/nonexistent-oma-uninstall-test-home",
}));
vi.mock("node:os", async (importOriginal) => {
  const actual = await importOriginal<typeof import("node:os")>();
  return {
    ...actual,
    homedir: () => mock.home,
    default: { ...actual, homedir: () => mock.home },
  };
});

// Never touch this machine's real launchd, systemd or Task Scheduler.
const services = vi.hoisted(() => ({ uninstallAgentMemoryService: vi.fn() }));
vi.mock("../../platform/agentmemory-service.js", () => services);
vi.mock("../../platform/serena-retirement.js", () => ({
  serenaTimers: vi.fn(() => []),
}));

// ── Helpers ──────────────────────────────────────────────────────────────────

const tmpDirs: string[] = [];

function makeTmpDir(): string {
  const d = fs.mkdtempSync(path.join(os.tmpdir(), "oma-uninstall-test-"));
  tmpDirs.push(d);
  return d;
}

/**
 * Seed a minimal oma-installed layout under `root`:
 *  - .agents/skills/oma-frontend/  (real dir — oma-owned)
 *  - .agents/workflows/            (real dir — oma-owned)
 *  - .agents/rules/                (real dir — oma-owned)
 *  - .agents/config/               (real dir — oma-owned)
 *  - .agents/_install.json         (file — oma metadata)
 *  - .agents/oma-config.yaml       (file — user-owned)
 *  - .agents/mcp.json              (file — user-owned)
 *  - .claude/skills/oma-frontend -> .agents/skills/oma-frontend  (symlink — oma-owned)
 *  - .claude/skills/my-custom/     (real dir — user-authored)
 */
function seedOmaLayout(root: string): void {
  // SSOT dirs
  const agentsDir = path.join(root, ".agents");
  const skillDir = path.join(agentsDir, "skills", "oma-frontend");
  const workflowsDir = path.join(agentsDir, "workflows");
  const rulesDir = path.join(agentsDir, "rules");
  const configDir = path.join(agentsDir, "config");

  fs.mkdirSync(skillDir, { recursive: true });
  fs.mkdirSync(workflowsDir, { recursive: true });
  fs.mkdirSync(rulesDir, { recursive: true });
  fs.mkdirSync(configDir, { recursive: true });
  recordManagedSkills(root, ["oma-frontend"]);

  // Metadata now lives inside _version.json (see Plan A merge)
  fs.writeFileSync(
    path.join(agentsDir, "skills", "_version.json"),
    JSON.stringify({ schemaVersion: 2, version: "8.5.2", mode: "project" }),
    "utf-8",
  );

  // User-owned
  fs.writeFileSync(
    path.join(agentsDir, "oma-config.yaml"),
    "language: en\n",
    "utf-8",
  );
  fs.writeFileSync(
    path.join(agentsDir, "mcp.json"),
    JSON.stringify({ mcpServers: {} }),
    "utf-8",
  );

  // Vendor symlink (oma-owned)
  const claudeSkillsDir = path.join(root, ".claude", "skills");
  fs.mkdirSync(claudeSkillsDir, { recursive: true });
  fs.symlinkSync(
    skillDir,
    path.join(claudeSkillsDir, "oma-frontend"),
    "junction",
  );

  // User-authored real dir (not a symlink)
  fs.mkdirSync(path.join(claudeSkillsDir, "my-custom"), { recursive: true });
}

// ── Setup / Teardown ──────────────────────────────────────────────────────────

beforeEach(() => {
  _resetInstallContext();
  vi.clearAllMocks();
  mock.home = "/nonexistent-oma-uninstall-test-home";
});

afterEach(() => {
  _resetInstallContext();
  vi.unstubAllEnvs();
  for (const d of tmpDirs) {
    fs.rmSync(d, { recursive: true, force: true });
  }
  tmpDirs.length = 0;
});

// ── Tests ─────────────────────────────────────────────────────────────────────

describe("buildRemovalPlan", () => {
  // Workflow file symlinks need elevated privileges on Windows.
  it("global removal uses native HOME projections while preserving unrelated source and user files", {
    skip: process.platform === "win32",
  }, async () => {
    const root = makeTmpDir();
    mock.home = makeTmpDir();
    setInstallContext({ installRoot: root, mode: "global" });
    seedOmaLayout(root);
    const skill = path.join(root, ".agents", "skills", "oma-frontend");
    const common = path.join(mock.home, ".agents", "skills", "oma-frontend");
    const vendor = path.join(mock.home, ".codex", "skills", "oma-frontend");
    for (const link of [common, vendor]) {
      fs.mkdirSync(path.dirname(link), { recursive: true });
      fs.symlinkSync(skill, link, "dir");
    }
    const user = path.join(mock.home, ".agents", "skills", "user-skill");
    fs.mkdirSync(user);
    fs.writeFileSync(path.join(user, "SKILL.md"), "user content");
    const commands = path.join(mock.home, ".zcode", "commands");
    fs.mkdirSync(commands, { recursive: true });
    const workflow = path.join(root, ".agents", "workflows", "debug.md");
    fs.writeFileSync(workflow, "# Debug");
    const command = path.join(commands, "debug.md");
    fs.symlinkSync(workflow, command);
    const planned = buildRemovalPlan(root).omaOwned.map((entry) => entry.path);
    expect(planned).toContain(common);
    expect(planned).toContain(vendor);
    expect(planned).toContain(command);
    await uninstall({ yes: true });
    expect(fs.existsSync(common)).toBe(false);
    expect(fs.existsSync(vendor)).toBe(false);
    expect(fs.readFileSync(path.join(user, "SKILL.md"), "utf8")).toBe(
      "user content",
    );
  });
  it("preserves unregistered SSOT skills and their vendor links", async () => {
    const root = makeTmpDir();
    setInstallContext({ installRoot: root, mode: "project" });
    seedOmaLayout(root);
    const userSkill = path.join(root, ".agents/skills/third-party-skill");
    fs.mkdirSync(userSkill, { recursive: true });
    fs.writeFileSync(path.join(userSkill, "SKILL.md"), "# Third-party skill\n");
    const vendorLink = path.join(root, ".claude/skills/third-party-skill");
    fs.symlinkSync(userSkill, vendorLink, "junction");

    await uninstall({ yes: true });

    expect(fs.existsSync(path.join(userSkill, "SKILL.md"))).toBe(true);
    expect(fs.lstatSync(vendorLink).isSymbolicLink()).toBe(true);
  });

  it("dry-run: produces expected oma-owned entries and does not modify the fs", () => {
    const root = makeTmpDir();
    setInstallContext({ installRoot: root, mode: "project" });
    seedOmaLayout(root);

    const { omaOwned, userOwned } = buildRemovalPlan(root);

    // oma-owned: skill dir, workflows, rules, config, oma-frontend symlink
    // (_version.json — which now carries install metadata — lives inside
    // .agents/skills/ and is removed as part of the skills directory deletion)
    const omaOwnedPaths = omaOwned.map((e) => e.path);
    expect(omaOwnedPaths).toContain(
      path.join(root, ".agents", "skills", "oma-frontend"),
    );
    expect(omaOwnedPaths).toContain(path.join(root, ".agents", "workflows"));
    expect(omaOwnedPaths).toContain(path.join(root, ".agents", "rules"));
    expect(omaOwnedPaths).toContain(path.join(root, ".agents", "config"));
    expect(omaOwnedPaths).toContain(
      path.join(root, ".claude", "skills", "oma-frontend"),
    );

    // user-owned: oma-config.yaml, mcp.json, my-custom real dir
    const userOwnedPaths = userOwned.map((e) => e.path);
    expect(userOwnedPaths).toContain(
      path.join(root, ".agents", "oma-config.yaml"),
    );
    expect(userOwnedPaths).toContain(path.join(root, ".agents", "mcp.json"));
    expect(userOwnedPaths).toContain(
      path.join(root, ".claude", "skills", "my-custom"),
    );

    // oma-config.yaml must NOT be in omaOwned
    expect(omaOwnedPaths).not.toContain(
      path.join(root, ".agents", "oma-config.yaml"),
    );

    // Filesystem must be untouched
    expect(fs.existsSync(path.join(root, ".agents", "oma-config.yaml"))).toBe(
      true,
    );
    expect(
      fs.existsSync(path.join(root, ".agents", "skills", "_version.json")),
    ).toBe(true);
  });

  it("user-authored real dir in .claude/skills/ is in userOwned and NOT in omaOwned", () => {
    const root = makeTmpDir();
    setInstallContext({ installRoot: root, mode: "project" });
    seedOmaLayout(root);

    const { omaOwned, userOwned } = buildRemovalPlan(root);

    const myCustomPath = path.join(root, ".claude", "skills", "my-custom");
    expect(userOwned.map((e) => e.path)).toContain(myCustomPath);
    expect(omaOwned.map((e) => e.path)).not.toContain(myCustomPath);
  });

  it("oma-config.cue is preserved in userOwned and NOT in omaOwned", () => {
    const root = makeTmpDir();
    setInstallContext({ installRoot: root, mode: "project" });
    seedOmaLayout(root);
    fs.writeFileSync(
      path.join(root, ".agents", "oma-config.cue"),
      "package config\n",
      "utf-8",
    );

    const { omaOwned, userOwned } = buildRemovalPlan(root);

    const cuePath = path.join(root, ".agents", "oma-config.cue");
    expect(userOwned.map((e) => e.path)).toContain(cuePath);
    expect(omaOwned.map((e) => e.path)).not.toContain(cuePath);
  });

  it("oma-config.yaml is always in userOwned", () => {
    const root = makeTmpDir();
    setInstallContext({ installRoot: root, mode: "project" });
    seedOmaLayout(root);

    const { userOwned, omaOwned } = buildRemovalPlan(root);

    const cfgPath = path.join(root, ".agents", "oma-config.yaml");
    expect(userOwned.map((e) => e.path)).toContain(cfgPath);
    expect(omaOwned.map((e) => e.path)).not.toContain(cfgPath);
  });
});

describe("uninstall (actual removal with --yes)", () => {
  // Workflow file symlinks need elevated privileges on Windows.
  it("removes workflow links and preserves user files in their directories", {
    skip: process.platform === "win32",
  }, async () => {
    const root = makeTmpDir();
    setInstallContext({ installRoot: root, mode: "project" });
    seedOmaLayout(root);
    const workflow = path.join(root, ".agents", "workflows", "debug.md");
    fs.writeFileSync(workflow, "# Debug\n");
    const workflowDir = path.join(root, ".claude", "skills", "debug");
    fs.mkdirSync(path.join(workflowDir, "scripts"), { recursive: true });
    const link = path.join(workflowDir, "SKILL.md");
    fs.symlinkSync(workflow, link);
    const note = path.join(workflowDir, "notes.md");
    const script = path.join(workflowDir, "scripts", "diagnose.sh");
    fs.writeFileSync(note, "My debugging notes.\n");
    fs.writeFileSync(script, "echo diagnose\n");

    const { omaOwned, userOwned } = buildRemovalPlan(root);
    expect(omaOwned).toContainEqual(
      expect.objectContaining({ path: link, kind: "symlink" }),
    );
    expect(omaOwned.map((entry) => entry.path)).not.toContain(workflowDir);
    expect(userOwned.map((entry) => entry.path)).toContain(workflowDir);

    await uninstall({ yes: true });

    expect(() => fs.lstatSync(link)).toThrow(
      expect.objectContaining({ code: "ENOENT" }),
    );
    expect(fs.readFileSync(note, "utf-8")).toBe("My debugging notes.\n");
    expect(fs.readFileSync(script, "utf-8")).toBe("echo diagnose\n");
  });

  // Workflow file symlinks need elevated privileges on Windows.
  it("removes workflow directories after their only link is removed", {
    skip: process.platform === "win32",
  }, async () => {
    const root = makeTmpDir();
    setInstallContext({ installRoot: root, mode: "project" });
    seedOmaLayout(root);
    const workflow = path.join(root, ".agents", "workflows", "debug.md");
    fs.writeFileSync(workflow, "# Debug\n");
    const workflowDir = path.join(root, ".claude", "skills", "debug");
    fs.mkdirSync(workflowDir, { recursive: true });
    fs.symlinkSync(workflow, path.join(workflowDir, "SKILL.md"));

    const { omaOwned } = buildRemovalPlan(root);
    expect(omaOwned).toContainEqual(
      expect.objectContaining({
        path: workflowDir,
        kind: "dir",
        removeIfEmpty: true,
      }),
    );

    await uninstall({ yes: true });

    expect(fs.existsSync(workflowDir)).toBe(false);
  });

  it("removes oma-owned entries and preserves user-owned files", async () => {
    const root = makeTmpDir();
    setInstallContext({ installRoot: root, mode: "project" });
    seedOmaLayout(root);

    await uninstall({ yes: true });

    // oma-owned dirs should be gone
    expect(fs.existsSync(path.join(root, ".agents", "workflows"))).toBe(false);
    expect(fs.existsSync(path.join(root, ".agents", "rules"))).toBe(false);
    expect(fs.existsSync(path.join(root, ".agents", "config"))).toBe(false);
    expect(
      fs.existsSync(path.join(root, ".agents", "skills", "oma-frontend")),
    ).toBe(false);

    // oma symlink in .claude/skills should be gone
    expect(
      fs.existsSync(path.join(root, ".claude", "skills", "oma-frontend")),
    ).toBe(false);

    // user-owned: oma-config.yaml must survive
    expect(fs.existsSync(path.join(root, ".agents", "oma-config.yaml"))).toBe(
      true,
    );

    // user-owned: mcp.json must survive
    expect(fs.existsSync(path.join(root, ".agents", "mcp.json"))).toBe(true);

    // user-authored real dir must survive
    expect(
      fs.existsSync(path.join(root, ".claude", "skills", "my-custom")),
    ).toBe(true);

    // skills/_version.json is removed with the .agents/skills directory
    expect(
      fs.existsSync(path.join(root, ".agents", "skills", "_version.json")),
    ).toBe(false);
  });

  it("removes the folders for reports and notes unless an agent wrote there", async () => {
    const root = makeTmpDir();
    setInstallContext({ installRoot: root, mode: "project" });
    seedOmaLayout(root);
    const [results = "", state = ""] = ["results", "state"].map((name) =>
      path.join(root, ".agents", name),
    );
    // Only the record of the skills, which goes with them.
    expect(fs.readdirSync(state)).toEqual(["managed-skills.json"]);
    fs.mkdirSync(results);

    await uninstall({ yes: true });

    expect(fs.existsSync(state)).toBe(false);
    expect(fs.existsSync(results)).toBe(false);

    fs.mkdirSync(results);
    fs.writeFileSync(path.join(results, "result-qa.md"), "mine");
    seedOmaLayout(root);
    fs.writeFileSync(path.join(state, "note.md"), "mine");

    await uninstall({ yes: true });

    expect(fs.readdirSync(results)).toEqual(["result-qa.md"]);
    expect(fs.readdirSync(state)).toEqual(["note.md"]);
  });
});

// ── Task 44 extended test suite ───────────────────────────────────────────────

describe("uninstall extended — dry-run vs real removal symmetry", () => {
  it("dry-run preview paths match the set of paths actually removed", async () => {
    const root = makeTmpDir();
    setInstallContext({ installRoot: root, mode: "project" });
    seedOmaLayout(root);

    // Capture the removal plan produced by buildRemovalPlan (same logic used
    // by both dry-run and the real run) so we can compare them.
    const { omaOwned: planEntries } = buildRemovalPlan(root);
    const previewPaths = new Set(planEntries.map((e) => e.path));
    expect(previewPaths.size).toBeGreaterThan(0);

    // Real run: execute removal
    _resetInstallContext();
    setInstallContext({ installRoot: root, mode: "project" });
    await uninstall({ yes: true });

    // Every path that was in the preview should now be absent.
    const survivors = [...previewPaths].filter((p) => fs.existsSync(p));
    expect(survivors, "previewed paths that were not removed").toEqual([]);
  });
});

describe("uninstall extended — user content preservation", () => {
  it("oma-config.yaml survives a full uninstall", async () => {
    const root = makeTmpDir();
    setInstallContext({ installRoot: root, mode: "project" });
    seedOmaLayout(root);

    await uninstall({ yes: true });

    const cfgPath = path.join(root, ".agents", "oma-config.yaml");
    expect(fs.existsSync(cfgPath)).toBe(true);
    expect(fs.readFileSync(cfgPath, "utf-8")).toBe("language: en\n");
  });

  it("mcp.json survives a full uninstall", async () => {
    const root = makeTmpDir();
    setInstallContext({ installRoot: root, mode: "project" });
    seedOmaLayout(root);

    await uninstall({ yes: true });

    const mcpPath = path.join(root, ".agents", "mcp.json");
    expect(fs.existsSync(mcpPath)).toBe(true);
    expect(JSON.parse(fs.readFileSync(mcpPath, "utf-8"))).toEqual({
      mcpServers: {},
    });
  });

  it("user-authored skill dir (real dir, no marker) survives", async () => {
    const root = makeTmpDir();
    setInstallContext({ installRoot: root, mode: "project" });
    seedOmaLayout(root);

    // Ensure the user-authored dir has a file in it (confirms it's a real dir)
    const userSkillDir = path.join(root, ".claude", "skills", "my-custom");
    fs.writeFileSync(
      path.join(userSkillDir, "SKILL.md"),
      "# My custom skill\n",
      "utf-8",
    );

    await uninstall({ yes: true });

    expect(fs.existsSync(userSkillDir)).toBe(true);
    expect(fs.existsSync(path.join(userSkillDir, "SKILL.md"))).toBe(true);
  });

  it("oma-owned symlink removed; user-authored real dir preserved side-by-side", async () => {
    const root = makeTmpDir();
    setInstallContext({ installRoot: root, mode: "project" });
    seedOmaLayout(root);

    const symlinkPath = path.join(root, ".claude", "skills", "oma-frontend");
    const userDirPath = path.join(root, ".claude", "skills", "my-custom");

    await uninstall({ yes: true });

    // Symlink must be gone (lstatSync to avoid following the link)
    expect(() => fs.lstatSync(symlinkPath)).toThrow(
      expect.objectContaining({ code: "ENOENT" }),
    );

    // User dir must be intact
    expect(fs.existsSync(userDirPath)).toBe(true);
  });
});

describe("uninstall extended — definitions, hooks and services", () => {
  it("removes shipped agents and hooks but keeps the user's own definitions", async () => {
    const root = makeTmpDir();
    setInstallContext({ installRoot: root, mode: "project" });
    seedOmaLayout(root);
    const write = (rel: string): string => {
      const file = path.join(root, ".agents", rel);
      fs.mkdirSync(path.dirname(file), { recursive: true });
      fs.writeFileSync(file, "content\n");
      return file;
    };
    const shipped = [
      write("agents/backend-engineer.md"),
      write("agents/variants/claude.json"),
      write("hooks/core/hud.ts"),
      write("workflows/debug.md"),
      write("rules/mobile.md"),
    ];
    const own = [
      write("agents/my-agent.md"),
      write("workflows/my-flow.md"),
      write("rules/my-rule.md"),
    ];

    await uninstall({ yes: true });

    expect(shipped.filter((file) => fs.existsSync(file))).toEqual([]);
    expect(own.filter((file) => fs.existsSync(file))).toEqual(own);
    expect(fs.existsSync(path.join(root, ".agents", "hooks"))).toBe(false);
  });

  it("removes oma's hook registration and keeps the user's settings", async () => {
    const root = makeTmpDir();
    setInstallContext({ installRoot: root, mode: "project" });
    seedOmaLayout(root);
    const settings = path.join(root, ".claude", "settings.json");
    fs.writeFileSync(
      settings,
      JSON.stringify({
        model: "opus",
        hooks: {
          Stop: [{ hooks: [{ command: ".claude/hooks/oma-hook.sh" }] }],
        },
      }),
    );

    await uninstall({ yes: true });

    expect(JSON.parse(fs.readFileSync(settings, "utf-8"))).toEqual({
      model: "opus",
    });
  });

  it.each(["project", "global"] as const)(
    "stops the shared services only for a global uninstall (%s)",
    async (mode) => {
      const root = makeTmpDir();
      mock.home = makeTmpDir();
      setInstallContext({ installRoot: root, mode });
      seedOmaLayout(root);
      const file = agentMemoryServicePath(mock.home, process.platform);
      if (!file) return;
      fs.mkdirSync(path.dirname(file), { recursive: true });
      fs.writeFileSync(file, "service");
      const timer = { path: path.join(mock.home, "timer"), remove: vi.fn() };
      vi.mocked(serenaTimers).mockReturnValue([timer]);

      await uninstall({ yes: true });

      const calls = mode === "global" ? 1 : 0;
      expect(services.uninstallAgentMemoryService).toHaveBeenCalledTimes(calls);
      expect(timer.remove).toHaveBeenCalledTimes(calls);
    },
  );

  it.each(["project", "global"] as const)(
    "removes the tools of all projects only with a global uninstall (%s)",
    async (mode) => {
      const root = makeTmpDir();
      mock.home = makeTmpDir();
      setInstallContext({ installRoot: root, mode });
      seedOmaLayout(root);
      // The setup files load omaHome() before `node:os` is mocked here.
      const omaHome = makeTmpDir();
      vi.stubEnv("OMA_HOME", omaHome);
      const tools = path.join(omaHome, "tools");
      fs.mkdirSync(path.join(tools, "oma-code"), { recursive: true });

      await uninstall({ yes: true });

      expect(fs.existsSync(tools)).toBe(mode === "project");
    },
  );
});

describe("the skills and workflows in the shared folder", () => {
  function write(file: string, text: string): string {
    fs.mkdirSync(path.dirname(file), { recursive: true });
    fs.writeFileSync(file, text);
    return file;
  }

  /** An entry that opens the workflow without a link, as Windows has it. */
  function show(workflow: string, folder: string): string {
    const file = path.join(folder, path.basename(workflow, ".md"), "SKILL.md");
    fs.mkdirSync(path.dirname(file), { recursive: true });
    fs.linkSync(workflow, file);
    return file;
  }

  it("go from a project, with what older releases left for the hosts", async () => {
    const root = makeTmpDir();
    setInstallContext({ installRoot: root, mode: "project" });
    seedOmaLayout(root);
    const workflow = (name: string) =>
      write(path.join(root, ".agents/workflows", `${name}.md`), `# ${name}\n`);
    const daily = workflow("daily");
    workflow("weekly");
    const skills = path.join(root, ".agents", "skills");
    const mine = write(path.join(skills, "weekly", "SKILL.md"), "# Mine\n");
    moveToSharedFolder(root);
    const old = path.join(root, ".codex", "skills");
    show(daily, old);
    fs.symlinkSync(
      path.join(skills, "oma-frontend"),
      path.join(old, "oma-frontend"),
      "junction",
    );

    const { userOwned } = buildRemovalPlan(root);
    expect(userOwned.map((entry) => entry.path)).toContain(path.dirname(mine));
    expect(userOwned.map((entry) => entry.path)).not.toContain(
      path.join(skills, "daily"),
    );

    await uninstall({ yes: true });

    expect(fs.readdirSync(skills)).toEqual(["weekly"]);
    expect(fs.readFileSync(mine, "utf-8")).toBe("# Mine\n");
    expect(fs.existsSync(old)).toBe(false);
  });

  it("go from HOME, and the user's own ones there stay", async () => {
    const root = makeTmpDir();
    mock.home = makeTmpDir();
    setInstallContext({ installRoot: root, mode: "global" });
    seedOmaLayout(root);
    const daily = write(path.join(root, ".agents/workflows/daily.md"), "# d\n");
    const shared = path.join(mock.home, ".agents", "skills");
    const old = path.join(mock.home, ".codex", "skills");
    for (const folder of [shared, old]) {
      show(daily, folder);
      fs.symlinkSync(
        path.join(root, ".agents", "skills", "oma-frontend"),
        path.join(folder, "oma-frontend"),
        "junction",
      );
    }
    const mine = write(path.join(shared, "mine", "SKILL.md"), "# Mine\n");

    await uninstall({ yes: true });

    expect(fs.readdirSync(shared)).toEqual(["mine"]);
    expect(fs.readFileSync(mine, "utf-8")).toBe("# Mine\n");
    expect(fs.existsSync(old)).toBe(false);
  });

  it("removes shipped native workflows in .agents/skills/ and keeps user-authored ones", async () => {
    const root = makeTmpDir();
    mock.home = makeTmpDir();
    setInstallContext({ installRoot: root, mode: "global" });
    seedOmaLayout(root);
    fs.rmSync(path.join(root, ".agents", "workflows"), { recursive: true });
    const native = (name: string) =>
      write(
        path.join(root, ".agents", "skills", name, "SKILL.md"),
        `---\nname: ${name}\ndescription: ${name}\ndisable-model-invocation: true\nmetadata:\n  oma-kind: workflow\n---\n`,
      );
    native("work");
    const userWf = native("my-workflow");
    const shared = path.join(mock.home, ".agents", "skills");
    fs.mkdirSync(shared, { recursive: true });
    fs.symlinkSync(
      path.join(root, ".agents", "skills", "work"),
      path.join(shared, "work"),
      "junction",
    );
    fs.symlinkSync(
      path.join(root, ".agents", "skills", "my-workflow"),
      path.join(shared, "my-workflow"),
      "junction",
    );

    await uninstall({ yes: true });

    expect(fs.existsSync(path.join(root, ".agents", "skills", "work"))).toBe(
      false,
    );
    expect(fs.existsSync(path.join(shared, "work"))).toBe(false);
    expect(fs.existsSync(userWf)).toBe(true);
    expect(
      fs.lstatSync(path.join(shared, "my-workflow")).isSymbolicLink(),
    ).toBe(true);
  });
});

describe("uninstall extended — .github/prompts marker handling", () => {
  it("removes oma-generated prompt file; preserves user-authored prompt", async () => {
    const root = makeTmpDir();
    setInstallContext({ installRoot: root, mode: "project" });
    seedOmaLayout(root);

    const promptsDir = path.join(root, ".github", "prompts");
    fs.mkdirSync(promptsDir, { recursive: true });

    // oma-generated prompt (has marker)
    const omaPrompt = path.join(promptsDir, "orchestrate.prompt.md");
    fs.writeFileSync(
      omaPrompt,
      "<!-- oma:generated -->\n# Orchestrate\n",
      "utf-8",
    );

    // User-authored prompt (no marker)
    const userPrompt = path.join(promptsDir, "my-workflow.prompt.md");
    fs.writeFileSync(userPrompt, "# My Workflow\n", "utf-8");

    await uninstall({ yes: true });

    expect(fs.existsSync(omaPrompt)).toBe(false);
    expect(fs.existsSync(userPrompt)).toBe(true);
  });

  it("keeps a generated prompt that the user changed, and removes an empty folder", async () => {
    const root = makeTmpDir();
    setInstallContext({ installRoot: root, mode: "project" });
    seedOmaLayout(root);
    const prompt = stampWorkflowWrapper(
      "---\ndescription: Workflow: plan\nmode: agent\n---\n\n<!-- oma:generated -->\n\nRead and follow [.agents/workflows/plan.md](../../.agents/workflows/plan.md) step by step.\n",
    );
    const write = (file: string, text: string): string => {
      const target = path.join(root, file);
      fs.mkdirSync(path.dirname(target), { recursive: true });
      fs.writeFileSync(target, text, "utf-8");
      return target;
    };
    const generated = write(".github/prompts/plan.prompt.md", prompt);
    const changed = write(".github/prompts/work.prompt.md", `${prompt}Mine\n`);
    write(".pi/prompts/plan.md", "<!-- oma:generated -->\n# Plan\n");

    await uninstall({ yes: true });

    expect(fs.existsSync(generated)).toBe(false);
    expect(fs.readFileSync(changed, "utf-8")).toBe(`${prompt}Mine\n`);
    expect(fs.existsSync(path.join(root, ".pi", "prompts"))).toBe(false);
  });
});

describe("uninstall extended — idempotency", () => {
  it("second run reports nothing to remove and does not error", async () => {
    const root = makeTmpDir();
    setInstallContext({ installRoot: root, mode: "project" });
    seedOmaLayout(root);

    // First run removes everything
    await uninstall({ yes: true });

    // Second run: reset context and run again — should not throw
    _resetInstallContext();
    setInstallContext({ installRoot: root, mode: "project" });

    await expect(uninstall({ yes: true })).resolves.toBeUndefined();

    // After second run, user-owned files still present
    expect(fs.existsSync(path.join(root, ".agents", "oma-config.yaml"))).toBe(
      true,
    );
  });
});

describe("uninstall extended — non-interactive behavior", () => {
  it("CI=true with --yes proceeds with removal", async () => {
    const root = makeTmpDir();
    setInstallContext({ installRoot: root, mode: "project" });
    seedOmaLayout(root);

    const savedCi = process.env.CI;
    process.env.CI = "true";
    delete process.env.OMA_YES;

    try {
      await uninstall({ yes: true });
      expect(fs.existsSync(path.join(root, ".agents", "workflows"))).toBe(
        false,
      );
    } finally {
      if (savedCi === undefined) delete process.env.CI;
      else process.env.CI = savedCi;
    }
  });

  it("CI=true without --yes aborts and preserves the install", async () => {
    const root = makeTmpDir();
    setInstallContext({ installRoot: root, mode: "project" });
    seedOmaLayout(root);

    const savedCi = process.env.CI;
    const savedExitCode = process.exitCode;
    process.env.CI = "true";
    delete process.env.OMA_YES;

    try {
      await uninstall({});
      expect(fs.existsSync(path.join(root, ".agents", "workflows"))).toBe(true);
      expect(process.exitCode).toBe(1);
    } finally {
      if (savedCi === undefined) delete process.env.CI;
      else process.env.CI = savedCi;
      process.exitCode = savedExitCode;
    }
  });

  it("CI=true dry-run stays allowed and removes nothing", async () => {
    const root = makeTmpDir();
    setInstallContext({ installRoot: root, mode: "project" });
    seedOmaLayout(root);

    const savedCi = process.env.CI;
    const savedExitCode = process.exitCode;
    process.env.CI = "true";
    delete process.env.OMA_YES;

    try {
      await uninstall({ dryRun: true });
      expect(fs.existsSync(path.join(root, ".agents", "workflows"))).toBe(true);
      expect(process.exitCode).toBe(savedExitCode);
    } finally {
      if (savedCi === undefined) delete process.env.CI;
      else process.env.CI = savedCi;
      process.exitCode = savedExitCode;
    }
  });
});

// ── Regression: home-consent vendor symlinks (hermes/antigravity/kimi) ───────
//
// createVendorSymlinks writes these vendors' symlinks under HOME even in
// project mode (vendorSkillsDir, requiresHomeConsent). buildRemovalPlan
// previously re-derived the path as installRoot + projectPath and never found
// them, leaking symlinks on uninstall.

describe("home-consent vendor symlinks", () => {
  /** Seed a hermes-style symlink under the mocked HOME. */
  function seedHermesSymlink(root: string, name: string): string {
    const hermesDir = path.join(mock.home, ".hermes", "skills", "oma");
    fs.mkdirSync(hermesDir, { recursive: true });
    const linkPath = path.join(hermesDir, name);
    fs.symlinkSync(
      path.join(root, ".agents", "skills", name),
      linkPath,
      "junction",
    );
    return linkPath;
  }

  it("project mode: finds oma-owned symlinks under HOME", () => {
    const root = makeTmpDir();
    mock.home = makeTmpDir();
    setInstallContext({ installRoot: root, mode: "project" });
    seedOmaLayout(root);
    const linkPath = seedHermesSymlink(root, "oma-frontend");

    const { omaOwned } = buildRemovalPlan(root);

    const found = omaOwned.find((e) => e.path === linkPath);
    expect(found).toBeDefined();
    expect(found?.kind).toBe("symlink");
    expect(found?.reason).toContain(".agents/skills/oma-frontend");
  });

  it("preserves symlinks that point at another install", () => {
    const root = makeTmpDir();
    const otherRoot = makeTmpDir();
    mock.home = makeTmpDir();
    setInstallContext({ installRoot: root, mode: "project" });
    seedOmaLayout(root);

    // Symlink created by ANOTHER project's install — must not be claimed.
    const hermesDir = path.join(mock.home, ".hermes", "skills", "oma");
    fs.mkdirSync(hermesDir, { recursive: true });
    const foreignSkill = path.join(otherRoot, ".agents", "skills", "oma-qa");
    fs.mkdirSync(foreignSkill, { recursive: true });
    const foreignLink = path.join(hermesDir, "oma-qa");
    fs.symlinkSync(foreignSkill, foreignLink, "junction");

    const { omaOwned, userOwned } = buildRemovalPlan(root);

    expect(omaOwned.some((e) => e.path === foreignLink)).toBe(false);
    expect(
      userOwned.some(
        (e) =>
          e.path === foreignLink && e.reason === "not created by this install",
      ),
    ).toBe(true);
  });

  it("removes this install's HOME symlinks on real uninstall, keeps foreign ones", async () => {
    const root = makeTmpDir();
    const otherRoot = makeTmpDir();
    mock.home = makeTmpDir();
    setInstallContext({ installRoot: root, mode: "project" });
    seedOmaLayout(root);
    const ownLink = seedHermesSymlink(root, "oma-frontend");

    const hermesDir = path.dirname(ownLink);
    const foreignSkill = path.join(otherRoot, ".agents", "skills", "oma-qa");
    fs.mkdirSync(foreignSkill, { recursive: true });
    const foreignLink = path.join(hermesDir, "oma-qa");
    fs.symlinkSync(foreignSkill, foreignLink, "junction");

    await uninstall({ yes: true });

    expect(fs.lstatSync(foreignLink).isSymbolicLink()).toBe(true);
    expect(() => fs.lstatSync(ownLink)).toThrow(
      expect.objectContaining({ code: "ENOENT" }),
    );
  });

  it("preserves dangling skill links without ownership evidence", () => {
    const root = makeTmpDir();
    mock.home = makeTmpDir();
    setInstallContext({ installRoot: root, mode: "project" });
    // No .agents on disk — half-removed install; link target is dangling.
    const hermesDir = path.join(mock.home, ".hermes", "skills", "oma");
    fs.mkdirSync(hermesDir, { recursive: true });
    const danglingLink = path.join(hermesDir, "oma-frontend");
    fs.symlinkSync(
      path.join(root, ".agents", "skills", "oma-frontend"),
      danglingLink,
      "junction",
    );

    const { omaOwned, userOwned } = buildRemovalPlan(root);

    expect(omaOwned.some((e) => e.path === danglingLink)).toBe(false);
    expect(userOwned.some((e) => e.path === danglingLink)).toBe(true);
  });
});
