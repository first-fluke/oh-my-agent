import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { Command } from "commander";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import pkg from "../../package.json";
import type { HookRequest } from "./types.js";

// Module factories run on first import, so these flags show whether the hook
// fast path loaded the self-update module or consulted auto_update_cli.
const loaded = vi.hoisted(() => ({
  selfUpdate: false,
  autoUpdateConfig: false,
  requests: [] as HookRequest[],
}));

vi.mock("../../io/self-update.js", () => {
  loaded.selfUpdate = true;
  return {
    maybeSelfUpdate: vi.fn(),
    getInstallationInfo: vi.fn(),
    isOutdated: () => false,
  };
});

vi.mock("../../utils/config.js", async (importOriginal) => ({
  ...(await importOriginal<typeof import("../../utils/config.js")>()),
  // Off, so the test never starts a background child.
  isAutoUpdateCliEnabled: () => {
    loaded.autoUpdateConfig = true;
    return false;
  },
}));

vi.mock("./dispatch.js", () => ({
  runHookDispatch: vi.fn(async (req: HookRequest) => {
    loaded.requests.push(req);
    return { output: "" };
  }),
}));

vi.mock("./dedup.js", () => ({ shouldDispatchHookDelivery: () => true }));
vi.mock("./foreign-host.js", () => ({
  shouldYieldToHostRegistration: () => false,
}));

let root: string;
let stdinIsTTY: PropertyDescriptor | undefined;

function bump(version: string, delta: number): string {
  const core = version.split("-")[0] ?? version;
  const [major = 0, minor = 0, patch = 0] = core.split(".").map(Number);
  return delta > 0
    ? `${major + 1}.0.0`
    : patch > 0
      ? `${major}.${minor}.${patch - 1}`
      : minor > 0
        ? `${major}.${minor - 1}.0`
        : `${Math.max(major - 1, 0)}.0.0`;
}

async function runHook(
  projectVersion: string,
  { vendor = "claude", cwd = root }: { vendor?: string; cwd?: string } = {},
): Promise<void> {
  mkdirSync(join(root, ".agents", "skills"), { recursive: true });
  writeFileSync(
    join(root, ".agents", "skills", "_version.json"),
    JSON.stringify({ version: projectVersion, schemaVersion: 2 }),
  );
  vi.spyOn(process, "cwd").mockReturnValue(cwd);
  const { registerHook } = await import("./command.js");
  const program = new Command();
  registerHook(program);
  await program.parseAsync(
    ["hook", "--vendor", vendor, "--event", "UserPromptSubmit"],
    { from: "user" },
  );
}

beforeEach(() => {
  vi.resetModules();
  loaded.selfUpdate = false;
  loaded.autoUpdateConfig = false;
  loaded.requests.length = 0;
  // CI exports OMA_SKIP_VERSION_CHECK=1 for the whole suite.
  vi.stubEnv("OMA_SKIP_VERSION_CHECK", "");
  root = mkdtempSync(join(tmpdir(), "oma-hook-command-"));
  mkdirSync(join(root, ".git"));
  // A TTY stdin skips the 2 s stdin read.
  stdinIsTTY = Object.getOwnPropertyDescriptor(process.stdin, "isTTY");
  Object.defineProperty(process.stdin, "isTTY", {
    value: true,
    configurable: true,
  });
});

afterEach(() => {
  vi.restoreAllMocks();
  vi.unstubAllEnvs();
  if (stdinIsTTY) Object.defineProperty(process.stdin, "isTTY", stdinIsTTY);
  else delete (process.stdin as { isTTY?: boolean }).isTTY;
  rmSync(root, { recursive: true, force: true });
});

describe("oma hook CLI version gate", () => {
  it("loads no updater when the CLI equals the project", async () => {
    await runHook(pkg.version);
    expect(loaded.requests).toHaveLength(1);
    expect(loaded.requests[0]?.cliVersionGap).toBeUndefined();
    expect(loaded.selfUpdate).toBe(false);
    expect(loaded.autoUpdateConfig).toBe(false);
  });

  it("loads no updater when the CLI is newer than the project", async () => {
    await runHook(bump(pkg.version, -1));
    expect(loaded.requests[0]?.cliVersionGap).toBeUndefined();
    expect(loaded.selfUpdate).toBe(false);
    expect(loaded.autoUpdateConfig).toBe(false);
  });

  it("passes the gap to dispatch when the CLI is older", async () => {
    const projectVersion = bump(pkg.version, 1);
    await runHook(projectVersion);
    expect(loaded.requests[0]?.cliVersionGap).toMatchObject({
      cliVersion: pkg.version,
      projectVersion,
      reason: "version",
    });
    expect(loaded.requests[0]?.cliUpdateStarted).toBe(false);
    // auto_update_cli was consulted; the hook itself never loads self-update.
    expect(loaded.autoUpdateConfig).toBe(true);
    expect(loaded.selfUpdate).toBe(false);
  });

  it("skips the check with OMA_SKIP_VERSION_CHECK=1", async () => {
    vi.stubEnv("OMA_SKIP_VERSION_CHECK", "1");
    await runHook(bump(pkg.version, 1));
    expect(loaded.requests[0]?.cliVersionGap).toBeUndefined();
    expect(loaded.autoUpdateConfig).toBe(false);
  });

  it("reads the project dispatch uses when the vendor reports it outside the process cwd", async () => {
    // Qwen names its project in QWEN_PROJECT_DIR; the hook process runs
    // elsewhere, where no OMA install exists.
    const elsewhere = mkdtempSync(join(tmpdir(), "oma-hook-elsewhere-"));
    mkdirSync(join(elsewhere, ".git"));
    vi.stubEnv("QWEN_PROJECT_DIR", root);
    try {
      await runHook(bump(pkg.version, 1), { vendor: "qwen", cwd: elsewhere });
      expect(loaded.requests[0]?.cliVersionGap?.projectRoot).toBe(root);
    } finally {
      rmSync(elsewhere, { recursive: true, force: true });
    }
  });
});
