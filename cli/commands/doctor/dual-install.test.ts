/**
 * Tests for checkDualInstall — dual-install detection and drift reporting.
 *
 * Install metadata lives inside `<root>/.agents/skills/_version.json` since
 * the merge of `_install.json` into `_version.json`. Tests write the file
 * directly to a temp dir to control fixtures.
 */

import {
  mkdirSync,
  mkdtempSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { delimiter, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
  checkCliOlderThanInstalls,
  checkDualInstall,
  checkOmaPathInstalls,
  findOmaOnPath,
  type InstallProbe,
} from "./dual-install.js";

// ── Temp dir lifecycle ───────────────────────────────────────────────────────

const tempRoots: string[] = [];

beforeEach(() => vi.stubEnv("OMA_HOME", ""));

afterEach(() => {
  for (const root of tempRoots) {
    rmSync(root, { recursive: true, force: true });
  }
  tempRoots.length = 0;
  vi.unstubAllEnvs();
});

function makeTempRoot(prefix = "oma-dual-install-"): string {
  const root = mkdtempSync(`${tmpdir()}/${prefix}`);
  tempRoots.push(root);
  return root;
}

// ── Fixture helpers ──────────────────────────────────────────────────────────

type VersionFixture = {
  version: string;
  mode?: "project" | "global";
  schemaVersion?: number;
};

function writeVersionFile(root: string, fixture: VersionFixture): void {
  const versionDir = join(root, ".agents", "skills");
  mkdirSync(versionDir, { recursive: true });
  const payload: Record<string, unknown> = { version: fixture.version };
  if (fixture.mode !== undefined) payload.mode = fixture.mode;
  if (fixture.schemaVersion !== undefined) {
    payload.schemaVersion = fixture.schemaVersion;
  } else if (fixture.mode !== undefined) {
    payload.schemaVersion = 2;
  }
  writeFileSync(
    join(versionDir, "_version.json"),
    `${JSON.stringify(payload, null, 2)}\n`,
    "utf-8",
  );
}

// ── Tests ────────────────────────────────────────────────────────────────────

describe("checkDualInstall", () => {
  it("reads the explicit OMA home rather than the native vendor home", async () => {
    const projectDir = makeTempRoot("proj-");
    const homeDir = makeTempRoot("home-");
    const omaRoot = makeTempRoot("oma-");
    writeVersionFile(omaRoot, { version: "9.1.0", mode: "global" });
    writeVersionFile(homeDir, { version: "8.0.0", mode: "global" });
    vi.stubEnv("OMA_HOME", omaRoot);
    const result = await checkDualInstall(projectDir, homeDir);
    expect(result.global).toMatchObject({ installed: true, version: "9.1.0" });
  });
  it("both installs present with matching version — no version-mismatch warning", async () => {
    const projectDir = makeTempRoot("proj-");
    const homeDir = makeTempRoot("home-");

    writeVersionFile(projectDir, { version: "8.5.0", mode: "project" });
    writeVersionFile(join(homeDir, ".oma"), {
      version: "8.5.0",
      mode: "global",
    });

    const result = await checkDualInstall(projectDir, homeDir);

    expect(result.project.installed).toBe(true);
    expect(result.global.installed).toBe(true);
    const versionMismatch = result.warnings.find((w) =>
      w.includes("Version mismatch"),
    );
    expect(versionMismatch).toBeUndefined();
  });

  it("both installs present with version mismatch — warning contains both versions and update hint", async () => {
    const projectDir = makeTempRoot("proj-");
    const homeDir = makeTempRoot("home-");

    writeVersionFile(projectDir, { version: "8.5.0", mode: "project" });
    writeVersionFile(join(homeDir, ".oma"), {
      version: "9.0.0",
      mode: "global",
    });

    const result = await checkDualInstall(projectDir, homeDir);

    const versionMismatch = result.warnings.find((w) =>
      w.includes("Version mismatch"),
    );
    expect(versionMismatch).toBeDefined();
    expect(versionMismatch).toContain("8.5.0");
    expect(versionMismatch).toContain("9.0.0");
    expect(versionMismatch).toContain("oma update");
  });

  it("project only — global is not installed, no version mismatch warning", async () => {
    const projectDir = makeTempRoot("proj-");
    const homeDir = makeTempRoot("home-");

    writeVersionFile(projectDir, { version: "8.5.0", mode: "project" });

    const result = await checkDualInstall(projectDir, homeDir);

    expect(result.project.installed).toBe(true);
    expect(result.global.installed).toBe(false);
    const versionMismatch = result.warnings.find((w) =>
      w.includes("Version mismatch"),
    );
    expect(versionMismatch).toBeUndefined();
  });

  it("global only — project is not installed", async () => {
    const projectDir = makeTempRoot("proj-");
    const homeDir = makeTempRoot("home-");

    writeVersionFile(join(homeDir, ".oma"), {
      version: "8.5.0",
      mode: "global",
    });

    const result = await checkDualInstall(projectDir, homeDir);

    expect(result.project.installed).toBe(false);
    expect(result.global.installed).toBe(true);
  });

  it("neither install present — warning suggests running install", async () => {
    const projectDir = makeTempRoot("proj-");
    const homeDir = makeTempRoot("home-");

    const result = await checkDualInstall(projectDir, homeDir);

    expect(result.project.installed).toBe(false);
    expect(result.global.installed).toBe(false);
    const hasInstallHint = result.warnings.some((w) => /oma install/i.test(w));
    expect(hasInstallHint).toBe(true);
  });

  it("project has wrong mode (global) — mode-mismatch warning", async () => {
    const projectDir = makeTempRoot("proj-");
    const homeDir = makeTempRoot("home-");

    writeVersionFile(projectDir, { version: "8.5.0", mode: "global" });
    writeVersionFile(join(homeDir, ".oma"), {
      version: "8.5.0",
      mode: "global",
    });

    const result = await checkDualInstall(projectDir, homeDir);

    const modeMismatch = result.warnings.find((w) =>
      w.includes('expected "project"'),
    );
    expect(modeMismatch).toBeDefined();
  });

  it("global has wrong mode (project) — mode-mismatch warning", async () => {
    const projectDir = makeTempRoot("proj-");
    const homeDir = makeTempRoot("home-");

    writeVersionFile(projectDir, { version: "8.5.0", mode: "project" });
    writeVersionFile(join(homeDir, ".oma"), {
      version: "8.5.0",
      mode: "project",
    });

    const result = await checkDualInstall(projectDir, homeDir);

    const modeMismatch = result.warnings.find((w) =>
      w.includes('expected "global"'),
    );
    expect(modeMismatch).toBeDefined();
  });

  it("legacy install (schemaVersion=1, no mode) emits backfill hint", async () => {
    const projectDir = makeTempRoot("proj-");
    const homeDir = makeTempRoot("home-");

    writeVersionFile(projectDir, { version: "8.0.0", schemaVersion: 1 });

    const result = await checkDualInstall(projectDir, homeDir);

    expect(result.project.installed).toBe(true);
    expect(result.project.mode).toBeNull();
    const backfillHint = result.warnings.find((w) =>
      w.includes("pre-dates the install-mode marker"),
    );
    expect(backfillHint).toBeDefined();
  });
});

describe("oma installs on PATH", () => {
  // Lay out <root>/<name>/lib/oh-my-agent/{package.json,bin/cli.js} and a
  // <root>/<name>/bin/oma symlink, the shape npm and bun global installs use.
  function installAt(root: string, name: string, version: string): string {
    const pkg = join(root, name, "lib", "oh-my-agent");
    mkdirSync(join(pkg, "bin"), { recursive: true });
    writeFileSync(
      join(pkg, "package.json"),
      JSON.stringify({ name: "oh-my-agent", version }),
    );
    writeFileSync(join(pkg, "bin", "cli.js"), "");
    const binDir = join(root, name, "bin");
    mkdirSync(binDir, { recursive: true });
    symlinkSync(join(pkg, "bin", "cli.js"), join(binDir, "oma"));
    return binDir;
  }

  it.skipIf(process.platform === "win32")(
    "lists distinct installs in PATH order with their versions",
    () => {
      const root = makeTempRoot();
      const stale = installAt(root, "homebrew", "15.0.17");
      const current = installAt(root, "mise", "15.6.0");
      const shimDir = join(root, "shims");
      mkdirSync(shimDir);
      writeFileSync(join(shimDir, "oma"), "#!/bin/sh\n");

      const found = findOmaOnPath(
        [shimDir, stale, current, stale].join(delimiter),
        "darwin",
      );

      expect(found).toEqual([
        { path: join(stale, "oma"), version: "15.0.17", dead: false },
        { path: join(current, "oma"), version: "15.6.0", dead: false },
      ]);
    },
  );

  it("warns only when the versions on PATH differ", () => {
    expect(
      checkOmaPathInstalls([
        { path: "/opt/homebrew/bin/oma", version: "15.0.17", dead: false },
        { path: "/home/u/.bun/bin/oma", version: "15.6.0", dead: false },
      ]),
    ).toEqual([
      expect.stringContaining(
        "/opt/homebrew/bin/oma (15.0.17), /home/u/.bun/bin/oma (15.6.0)",
      ),
    ]);
    expect(
      checkOmaPathInstalls([
        { path: "/a/oma", version: "15.6.0", dead: false },
        { path: "/b/oma", version: "15.6.0", dead: false },
      ]),
    ).toEqual([]);
    expect(checkOmaPathInstalls([])).toEqual([]);
  });

  describe("package-manager launcher layouts", () => {
    // npm's Windows prefix: `<prefix>\oma.cmd` sitting next to
    // `<prefix>\node_modules\oh-my-agent`, with the package path quoted in the
    // launcher. Neither is an ancestor of the other.
    function npmPrefixAt(root: string, version: string | null): string {
      const prefix = join(root, "npm-prefix");
      mkdirSync(prefix, { recursive: true });
      writeFileSync(
        join(prefix, "oma.cmd"),
        [
          "@ECHO off",
          "SET basedir=%~dp0",
          '"node"  "%basedir%\\node_modules\\oh-my-agent\\bin\\cli.js" %*',
        ].join("\r\n"),
      );
      if (version) {
        const pkg = join(prefix, "node_modules", "oh-my-agent");
        mkdirSync(join(pkg, "bin"), { recursive: true });
        writeFileSync(
          join(pkg, "package.json"),
          JSON.stringify({ name: "oh-my-agent", version }),
        );
        writeFileSync(join(pkg, "bin", "cli.js"), "");
      }
      return prefix;
    }

    // bun's global layout: the shim lives in `~/.bun/bin`, the package in
    // `~/.bun/install/global/node_modules/oh-my-agent`.
    function bunBinAt(root: string, version: string): string {
      const pkg = join(
        root,
        ".bun",
        "install",
        "global",
        "node_modules",
        "oh-my-agent",
      );
      mkdirSync(join(pkg, "bin"), { recursive: true });
      writeFileSync(
        join(pkg, "package.json"),
        JSON.stringify({ name: "oh-my-agent", version }),
      );
      writeFileSync(join(pkg, "bin", "cli.js"), "");
      const binDir = join(root, ".bun", "bin");
      mkdirSync(binDir, { recursive: true });
      writeFileSync(join(binDir, "oma.exe"), "");
      return binDir;
    }

    it("resolves the npm Windows prefix, which no ancestor walk can reach", () => {
      const root = makeTempRoot();
      const prefix = npmPrefixAt(root, "20.40.5");

      expect(findOmaOnPath(prefix, "win32")).toEqual([
        { path: join(prefix, "oma.cmd"), version: "20.40.5", dead: false },
      ]);
    });

    it("resolves bun's split bin and install/global directories", () => {
      const root = makeTempRoot();
      const binDir = bunBinAt(root, "20.40.5");

      expect(findOmaOnPath(binDir, "win32")).toEqual([
        { path: join(binDir, "oma.exe"), version: "20.40.5", dead: false },
      ]);
    });

    it("reports a launcher whose package dir is gone, so a working install behind it is not blamed", () => {
      const root = makeTempRoot();
      const prefix = npmPrefixAt(root, null);
      const binDir = bunBinAt(root, "20.40.5");

      const found = findOmaOnPath([prefix, binDir].join(delimiter), "win32");

      expect(found).toEqual([
        { path: join(prefix, "oma.cmd"), version: null, dead: true },
        { path: join(binDir, "oma.exe"), version: "20.40.5", dead: false },
      ]);
      expect(checkOmaPathInstalls(found)[0]).toContain(
        `Dead oma launcher on PATH: ${join(prefix, "oma.cmd")}`,
      );
    });

    it("warns about a dead launcher even when it is the only oma on PATH", () => {
      const root = makeTempRoot();
      const prefix = npmPrefixAt(root, null);

      const warnings = checkOmaPathInstalls(findOmaOnPath(prefix, "win32"));

      expect(warnings).toHaveLength(1);
      expect(warnings[0]).toContain("npm uninstall -g oh-my-agent");
    });
  });
});

describe("checkCliOlderThanInstalls", () => {
  const none: InstallProbe = {
    installed: false,
    version: null,
    mode: null,
    schemaVersion: 0,
  };
  const probe = (
    version: string,
    mode: "project" | "global",
    schemaVersion = 2,
  ): InstallProbe => ({ installed: true, version, mode, schemaVersion });
  const npm = () => ({
    packageManager: "npm" as const,
    isGlobal: true,
    updateCommand: "npm install -g oh-my-agent@latest",
  });

  it("says nothing without an install record", () => {
    const detect = vi.fn(npm);
    expect(
      checkCliOlderThanInstalls(
        { project: none, global: none },
        "8.0.0",
        detect,
      ),
    ).toEqual([]);
    expect(detect).not.toHaveBeenCalled();
  });

  it.each([
    ["equal", "8.1.0"],
    ["newer", "8.2.0"],
  ])("says nothing when the CLI is %s than the project", (_label, cli) => {
    const detect = vi.fn(npm);
    expect(
      checkCliOlderThanInstalls(
        { project: probe("8.1.0", "project"), global: none },
        cli,
        detect,
      ),
    ).toEqual([]);
    // Detection can shell out to brew; it only runs once there is a warning.
    expect(detect).not.toHaveBeenCalled();
  });

  it("names both versions, the hook consequence and the update command", () => {
    const [warning, ...rest] = checkCliOlderThanInstalls(
      { project: probe("8.1.0", "project"), global: none },
      "8.0.0",
      npm,
    );
    expect(rest).toEqual([]);
    expect(warning).toBe(
      "oma CLI 8.0.0 is older than this project's assets (8.1.0). Hooks may skip newer handlers until the CLI is updated. Update it with: npm install -g oh-my-agent@latest",
    );
  });

  it("reports the user-level record separately", () => {
    const warnings = checkCliOlderThanInstalls(
      {
        project: probe("8.0.0", "project"),
        global: probe("8.3.0", "global"),
      },
      "8.0.0",
      npm,
    );
    expect(warnings).toHaveLength(1);
    expect(warnings[0]).toContain("older than the user-level assets (8.3.0)");
  });

  it("reports both records when both are newer", () => {
    expect(
      checkCliOlderThanInstalls(
        {
          project: probe("8.1.0", "project"),
          global: probe("8.3.0", "global"),
        },
        "8.0.0",
        npm,
      ),
    ).toHaveLength(2);
  });

  it("treats a newer schemaVersion as newer even at the same version", () => {
    const [warning] = checkCliOlderThanInstalls(
      { project: probe("8.1.0", "project", 3), global: none },
      "8.1.0",
      npm,
    );
    expect(warning).toContain("older than this project's assets");
    expect(warning).toContain("schemaVersion 3");
  });

  it("gives the by-hand instruction where the updater cannot act", () => {
    const [warning] = checkCliOlderThanInstalls(
      { project: probe("8.1.0", "project"), global: none },
      "8.0.0",
      () => ({
        packageManager: "unknown",
        isGlobal: false,
        updateMessage:
          "Cannot tell how this copy was installed; update it with the command you used to install it.",
      }),
    );
    expect(warning).toContain("automatic updater cannot handle");
    expect(warning).toContain("Cannot tell how this copy was installed");
    expect(warning).toContain("oh-my-agent@latest");
    expect(warning).not.toContain("Update it with:");
  });
});
