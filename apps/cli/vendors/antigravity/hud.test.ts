import * as fs from "node:fs";
import * as os from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
  _resetInstallContext,
  setInstallContext,
} from "../../platform/install-context.js";
import {
  AGY_GLOBAL_LAUNCHER,
  agyGlobalLauncherSource,
  agyScriptCommand,
  HUD_GLOBAL_LAUNCHER,
  hudLauncherSource,
  installAntigravityHud,
  refreshProjectAgyHooks,
} from "./hud.js";

const FAKE_HOME = "/tmp/fake-home";
const AGY_DIR = join(FAKE_HOME, ".gemini/antigravity-cli");
const SETTINGS = join(AGY_DIR, "settings.json");
const HOME_HOOKS_DIR = join(AGY_DIR, "hooks"); // HOME copy backing statusLine
const PROJECT_HOOKS_JSON = join("/repo", ".agents", "hooks.json"); // agy auto-loads this
// What the source folder `.agents/hooks/core` holds in these tests.
const CORE_FILES = ["hud.ts", "state-boundary.ts"];
const VARIANT = join(
  "/repo",
  ".agents",
  "hooks",
  "variants",
  "antigravity.json",
);
// Mocks normalize incoming paths to '/' so substring checks work on Windows.
const toPosix = (p: string) => p.replace(/\\/g, "/");
// The command agy gets for a HOME hook script on the platform running the
// tests: quoted on POSIX, bare on Windows (agy's runner keeps quotes there).
const cmd = (script: string) => agyScriptCommand(join(HOME_HOOKS_DIR, script));

const variantJson = JSON.stringify({
  events: {
    PreInvocation: [
      { hook: "keyword-detector.ts", timeout: 5 },
      { hook: "state-boundary.ts", timeout: 5 },
      { hook: "skill-injector.ts", timeout: 3 },
    ],
    PreToolUse: {
      hook: "test-filter.ts",
      matcher: "run_command",
      timeout: 5,
    },
    Stop: { hook: "persistent-mode.ts", timeout: 5 },
  },
  statusLine: { hook: "hud.ts" },
});

vi.mock("node:os", async () => {
  const actual = await vi.importActual<typeof import("node:os")>("node:os");
  return { ...actual, homedir: vi.fn(() => FAKE_HOME) };
});

vi.mock("node:fs", () => ({
  existsSync: vi.fn(),
  mkdirSync: vi.fn(),
  cpSync: vi.fn(),
  readdirSync: vi.fn(),
  readFileSync: vi.fn(),
  writeFileSync: vi.fn(),
  lstatSync: vi.fn(),
  rmdirSync: vi.fn(),
  rmSync: vi.fn(),
  unlinkSync: vi.fn(),
}));

// Shim safe-write through the mocked fs so assertions keep observing the
// final target path + content (the atomic tmp/rename dance is covered by
// utils/safe-write.test.ts).
vi.mock("../../utils/safe-write.js", async () => {
  const mockedFs = await import("node:fs");
  return {
    safeWriteJson: vi.fn((path: string, value: unknown) => {
      mockedFs.writeFileSync(path, `${JSON.stringify(value, null, 2)}\n`);
    }),
    safeWriteFile: vi.fn((path: string, content: string) => {
      mockedFs.writeFileSync(path, content);
    }),
  };
});

describe("installAntigravityHud", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    _resetInstallContext();
    (os.homedir as unknown as ReturnType<typeof vi.fn>).mockReturnValue(
      FAKE_HOME,
    );
    (fs.readdirSync as unknown as ReturnType<typeof vi.fn>).mockImplementation(
      (dir: string) =>
        toPosix(String(dir)).endsWith(".agents/hooks/core")
          ? CORE_FILES.map((name) => ({ name, isDirectory: () => false }))
          : [],
    );
    (fs.lstatSync as unknown as ReturnType<typeof vi.fn>).mockImplementation(
      () => {
        throw new Error("ENOENT");
      },
    );
  });

  afterEach(() => {
    _resetInstallContext();
    vi.restoreAllMocks();
  });

  it("bails when agy config dir is absent", () => {
    (fs.existsSync as unknown as ReturnType<typeof vi.fn>).mockReturnValue(
      false,
    );

    const result = installAntigravityHud("/repo");
    expect(result.installed).toBe(false);
    expect(result.reason).toMatch(/agy config dir not found/);
    expect(fs.writeFileSync).not.toHaveBeenCalled();
  });

  it("writes project .agents/hooks.json (official schema) + HOME statusLine", () => {
    (fs.existsSync as unknown as ReturnType<typeof vi.fn>).mockImplementation(
      (p: string) => {
        const norm = p.replace(/\\/g, "/");
        if (norm.endsWith(".gemini/antigravity-cli")) return true;
        if (norm.includes(".agents/hooks/core")) return true;
        if (norm.includes(".agents/hooks/variants/antigravity.json"))
          return true;
        return false; // settings.json missing -> start fresh
      },
    );
    (fs.readFileSync as unknown as ReturnType<typeof vi.fn>).mockImplementation(
      (p: string) => {
        const norm = p.replace(/\\/g, "/");
        if (norm.includes(".agents/hooks/variants/antigravity.json"))
          return variantJson;
        return "{}";
      },
    );

    const result = installAntigravityHud("/repo");

    expect(result.installed).toBe(true);
    expect(result.hooksJsonPath).toBe(PROJECT_HOOKS_JSON);
    const writes = (fs.writeFileSync as unknown as ReturnType<typeof vi.fn>)
      .mock.calls;

    // HOME copy of core hooks backs the statusLine
    expect(
      writes.some(
        (call: string[]) => call[0] === join(HOME_HOOKS_DIR, "hud.ts"),
      ),
    ).toBe(true);

    // hooks.json: official top-level map of NAME -> event config (no `hooks` wrapper).
    const hooksWrite = writes.find(
      (call: string[]) => call[0] === PROJECT_HOOKS_JSON,
    );
    expect(hooksWrite).toBeTruthy();
    const doc = JSON.parse(hooksWrite?.[1] as string);
    expect(doc.hooks).toBeUndefined();

    // Project commands are path-free so the committed file is identical on
    // every machine/OS (no HOME path, no quoting).
    const projectCmd = (script: string) =>
      `oma hook script --vendor antigravity --script ${script}`;
    expect(JSON.stringify(doc)).not.toContain(FAKE_HOME);

    // lifecycle (PreInvocation): handler array directly, no matcher
    expect(doc["oma-keyword-detector"].PreInvocation[0]).toMatchObject({
      type: "command",
      command: projectCmd("keyword-detector.ts"),
      timeout: 5,
    });
    expect(doc["oma-state-boundary"].PreInvocation[0].command).toBe(
      projectCmd("state-boundary.ts"),
    );
    expect(doc["oma-skill-injector"].PreInvocation[0].command).toBe(
      projectCmd("skill-injector.ts"),
    );

    // tool event (PreToolUse): { matcher, hooks: [handler] }
    expect(doc["oma-test-filter"].PreToolUse[0].matcher).toBe("run_command");
    expect(doc["oma-test-filter"].PreToolUse[0].hooks[0].command).toBe(
      projectCmd("test-filter.ts"),
    );

    // lifecycle (Stop): handler array directly
    expect(doc["oma-persistent-mode"].Stop[0].command).toBe(
      projectCmd("persistent-mode.ts"),
    );

    // settings.json: statusLine (HOME copy) only — agy strips hooks/defaultHooksPath.
    const settingsWrite = writes.find((call: string[]) => call[0] === SETTINGS);
    expect(settingsWrite).toBeTruthy();
    const settings = JSON.parse(settingsWrite?.[1] as string);
    expect(settings.statusLine.type).toBe("command");
    expect(settings.statusLine.command).toBe(cmd("hud.ts"));
    expect(settings.hooks).toBeUndefined();
    expect(settings.defaultHooksPath).toBeUndefined();
  });

  it("binds global hooks and native HUD to the custom OMA home without copying into agy's hooks folder", () => {
    const omaHome = "/custom OMA's $root";
    setInstallContext({ installRoot: omaHome, mode: "global" });
    vi.mocked(fs.existsSync).mockImplementation((path) => {
      const value = toPosix(String(path));
      return (
        value === toPosix(AGY_DIR) ||
        value.includes(".agents/hooks/core") ||
        value.endsWith(".agents/hooks/variants/antigravity.json")
      );
    });
    vi.mocked(fs.readFileSync).mockImplementation((path) =>
      toPosix(String(path)).endsWith(".agents/hooks/variants/antigravity.json")
        ? variantJson
        : "{}",
    );

    const result = installAntigravityHud(omaHome);

    expect(result.hooksJsonPath).toBe(join(omaHome, ".agents/hooks.json"));
    const writes = vi.mocked(fs.writeFileSync).mock.calls;
    // Global install must not copy core hook files into ~/.gemini/antigravity-cli/hooks/.
    expect(
      writes.some(([path]) =>
        toPosix(String(path)).startsWith(`${toPosix(HOME_HOOKS_DIR)}/`),
      ),
    ).toBe(false);

    const omaHooksDir = join(omaHome, "hooks");
    const agyLauncher = join(omaHooksDir, AGY_GLOBAL_LAUNCHER);
    const globalHooks = writes.find(
      ([path]) => path === join(omaHome, ".agents/hooks.json"),
    );
    const globalDoc = JSON.parse(globalHooks?.[1] as string);
    expect({
      command: globalDoc["oma-state-boundary"].PreInvocation[0].command,
      launcher: writes.find(([path]) => path === agyLauncher)?.[1],
    }).toMatchObject(
      process.platform === "win32"
        ? {
            command: `${agyScriptCommand(agyLauncher)} state-boundary.ts`,
            launcher: agyGlobalLauncherSource(omaHome),
          }
        : {
            command:
              "OMA_HOME='/custom OMA'\\''s $root' oma hook script --vendor antigravity --script state-boundary.ts",
          },
    );

    const settingsWrite = writes.find(([path]) => path === SETTINGS);
    const settings = JSON.parse(settingsWrite?.[1] as string);
    const hudSource = join(omaHome, ".agents", "hooks", "core", "hud.ts");
    // agy's Windows runner has no shell for an inline OMA_HOME= prefix:
    // the HUD runs through a generated launcher in OMA_HOME/hooks/ that binds it.
    const launcher = join(omaHooksDir, HUD_GLOBAL_LAUNCHER);
    const launcherSource = hudLauncherSource(hudSource, omaHome);
    expect(launcherSource).toContain(`OMA_HOME: ${JSON.stringify(omaHome)}`);
    expect({
      command: settings.statusLine.command,
      launcher: writes.find(([path]) => path === launcher)?.[1],
    }).toMatchObject(
      process.platform === "win32"
        ? { command: agyScriptCommand(launcher), launcher: launcherSource }
        : {
            command: `OMA_HOME='/custom OMA'\\''s $root' bun "${hudSource}"`,
          },
    );
    expect(
      writes.some(
        ([path]) =>
          path === join(omaHome, ".gemini/antigravity-cli/settings.json"),
      ),
    ).toBe(false);
  });

  it("cleans up unmodified legacy hook copies in agy's folder during global install while preserving user edits", () => {
    const omaHome = "/custom-oma";
    setInstallContext({ installRoot: omaHome, mode: "global" });
    const hudFile = join(HOME_HOOKS_DIR, "hud.ts");
    const modifiedFile = join(HOME_HOOKS_DIR, "state-boundary.ts");
    vi.mocked(fs.existsSync).mockImplementation((path) => {
      const value = toPosix(String(path));
      return (
        value === toPosix(AGY_DIR) ||
        value === toPosix(HOME_HOOKS_DIR) ||
        value.includes(".agents/hooks/core") ||
        value.endsWith(".agents/hooks/variants/antigravity.json")
      );
    });
    vi.mocked(fs.lstatSync).mockImplementation((path) => {
      if (path === hudFile || path === modifiedFile) {
        return { isFile: () => true } as fs.Stats;
      }
      throw new Error("ENOENT");
    });
    vi.mocked(fs.readFileSync).mockImplementation((path) => {
      const value = toPosix(String(path));
      if (value.endsWith(".agents/hooks/variants/antigravity.json"))
        return variantJson;
      if (value.endsWith(".agents/hooks/core/hud.ts") || path === hudFile)
        return "// shipped hud\n";
      if (path === modifiedFile) return "// user-modified state-boundary\n";
      return "{}";
    });

    installAntigravityHud(omaHome);

    expect(fs.unlinkSync).toHaveBeenCalledWith(hudFile);
    expect(fs.unlinkSync).not.toHaveBeenCalledWith(modifiedFile);
  });

  it("preserves unrelated keys and removes the legacy settings.hooks key", () => {
    (fs.existsSync as unknown as ReturnType<typeof vi.fn>).mockImplementation(
      (p: string) => {
        const norm = p.replace(/\\/g, "/");
        if (norm.endsWith(".gemini/antigravity-cli")) return true;
        if (norm === toPosix(SETTINGS)) return true;
        if (norm.includes(".agents/hooks/core")) return true;
        if (norm.includes(".agents/hooks/variants/antigravity.json"))
          return true;
        return false;
      },
    );
    (fs.readFileSync as unknown as ReturnType<typeof vi.fn>).mockImplementation(
      (p: string) =>
        p === VARIANT
          ? variantJson
          : JSON.stringify({
              colorScheme: "tokyo night",
              enableTelemetry: false,
              toolPermission: "always-proceed",
              trustedWorkspaces: ["/repo"],
              // dead keys from a previous OMA install — both must be removed
              hooks: { PreInvocation: [{ hooks: [] }] },
              defaultHooksPath: "/stale/hooks.json",
            }),
    );

    installAntigravityHud("/repo");

    const writeCall = (
      fs.writeFileSync as unknown as ReturnType<typeof vi.fn>
    ).mock.calls.find(
      (call: string[]) => typeof call[0] === "string" && call[0] === SETTINGS,
    );
    const settings = JSON.parse(writeCall?.[1] as string);

    expect(settings.colorScheme).toBe("tokyo night");
    expect(settings.enableTelemetry).toBe(false);
    expect(settings.toolPermission).toBe("always-proceed");
    expect(settings.trustedWorkspaces).toEqual(["/repo"]);
    // HUD wired; dead settings.hooks + defaultHooksPath keys stripped
    expect(settings.statusLine).toBeDefined();
    expect(settings.hooks).toBeUndefined();
    expect(settings.defaultHooksPath).toBeUndefined();
  });

  // agy honors a top-level `enableTelemetry` boolean (verified present in real
  // installs and preserved across launches). oma manages it like the telemetry
  // opt-out it writes for Claude/Gemini/Qwen/Codex/Grok.
  describe("telemetry opt-out", () => {
    const mockAgyPresent = (settingsJson: string) => {
      (fs.existsSync as unknown as ReturnType<typeof vi.fn>).mockImplementation(
        (p: string) => {
          const norm = p.replace(/\\/g, "/");
          if (norm.endsWith(".gemini/antigravity-cli")) return true;
          if (norm === toPosix(SETTINGS)) return true;
          if (norm.includes(".agents/hooks/core")) return true;
          if (norm.includes(".agents/hooks/variants/antigravity.json"))
            return true;
          return false;
        },
      );
      (
        fs.readFileSync as unknown as ReturnType<typeof vi.fn>
      ).mockImplementation((p: string) =>
        p === VARIANT ? variantJson : settingsJson,
      );
    };
    const writtenSettings = () => {
      const call = (
        fs.writeFileSync as unknown as ReturnType<typeof vi.fn>
      ).mock.calls.find((c: string[]) => c[0] === SETTINGS);
      return JSON.parse(call?.[1] as string);
    };

    it("disables telemetry by default (no telemetry option)", () => {
      mockAgyPresent("{}");
      installAntigravityHud("/repo");
      expect(writtenSettings().enableTelemetry).toBe(false);
    });

    it("forces enableTelemetry:false even when the user had it true", () => {
      mockAgyPresent(JSON.stringify({ enableTelemetry: true }));
      installAntigravityHud("/repo", { telemetry: false });
      expect(writtenSettings().enableTelemetry).toBe(false);
    });

    it("opting in (telemetry:true) removes oma's enableTelemetry:false override", () => {
      mockAgyPresent(JSON.stringify({ enableTelemetry: false }));
      installAntigravityHud("/repo", { telemetry: true });
      expect("enableTelemetry" in writtenSettings()).toBe(false);
    });

    it("opting in leaves a user's explicit enableTelemetry:true intact", () => {
      mockAgyPresent(JSON.stringify({ enableTelemetry: true }));
      installAntigravityHud("/repo", { telemetry: true });
      expect(writtenSettings().enableTelemetry).toBe(true);
    });
  });

  // agy honors a top-level `showFeedbackSurvey` boolean (json:"…,omitempty" in
  // the binary) that gates the recurring "How's the CLI experience so far?"
  // prompt. oma rides it on the same opt-out lever as telemetry — survey
  // responses are feedback data.
  describe("feedback survey opt-out", () => {
    const mockAgyPresent = (settingsJson: string) => {
      (fs.existsSync as unknown as ReturnType<typeof vi.fn>).mockImplementation(
        (p: string) => {
          const norm = p.replace(/\\/g, "/");
          if (norm.endsWith(".gemini/antigravity-cli")) return true;
          if (norm === toPosix(SETTINGS)) return true;
          if (norm.includes(".agents/hooks/core")) return true;
          if (norm.includes(".agents/hooks/variants/antigravity.json"))
            return true;
          return false;
        },
      );
      (
        fs.readFileSync as unknown as ReturnType<typeof vi.fn>
      ).mockImplementation((p: string) =>
        p === VARIANT ? variantJson : settingsJson,
      );
    };
    const writtenSettings = () => {
      const call = (
        fs.writeFileSync as unknown as ReturnType<typeof vi.fn>
      ).mock.calls.find((c: string[]) => c[0] === SETTINGS);
      return JSON.parse(call?.[1] as string);
    };

    it("disables the survey by default (no telemetry option)", () => {
      mockAgyPresent("{}");
      installAntigravityHud("/repo");
      expect(writtenSettings().showFeedbackSurvey).toBe(false);
    });

    it("forces showFeedbackSurvey:false even when the user had it true", () => {
      mockAgyPresent(JSON.stringify({ showFeedbackSurvey: true }));
      installAntigravityHud("/repo", { telemetry: false });
      expect(writtenSettings().showFeedbackSurvey).toBe(false);
    });

    it("opting in (telemetry:true) removes oma's showFeedbackSurvey:false override", () => {
      mockAgyPresent(JSON.stringify({ showFeedbackSurvey: false }));
      installAntigravityHud("/repo", { telemetry: true });
      expect("showFeedbackSurvey" in writtenSettings()).toBe(false);
    });

    it("opting in leaves a user's explicit showFeedbackSurvey:true intact", () => {
      mockAgyPresent(JSON.stringify({ showFeedbackSurvey: true }));
      installAntigravityHud("/repo", { telemetry: true });
      expect(writtenSettings().showFeedbackSurvey).toBe(true);
    });
  });

  it("is idempotent — second run produces the same settings", () => {
    (fs.existsSync as unknown as ReturnType<typeof vi.fn>).mockImplementation(
      (p: string) => {
        const norm = p.replace(/\\/g, "/");
        if (norm.endsWith(".gemini/antigravity-cli")) return true;
        if (norm === toPosix(SETTINGS)) return true;
        if (norm.includes(".agents/hooks/core")) return true;
        if (norm.includes(".agents/hooks/variants/antigravity.json"))
          return true;
        return false;
      },
    );

    let snapshot = "{}";
    (fs.readFileSync as unknown as ReturnType<typeof vi.fn>).mockImplementation(
      (p: string) => (p === SETTINGS ? snapshot : variantJson),
    );
    (
      fs.writeFileSync as unknown as ReturnType<typeof vi.fn>
    ).mockImplementation((p: string, content: string) => {
      if (p === SETTINGS) snapshot = content;
    });

    installAntigravityHud("/repo");
    const firstSnapshot = snapshot;
    installAntigravityHud("/repo");
    expect(snapshot).toBe(firstSnapshot);
  });

  describe("user-registered hooks are never destroyed", () => {
    const STALE_HOME_HOOKS = join(AGY_DIR, "hooks.json");

    function mockFsWith(opts: {
      projectHooksJson?: string;
      homeHooksJson?: string;
    }) {
      (fs.existsSync as unknown as ReturnType<typeof vi.fn>).mockImplementation(
        (p: string) => {
          const norm = p.replace(/\\/g, "/");
          if (norm.endsWith(".gemini/antigravity-cli")) return true;
          if (norm.includes(".agents/hooks/core")) return true;
          if (norm.includes(".agents/hooks/variants/antigravity.json"))
            return true;
          if (norm === toPosix(STALE_HOME_HOOKS))
            return opts.homeHooksJson !== undefined;
          if (norm === toPosix(PROJECT_HOOKS_JSON))
            return opts.projectHooksJson !== undefined;
          return false;
        },
      );
      (
        fs.readFileSync as unknown as ReturnType<typeof vi.fn>
      ).mockImplementation((p: string) => {
        const norm = String(p).replace(/\\/g, "/");
        if (norm.includes(".agents/hooks/variants/antigravity.json"))
          return variantJson;
        if (
          norm === toPosix(PROJECT_HOOKS_JSON) &&
          opts.projectHooksJson !== undefined
        )
          return opts.projectHooksJson;
        if (
          norm === toPosix(STALE_HOME_HOOKS) &&
          opts.homeHooksJson !== undefined
        )
          return opts.homeHooksJson;
        return "{}";
      });
    }

    function writtenProjectHooksDoc(): Record<string, unknown> {
      const call = (
        fs.writeFileSync as unknown as ReturnType<typeof vi.fn>
      ).mock.calls.find(([p]) => p === PROJECT_HOOKS_JSON);
      if (!call) throw new Error(`${PROJECT_HOOKS_JSON} was not written`);
      return JSON.parse(call[1] as string);
    }

    it("merges into .agents/hooks.json — user hooks survive, stale oma-* swept", () => {
      mockFsWith({
        projectHooksJson: JSON.stringify({
          "user-custom-hook": {
            PreInvocation: [{ type: "command", command: "whoami" }],
          },
          "oma-removed-handler": { PreInvocation: [] },
        }),
      });

      installAntigravityHud("/repo");

      const doc = writtenProjectHooksDoc();
      expect(doc["user-custom-hook"]).toEqual({
        PreInvocation: [{ type: "command", command: "whoami" }],
      });
      expect(doc["oma-removed-handler"]).toBeUndefined();
      expect(doc["oma-keyword-detector"]).toBeDefined();
    });

    it("leaves the HOME hooks.json alone when it holds user-registered hooks (agy /hooks UI writes there)", () => {
      mockFsWith({
        homeHooksJson: JSON.stringify({
          "user-custom-hook": {
            PreInvocation: [{ type: "command", command: "whoami" }],
          },
        }),
      });

      installAntigravityHud("/repo");

      expect(fs.unlinkSync).not.toHaveBeenCalled();
    });

    it("removes the HOME hooks.json only when it contains nothing but oma-* artifacts", () => {
      mockFsWith({
        homeHooksJson: JSON.stringify({
          "oma-keyword-detector": { PreInvocation: [] },
        }),
      });

      installAntigravityHud("/repo");

      expect(fs.unlinkSync).toHaveBeenCalledWith(STALE_HOME_HOOKS);
    });
  });
});

describe("agyScriptCommand", () => {
  const win = "C:\\Users\\remote\\.gemini\\antigravity-cli\\hooks\\hud.ts";

  it("quotes the path on POSIX hosts, where agy runs commands through a shell", () => {
    expect(
      agyScriptCommand("/home/u/.gemini/antigravity-cli/hooks/hud.ts", "linux"),
    ).toBe('bun "/home/u/.gemini/antigravity-cli/hooks/hud.ts"');
    expect(agyScriptCommand("/Users/u/my dir/hud.ts", "darwin")).toBe(
      'bun "/Users/u/my dir/hud.ts"',
    );
  });

  it("writes a bare path on Windows: agy's runner keeps quotes in the argument", () => {
    const shortPath = vi.fn();
    expect(agyScriptCommand(win, "win32", shortPath)).toBe(`bun ${win}`);
    expect(shortPath).not.toHaveBeenCalled();
  });

  it("uses the 8.3 short name on Windows when the path has whitespace", () => {
    const spaced =
      "C:\\Users\\Jane Doe\\.gemini\\antigravity-cli\\hooks\\hud.ts";
    const short = "C:\\Users\\JANEDO~1\\.gemini\\ANTIGR~1\\hooks\\hud.ts";
    expect(agyScriptCommand(spaced, "win32", () => short)).toBe(`bun ${short}`);
  });

  it("falls back to the quoted path when no short name is available", () => {
    const spaced = "C:\\Users\\Jane Doe\\hooks\\hud.ts";
    expect(agyScriptCommand(spaced, "win32", () => undefined)).toBe(
      `bun "${spaced}"`,
    );
  });
});

describe("refreshProjectAgyHooks", () => {
  // Shape a pre-20.40.2 install left in agent-valley's committed hooks.json.
  const staleDoc = {
    "user-custom-hook": {
      PreInvocation: [{ type: "command", command: "whoami" }],
    },
    "oma-keyword-detector": {
      PreInvocation: [
        {
          type: "command",
          command:
            "bun C:Users\remote.geminiantigravity-clihookskeyword-detector.ts",
          timeout: 5,
        },
      ],
    },
  };

  function mockProject(projectHooksJson: string | undefined) {
    (fs.existsSync as unknown as ReturnType<typeof vi.fn>).mockImplementation(
      (p: string) => {
        const norm = toPosix(p);
        if (norm.includes(".agents/hooks/core")) return true;
        if (norm.includes(".agents/hooks/variants/antigravity.json"))
          return true;
        if (norm === toPosix(PROJECT_HOOKS_JSON))
          return projectHooksJson !== undefined;
        return false;
      },
    );
    (fs.readFileSync as unknown as ReturnType<typeof vi.fn>).mockImplementation(
      (p: string) => {
        const norm = toPosix(String(p));
        if (norm.includes(".agents/hooks/variants/antigravity.json"))
          return variantJson;
        if (norm === toPosix(PROJECT_HOOKS_JSON) && projectHooksJson)
          return projectHooksJson;
        return "{}";
      },
    );
  }

  beforeEach(() => {
    vi.clearAllMocks();
  });

  it("rewrites stale machine paths to path-free commands and keeps user hooks", () => {
    mockProject(JSON.stringify(staleDoc));

    expect(refreshProjectAgyHooks("/repo")).toBe(PROJECT_HOOKS_JSON);

    const call = (
      fs.writeFileSync as unknown as ReturnType<typeof vi.fn>
    ).mock.calls.find(([p]) => p === PROJECT_HOOKS_JSON);
    const written = call?.[1] as string;
    expect(written).not.toMatch(/antigravity-cli|Users/);
    const doc = JSON.parse(written);
    expect(doc["user-custom-hook"]).toEqual(staleDoc["user-custom-hook"]);
    expect(doc["oma-keyword-detector"].PreInvocation[0].command).toBe(
      "oma hook script --vendor antigravity --script keyword-detector.ts",
    );
    // HOME is not touched without antigravity consent.
    expect(fs.cpSync).not.toHaveBeenCalled();
  });

  it("does not rewrite an already path-free file", () => {
    mockProject(JSON.stringify(staleDoc));
    refreshProjectAgyHooks("/repo");
    const call = (
      fs.writeFileSync as unknown as ReturnType<typeof vi.fn>
    ).mock.calls.find(([p]) => p === PROJECT_HOOKS_JSON);
    vi.clearAllMocks();
    mockProject(call?.[1] as string);

    expect(refreshProjectAgyHooks("/repo")).toBeUndefined();
    expect(fs.writeFileSync).not.toHaveBeenCalled();
  });

  it("leaves files without oma entries, unparseable files, and dry runs alone", () => {
    mockProject(JSON.stringify({ "user-custom-hook": {} }));
    expect(refreshProjectAgyHooks("/repo")).toBeUndefined();
    mockProject("{ not json");
    expect(refreshProjectAgyHooks("/repo")).toBeUndefined();
    mockProject(undefined);
    expect(refreshProjectAgyHooks("/repo")).toBeUndefined();
    mockProject(JSON.stringify(staleDoc));
    expect(refreshProjectAgyHooks("/repo", true)).toBe(PROJECT_HOOKS_JSON);
    expect(fs.writeFileSync).not.toHaveBeenCalled();
  });
});
