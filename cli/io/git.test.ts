import { execFileSync } from "node:child_process";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { getGitStats, git as gitOutput, runGit } from "./git.js";

let repo: string;
let plainDir: string;

function git(cwd: string, args: string[]): string {
  return execFileSync("git", args, {
    cwd,
    encoding: "utf-8",
    stdio: ["pipe", "pipe", "pipe"],
  }).trim();
}

beforeEach(() => {
  repo = mkdtempSync(join(tmpdir(), "oma-git-test-"));
  plainDir = mkdtempSync(join(tmpdir(), "oma-git-plain-"));
  git(repo, ["init", "--quiet"]);
  git(repo, ["config", "user.email", "test@example.com"]);
  git(repo, ["config", "user.name", "Test User"]);
  git(repo, ["config", "commit.gpgsign", "false"]);
  writeFileSync(join(repo, "a.txt"), "line one\n");
  git(repo, ["add", "a.txt"]);
  git(repo, ["commit", "--quiet", "-m", "feat: initial"]);
});

afterEach(() => {
  rmSync(repo, { recursive: true, force: true });
  rmSync(plainDir, { recursive: true, force: true });
});

describe("git helpers on a real repo (Windows regression: no 2>/dev/null)", () => {
  it("getGitStats falls back to plain diff on shallow history", () => {
    // HEAD~10 does not exist with a single commit; the old shell used
    // `|| git diff --stat` — the argv rewrite must keep that fallback.
    writeFileSync(join(repo, "a.txt"), "line one\nline two\n");
    const stats = getGitStats(repo);
    expect(stats.filesChanged).toBe(1);
    expect(stats.linesAdded).toBe(1);
    expect(stats.linesRemoved).toBe(0);
  });
});

describe("git and runGit", () => {
  it("give the output, with the spaces at its start", () => {
    writeFileSync(join(repo, "a.txt"), "changed\n");
    expect(gitOutput(repo, ["status", "--porcelain"])).toBe(" M a.txt");
    expect(gitOutput(repo, ["stripspace"], "one  \n\n\ntwo\n")).toBe(
      "one\n\ntwo",
    );
  });

  it("tell what Git said when a command fails", () => {
    expect(runGit(repo, ["no-such-command"])).toMatchObject({
      ok: false,
      stdout: "",
      message: expect.stringContaining("no-such-command"),
    });
    expect(() => gitOutput(repo, ["no-such-command"])).toThrow(
      /no-such-command/,
    );
  });
});

describe("failure contracts outside a git repo", () => {
  it("returns empty/zero fallbacks instead of throwing", () => {
    expect(getGitStats(plainDir)).toEqual({
      filesChanged: 0,
      linesAdded: 0,
      linesRemoved: 0,
    });
  });
});
