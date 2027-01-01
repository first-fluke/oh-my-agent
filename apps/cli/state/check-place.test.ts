import { describe, expect, it } from "vitest";
import { inSessionOf, placeHere, placeOfAgent } from "./check-place.js";

describe("the place of a check", () => {
  const codex = { CODEX_THREAD_ID: "t" };
  const claude = { CLAUDECODE: "1" };

  it.each<[string, NodeJS.ProcessEnv, string | undefined]>([
    ["no agent", {}, undefined],
    ["Codex", codex, "codex"],
    [
      "Codex in its sandbox on macOS",
      { ...codex, CODEX_SANDBOX: "seatbelt" },
      "codex (CODEX_SANDBOX)",
    ],
    [
      "Codex without a network",
      { ...codex, CODEX_SANDBOX_NETWORK_DISABLED: "1" },
      "codex (CODEX_SANDBOX_NETWORK_DISABLED)",
    ],
    ["Claude Code", claude, "claude"],
    [
      "Claude Code in its sandbox",
      { ...claude, SANDBOX_RUNTIME: "1" },
      "claude (SANDBOX_RUNTIME)",
    ],
    [
      "Cursor in its sandbox",
      { CURSOR_AGENT: "1", CURSOR_SANDBOX: "native" },
      "cursor (CURSOR_SANDBOX)",
    ],
    [
      "Qwen Code in its sandbox",
      { QWEN_CODE: "1", SANDBOX: "sandbox-exec" },
      "qwen (SANDBOX)",
    ],
    [
      "a variable that means something else elsewhere",
      { ...claude, SANDBOX: "staging" },
      "claude",
    ],
    [
      "Codex that somebody started in a session of Claude Code",
      { ...claude, ...codex, CODEX_SANDBOX: "seatbelt" },
      "claude (CODEX_SANDBOX)",
    ],
    [
      "a sandbox of an agent that OMA does not know",
      { SANDBOX_RUNTIME: "1" },
      "an unknown agent (SANDBOX_RUNTIME)",
    ],
  ])("has the name that follows from the environment: %s", (_, env, place) => {
    expect(placeHere(env)).toBe(place);
    expect(placeOfAgent({ vendor: "native" }, env)).toBe(place);
  });

  it("tells a spawned agent from its parent of the same vendor", () => {
    const spawned = { vendor: "codex", runnerPid: 7 };
    expect(placeOfAgent(spawned, codex)).toBe("codex (spawned)");
    expect(placeOfAgent(spawned, { ...claude, CODEX_SANDBOX: "x" })).toBe(
      "codex (spawned, CODEX_SANDBOX)",
    );
  });

  it("is part of a sentence, unless nobody has noted it", () => {
    expect(inSessionOf(undefined)).toBe("");
    expect(inSessionOf("codex", undefined, "codex")).toBe(
      " in the session of codex",
    );
    expect(inSessionOf("codex", "claude")).toBe(
      " in the sessions of codex and claude",
    );
  });
});
