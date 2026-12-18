import { execFileSync } from "node:child_process";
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
import {
  extractSessionId,
  nativeEventToKind,
  normalizeInput,
} from "@cli/commands/hook/adapters.js";
import {
  dispatchedHandlerIds,
  runHookDispatch,
} from "@cli/commands/hook/dispatch.js";
import {
  _resetInstallContext,
  setInstallContext,
} from "@cli/platform/install-context.js";
import {
  createVendorSymlinks,
  createVendorWorkflowSymlinks,
} from "@cli/platform/skills-installer.js";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
  makePostToolBlockOutput,
  makePreToolOutput,
  makePromptOutput,
} from "../../../.agents/hooks/core/hook-output.js";
import {
  buildClaudeStatusline,
  shortModel,
} from "../../../.agents/hooks/core/hud.js";
import variant from "../../../.agents/hooks/variants/qoder.json" with {
  type: "json",
};
import { installQoderHooks, removeQoderHooks } from "./hooks.js";

const sourceDir = join(__dirname, "../../..");
let root: string;
beforeEach(() => {
  root = mkdtempSync(join(tmpdir(), "oma-qoder-hooks-"));
  mkdirSync(join(root, "user"));
  vi.stubEnv("QODER_CONFIG_DIR", join(root, "user"));
  vi.stubEnv("OMA_HUD_VENDOR", "qoder");
  vi.stubEnv("QODER_SESSION_ID", "env-session");
  _resetInstallContext();
  setInstallContext({ installRoot: root, mode: "project" });
});
afterEach(() => {
  _resetInstallContext();
  vi.unstubAllEnvs();
  vi.restoreAllMocks();
  rmSync(root, { recursive: true, force: true });
});

describe("Qoder hook contract", () => {
  it("installs lightweight quoted commands and supported lifecycle events", () => {
    installQoderHooks(sourceDir, root, false);
    const settings = JSON.parse(
      readFileSync(join(root, ".qoder/settings.json"), "utf8"),
    );
    expect(Object.keys(settings.hooks)).toEqual(
      expect.arrayContaining([
        "SessionStart",
        "UserPromptSubmit",
        "PreToolUse",
        "PostToolUse",
        "Stop",
        "SubagentStart",
        "SubagentStop",
      ]),
    );
    for (const groups of Object.values(settings.hooks) as Array<
      Array<{ hooks: Array<{ command: string }> }>
    >) {
      expect(groups).toHaveLength(1);
      expect(groups[0]?.hooks[0]?.command).toContain(
        '"$QODER_PROJECT_DIR/.qoder/hooks/oma-hook.sh"',
      );
      expect(groups[0]?.hooks[0]?.command).toContain("--vendor 'qoder'");
      expect(groups[0]?.hooks[0]?.command).not.toContain("bun");
    }
    expect(settings.statusLine.command).toContain(
      '"$QODER_PROJECT_DIR/.qoder/hooks/oma/hud.ts"',
    );
    expect(settings.ui).toBeUndefined();
    expect(settings.permissions).toBeUndefined();
    removeQoderHooks(root, false);
    expect(
      JSON.parse(readFileSync(join(root, ".qoder/settings.json"), "utf8")),
    ).toEqual({});
    expect(existsSync(join(root, ".qoder/hooks/oma-hook.sh"))).toBe(false);
    expect(existsSync(join(root, ".qoder/hooks/oma"))).toBe(false);
  });

  it("uses QODER_CONFIG_DIR for global wiring", () => {
    _resetInstallContext();
    setInstallContext({ installRoot: sourceDir, mode: "global" });
    installQoderHooks(sourceDir, root, true);
    const settings = JSON.parse(
      readFileSync(join(root, "user/settings.json"), "utf8"),
    );
    expect(settings.hooks.Stop[0].hooks[0].command).toContain(
      join(root, "user/hooks/oma-hook.sh"),
    );
    expect(settings.hooks.Stop[0].hooks[0].command).not.toContain(
      "$QODER_PROJECT_DIR",
    );
    removeQoderHooks(sourceDir, true);
    expect(
      JSON.parse(readFileSync(join(root, "user/settings.json"), "utf8")),
    ).toEqual({});
  });

  it("preserves a custom wrapper", () => {
    mkdirSync(join(root, ".qoder/hooks"), { recursive: true });
    const path = join(root, ".qoder/hooks/oma-hook.sh");
    writeFileSync(path, "custom wrapper");
    vi.spyOn(console, "warn").mockImplementation(() => {});
    installQoderHooks(sourceDir, root, false);
    expect(readFileSync(path, "utf8")).toBe("custom wrapper");
    expect(existsSync(join(root, ".qoder/settings.json"))).toBe(false);
  });

  it("does not duplicate native shared skills", () => {
    mkdirSync(join(root, ".agents/skills/oma-debug"), { recursive: true });
    writeFileSync(
      join(root, ".agents/skills/oma-debug/SKILL.md"),
      "native fixture",
    );
    createVendorSymlinks(root, ["qoder"], ["oma-debug"]);
    mkdirSync(join(root, ".agents/workflows"));
    writeFileSync(
      join(root, ".agents/workflows/work.md"),
      "native workflow fixture",
    );
    createVendorWorkflowSymlinks(root, ["qoder"], ["work"]);
    expect(existsSync(join(root, ".qoder/skills"))).toBe(false);
  });

  it.each(["SessionStart", "UserPromptSubmit", "PostToolUse"])(
    "names context output for the actual %s event",
    (event) => {
      expect(JSON.parse(makePromptOutput("qoder", "context", event))).toEqual({
        hookSpecificOutput: {
          hookEventName: event,
          additionalContext: "context",
        },
      });
    },
  );

  it("uses only the documented post-tool context dialect", () => {
    expect(JSON.parse(makePostToolBlockOutput("qoder", "feedback"))).toEqual({
      hookSpecificOutput: {
        hookEventName: "PostToolUse",
        additionalContext: "feedback",
      },
    });
  });

  it("preserves custom and modified hook scripts during install and uninstall", () => {
    mkdirSync(join(root, ".qoder/hooks/oma"), { recursive: true });
    const hud = join(root, ".qoder/hooks/oma/hud.ts");
    writeFileSync(hud, "custom HUD");
    vi.spyOn(console, "warn").mockImplementation(() => {});
    installQoderHooks(sourceDir, root, false);
    expect(readFileSync(hud, "utf8")).toBe("custom HUD");
    const filter = join(root, ".qoder/hooks/oma/filter-test-output.sh");
    writeFileSync(filter, "customized filter");
    removeQoderHooks(root, false);
    expect(readFileSync(hud, "utf8")).toBe("custom HUD");
    expect(readFileSync(filter, "utf8")).toBe("customized filter");
  });

  it("rewrites without silently approving a tool", () => {
    const output = JSON.parse(
      makePreToolOutput("qoder", { command: "git status" }),
    );
    expect(output.hookSpecificOutput.hookEventName).toBe("PreToolUse");
    expect(output.hookSpecificOutput.permissionDecision).toBeUndefined();
  });

  it("uses payload session IDs ahead of QODER_SESSION_ID and supports the env fallback", () => {
    expect(extractSessionId("qoder", '{"session_id":"payload-session"}')).toBe(
      "payload-session",
    );
    expect(extractSessionId("qoder", "{}")).toBe("env-session");
    expect(extractSessionId("qoder", "")).toBe("env-session");
    expect(extractSessionId("qoder", "{broken")).toBe("env-session");
    expect(extractSessionId("qoder", "null")).toBe("env-session");
    expect(extractSessionId("claude", "{}")).toBeUndefined();
    expect(nativeEventToKind("qoder", "SessionStart")).toBe("prompt");
    expect(
      normalizeInput(
        "qoder",
        "Stop",
        '{"last_assistant_message":"workflow done"}',
      ),
    ).toMatchObject({ responseText: "workflow done" });
  });

  it("observes a child stop without invoking the parent completion chain", async () => {
    expect(dispatchedHandlerIds("qoder", "Stop")).toContain("persistent-mode");
    expect(dispatchedHandlerIds("qoder", "SubagentStop")).toEqual([]);
    expect(
      await runHookDispatch({
        vendor: "qoder",
        nativeEvent: "SubagentStop",
        rawStdin: JSON.stringify({ cwd: root, agent_id: "child" }),
        cwd: root,
        sid: "parent",
      }),
    ).toEqual({ output: "" });
  });

  it.each(["{broken", "null", "{}"])(
    "renders a usable standalone HUD for malformed or empty stdin: %s",
    (input) => {
      const output = execFileSync(
        "bun",
        [join(sourceDir, ".agents/hooks/core/hud.ts")],
        {
          input,
          encoding: "utf8",
          cwd: root,
          timeout: 10_000,
          env: { ...process.env, OMA_HUD_DEBUG: "0", QODER_PROJECT_DIR: root },
        },
      );
      expect(output).toContain("[OMA]");
      expect(output).not.toContain("undefined");
    },
  );

  it("keeps HUD workflow state isolated by QODER_SESSION_ID and payload session", () => {
    mkdirSync(join(root, ".agents/state"), { recursive: true });
    const activatedAt = new Date().toISOString();
    writeFileSync(
      join(root, ".agents/state/work-state-env-session.json"),
      JSON.stringify({ workflow: "work", activatedAt, reinforcementCount: 2 }),
    );
    writeFileSync(
      join(root, ".agents/state/review-state-payload.json"),
      JSON.stringify({
        workflow: "review",
        activatedAt,
        reinforcementCount: 3,
      }),
    );
    expect(buildClaudeStatusline({ cwd: root })).toContain("work:2");
    const output = buildClaudeStatusline({ cwd: root, session_id: "payload" });
    expect(output).toContain("review:3");
    expect(output).not.toContain("work:2");
  });

  it("renders Qoder stdin model/context fields and tolerates missing fields", () => {
    expect(
      buildClaudeStatusline({
        cwd: root,
        model: { display_name: "Native model" },
        context_window: { used_percentage: 42 },
      }),
    ).toContain("Native model");
    expect(
      buildClaudeStatusline({
        cwd: root,
        model: "Native model",
        context_window: { used_percentage: 42 },
      }),
    ).toContain("ctx:42%");
    expect(shortModel({ name: "Qoder native" })).toBe("Qoder native");
    expect(buildClaudeStatusline({ cwd: root })).not.toContain("ctx:");
    expect(
      buildClaudeStatusline({
        cwd: root,
        context_window: { used_percentage: Number.NaN },
      }),
    ).not.toContain("NaN");
    expect(variant.projectDirEnv).toBe("QODER_PROJECT_DIR");
  });
});
