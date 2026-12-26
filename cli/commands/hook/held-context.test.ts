import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { runHookDispatch } from "./dispatch.js";
import { type HeldContextScope, passHeldContext } from "./held-context.js";
import type { HandlerResult } from "./types.js";

const context = (additionalContext: string): HandlerResult => ({
  type: "context",
  additionalContext,
});
const refusal: HandlerResult = { type: "block", reason: "no" };

describe("passHeldContext", () => {
  let projectRoot: string;

  beforeEach(() => {
    projectRoot = mkdtempSync(join(tmpdir(), "oma-held-context-"));
  });

  afterEach(() => {
    rmSync(projectRoot, { recursive: true, force: true });
  });

  function pass(
    kind: HeldContextScope["kind"],
    result: HandlerResult | null = null,
    scope: Partial<HeldContextScope> = {},
  ) {
    return passHeldContext(result, {
      vendor: "grok",
      kind,
      projectRoot,
      sid: "s1",
      ...scope,
    });
  }

  it.each(["pre_tool", "post_tool"] as const)(
    "gives the context of a prompt to one %s",
    (kind) => {
      expect(pass("prompt", context("workflow"))).toBeNull();
      expect(pass(kind)).toEqual(context("workflow"));
      expect(pass(kind)).toBeNull();
      expect(readdirSync(join(projectRoot, ".agents/state"))).toEqual([]);
    },
  );

  it("joins what the tool hook says itself", () => {
    pass("prompt", context("workflow"));
    expect(pass("post_tool", context("route"))).toEqual(
      context("workflow\n\nroute"),
    );

    const mutation: HandlerResult = {
      type: "mutate",
      updatedInput: { command: "filtered" },
    };
    pass("prompt", context("workflow"));
    expect(pass("pre_tool", mutation)).toEqual({
      ...mutation,
      additionalContext: "workflow",
    });
  });

  it("waits while a call is refused or the turn is held back", () => {
    pass("prompt", context("workflow"));
    expect(pass("pre_tool", refusal)).toEqual(refusal);
    expect(pass("stop", refusal)).toEqual(refusal);
    expect(pass("pre_tool")).toEqual(context("workflow"));
  });

  it.each([
    ["the next prompt", () => pass("prompt")],
    ["the end of the turn", () => pass("stop")],
  ])("is out of date after %s", (_, next) => {
    pass("prompt", context("workflow"));
    expect(next()).toBeNull();
    expect(pass("pre_tool")).toBeNull();
  });

  it("keeps sessions apart", () => {
    pass("prompt", context("workflow"));
    expect(pass("pre_tool", null, { sid: "s2" })).toBeNull();
    expect(pass("pre_tool")).toEqual(context("workflow"));
  });

  it("gives Copilot the context after a tool, the only call that takes it", () => {
    const copilot = { vendor: "copilot" } as const;
    expect(pass("prompt", context("workflow"), copilot)).toBeNull();
    expect(pass("pre_tool", null, copilot)).toBeNull();
    expect(pass("post_tool", null, copilot)).toEqual(context("workflow"));
  });

  it.each([
    ["cursor", "post_tool"],
    ["copilot", "post_tool"],
    ["kiro", "post_tool"],
    ["antigravity", "prompt"],
  ] as const)(
    "gives %s what a hook says before a tool at the next %s",
    (vendor, kind) => {
      const call: HandlerResult = {
        type: "mutate",
        updatedInput: { command: "filtered" },
      };
      const told = { ...call, additionalContext: "first" };
      expect(pass("pre_tool", told, { vendor })).toEqual(call);
      expect(pass("pre_tool", context("second"), { vendor })).toBeNull();
      expect(pass("pre_tool", call, { vendor })).toEqual(call);
      expect(pass(kind, null, { vendor })).toEqual(context("first\n\nsecond"));
      expect(pass(kind, null, { vendor })).toBeNull();
    },
  );

  it("reaches Antigravity at a later call of the model, which runs no handler", async () => {
    mkdirSync(join(projectRoot, ".agents"));
    writeFileSync(
      join(projectRoot, ".agents/oma-config.yaml"),
      "providers:\n  code_intelligence: gortex\n  semantic_memory: none\n",
    );
    const fire = async (nativeEvent: string, payload: object) => {
      const { output } = await runHookDispatch({
        vendor: "antigravity",
        nativeEvent,
        // The folder of the hook's own process is another one.
        cwd: tmpdir(),
        sid: "s1",
        rawStdin: JSON.stringify({
          conversationId: "s1",
          workspacePaths: [projectRoot],
          ...payload,
        }),
      });
      return output;
    };
    const CommandLine = "npm run build && grep -rn total .";
    const toolCall = { name: "run_command", args: { CommandLine } };
    expect(await fire("PreToolUse", { toolCall })).toBe("");
    const later = { invocationNum: 4 };
    expect(JSON.parse(await fire("PreInvocation", later))).toEqual({
      injectSteps: [{ ephemeralMessage: expect.stringContaining("`grep`") }],
    });
    expect(await fire("PreInvocation", later)).toBe("");
  });

  it("leaves the context of a session start, which Copilot reads", () => {
    const result = context("primer");
    const start = { vendor: "copilot", event: "SessionStart" } as const;
    expect(pass("prompt", result, start)).toBe(result);
  });

  it("leaves the prompt to a host that listens to it", () => {
    const result = context("workflow");
    expect(pass("prompt", result, { vendor: "claude" })).toBe(result);
    expect(existsSync(join(projectRoot, ".agents"))).toBe(false);
  });

  it("gives up without an error when the state cannot be written", () => {
    writeFileSync(join(projectRoot, ".agents"), "a file, not a folder");
    const result = context("workflow");
    expect(pass("prompt", result)).toBe(result);
    expect(pass("pre_tool")).toBeNull();
  });
});
