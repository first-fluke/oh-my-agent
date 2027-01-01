import { describe, expect, it } from "vitest";
import { isolateEvalMemory } from "./dispatch.js";

describe("evaluation memory isolation", () => {
  it("disables AgentMemory without mutating the original invocation", () => {
    const invocation = {
      command: "agent-cli",
      args: ["--prompt", "task"],
      env: { KEEP: "1", OMA_NO_AGENTMEMORY: "0" },
    };
    const isolated = isolateEvalMemory(invocation);

    expect(isolated.env).toMatchObject({
      KEEP: "1",
      OMA_NO_AGENTMEMORY: "1",
    });
    expect(invocation.env.OMA_NO_AGENTMEMORY).toBe("0");
    expect(isolated.args).toBe(invocation.args);
  });
});
