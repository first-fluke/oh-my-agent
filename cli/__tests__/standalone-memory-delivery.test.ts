import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import {
  cpSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { projectIdentity } from "../../.agents/hooks/core/session-storage.ts";
import {
  emitEvent as appendEvent,
  readEvents,
} from "../../.agents/hooks/core/state-core.ts";
import {
  STANDALONE_HOOK_SCRIPTS,
  type StandaloneHookVendor,
} from "../constants/standalone-hooks.js";
import {
  installOpencodePlugin,
  OPENCODE_PLUGIN_DIR,
} from "../platform/opencode-plugin-composer.js";
import {
  installPiExtension,
  PI_EXTENSION_DIR,
} from "../platform/pi-extension-composer.js";
import { retryObservePath } from "../state/memory-retry-queue.js";
import { installAntigravityHud } from "../vendors/antigravity/hud.js";

const REPO_ROOT = resolve(__dirname, "../..");
const CORE = join(REPO_ROOT, ".agents/hooks/core");
const sid = "2026-10-08_standalone-memory";
const vendorSid = "vendor-original-session";
// The installed wrappers exec $OMA_BIN directly; the fixture launcher is a
// `#!` script, which Windows cannot exec without a shell.
const execsShebangLauncher = process.platform !== "win32";

function coreFingerprint(): string {
  const hash = createHash("sha256");
  for (const name of readdirSync(CORE).sort()) {
    hash.update(name).update(readFileSync(join(CORE, name)));
  }
  return hash.digest("hex");
}

describe("installed standalone semantic delivery", () => {
  let root: string;
  let cliLauncher: string;
  let initialCore: string;

  beforeEach(() => {
    root = mkdtempSync(join(tmpdir(), "oma-standalone-memory-"));
    mkdirSync(join(root, ".git"));
    mkdirSync(join(root, ".agents"));
    vi.stubEnv("HOME", join(root, "home"));
    // os.homedir() reads USERPROFILE on Windows.
    vi.stubEnv("USERPROFILE", join(root, "home"));
    vi.stubEnv("OMA_PROFILE", "7");
    vi.stubEnv("AGENTMEMORY_URL", "http://127.0.0.1:1");
    vi.stubEnv("OMA_NO_AGENTMEMORY", "0");
    cliLauncher = join(root, "oma cli launcher");
    writeFileSync(
      cliLauncher,
      `#!/usr/bin/env bun\nimport ${JSON.stringify(join(REPO_ROOT, "cli/cli.ts"))};\n`,
      { mode: 0o700 },
    );
    vi.stubEnv("OMA_BIN", cliLauncher);
    initialCore = coreFingerprint();
  });

  afterEach(() => {
    // Failing a hook fails the test that just ran, so a test that touches the
    // repository's hook sources is reported by name.
    const core = coreFingerprint();
    vi.unstubAllEnvs();
    rmSync(root, { recursive: true, force: true });
    if (core !== initialCore) {
      throw new Error("the test modified the repository's .agents/hooks/core");
    }
  });

  function configure(provider: "agentmemory" | "none" | "honcho") {
    writeFileSync(
      join(root, ".agents/oma-config.yaml"),
      `providers:\n  semantic_memory: ${provider}\n${provider === "honcho" ? "honcho:\n  base_url: not-a-url\n" : ""}`,
    );
  }

  function install(vendor: StandaloneHookVendor): string {
    if (vendor === "pi") {
      installPiExtension(REPO_ROOT, root);
      return join(root, PI_EXTENSION_DIR);
    }
    if (vendor === "opencode") {
      installOpencodePlugin(REPO_ROOT, root);
      return join(root, OPENCODE_PLUGIN_DIR);
    }
    if (vendor === "kilo") {
      installOpencodePlugin(REPO_ROOT, root, "kilo");
      return join(root, ".kilo", "plugins", "oma");
    }
    cpSync(CORE, join(root, ".agents/hooks/core"), { recursive: true });
    mkdirSync(join(root, ".agents/hooks/variants"), { recursive: true });
    cpSync(
      join(REPO_ROOT, ".agents/hooks/variants/antigravity.json"),
      join(root, ".agents/hooks/variants/antigravity.json"),
    );
    const agy = join(root, "home/.gemini/antigravity-cli");
    mkdirSync(agy, { recursive: true });
    if (!installAntigravityHud(root).installed) {
      throw new Error("installAntigravityHud did not install the hooks");
    }
    return join(agy, "hooks");
  }

  function seedEnding() {
    appendEvent(root, sid, {
      kind: "session.created",
      payload: { workflow: "work" },
    });
    mkdirSync(join(root, ".agents/state"), { recursive: true });
    writeFileSync(
      join(root, `.agents/state/work-state-${vendorSid}.json`),
      JSON.stringify({
        workflow: "work",
        sessionId: vendorSid,
        omaSid: sid,
        activatedAt: new Date().toISOString(),
        reinforcementCount: 5,
      }),
    );
  }

  function invoke(
    hooks: string,
    script = "persistent-mode.ts",
    cwd = root,
    payload: Record<string, unknown> = {
      cwd: root,
      sessionId: vendorSid,
      hook_event_name: "Stop",
    },
  ) {
    const result = spawnSync("bun", [join(hooks, script)], {
      cwd,
      env: process.env,
      input: JSON.stringify(payload),
      encoding: "utf8",
      timeout: 15_000,
    });
    return result;
  }

  /** The exit fields of an invoke() result; CLEAN_EXIT when the hook succeeded. */
  function exitOf(result: ReturnType<typeof invoke>) {
    return { error: result.error, status: result.status };
  }
  const CLEAN_EXIT = { error: undefined, status: 0 };

  it("antigravity install writes a path-free project Stop hook", {
    skip: !execsShebangLauncher,
  }, () => {
    install("antigravity");
    const doc = JSON.parse(
      readFileSync(join(root, ".agents/hooks.json"), "utf8"),
    );
    // Project hooks.json is path-free; it runs the same `oma hook script`
    // dispatch the HOME wrapper spawns.
    expect(doc["oma-persistent-mode"].Stop[0].command).toBe(
      "oma hook script --vendor antigravity --script persistent-mode.ts",
    );
    expect(
      Object.keys(doc).filter((key) => key === "oma-persistent-mode"),
    ).toHaveLength(1);
  });

  for (const vendor of ["pi", "opencode", "kilo", "antigravity"] as const) {
    it(`${vendor} writes one L1 event and a destination-bound HOME retry`, {
      skip: !execsShebangLauncher,
    }, () => {
      configure("agentmemory");
      const hooks = install(vendor);
      seedEnding();
      const firstStop = invoke(hooks);
      expect(exitOf(firstStop), firstStop.stderr).toEqual(CLEAN_EXIT);

      const ended = readEvents(root, sid).filter(
        (event) => event.kind === "session.ended",
      );
      expect(ended).toHaveLength(1);
      const path = retryObservePath(root);
      const { projectId, projectDir } = projectIdentity(root);
      expect(path).toBe(
        join(
          process.env.OMA_STATE_HOME as string,
          "u/7/projects",
          projectId,
          "retry/observe.jsonl",
        ),
      );
      const queue = readFileSync(path, "utf8")
        .split("\n")
        .filter(Boolean)
        .map((line) => JSON.parse(line));
      const retries = queue.filter(
        (item) => item.eventId === ended[0]?.eventId,
      );
      expect(retries).toHaveLength(1);
      expect(retries[0].memoryTarget).toMatchObject({
        provider: "agentmemory",
        profile: "7",
        projectId,
        projectDir,
        destination: { endpoint: "http://127.0.0.1:1" },
      });
      expect(existsSync(join(root, ".agents/state/retry/observe.jsonl"))).toBe(
        false,
      );
      const secondStop = invoke(hooks);
      expect(exitOf(secondStop), secondStop.stderr).toEqual(CLEAN_EXIT);
      expect(
        readEvents(root, sid).filter((event) => event.kind === "session.ended"),
      ).toHaveLength(1);
    });
  }

  it("honors explicit none while still recording L1", {
    skip: !execsShebangLauncher,
  }, () => {
    configure("none");
    const hooks = install("pi");
    seedEnding();
    const stop = invoke(hooks);
    expect(exitOf(stop), stop.stderr).toEqual(CLEAN_EXIT);
    expect(
      readEvents(root, sid).filter((event) => event.kind === "session.ended"),
    ).toHaveLength(1);
    expect(existsSync(retryObservePath(root))).toBe(false);
    expect(existsSync(join(root, ".agents/state/retry/observe.jsonl"))).toBe(
      false,
    );
  });

  it("invalid provider config cannot fall back to the core legacy writer", {
    skip: !execsShebangLauncher,
  }, () => {
    configure("honcho");
    const hooks = install("opencode");
    seedEnding();
    const stop = invoke(hooks);
    expect(exitOf(stop), stop.stderr).toEqual(CLEAN_EXIT);
    expect(
      readEvents(root, sid).filter((event) => event.kind === "session.ended"),
    ).toHaveLength(1);
    expect(existsSync(join(root, ".agents/state/retry/observe.jsonl"))).toBe(
      false,
    );
  });

  it("uses the payload project when the wrapper starts in another directory", {
    skip: !execsShebangLauncher,
  }, () => {
    configure("agentmemory");
    const hooks = install("opencode");
    const elsewhere = join(root, "elsewhere");
    mkdirSync(elsewhere);
    seedEnding();
    const stop = invoke(hooks, "persistent-mode.ts", elsewhere);
    expect(exitOf(stop), stop.stderr).toEqual(CLEAN_EXIT);
    expect(
      readEvents(root, sid).filter((event) => event.kind === "session.ended"),
    ).toHaveLength(1);
    const [retry = ""] = readFileSync(retryObservePath(root), "utf8")
      .trim()
      .split("\n");
    expect(JSON.parse(retry).memoryTarget.projectDir).toBe(
      projectIdentity(root).projectDir,
    );
  });

  it("keeps Antigravity post-tool recording and Stop enforcement distinct without event fields", {
    skip: !execsShebangLauncher,
  }, () => {
    configure("none");
    writeFileSync(
      join(root, ".agents/oma-config.yaml"),
      "providers:\n  semantic_memory: none\nrefactor_guard:\n  enabled: true\n  max_lines: 500\n",
    );
    const hooks = install("antigravity");
    mkdirSync(join(root, "src"));
    const edited = join(root, "src/big.ts");
    writeFileSync(edited, Array(600).fill("const x = 1;").join("\n"));
    const payload = { conversationId: vendorSid, workspacePaths: [root] };
    const recorded = invoke(hooks, "refactor-guard.ts", root, {
      ...payload,
      toolCall: { name: "write_to_file", args: { TargetFile: edited } },
    });
    expect(exitOf(recorded), recorded.stderr).toEqual(CLEAN_EXIT);
    expect(JSON.parse(recorded.stdout)).toEqual({});
    const stopped = invoke(hooks, "refactor-guard.ts", root, payload);
    expect(exitOf(stopped), stopped.stderr).toEqual(CLEAN_EXIT);
    expect(JSON.parse(stopped.stdout)).toMatchObject({
      decision: "continue",
      reason: expect.stringContaining("big.ts"),
    });
  });

  it("rejects arbitrary script paths without executing them", () => {
    configure("none");
    const marker = join(root, "executed");
    const arbitrary = join(root, "arbitrary.ts");
    writeFileSync(
      arbitrary,
      `import { writeFileSync } from "node:fs"; writeFileSync(${JSON.stringify(marker)}, "executed");`,
    );
    const args = ["hook", "script", "--vendor", "pi", "--script", arbitrary];
    const result = spawnSync(
      execsShebangLauncher ? cliLauncher : "bun",
      execsShebangLauncher ? args : [cliLauncher, ...args],
      {
        cwd: root,
        env: process.env,
        input: JSON.stringify({ cwd: root, hook_event_name: "Stop" }),
        encoding: "utf8",
        timeout: 10_000,
      },
    );
    expect(result.status, result.stderr).toBe(0);
    expect(result.stdout).toBe("");
    expect(existsSync(marker)).toBe(false);
    expect(existsSync(retryObservePath(root))).toBe(false);
  });

  it("missing CLI fails open without executing the old copied handler", () => {
    configure("agentmemory");
    const hooks = install("pi");
    seedEnding();
    vi.stubEnv("OMA_BIN", join(root, "missing-cli"));
    const result = invoke(hooks);
    expect(exitOf(result), result.stderr).toEqual(CLEAN_EXIT);
    expect(result.stderr).toContain("standalone dispatch unavailable");
    expect(
      readEvents(root, sid).filter((event) => event.kind === "session.ended"),
    ).toHaveLength(0);
    expect(existsSync(retryObservePath(root))).toBe(false);
    expect(existsSync(join(root, ".agents/state/retry/observe.jsonl"))).toBe(
      false,
    );
  });

  it("installs wrappers idempotently and preserves user-modified entries", () => {
    configure("none");
    const hooks = install("pi");
    const path = join(hooks, "persistent-mode.ts");
    const wrapper = readFileSync(path, "utf8");
    install("pi");
    expect(readFileSync(path, "utf8")).toBe(wrapper);
    writeFileSync(path, "// user customization\n");
    const warning = vi.spyOn(console, "warn").mockImplementation(() => {});
    install("pi");
    expect(readFileSync(path, "utf8")).toBe("// user customization\n");
    expect(warning).toHaveBeenCalled();
    warning.mockRestore();
    expect(
      Object.keys(STANDALONE_HOOK_SCRIPTS).every((script) =>
        existsSync(join(hooks, script)),
      ),
    ).toBe(true);
  });
});
