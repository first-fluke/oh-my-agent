import { describe, expect, it, vi } from "vitest";
import { isExcludedSearchScope } from "../../../.agents/hooks/core/code-intelligence-scope.ts";

vi.mock("node:path", async (importOriginal) => {
  const actual = await importOriginal<typeof import("node:path")>();
  return actual.win32;
});

vi.mock("node:child_process", () => ({
  // Git lists no file below a folder that it ignores.
  execFileSync: vi.fn((_git: string, args: string[]) =>
    args.at(-1)?.startsWith("node_modules/") ? "" : "src/a.ts\n",
  ),
}));

describe("code intelligence search scope with Windows paths", () => {
  it("recognizes excluded paths with native separators", () => {
    expect(
      isExcludedSearchScope("C:\\repo", ["C:\\repo\\node_modules\\pkg"]),
    ).toBe(true);
  });

  it("keeps mixed and parent-traversal scopes guarded", () => {
    expect(
      isExcludedSearchScope("C:\\repo", [
        "C:\\repo\\node_modules\\pkg",
        "C:\\repo\\src",
      ]),
    ).toBe(false);
    expect(
      isExcludedSearchScope("C:\\repo", ["C:\\repo\\node_modules\\..\\src"]),
    ).toBe(false);
  });

  it("allows package caches on another drive", () => {
    expect(isExcludedSearchScope("C:\\repo", ["D:\\uv\\cache\\pkg"])).toBe(
      true,
    );
  });
});
