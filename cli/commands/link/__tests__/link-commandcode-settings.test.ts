import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

// Point `homedir()` at a fixture HOME: Command Code's status line seed writes
// ~/.commandcode/settings.json, and a global link targets that same file, so
// no pass here may resolve the developer's real home.
const fixture = vi.hoisted(() => ({ home: "/unused-fixture-home" }));
vi.mock("node:os", async (importOriginal) => ({
  ...(await importOriginal<typeof import("node:os")>()),
  homedir: () => fixture.home,
}));
// Keep the project writers real and prevent unrelated HOME settings writes.
vi.mock("../../../vendors/host-trust.js", () => ({
  hostTrustSteps: () => [],
}));
vi.mock("../../../vendors/limits.js", () => ({
  syncVendorLimits: () => [],
}));

import {
  _resetInstallContext,
  setInstallContext,
} from "../../../platform/install-context.js";
import { listBackups } from "../../../utils/safe-write.js";
import { link } from "../run.js";

const REASON = "commandcode settings (native co-author)";

describe("link Command Code settings", () => {
  let root: string;
  let settingsPath: string;

  beforeEach(() => {
    _resetInstallContext();
    root = mkdtempSync(join(tmpdir(), "oma-link-commandcode-settings-"));
    fixture.home = mkdtempSync(join(tmpdir(), "oma-link-commandcode-home-"));
    settingsPath = join(root, ".commandcode", "settings.json");
    mkdirSync(join(root, ".agents", "rules"), { recursive: true });
    configure("vendors: [commandcode]\n");
    setInstallContext({ installRoot: root, mode: "project" });
  });

  afterEach(() => {
    _resetInstallContext();
    vi.restoreAllMocks();
    rmSync(root, { recursive: true, force: true });
    rmSync(fixture.home, { recursive: true, force: true });
  });

  function configure(content: string): void {
    writeFileSync(join(root, ".agents", "oma-config.yaml"), content);
  }

  function seed(content: string, path = settingsPath): void {
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, content);
  }

  function readSettings(path = settingsPath): unknown {
    return JSON.parse(readFileSync(path, "utf-8"));
  }

  it("creates project settings with an empty commit trailer", () => {
    const { plan } = link({ root, quiet: true });

    expect(readSettings()).toEqual({ attribution: { commit: "" } });
    expect(plan).toContainEqual({
      path: settingsPath,
      kind: "write",
      reason: REASON,
    });
  });

  it("uses the explicit vendor filter when Command Code is absent from config", () => {
    configure("vendors: [zcode]\n");

    link({ root, quiet: true, vendorFilter: ["commandcode"] });

    expect(readSettings()).toEqual({ attribution: { commit: "" } });
  });

  it.each([{ vendorFilter: undefined }, { vendorFilter: ["zcode"] }])(
    "does not create settings when Command Code is unselected ($vendorFilter)",
    ({ vendorFilter }) => {
      configure("vendors: [zcode]\n");

      const { plan } = link({ root, quiet: true, vendorFilter });

      expect(existsSync(settingsPath)).toBe(false);
      expect(plan.some((entry) => entry.path === settingsPath)).toBe(false);
    },
  );

  it("leaves existing settings untouched when the filter excludes Command Code", () => {
    const original =
      '{ "attribution": { "commit": "Co-authored-by: Me <me@example.com>" } }\n';
    seed(original);

    const { plan } = link({ root, quiet: true, vendorFilter: ["codex"] });

    expect(readFileSync(settingsPath, "utf-8")).toBe(original);
    expect(plan.some((entry) => entry.path === settingsPath)).toBe(false);
  });

  it.each([true, false])(
    "disables the native trailer with scm.co_author.enabled=%s",
    (enabled) => {
      configure(
        `vendors: [commandcode]\nscm:\n  co_author:\n    enabled: ${enabled}\n`,
      );
      seed(
        '{ "attribution": { "commit": "Co-authored-by: CommandCodeBot <noreply@commandcode.ai>" } }\n',
      );

      link({ root, quiet: true });

      expect(readSettings()).toEqual({ attribution: { commit: "" } });
    },
  );

  it("keeps the deprecated includeCoAuthoredBy key and adds attribution.commit", () => {
    seed('{ "includeCoAuthoredBy": true }\n');

    link({ root, quiet: true });

    expect(readSettings()).toEqual({
      includeCoAuthoredBy: true,
      attribution: { commit: "" },
    });
  });

  it.each([
    { attribution: "", expected: { commit: "" } },
    {
      attribution:
        '"attribution": { "commit": "Co-authored-by: Me <me@example.com>", "extra": 1 },',
      expected: { commit: "", extra: 1 },
    },
  ])(
    "merges JSONC settings into strict JSON without losing unrelated values ($attribution)",
    ({ attribution, expected }) => {
      const original = `{
  // Team settings
  ${attribution}
  "hooks": { "SessionStart": [{ "hooks": [{ "type": "command", "command": "true" }] }] },
  "statusline": { "version": 1, "enabled": true },
  "custom": { "nested": [1, false, null] },
}
`;
      seed(original);

      link({ root, quiet: true });

      expect(readSettings()).toEqual({
        attribution: expected,
        hooks: {
          SessionStart: [{ hooks: [{ type: "command", command: "true" }] }],
        },
        statusline: { version: 1, enabled: true },
        custom: { nested: [1, false, null] },
      });
      const backup = listBackups(settingsPath)[0];
      expect(backup).toBeDefined();
      expect(readFileSync(backup as string, "utf-8")).toBe(original);
    },
  );

  it("keeps already-disabled settings byte-identical on repeated links", () => {
    const original =
      '{\n  // Keep this comment\n  "attribution": { "commit": "" },\n}\n';
    seed(original);

    for (const pass of [1, 2]) {
      const { plan } = link({ root, quiet: true });

      expect(readFileSync(settingsPath, "utf-8"), `pass ${pass}`).toBe(
        original,
      );
      expect(listBackups(settingsPath)).toEqual([]);
      expect(plan.some((entry) => entry.path === settingsPath)).toBe(false);
    }
  });

  it("does not rewrite settings on relink after turning the trailer off", () => {
    seed(
      '{ "attribution": { "commit": "Co-authored-by: Me <me@example.com>" } }\n',
    );
    link({ root, quiet: true });
    const first = readFileSync(settingsPath, "utf-8");
    const backups = listBackups(settingsPath);

    const { plan } = link({ root, quiet: true });

    expect(readFileSync(settingsPath, "utf-8")).toBe(first);
    expect(listBackups(settingsPath)).toEqual(backups);
    expect(plan.some((entry) => entry.path === settingsPath)).toBe(false);
  });

  it("previews the settings write without creating the settings directory", () => {
    const { plan } = link({ root, quiet: true, dryRun: true });

    expect(plan).toContainEqual({
      path: settingsPath,
      kind: "write",
      reason: REASON,
    });
    expect(existsSync(dirname(settingsPath))).toBe(false);
    expect(listBackups(settingsPath)).toEqual([]);
  });

  it("previews the settings write without changing existing settings", () => {
    const original = '{ "includeCoAuthoredBy": true }\n';
    seed(original);

    const { plan } = link({ root, quiet: true, dryRun: true });

    expect(plan).toContainEqual({
      path: settingsPath,
      kind: "write",
      reason: REASON,
    });
    expect(readFileSync(settingsPath, "utf-8")).toBe(original);
    expect(listBackups(settingsPath)).toEqual([]);
  });

  it.each(['{ "attribution":', "null", "[]"])(
    "leaves invalid settings untouched and warns (%s)",
    (original) => {
      seed(original);
      const warn = vi.spyOn(console, "warn").mockImplementation(() => {});

      const { plan } = link({ root, quiet: true });

      expect(readFileSync(settingsPath, "utf-8")).toBe(original);
      expect(plan.some((entry) => entry.path === settingsPath)).toBe(false);
      expect(warn).toHaveBeenCalledWith(expect.stringContaining(settingsPath));
    },
  );

  it("does not touch the project-local settings file", () => {
    const localPath = join(root, ".commandcode", "settings.local.json");
    const original =
      '{ "attribution": { "commit": "Co-authored-by: Me <me@example.com>" } }\n';
    seed(original, localPath);

    link({ root, quiet: true });

    expect(readFileSync(localPath, "utf-8")).toBe(original);
  });

  describe("global mode", () => {
    let userSettingsPath: string;

    beforeEach(() => {
      _resetInstallContext();
      setInstallContext({ installRoot: root, mode: "global" });
      userSettingsPath = join(fixture.home, ".commandcode", "settings.json");
    });

    it("targets the user settings file instead of the project", () => {
      const { plan } = link({ root, quiet: true, dryRun: true });

      expect(plan).toContainEqual({
        path: userSettingsPath,
        kind: "write",
        reason: REASON,
      });
      expect(plan).not.toContainEqual(
        expect.objectContaining({ path: settingsPath, reason: REASON }),
      );
      expect(existsSync(userSettingsPath)).toBe(false);
      expect(existsSync(settingsPath)).toBe(false);
    });

    it("plans nothing when the user settings already turn the trailer off", () => {
      const original = '{ "attribution": { "commit": "" }, "theme": "dark" }\n';
      seed(original, userSettingsPath);

      const { plan } = link({ root, quiet: true, dryRun: true });

      expect(plan.some((entry) => entry.reason === REASON)).toBe(false);
      expect(readFileSync(userSettingsPath, "utf-8")).toBe(original);
    });
  });
});
