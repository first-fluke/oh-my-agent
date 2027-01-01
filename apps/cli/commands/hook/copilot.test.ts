import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { normalizeInput } from "../../../../packages/hook-core/adapters.js";
import { placeOmaCode } from "../../__tests__/fake-oma-code.js";
import { renderHookResult, runHookDispatch } from "./dispatch.js";
import type { HandlerResult, HookInput } from "./types.js";

const roots: string[] = [];
afterEach(() => {
  vi.unstubAllEnvs();
  for (const path of roots.splice(0))
    rmSync(path, { recursive: true, force: true });
});

function project(): string {
  const root = mkdtempSync(join(tmpdir(), "oma-copilot-dispatch-"));
  roots.push(root);
  mkdirSync(join(root, ".git"));
  mkdirSync(join(root, ".agents"));
  writeFileSync(
    join(root, ".agents/oma-config.yaml"),
    "providers:\n  code_intelligence: oma-code\n  semantic_memory: none\n",
  );
  vi.stubEnv("OMA_HOME", join(root, "oma-home"));
  placeOmaCode(join(root, "oma-home"));
  return root;
}

describe("Copilot hook compatibility", () => {
  it("dispatches installed core handlers and renders Copilot session context", async () => {
    const root = project();
    const response = await runHookDispatch({
      vendor: "copilot",
      nativeEvent: "SessionStart",
      cwd: root,
      sid: "copilot-test",
      rawStdin: JSON.stringify({
        cwd: root,
        session_id: "copilot-test",
        source: "startup",
      }),
    });
    expect(JSON.parse(response.output)).toEqual({
      additionalContext: expect.stringContaining("[OMA CODE PRIMER]"),
    });
  });

  it("dispatches a provider guard denial in Copilot's permission dialect", async () => {
    const root = project();
    const response = await runHookDispatch({
      vendor: "copilot",
      nativeEvent: "PreToolUse",
      cwd: root,
      sid: "copilot-test",
      rawStdin: JSON.stringify({
        cwd: root,
        tool_name: "Grep",
        tool_input: { pattern: "secret", path: root },
      }),
    });
    expect(JSON.parse(response.output)).toEqual({
      permissionDecision: "deny",
      permissionDecisionReason: expect.stringContaining("oma-code"),
    });
  });

  it("normalizes both native toolArgs JSON and PascalCase compatibility payloads", () => {
    const native = normalizeInput(
      "copilot",
      "preToolUse",
      JSON.stringify({
        cwd: "/workspace",
        toolName: "bash",
        toolArgs: JSON.stringify({ command: "git status" }),
      }),
    );
    const compatible = normalizeInput(
      "copilot",
      "PreToolUse",
      JSON.stringify({
        cwd: "/workspace",
        tool_name: "Bash",
        tool_input: { command: "git status" },
      }),
    );
    expect(native).toEqual(compatible);
    expect(native).toEqual({
      kind: "pre_tool",
      cwd: "/workspace",
      toolName: "Bash",
      toolInput: { command: "git status" },
    });
  });

  it("normalizes file paths and rejects malformed tool arguments", () => {
    expect(
      normalizeInput(
        "copilot",
        "postToolUse",
        JSON.stringify({ toolName: "edit", toolArgs: { path: "src/a.ts" } }),
      ),
    ).toMatchObject({
      kind: "post_tool",
      toolName: "Edit",
      toolInput: { file_path: "src/a.ts", path: "src/a.ts" },
    });
    expect(
      normalizeInput(
        "copilot",
        "preToolUse",
        JSON.stringify({ toolName: "bash", toolArgs: "{" }),
      ),
    ).toMatchObject({ toolInput: {} });
  });

  const render = (
    result: HandlerResult,
    kind: HookInput["kind"],
    event: string,
  ) => renderHookResult(result, "copilot", kind, event).output;

  it("emits top-level permission and mutation fields without Claude envelopes", () => {
    expect(
      JSON.parse(
        render(
          { type: "block", reason: "protected command" },
          "pre_tool",
          "PreToolUse",
        ),
      ),
    ).toEqual({
      permissionDecision: "deny",
      permissionDecisionReason: "protected command",
    });
    expect(
      JSON.parse(
        render(
          { type: "mutate", updatedInput: { command: "bash filter.sh" } },
          "pre_tool",
          "PreToolUse",
        ),
      ),
    ).toEqual({ modifiedArgs: { command: "bash filter.sh" } });
  });

  it("injects session and post-tool context and keeps prompt-submit output empty", () => {
    const context = {
      type: "context",
      additionalContext: "project context",
    } as const;
    const injected = { additionalContext: "project context" };
    expect(JSON.parse(render(context, "prompt", "SessionStart"))).toEqual(
      injected,
    );
    expect(JSON.parse(render(context, "post_tool", "PostToolUse"))).toEqual(
      injected,
    );
    expect(render(context, "prompt", "UserPromptSubmit")).toBe("");
    expect(
      JSON.parse(
        render({ type: "block", reason: "work remains" }, "stop", "Stop"),
      ),
    ).toEqual({ decision: "block", reason: "work remains" });
  });
});
