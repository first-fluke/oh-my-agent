import { execFileSync } from "node:child_process";
import {
  mkdirSync,
  mkdtempSync,
  readdirSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

/**
 * Companion to link.test.ts, which mocks the whole installer layer.
 *
 * This file leaves every project-scoped writer REAL — skills-installer, rules,
 * agent-composer, safe-write, gitignore — and mocks only the writers that
 * escape the install root. That split buys two things link.test.ts cannot
 * assert:
 *
 *  1. A missing `dryRun` guard on a HOME-scoped writer mutates the developer's
 *     actual home directory, not the fixture, so a "no files appeared under the
 *     temp root" check would still pass. Those writers are mocked here purely
 *     so the assertion is `not.toHaveBeenCalled()` instead of a wrecked HOME.
 *  2. The fixture is a real git repo, so `ensureOmaProjectGitignore` is armed.
 *     link.test.ts notes its own fixture is not a repo, which makes that writer
 *     a silent no-op there.
 */

const homeWriters = {
  trust: vi.fn(() => ({ changed: false, alreadyTrusted: true })),
  claudeFeedbackDrafts: vi.fn(() => ({ changed: true, warned: false })),
  qwenApproval: vi.fn(() => ({
    changed: false,
    alreadyApproved: true,
    path: "/tmp/hookApprovals.json",
  })),
  agyHud: vi.fn(() => ({ installed: false, reason: "stubbed" })),
  agyMcp: vi.fn(() => undefined),
  kimiHooks: vi.fn(() => ({ installed: false, reason: "stubbed" })),
  kimiMcp: vi.fn(() => ({ installed: false })),
  grokTelemetry: vi.fn(),
  grokProjectMcp: vi.fn(),
  cursorAttribution: vi.fn(),
};

// Host trust writes HOME files (~/.codex, ~/.cursor, ~/.pi, …).
vi.mock("../../../vendors/host-trust.js", () => ({
  hostTrustSteps: vi.fn(() => []),
}));
vi.mock("../../../vendors/claude/trust.js", () => ({
  claudeJsonPath: () => "/nonexistent/.claude.json",
  ensureClaudeWorkspaceTrust: (...args: unknown[]) =>
    homeWriters.trust(...(args as [])),
}));
// Reads the developer's own ~/.claude/settings.json and, on a real pass,
// writes it. Under dryRun it is still called, to preview the change.
vi.mock("../../../vendors/claude/user-settings.js", () => ({
  claudeUserSettingsPath: () => "/nonexistent/.claude/settings.json",
  checkClaudeFeedbackDraftsSetting: (...args: unknown[]) =>
    homeWriters.claudeFeedbackDrafts(...(args as [])),
}));
vi.mock("../../../vendors/qwen/hook-approvals.js", () => ({
  ensureQwenHookApproval: (...args: unknown[]) =>
    homeWriters.qwenApproval(...(args as [])),
  qwenHookApprovalsPath: () => "/tmp/hookApprovals.json",
}));

vi.mock("../../../vendors/antigravity/hud.js", () => ({
  refreshProjectAgyHooks: () => undefined,
  installAntigravityHud: (...args: unknown[]) =>
    homeWriters.agyHud(...(args as [])),
}));

vi.mock("../../../vendors/antigravity/mcp.js", () => ({
  applyAntigravityMcpConfig: (...args: unknown[]) =>
    homeWriters.agyMcp(...(args as [])),
}));

vi.mock("../../../vendors/kimi/hooks.js", () => ({
  installKimiHooks: (...args: unknown[]) =>
    homeWriters.kimiHooks(...(args as [])),
}));

// Spread the real module so the path resolver run.ts records with stays real:
// the plan must name the file the writer would actually touch.
vi.mock("../../../vendors/kimi/mcp.js", async (importOriginal) => ({
  ...(await importOriginal<typeof import("../../../vendors/kimi/mcp.js")>()),
  installKimiMcp: (...args: unknown[]) => homeWriters.kimiMcp(...(args as [])),
}));

// Lets a test point `homedir()` at a temp dir, so global-mode plans resolve
// against a fixture HOME instead of the developer's. `null` = real homedir.
const osMock = vi.hoisted(() => ({ home: null as string | null }));
vi.mock("node:os", async (importOriginal) => {
  const actual = await importOriginal<typeof import("node:os")>();
  return {
    ...actual,
    homedir: () => osMock.home ?? actual.homedir(),
  };
});

// needs* probes are forced true so a missing guard actually reaches the writer.
// Left false, these tests would pass even with the guards deleted.
vi.mock("../../../vendors/grok/settings.js", () => ({
  applyGrokTelemetryConfig: (...args: unknown[]) =>
    homeWriters.grokTelemetry(...(args as [])),
  applyGrokProjectMcp: (...args: unknown[]) =>
    homeWriters.grokProjectMcp(...(args as [])),
  needsGrokTelemetryUpdate: () => true,
  needsGrokProjectMcpUpdate: () => true,
}));

vi.mock("../../../vendors/cursor/settings.js", () => ({
  disableCursorAgentAttribution: (...args: unknown[]) =>
    homeWriters.cursorAttribution(...(args as [])),
}));

// Kimi's and Copilot's limits live in their HOME config, so the real pass in
// the control test would edit the developer's own files. The module's dry-run
// and HOME guards are covered in vendors/limits.test.ts.
vi.mock("../../../vendors/limits.js", () => ({
  syncVendorLimits: () => [],
}));

import {
  _resetInstallContext,
  setInstallContext,
} from "../../../platform/install-context.js";
import { link } from "../run.js";

describe("link --dry-run (real project writers)", () => {
  const tempRoots: string[] = [];
  const originalCwd = process.cwd();

  beforeEach(() => {
    vi.clearAllMocks();
    _resetInstallContext();
  });

  afterEach(() => {
    process.chdir(originalCwd);
    _resetInstallContext();
    osMock.home = null;
    vi.unstubAllEnvs();
    for (const root of tempRoots) {
      rmSync(root, {
        recursive: true,
        force: true,
        maxRetries: 5,
        retryDelay: 100,
      });
    }
    tempRoots.length = 0;
  });

  /**
   * A fixture with enough SSOT for the real installers to have work to do:
   * rules feed the doc merge and the cursor rule export, a skill plus an
   * existing `.claude/skills/` dir arms the symlink refresh, and `git init`
   * arms the .gitignore writer.
   */
  function makeProject(
    config = "vendors:\n  - claude\n  - cursor\n  - antigravity\n  - kimi\n  - grok\n",
  ): string {
    const root = mkdtempSync(join(tmpdir(), "oma-link-dryrun-"));
    tempRoots.push(root);

    mkdirSync(join(root, ".agents", "rules"), { recursive: true });
    mkdirSync(join(root, ".agents", "skills", "oma-frontend"), {
      recursive: true,
    });
    mkdirSync(join(root, ".agents", "workflows"), { recursive: true });
    // Pre-existing vendor skills dir: detectExistingCliSymlinkDirs only
    // considers vendors that already have one.
    mkdirSync(join(root, ".claude", "skills"), { recursive: true });

    writeFileSync(join(root, ".agents", "oma-config.yaml"), config, "utf-8");
    writeFileSync(
      join(root, ".agents", "rules", "quality.md"),
      "---\ndescription: Quality rules\nalwaysApply: true\n---\n\nBe careful.\n",
      "utf-8",
    );
    writeFileSync(
      join(root, ".agents", "skills", "oma-frontend", "SKILL.md"),
      "---\nname: oma-frontend\n---\n\nFrontend skill.\n",
      "utf-8",
    );
    writeFileSync(
      join(root, ".agents", "workflows", "plan.md"),
      "---\nname: plan\ndescription: Plan workflow\n---\n\nPlan.\n",
      "utf-8",
    );

    execFileSync("git", ["init", "--quiet"], { cwd: root, stdio: "ignore" });

    setInstallContext({ installRoot: root, mode: "project" });
    return root;
  }

  /** Every path under `dir`, sorted. `.git` is skipped — git mutates its own
   * internals and those churn independently of what link does. */
  function snapshot(dir: string, prefix = ""): string[] {
    const out: string[] = [];
    for (const entry of readdirSync(dir, { withFileTypes: true })) {
      if (entry.name === ".git") continue;
      const rel = prefix ? `${prefix}/${entry.name}` : entry.name;
      out.push(rel);
      if (entry.isDirectory()) {
        out.push(...snapshot(join(dir, entry.name), rel));
      }
    }
    return out.sort();
  }

  it("touches no HOME-scoped writer", () => {
    const root = makeProject();
    process.chdir(root);

    link({ quiet: true, dryRun: true });

    expect(homeWriters.trust).not.toHaveBeenCalled();
    // The one HOME probe a dry run makes: always in its read-only mode.
    expect(homeWriters.claudeFeedbackDrafts).toHaveBeenCalledTimes(1);
    expect(homeWriters.claudeFeedbackDrafts).toHaveBeenCalledWith(
      expect.any(String),
      { dryRun: true },
    );
    expect(homeWriters.qwenApproval).not.toHaveBeenCalled();
    expect(homeWriters.agyHud).not.toHaveBeenCalled();
    expect(homeWriters.agyMcp).not.toHaveBeenCalled();
    expect(homeWriters.kimiHooks).not.toHaveBeenCalled();
    expect(homeWriters.kimiMcp).not.toHaveBeenCalled();
    expect(homeWriters.grokTelemetry).not.toHaveBeenCalled();
    expect(homeWriters.grokProjectMcp).not.toHaveBeenCalled();
    expect(homeWriters.cursorAttribution).not.toHaveBeenCalled();
  });

  it("adds no file to the project, with the real installers in play", () => {
    const root = makeProject();
    process.chdir(root);
    const before = snapshot(root);

    link({ quiet: true, dryRun: true });

    expect(snapshot(root)).toEqual(before);
  });

  it("leaves .gitignore alone in a real git repo", () => {
    const root = makeProject();
    process.chdir(root);

    link({ quiet: true, dryRun: true });

    expect(snapshot(root)).not.toContain(".gitignore");
  });

  it("creates no CLAUDE.md, .cursor/rules, or skill symlinks", () => {
    const root = makeProject();
    process.chdir(root);

    link({ quiet: true, dryRun: true });

    const after = snapshot(root);
    expect(after).not.toContain("CLAUDE.md");
    expect(after).not.toContain(".cursor/rules");
    expect(after).not.toContain(".claude/skills/oma-frontend");
    expect(after).not.toContain(".claude/agents");
  });

  it("plans skill refreshes only for explicitly selected vendors", () => {
    const root = makeProject("vendors: [claude, qwen]\n");
    mkdirSync(join(root, ".qwen", "skills"), { recursive: true });
    const { plan } = link({
      root,
      quiet: true,
      dryRun: true,
      vendorFilter: ["claude"],
    });
    const targets = plan
      .filter((entry) => entry.kind === "link")
      .map((entry) => entry.path);
    expect(targets).toContain(join(root, ".claude", "skills"));
    expect(targets).not.toContain(join(root, ".qwen", "skills"));
  });

  it("does not select vendors when the config records an empty array", () => {
    const root = makeProject("vendors: []\n");
    process.chdir(root);

    const result = link({ quiet: true, dryRun: true });

    expect(result.vendors).toEqual([]);
    expect(result.plan).toEqual([]);
  });

  /** A temp dir standing in for HOME, cleaned up with the fixtures. */
  function makeHome(): string {
    const home = mkdtempSync(join(tmpdir(), "oma-link-dryrun-home-"));
    tempRoots.push(home);
    osMock.home = home;
    return home;
  }

  function planPath(plan: { path: string; reason: string }[], reason: string) {
    return plan.find((e) => e.reason === reason)?.path;
  }

  describe("recorded paths match the writers' targets", () => {
    it("records .opencode/opencode.jsonc for registerOpencodePlugin in project mode", () => {
      const root = makeProject("vendors:\n  - opencode\n");
      process.chdir(root);

      const { plan } = link({ quiet: true, dryRun: true });

      expect(planPath(plan, "registerOpencodePlugin")).toBe(
        join(root, ".opencode", "opencode.jsonc"),
      );
      expect(planPath(plan, "installOpencodePlugin")).toBe(
        join(root, ".opencode", "plugins", "oma"),
      );
      expect(planPath(plan, "installVendorAgents (opencode)")).toBe(
        join(root, ".opencode", "agents"),
      );
    });

    it("records ~/.config/opencode/opencode.jsonc in global mode", () => {
      const root = makeProject("vendors:\n  - opencode\n");
      const home = makeHome();
      _resetInstallContext();
      setInstallContext({ installRoot: root, mode: "global" });
      process.chdir(root);

      const { plan } = link({ root, quiet: true, dryRun: true });

      expect(planPath(plan, "registerOpencodePlugin")).toBe(
        join(home, ".config", "opencode", "opencode.jsonc"),
      );
      expect(planPath(plan, "installOpencodePlugin")).toBe(
        join(home, ".config", "opencode", "plugins", "oma"),
      );
      expect(planPath(plan, "installVendorAgents (opencode)")).toBe(
        join(home, ".config", "opencode", "agents"),
      );
    });

    // registerOpencodePlugin rewrites an existing opencode.json in place rather
    // than creating opencode.jsonc beside it.
    it("records an existing .opencode/opencode.json instead of opencode.jsonc", () => {
      const root = makeProject("vendors:\n  - opencode\n");
      mkdirSync(join(root, ".opencode"), { recursive: true });
      writeFileSync(join(root, ".opencode", "opencode.json"), "{}\n", "utf-8");
      process.chdir(root);

      const { plan } = link({ quiet: true, dryRun: true });

      expect(planPath(plan, "registerOpencodePlugin")).toBe(
        join(root, ".opencode", "opencode.json"),
      );
    });

    it("records .kilo/ targets and the kilo AGENTS.md merge for a kilo-only project", () => {
      const root = makeProject("vendors:\n  - kilo\n");
      process.chdir(root);

      const { plan } = link({ quiet: true, dryRun: true });

      expect(planPath(plan, "installOpencodePlugin (kilo)")).toBe(
        join(root, ".kilo", "plugins", "oma"),
      );
      expect(planPath(plan, "installVendorAgents (kilo)")).toBe(
        join(root, ".kilo", "agents"),
      );
      expect(planPath(plan, "registerOpencodePlugin (kilo)")).toBe(
        join(root, ".kilo", "kilo.jsonc"),
      );
      expect(planPath(plan, "mergeRulesIndexForVendor (kilo)")).toBe(
        join(root, "AGENTS.md"),
      );
      // Kilo shares opencode's composer but never touches opencode's paths.
      expect(planPath(plan, "installOpencodePlugin")).toBeUndefined();
      expect(plan.some((e) => e.path.includes(".opencode"))).toBe(false);
    });

    it("records ~/.config/kilo targets in global mode", () => {
      const root = makeProject("vendors:\n  - kilo\n");
      const home = makeHome();
      _resetInstallContext();
      setInstallContext({ installRoot: root, mode: "global" });
      process.chdir(root);

      const { plan } = link({ root, quiet: true, dryRun: true });

      expect(planPath(plan, "registerOpencodePlugin (kilo)")).toBe(
        join(home, ".config", "kilo", "kilo.jsonc"),
      );
      expect(planPath(plan, "installOpencodePlugin (kilo)")).toBe(
        join(home, ".config", "kilo", "plugins", "oma"),
      );
      expect(planPath(plan, "installVendorAgents (kilo)")).toBe(
        join(home, ".config", "kilo", "agents"),
      );
    });

    it("records an existing .kilo/kilo.json instead of kilo.jsonc", () => {
      const root = makeProject("vendors:\n  - kilo\n");
      mkdirSync(join(root, ".kilo"), { recursive: true });
      writeFileSync(join(root, ".kilo", "kilo.json"), "{}\n", "utf-8");
      process.chdir(root);

      const { plan } = link({ quiet: true, dryRun: true });

      expect(planPath(plan, "registerOpencodePlugin (kilo)")).toBe(
        join(root, ".kilo", "kilo.json"),
      );
    });

    it("keeps opencode's plan reasons when opencode and kilo are linked together", () => {
      const root = makeProject("vendors:\n  - opencode\n  - kilo\n");
      process.chdir(root);

      const { plan } = link({ quiet: true, dryRun: true });

      expect(planPath(plan, "registerOpencodePlugin")).toBe(
        join(root, ".opencode", "opencode.jsonc"),
      );
      expect(planPath(plan, "registerOpencodePlugin (kilo)")).toBe(
        join(root, ".kilo", "kilo.jsonc"),
      );
    });

    it("records the kimi targets under KIMI_CODE_HOME, and mcp.json there in global mode", () => {
      const root = makeProject("vendors:\n  - kimi\n");
      const home = makeHome();
      const kimiHome = join(home, "custom-kimi");
      vi.stubEnv("KIMI_CODE_HOME", kimiHome);
      _resetInstallContext();
      setInstallContext({ installRoot: root, mode: "global" });
      process.chdir(root);

      const { plan } = link({ root, quiet: true, dryRun: true });

      expect(planPath(plan, "installKimiHooks (merge)")).toBe(
        join(kimiHome, "config.toml"),
      );
      expect(planPath(plan, "installKimiMcp")).toBe(join(kimiHome, "mcp.json"));
    });

    it("records the project-local kimi mcp.json in project mode", () => {
      const root = makeProject("vendors:\n  - kimi\n");
      process.chdir(root);

      const { plan } = link({ quiet: true, dryRun: true });

      expect(planPath(plan, "installKimiMcp")).toBe(
        join(root, ".kimi-code", "mcp.json"),
      );
    });
  });

  // Control: proves the assertions above are armed rather than vacuous. If the
  // vendor gating alone kept these writers idle, this would fail too.
  it("control — a real pass does reach those writers and does write", () => {
    const root = makeProject();
    process.chdir(root);
    const before = snapshot(root);

    link({ quiet: true });

    expect(homeWriters.trust).toHaveBeenCalled();
    expect(homeWriters.claudeFeedbackDrafts).toHaveBeenCalledWith(
      expect.any(String),
      { dryRun: false },
    );
    expect(homeWriters.agyHud).toHaveBeenCalled();
    expect(homeWriters.kimiHooks).toHaveBeenCalled();
    expect(homeWriters.grokTelemetry).toHaveBeenCalled();
    expect(homeWriters.cursorAttribution).toHaveBeenCalled();
    expect(snapshot(root)).not.toEqual(before);
  });
});
