import { expect, it, vi } from "vitest";
import plugin from "../../../../.agents/hooks/variants/opencode/oma.ts";
import { runBridgeHook } from "./dispatch.js";

const calls = vi.hoisted(() => ({
  boundary: vi.fn(async () => ({
    type: "context",
    additionalContext: "advisory",
  })),
  spawn: vi.fn(() => ({
    stdout: JSON.stringify({ type: "context", additionalContext: "advisory" }),
  })),
}));
vi.mock("node:child_process", async (original) => ({
  ...(await original<typeof import("node:child_process")>()),
  spawnSync: calls.spawn,
}));
vi.mock("../../../../.agents/hooks/core/fs-utils.js", () => ({
  resolveProjectRoot: (p: string) => p,
}));
vi.mock("../../../../.agents/hooks/core/state-boundary.js", () => ({
  run: calls.boundary,
}));
vi.mock("../../../../.agents/hooks/core/keyword-detector.js", () => ({
  run: async () => null,
}));
vi.mock("../../../../.agents/hooks/core/skill-injector.js", () => ({
  run: async () => null,
}));
it("dispatches an OpenCode prompt once with the original host and returns its card to the system transform", async () => {
  const hooks = await plugin({ directory: "/repo" });
  await hooks["chat.message"](
    { sessionID: "chat" },
    { parts: [{ type: "text", text: "이어서 해줘" }] },
  );
  const [_, args, options] = calls.spawn.mock.calls[0] as unknown as [
    string,
    string[],
    { input: string },
  ];
  expect(args).toContain("UserPromptSubmit");
  const result = await runBridgeHook({
    vendor: "opencode",
    nativeEvent: "UserPromptSubmit",
    rawStdin: options.input,
    cwd: "/repo",
    sid: "chat",
  });
  expect(calls.boundary).toHaveBeenCalledExactlyOnceWith(
    expect.objectContaining({ prompt: "이어서 해줘" }),
    expect.objectContaining({ host: "opencode", sid: "chat" }),
  );
  const output = { system: [] as string[] };
  await hooks["experimental.chat.system.transform"](
    { sessionID: "chat" },
    output,
  );
  expect(output.system).toEqual([JSON.parse(result.output).additionalContext]);
});
