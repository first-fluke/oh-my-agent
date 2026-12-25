/**
 * Unit tests: worktree.ts
 *
 * Covers createWorktree against a real git repo created in a tempdir, plus
 * formatWorktreeSummary output shape. Real git is used here because the
 * module shells out to git; mocking it would not test the integration.
 */

import { execFileSync, execSync, spawnSync } from "node:child_process";
import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  realpathSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
  createWorktree,
  formatWorktreeSummary,
  listWorktrees,
  worktreeStatus,
} from "./worktree.js";

let repoDir: string;
let sessionsToCleanup: string[] = [];

beforeEach(() => {
  sessionsToCleanup = [];
  repoDir = mkdtempSync(path.join(tmpdir(), "oma-worktree-test-"));
  execSync("git init -b main", { cwd: repoDir, stdio: "pipe" });
  execSync('git config user.email "test@example.com"', {
    cwd: repoDir,
    stdio: "pipe",
  });
  execSync('git config user.name "Test"', { cwd: repoDir, stdio: "pipe" });
  execSync("git commit --allow-empty -m init", {
    cwd: repoDir,
    stdio: "pipe",
  });
});

afterEach(() => {
  // Clean up any worktrees created off the test repo before deleting it
  // spawnSync reports a failed git run in its status instead of throwing; a
  // repo that is already torn down lists no worktrees.
  const list = spawnSync("git", ["worktree", "list", "--porcelain"], {
    cwd: repoDir,
    encoding: "utf-8",
  });
  const listed = list.status === 0 ? list.stdout : "";
  for (const line of listed.split("\n")) {
    const match = line.match(/^worktree (.+)$/);
    if (match?.[1] && match[1] !== repoDir) {
      // A worktree git cannot remove is deleted with the tmp roots below.
      spawnSync("git", ["worktree", "remove", match[1], "--force"], {
        cwd: repoDir,
        stdio: "pipe",
      });
    }
  }

  // Clean up any worktree directories from tmp; force ignores missing ones.
  for (const sess of sessionsToCleanup) {
    rmSync(path.join(tmpdir(), "oma-worktrees", sess), {
      recursive: true,
      force: true,
    });
  }

  if (existsSync(repoDir)) {
    rmSync(repoDir, { recursive: true, force: true });
  }
});

describe("createWorktree", () => {
  it("creates a worktree + branch from the current HEAD", () => {
    const sessId = `sess-001-${Math.random().toString(36).slice(2)}`;
    sessionsToCleanup.push(sessId);

    const handle = createWorktree(sessId, "oma-backend", repoDir);
    expect(existsSync(handle.path)).toBe(true);
    expect(handle.branch).toBe(`oma/${sessId}/oma-backend`);
    expect(handle.base).toBe("main");

    // The branch should be checked out at the new path
    const headBranch = execSync("git rev-parse --abbrev-ref HEAD", {
      cwd: handle.path,
      encoding: "utf-8",
    }).trim();
    expect(headBranch).toBe(handle.branch);
  });

  it("works when the repo path contains spaces (shell-free runGit regression)", () => {
    // The old runGit built a shell string with JSON.stringify quoting,
    // which cmd.exe mangles. A space-bearing repo path is the witness.
    const spaceRepo = mkdtempSync(path.join(tmpdir(), "oma worktree space-"));
    const sessId = `space-sess-${Math.random().toString(36).slice(2)}`;
    sessionsToCleanup.push(sessId);
    try {
      const g = (args: string[]) =>
        execFileSync("git", args, { cwd: spaceRepo, stdio: "pipe" });
      g(["init", "-b", "main"]);
      g(["config", "user.email", "test@example.com"]);
      g(["config", "user.name", "Test"]);
      g(["commit", "--allow-empty", "-m", "init"]);

      const handle = createWorktree(sessId, "backend", spaceRepo);
      expect(existsSync(handle.path)).toBe(true);
      expect(handle.base).toBe("main");
      expect(
        execFileSync("git", ["rev-parse", "--abbrev-ref", "HEAD"], {
          cwd: handle.path,
          encoding: "utf-8",
        }).trim(),
      ).toBe(handle.branch);

      execFileSync("git", ["worktree", "remove", "--force", handle.path], {
        cwd: spaceRepo,
        stdio: "pipe",
      });
      execFileSync("git", ["branch", "-D", handle.branch], {
        cwd: spaceRepo,
        stdio: "pipe",
      });
    } finally {
      rmSync(spaceRepo, { recursive: true, force: true });
    }
  });

  it("sanitizes unsafe characters in sessionId / agentId for the branch", () => {
    const sessId = `sess with space-${Math.random().toString(36).slice(2)}`;
    sessionsToCleanup.push(sessId);

    const handle = createWorktree(sessId, "agent$weird", repoDir);
    const safeSess = sessId.replace(/[^A-Za-z0-9._-]/g, "-").slice(0, 64);
    expect(handle.branch).toBe(`oma/${safeSess}/agent-weird`);
  });

  it("throws when source is not a git repo", () => {
    const nonRepo = mkdtempSync(path.join(tmpdir(), "oma-non-git-"));
    expect(() => createWorktree("a", "b", nonRepo)).toThrow(
      /requires a git repository/,
    );
    rmSync(nonRepo, { recursive: true, force: true });
  });

  it("throws when the target worktree path already exists", () => {
    const sessId = `dup-session-${Math.random().toString(36).slice(2)}`;
    sessionsToCleanup.push(sessId);

    createWorktree(sessId, "agent", repoDir);
    expect(() => createWorktree(sessId, "agent", repoDir)).toThrow(
      /Worktree path already exists/,
    );
  });
});

describe("listWorktrees", () => {
  it("has the real path and the branch, and skips a folder that is gone", () => {
    const run = (...args: string[]) =>
      execFileSync("git", args, {
        cwd: repoDir,
        encoding: "utf-8",
        stdio: "pipe",
      }).trim();
    const head = run("rev-parse", "HEAD");
    const topic = path.join(repoDir, "a space ü");
    const detached = path.join(repoDir, "detached");
    const gone = path.join(repoDir, "gone");
    run("worktree", "add", "-q", "-b", "topic/one", topic);
    run("worktree", "add", "-q", "--detach", detached);
    run("worktree", "add", "-q", "--detach", gone);
    rmSync(gone, { recursive: true });

    expect(listWorktrees(topic)).toEqual([
      { path: realpathSync.native(repoDir), head, branch: "main" },
      { path: realpathSync.native(topic), head, branch: "topic/one" },
      { path: realpathSync.native(detached), head, branch: null },
    ]);
  });
});

describe("worktreeStatus", () => {
  it("tells staged, changed, new and ignored files apart", () => {
    const write = (file: string, text: string) =>
      writeFileSync(path.join(repoDir, file), text);
    const run = (...args: string[]) =>
      execFileSync("git", args, { cwd: repoDir, stdio: "pipe" });
    write(".gitignore", "data/\n*.log\n");
    write("deleted.txt", "1\n");
    write("changed.txt", "1\n");
    run("add", "-A");
    run("commit", "-q", "-m", "files");

    run("rm", "-q", "deleted.txt");
    write("changed.txt", "2\n");
    write("new ü [1].txt", "1\n");
    write("x.log", "1\n");
    mkdirSync(path.join(repoDir, "data"));
    write("data/a", "1\n");
    expect(worktreeStatus(repoDir)).toEqual({
      uncommitted: ["changed.txt", "deleted.txt", "new ü [1].txt"],
      unstaged: ["changed.txt", "new ü [1].txt"],
      untracked: ["new ü [1].txt"],
      ignored: ["data/", "x.log"],
    });
  });
});

describe("formatWorktreeSummary", () => {
  it("lists review, commit, merge and discard in the order to run them", () => {
    const summary = formatWorktreeSummary({
      path: "/tmp/wt/foo",
      branch: "oma/s/a",
      base: "main",
    });
    expect(summary).toContain("worktree: /tmp/wt/foo");
    expect(summary).toContain("branch: oma/s/a (from main)");
    // The agent leaves its work uncommitted: without the commit, the merge says
    // "Already up to date." and the discard deletes the work.
    expect(summary.split("\n").slice(2)).toEqual([
      'review: git -C "/tmp/wt/foo" status --short',
      `commit: git -C "/tmp/wt/foo" add <the task's files> && git -C "/tmp/wt/foo" commit`,
      "merge (after the commit): git merge oma/s/a",
      'discard (loses uncommitted work): git worktree remove "/tmp/wt/foo" --force && git branch -D oma/s/a',
    ]);
  });
});
