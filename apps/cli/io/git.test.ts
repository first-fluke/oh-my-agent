import { execFileSync } from "node:child_process";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
  committedChangesCommand,
  getGitStats,
  git as gitOutput,
  runGit,
} from "./git.js";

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

describe("committedChangesCommand", () => {
  const commit = (file: string) => {
    writeFileSync(join(repo, file), "committed\n");
    git(repo, ["add", file]);
    git(repo, ["commit", "--quiet", "-m", `feat: ${file}`]);
  };
  const shown = () =>
    git(repo, committedChangesCommand(repo)?.split(" ").slice(1) ?? []);
  const files = () =>
    Array.from(shown().matchAll(/^\+\+\+ b\/(.+)$/gm), ([, file]) => file);

  beforeEach(() => {
    git(repo, ["branch", "-M", "main"]);
  });

  it("shows the commits of the branch and nothing that is uncommitted", () => {
    git(repo, ["switch", "--quiet", "-c", "feature"]);
    commit("one.txt");
    commit("two.txt");
    git(repo, ["switch", "--quiet", "main"]);
    commit("later.txt");
    git(repo, ["switch", "--quiet", "feature"]);
    writeFileSync(join(repo, "one.txt"), "not yet\n");
    expect(files()).toEqual(["one.txt", "two.txt"]);
    expect(shown()).not.toContain("not yet");
  });

  it("compares with the default branch of the remote when there is one", () => {
    commit("pushed.txt");
    git(repo, ["update-ref", "refs/remotes/origin/develop", "HEAD"]);
    git(repo, [
      "symbolic-ref",
      "refs/remotes/origin/HEAD",
      "refs/remotes/origin/develop",
    ]);
    commit("one.txt");
    commit("two.txt");
    expect(files()).toEqual(["one.txt", "two.txt"]);
  });

  it("shows the last commit when the default branch has them all", () => {
    expect(files()).toEqual(["a.txt"]);
    commit("one.txt");
    commit("two.txt");
    expect(files()).toEqual(["two.txt"]);
    // A merge counts with all that it brought.
    git(repo, ["switch", "--quiet", "-c", "feature"]);
    commit("three.txt");
    commit("four.txt");
    git(repo, ["switch", "--quiet", "main"]);
    git(repo, ["merge", "--quiet", "--no-ff", "--no-edit", "feature"]);
    expect(files()).toEqual(["four.txt", "three.txt"]);
  });
});

describe("failure contracts outside a git repo", () => {
  it("returns empty/zero fallbacks instead of throwing", () => {
    expect(committedChangesCommand(plainDir)).toBeNull();
    expect(getGitStats(plainDir)).toEqual({
      filesChanged: 0,
      linesAdded: 0,
      linesRemoved: 0,
    });
  });
});
