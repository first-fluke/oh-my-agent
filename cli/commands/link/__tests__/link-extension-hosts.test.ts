import { execFileSync, spawnSync } from "node:child_process";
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
import {
  _resetInstallContext,
  setInstallContext,
} from "../../../platform/install-context.js";
import { link } from "../run.js";

const fixture = vi.hoisted(() => ({ home: "/unused-fixture-home" }));
vi.mock("node:os", async (original) => ({
  ...(await original<typeof import("node:os")>()),
  homedir: () => fixture.home,
}));
// These write HOME files of the hosts; the project hygiene under test does not.
vi.mock("../internal/vendor-settings.js", () => ({
  syncVendorSettings: () => ({ agyInstalled: false, hostTrust: {} }),
}));

let scratch: string;
let root: string;

beforeEach(() => {
  scratch = mkdtempSync(join(tmpdir(), "oma-link-extension-"));
  fixture.home = join(scratch, "home");
  root = join(scratch, "project");
  for (const dir of [
    fixture.home,
    join(root, ".agents", "skills", "oma-live"),
    join(root, ".claude", "skills"),
  ])
    mkdirSync(dir, { recursive: true });
  vi.stubEnv("HOME", fixture.home);
  vi.stubEnv("USERPROFILE", fixture.home);
  vi.stubEnv("XDG_CONFIG_HOME", join(fixture.home, ".config"));
  vi.stubEnv("GIT_CONFIG_GLOBAL", join(fixture.home, ".gitconfig"));
  vi.stubEnv("GIT_CONFIG_NOSYSTEM", "1");
  for (const name of ["GIT_DIR", "GIT_COMMON_DIR", "GIT_WORK_TREE"])
    vi.stubEnv(name, undefined);
  execFileSync("git", ["init", "--quiet", root]);
});

afterEach(() => {
  _resetInstallContext();
  vi.unstubAllEnvs();
  rmSync(scratch, { recursive: true, force: true });
});

// Regression: link returned before its last steps when no selected vendor uses
// a settings-file hook, so `.agents/state/` could be committed and the
// co-author guard was missing.
describe("link in a project without a hook vendor", () => {
  it.each(["opencode", "kilo", "pi", "zcode", "hermes"])(
    "writes .gitignore and the commit hook for a %s-only project",
    (vendor) => {
      writeFileSync(
        join(root, ".agents", "oma-config.yaml"),
        `language: en\nmodel_preset: auto\nvendors: [${vendor}]\nscm:\n  co_author:\n    enabled: true\n    email: agent@example.com\n`,
      );
      setInstallContext({ mode: "project", installRoot: root });

      const { plan } = link({ quiet: true });

      expect(readFileSync(join(root, ".gitignore"), "utf-8")).toContain(
        ".agents/state/",
      );
      expect(existsSync(join(root, ".githooks", "commit-msg"))).toBe(true);
      expect(
        plan.some((entry) => entry.reason.startsWith("installVendorAdapt")),
      ).toBe(false);
      // The user's own Claude folder is not a target of this project.
      expect(existsSync(join(root, ".claude", "skills", "oma-live"))).toBe(
        false,
      );
    },
  );
});

// Regression: `oma update` set core.hooksPath in the config of the clone, which
// all its worktrees share, and git then ignores the hooks in .git/hooks.
describe("core.hooksPath of the clone", () => {
  it.each([
    { run: "an update", firstInstall: undefined, expected: "" },
    { run: "the first install", firstInstall: true, expected: ".githooks" },
  ])("is $expected after $run", ({ firstInstall, expected }) => {
    writeFileSync(
      join(root, ".agents", "oma-config.yaml"),
      "language: en\nmodel_preset: auto\nvendors: [opencode]\nscm:\n  co_author:\n    enabled: true\n    email: agent@example.com\n",
    );
    setInstallContext({ mode: "project", installRoot: root });

    link({ quiet: true, firstInstall });

    const { stdout } = spawnSync("git", ["config", "core.hooksPath"], {
      cwd: root,
      encoding: "utf-8",
    });
    expect(stdout.trim()).toBe(expected);
  });
});
