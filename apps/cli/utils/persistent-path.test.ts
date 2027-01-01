import { mkdirSync, mkdtempSync, rmSync, symlinkSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, expect, it } from "vitest";
import { canonicalPath, isTransientPath } from "./persistent-path.js";

let stable: string;
let temporary: string;
beforeEach(() => {
  stable = mkdtempSync(join(process.cwd(), ".oma-persistent-path-"));
  temporary = mkdtempSync(join(tmpdir(), "oma-transient-path-"));
});
afterEach(() => {
  rmSync(stable, { recursive: true, force: true });
  rmSync(temporary, { recursive: true, force: true });
});

it.each([
  [
    ".bun",
    "install",
    "cache",
    ".bunx-1000",
    "node_modules",
    "oh-my-agent",
    "cli.js",
  ],
  [".bun", "bunx", "package", "cli.js"],
  [".npm", "_npx", "package", "cli.js"],
  [".cache", "pnpm", "dlx", "package", "cli.js"],
  ["AppData", "Local", "pnpm-cache", "dlx", "package", "cli.js"],
  [".pnpm-store", "v3", "tmp", "dlx", "package", "cli.js"],
])("rejects package-runner cache paths: %j", (...parts) => {
  expect(isTransientPath(join(stable, ...parts))).toBe(true);
});

it("rejects temp roots, descendants and aliases, including missing descendants", () => {
  const alias = join(stable, "alias");
  symlinkSync(temporary, alias, "junction");
  expect(isTransientPath(temporary)).toBe(true);
  expect(isTransientPath(join(alias, "nested", "cli.js"))).toBe(true);
  expect(canonicalPath(join(alias, "nested"))).toBe(
    join(canonicalPath(temporary), "nested"),
  );
  for (const root of ["/tmp", "/private/tmp", "/var/tmp", "/private/var/tmp"]) {
    expect(isTransientPath(root)).toBe(true);
    expect(isTransientPath(join(root, "fixture", "cli.js"))).toBe(true);
  }
});

it("rejects stable-looking executable symlinks resolving into a cache", () => {
  const cache = join(stable, ".npm", "_npx", "fixture");
  mkdirSync(cache, { recursive: true });
  const alias = join(stable, "bin");
  symlinkSync(cache, alias, "junction");
  expect(isTransientPath(join(alias, "oma"))).toBe(true);
  expect(isTransientPath(join(stable, ".bun", "bin", "oma"))).toBe(false);
  expect(isTransientPath(join(stable, "tmp-archive", "cli.ts"))).toBe(false);
});
