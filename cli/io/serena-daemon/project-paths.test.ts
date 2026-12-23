import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, expect, it } from "vitest";
import { missingProjectPath, projectPaths } from "./project-paths.js";

let worktree: string;
beforeEach(() => {
  worktree = mkdtempSync(join(tmpdir(), "oma-project-paths-"));
  mkdirSync(join(worktree, ".git"));
  mkdirSync(join(worktree, "apps", "mobile"), { recursive: true });
});
afterEach(() => rmSync(worktree, { recursive: true, force: true }));

it("names the root and the nearest .git", () => {
  const git = join(worktree, ".git");
  expect(projectPaths(worktree)).toEqual([worktree, git]);
  const app = join(worktree, "apps", "mobile");
  expect(projectPaths(app)).toEqual([app, git]);
});

it("notices a deleted worktree although its folder is still there", () => {
  const paths = projectPaths(worktree);
  expect(missingProjectPath(paths)).toBeUndefined();
  rmSync(join(worktree, ".git"), { recursive: true });
  expect(missingProjectPath(paths)).toBe(join(worktree, ".git"));
  mkdirSync(join(worktree, ".git"));
  expect(missingProjectPath(paths)).toBeUndefined();
  rmSync(worktree, { recursive: true });
  expect(missingProjectPath(paths)).toBe(worktree);
});
