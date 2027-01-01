import { describe, expect, it, vi } from "vitest";
import { captureCodeFingerprint } from "../../../.agents/hooks/core/code-fingerprint.js";

vi.mock("node:child_process", () => ({
  execFile: (
    _: string,
    args: string[],
    _options: unknown,
    done: (err: null, out: string) => void,
  ) => {
    done(
      null,
      args[0] === "status"
        ? [
            `# branch.oid ${"f".repeat(40)}`,
            "1 M. staged",
            "1 MM both",
            "1 .D deleted",
            "u UU conflict",
            "? private-file",
          ].join("\0")
        : "RAW DIFF",
    );
  },
}));

describe("checkpoint change counts", () => {
  it("counts both dimensions of partially staged changes, without persisting names or diff", async () => {
    const code = await captureCodeFingerprint("/repo");
    expect(code).toMatchObject({ staged: 2, unstaged: 3, untracked: 1 });
    expect(JSON.stringify(code)).not.toMatch(/private-file|RAW DIFF/);
  });
});
