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
import { parse as parseJsonc } from "jsonc-parser";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

// Copilot's own settings live in HOME; no pass here may touch the real one.
const fixture = vi.hoisted(() => ({ home: "/unused-fixture-home" }));
vi.mock("node:os", async (importOriginal) => ({
  ...(await importOriginal<typeof import("node:os")>()),
  homedir: () => fixture.home,
}));
vi.mock("../../../vendors/host-trust.js", () => ({
  hostTrustSteps: () => [],
}));

import {
  _resetInstallContext,
  setInstallContext,
} from "../../../platform/install-context.js";
import { listBackups } from "../../../utils/safe-write.js";
import { link } from "../run.js";

describe("link Copilot project settings", () => {
  let root: string;
  let settingsPath: string;

  beforeEach(() => {
    _resetInstallContext();
    root = mkdtempSync(join(tmpdir(), "oma-link-copilot-settings-"));
    fixture.home = join(root, "home");
    settingsPath = join(root, ".github", "copilot", "settings.json");
    mkdirSync(join(root, ".agents", "rules"), { recursive: true });
    configure("vendors: [copilot]\n");
    setInstallContext({ installRoot: root, mode: "project" });
  });

  afterEach(() => {
    _resetInstallContext();
    vi.restoreAllMocks();
    rmSync(root, { recursive: true, force: true });
  });

  function configure(content: string): void {
    writeFileSync(join(root, ".agents", "oma-config.yaml"), content);
  }

  function seed(content: string): void {
    mkdirSync(dirname(settingsPath), { recursive: true });
    writeFileSync(settingsPath, content);
  }

  it("creates settings with boolean false when Copilot is configured", () => {
    const { plan } = link({ root, quiet: true });

    expect(JSON.parse(readFileSync(settingsPath, "utf-8"))).toEqual({
      includeCoAuthoredBy: false,
    });
    expect(plan).toContainEqual({
      path: settingsPath,
      kind: "write",
      reason: "host settings",
    });
  });

  it("uses the explicit vendor filter when Copilot is absent from config", () => {
    configure("vendors: [zcode]\n");

    link({ root, quiet: true, vendorFilter: ["copilot"] });

    expect(JSON.parse(readFileSync(settingsPath, "utf-8"))).toEqual({
      includeCoAuthoredBy: false,
    });
  });

  it.each([{ vendorFilter: undefined }, { vendorFilter: ["zcode"] }])(
    "does not create settings when Copilot is unselected ($vendorFilter)",
    ({ vendorFilter }) => {
      configure("vendors: [zcode]\n");

      const { plan } = link({ root, quiet: true, vendorFilter });

      expect(existsSync(settingsPath)).toBe(false);
      expect(plan.some((entry) => entry.path === settingsPath)).toBe(false);
    },
  );

  it("leaves existing settings untouched when the filter excludes Copilot", () => {
    const original = '{ "includeCoAuthoredBy": true, "theme": "dark" }\n';
    seed(original);

    const { plan } = link({ root, quiet: true, vendorFilter: ["codex"] });

    expect(readFileSync(settingsPath, "utf-8")).toBe(original);
    expect(plan.some((entry) => entry.path === settingsPath)).toBe(false);
  });

  it.each([true, false])(
    "disables native attribution with scm.co_author.enabled=%s",
    (enabled) => {
      configure(
        `vendors: [copilot]\nscm:\n  co_author:\n    enabled: ${enabled}\n`,
      );
      seed('{ "includeCoAuthoredBy": true }\n');

      link({ root, quiet: true });

      expect(JSON.parse(readFileSync(settingsPath, "utf-8"))).toEqual({
        includeCoAuthoredBy: false,
      });
    },
  );

  it.each(["", '"includeCoAuthoredBy": true,'])(
    "merges JSONC settings without losing unrelated values (%s)",
    (attribution) => {
      const original = `{
  // Team settings
  ${attribution}
  "theme": "dark",
  "permissions": { "allow": ["shell(git status)"] },
  "custom": { "nested": [1, false, null] },
}
`;
      seed(original);

      link({ root, quiet: true });

      expect(parseJsonc(readFileSync(settingsPath, "utf-8"))).toEqual({
        includeCoAuthoredBy: false,
        theme: "dark",
        permissions: { allow: ["shell(git status)"] },
        custom: { nested: [1, false, null] },
      });
      const backup = listBackups(settingsPath)[0];
      expect(backup).toBeDefined();
      expect(readFileSync(backup as string, "utf-8")).toBe(original);
    },
  );

  it("keeps already-disabled settings byte-identical on repeated links", () => {
    const original =
      '{\n  // Keep this comment\n  "includeCoAuthoredBy": false,\n}\n';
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

  it("does not rewrite settings on relink after changing true to false", () => {
    seed('{ "includeCoAuthoredBy": true }\n');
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
      reason: "host settings",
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
      reason: "host settings",
    });
    expect(readFileSync(settingsPath, "utf-8")).toBe(original);
    expect(listBackups(settingsPath)).toEqual([]);
  });

  it.each(['{ "includeCoAuthoredBy":', "null", "[]"])(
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

  it("does not project repository settings in global mode", () => {
    _resetInstallContext();
    setInstallContext({ installRoot: root, mode: "global" });

    const { plan } = link({ root, quiet: true, dryRun: true });

    expect(existsSync(settingsPath)).toBe(false);
    expect(plan.some((entry) => entry.reason === "host settings")).toBe(false);
  });
});
