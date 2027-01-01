/**
 * Unit tests for collectHookWrapperChecks (hook-wrapper-check.ts).
 *
 * Covers:
 *   1. Wrapper exists + oma on PATH → "pass"
 *   2. Wrapper exists + oma nowhere the wrapper looks → "warning" with remediation
 *   3. Wrapper exists + oma only in a well-known install dir → "pass"
 *   4. Wrapper exists + oma only via $OMA_BIN → "pass"
 *   5. No wrapper installed for a vendor → "skip" (no crash)
 *   6. Global install → the wrapper in the user folder that the host reads
 */

import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

// ---------------------------------------------------------------------------
// Hoist mock state so it is available before imports.
// ---------------------------------------------------------------------------
const fsState = vi.hoisted(() => ({
  existsSyncFn: vi.fn((_p: unknown) => false),
  accessSyncFn: vi.fn((_p: unknown, _mode?: unknown): void => undefined),
  readFileSyncFn: vi.fn((_p: unknown) => ""),
}));

vi.mock("node:fs", async (importOriginal) => {
  const original = await importOriginal<typeof import("node:fs")>();
  return {
    ...original,
    existsSync: fsState.existsSyncFn,
    accessSync: fsState.accessSyncFn,
    readFileSync: fsState.readFileSyncFn,
  };
});

// homedir is called at module import time in the hook-wrapper-check source;
// stub it to a fixed value so paths are predictable in tests.
vi.mock("node:os", async (importOriginal) => {
  const original = await importOriginal<typeof import("node:os")>();
  return { ...original, homedir: () => "/home/testuser" };
});

import {
  _resetInstallContext,
  setInstallContext,
} from "../../platform/install-context.js";
import { collectHookWrapperChecks } from "./hook-wrapper-check.js";

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

function makeEnv(pathDirs: string[] = []): NodeJS.ProcessEnv {
  return { PATH: pathDirs.join(":") };
}

/**
 * These cases exercise POSIX resolution (':'-separated PATH, execute bit), so
 * pin the platform instead of inheriting the host's — Windows lookup is covered
 * by apps/cli/utils/find-executable.test.ts.
 */
function checkPosix(projectDir: string, env: NodeJS.ProcessEnv) {
  return collectHookWrapperChecks(projectDir, env, "linux");
}

/**
 * Only the given absolute paths exist (plus the vendor's wrapper), and anything
 * that exists is executable. Paths are compared with '/' separators because
 * `path.join` emits '\' on a Windows host.
 */
function onlyTheseExist(wrapperSuffix: string, paths: string[]): void {
  fsState.existsSyncFn.mockImplementation((p: unknown) => {
    const path = String(p).replace(/\\/g, "/");
    return path.endsWith(wrapperSuffix) || paths.includes(path);
  });
  fsState.accessSyncFn.mockImplementation(() => {
    // accessSync does not throw → executable
  });
}

beforeEach(() => {
  vi.clearAllMocks();
  _resetInstallContext();
  fsState.readFileSyncFn.mockReturnValue("");
});
afterEach(() => {
  _resetInstallContext();
  vi.unstubAllEnvs();
});

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

describe("collectHookWrapperChecks", () => {
  it("returns 'skip' when the oma-hook.sh wrapper is not installed for a vendor", () => {
    // existsSync always returns false → no wrapper found anywhere
    fsState.existsSyncFn.mockReturnValue(false);

    const checks = checkPosix("/project", makeEnv());

    // All vendors should be "skip" — no crash
    expect(checks.length).toBeGreaterThan(0);
    for (const check of checks) {
      expect(check.status).toBe("skip");
    }
  });

  it("returns 'pass' when wrapper exists and oma is on PATH", () => {
    onlyTheseExist(".claude/hooks/oma-hook.sh", ["/usr/local/bin/oma"]);

    const checks = checkPosix("/project", makeEnv(["/usr/local/bin"]));

    expect(checks.find((c) => c.vendor === "claude")?.status).toBe("pass");
  });

  it("returns 'warning' with remediation when oma is nowhere the wrapper looks", () => {
    onlyTheseExist(".claude/hooks/oma-hook.sh", []);

    // Empty PATH and no oma in any well-known install dir
    const checks = checkPosix("/project", makeEnv([]));

    const claude = checks.find((c) => c.vendor === "claude");
    expect(claude?.status).toBe("warning");
    expect(claude?.remediation).toMatch(/OMA_BIN/);
  });

  it("returns 'pass' when oma is only in a well-known install dir, not on PATH", () => {
    // Mirrors a GUI-launched agent: minimal PATH, oma installed by mise.
    onlyTheseExist(".qwen/hooks/oma-hook.sh", [
      "/home/testuser/.local/share/mise/shims/oma",
    ]);

    const checks = checkPosix("/project", makeEnv([]));

    expect(checks.find((c) => c.vendor === "qwen")?.status).toBe("pass");
  });

  it("returns 'pass' when only $OMA_BIN points at an executable oma", () => {
    onlyTheseExist(".claude/hooks/oma-hook.sh", ["/opt/custom/oma"]);

    const checks = checkPosix("/project", {
      ...makeEnv([]),
      OMA_BIN: "/opt/custom/oma",
    });

    expect(checks.find((c) => c.vendor === "claude")?.status).toBe("pass");
  });

  it.each([
    ["claude", "", "/home/testuser/.claude/settings.json"],
    ["claude", "/data/claude config", "/data/claude config/settings.json"],
    ["copilot", "", "/home/testuser/.copilot/hooks/oma.json"],
    ["minimax", "", "/home/testuser/.minimax/hooks.json"],
    ["kiro", "", "/home/testuser/.kiro/agents/oma-hooks.json"],
  ])(
    "finds the shared OMA_HOME wrapper for a global %s install (CLAUDE_CONFIG_DIR=%j)",
    (vendor, folder, settingsPath) => {
      vi.stubEnv("CLAUDE_CONFIG_DIR", folder);
      setInstallContext({ mode: "global", installRoot: "/home/testuser/.oma" });
      const sharedWrapper = "/home/testuser/.oma/hooks/oma-hook.sh";
      fsState.existsSyncFn.mockImplementation((p: unknown) => {
        const path = String(p).replace(/\\/g, "/");
        return (
          path.endsWith(settingsPath) ||
          path.endsWith(sharedWrapper) ||
          path === "/usr/local/bin/oma"
        );
      });
      fsState.readFileSyncFn.mockImplementation((p: unknown) =>
        String(p).replace(/\\/g, "/").endsWith(settingsPath)
          ? `'${sharedWrapper}' --vendor '${vendor}'`
          : "",
      );
      fsState.accessSyncFn.mockImplementation(() => {});

      const checks = checkPosix("/home/testuser", makeEnv(["/usr/local/bin"]));

      expect(checks.filter((c) => c.status === "pass")).toEqual([
        expect.objectContaining({
          vendor,
          wrapperPath: expect.stringMatching(
            /\.oma[\\/]hooks[\\/]oma-hook\.sh$/,
          ),
        }),
      ]);
    },
  );

  it("warns when a global host registers oma-hook.sh but the shared OMA_HOME wrapper is missing", () => {
    setInstallContext({ mode: "global", installRoot: "/home/testuser/.oma" });
    const settingsPath = "/home/testuser/.codex/hooks.json";
    fsState.existsSyncFn.mockImplementation((p: unknown) => {
      const path = String(p).replace(/\\/g, "/");
      return path.endsWith(settingsPath) || path === "/usr/local/bin/oma";
    });
    fsState.readFileSyncFn.mockImplementation((p: unknown) =>
      String(p).replace(/\\/g, "/").endsWith(settingsPath)
        ? "'/home/testuser/.oma/hooks/oma-hook.sh' --vendor 'codex'"
        : "",
    );

    const checks = checkPosix("/home/testuser", makeEnv(["/usr/local/bin"]));
    const codex = checks.find((c) => c.vendor === "codex");
    expect(codex?.status).toBe("warning");
    expect(codex?.reason).toMatch(/missing/i);
    expect(codex?.remediation).toContain("oma link --global");
  });

  it.each([
    ["claude", "", "/home/testuser/.claude/hooks/oma-hook.sh"],
    ["claude", "/data/claude config", "/data/claude config/hooks/oma-hook.sh"],
    ["copilot", "", "/home/testuser/.copilot/hooks/oma-hook.sh"],
    ["minimax", "", "/home/testuser/.minimax/oma-hook.sh"],
  ])(
    "still checks a legacy per-vendor wrapper of a global install for %s (CLAUDE_CONFIG_DIR=%j)",
    (vendor, folder, wrapper) => {
      vi.stubEnv("CLAUDE_CONFIG_DIR", folder);
      setInstallContext({ mode: "global", installRoot: "/home/testuser/.oma" });
      onlyTheseExist(wrapper, ["/usr/local/bin/oma"]);

      const checks = checkPosix("/home/testuser", makeEnv(["/usr/local/bin"]));

      expect(checks.filter((c) => c.status === "pass")).toEqual([
        expect.objectContaining({ vendor }),
      ]);
    },
  );

  it("excludes the antigravity vendor (no oma-hook.sh — .agents/hooks.json runs handlers directly)", () => {
    fsState.existsSyncFn.mockReturnValue(false);
    const checks = checkPosix("/project", makeEnv());
    const agy = checks.find((c) => c.vendor === "antigravity");
    expect(agy).toBeUndefined();
  });
});
