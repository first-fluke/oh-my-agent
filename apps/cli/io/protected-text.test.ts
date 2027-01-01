import { describe, expect, it } from "vitest";
import {
  getProtectedTextCapability,
  type ProtectedAccess,
  protectTextInvocation,
} from "./protected-text.js";

describe("protected text capability", () => {
  it("supports Claude and keeps every other vendor closed", () => {
    expect(getProtectedTextCapability("claude").supported).toBe(true);
    for (const vendor of ["codex", "qwen", "gemini", "cursor", "unknown"]) {
      expect(getProtectedTextCapability(vendor).supported).toBe(false);
      expect(() =>
        protectTextInvocation(
          { command: vendor, args: [], env: {} },
          vendor,
          "prompt",
        ),
      ).toThrow("unavailable");
    }
  });
});

describe("what a protected process may do", () => {
  const args = (...access: [ProtectedAccess?]) =>
    protectTextInvocation(
      { command: "claude", args: ["--model", "m", "--add-dir", "/"], env: {} },
      "claude",
      "prompt",
      ...access,
    ).args;
  const optionOf = (list: string[], flag: string) =>
    list[list.indexOf(flag) + 1];

  it("answers without tools, or opens files, and stays restricted in both cases", () => {
    expect(optionOf(args(), "--tools")).toBe("");
    expect(optionOf(args("read"), "--tools")).toBe("Read,Grep,Glob");
    for (const list of [args(), args("read")]) {
      expect(list).toContain("--restricted");
      expect(list).not.toContain("--permission-mode");
      expect(list).not.toContain("--add-dir");
    }
  });

  it("works only inside the sandbox and keeps the closed folders unreadable", () => {
    const list = args({ dir: "/runs/a", closed: ["/runs", "/project"] });
    expect(optionOf(list, "--tools")).toContain("Bash");
    expect(list).toContain("--restricted");
    expect(optionOf(list, "--permission-mode")).toBe("acceptEdits");
    expect(JSON.parse(optionOf(list, "--settings") ?? "")).toMatchObject({
      permissions: { allow: ["Bash"] },
      sandbox: {
        enabled: true,
        failIfUnavailable: true,
        allowUnsandboxedCommands: false,
        filesystem: { denyRead: ["/runs", "/project"], allowRead: ["/runs/a"] },
      },
    });
  });
});
