import {
  existsSync,
  mkdtempSync,
  readdirSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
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
