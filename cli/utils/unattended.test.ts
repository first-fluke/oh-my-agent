import { beforeEach, describe, expect, it, vi } from "vitest";

const terminals = vi.hoisted(() => new Set<number>());
vi.mock("node:tty", async (importOriginal) => ({
  ...(await importOriginal<typeof import("node:tty")>()),
  isatty: (fd: number) => terminals.has(fd),
}));

import { isUnattended } from "./unattended.js";

describe("isUnattended", () => {
  beforeEach(() => {
    vi.unstubAllEnvs();
    vi.stubEnv("CI", "");
    vi.stubEnv("OMA_YES", "");
    terminals.clear();
    terminals.add(0).add(1);
  });

  it("is false for a person at a terminal", () => {
    expect(isUnattended()).toBe(false);
  });

  it.each([
    ["stdin", 0],
    ["stdout", 1],
  ])("is true when %s is not a terminal", (_name, fd) => {
    terminals.delete(fd);
    expect(isUnattended()).toBe(true);
  });

  it.each(["CI", "OMA_YES"])("follows %s in a terminal", (name) => {
    for (const value of ["1", "true"]) {
      vi.stubEnv(name, value);
      expect(isUnattended()).toBe(true);
    }
    vi.stubEnv(name, "false");
    expect(isUnattended()).toBe(false);
  });
});
