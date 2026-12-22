import { describe, expect, it } from "vitest";
import {
  getProtectedTextCapability,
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
