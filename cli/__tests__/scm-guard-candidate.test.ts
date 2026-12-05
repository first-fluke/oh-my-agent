/**
 * scm-guard merge-invariant candidates against a real git repository: the
 * merged tree comes from `git merge-tree` (no checkout), only the paths the
 * invariant needs are written, the index holds the whole merged tree, and the
 * temporary worktree is gone afterwards.
 */

import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { blockMergeInvariant } from "../../.agents/hooks/core/scm-guard.ts";

const GIT_ENV = {
  ...process.env,
  GIT_AUTHOR_NAME: "oma test",
  GIT_AUTHOR_EMAIL: "oma-test@example.invalid",
  GIT_COMMITTER_NAME: "oma test",
  GIT_COMMITTER_EMAIL: "oma-test@example.invalid",
};

function git(cwd: string, ...args: string[]): string {
  return execFileSync(
    "git",
    ["-c", "core.autocrlf=false", "-c", "commit.gpgsign=false", ...args],
    { cwd, env: GIT_ENV, encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] },
  ).trim();
}

function write(root: string, path: string, content: string): void {
  mkdirSync(join(root, path, ".."), { recursive: true });
  writeFileSync(join(root, path), content);
}

// The check proves the candidate contract from inside the candidate: only
// scripts/ is on disk, the index and OMA_SCM_CANDIDATE_TREE hold the merged
// tree (base file + head file), and HEAD is the base commit.
const CHECK = [
  "#!/usr/bin/env bash",
  "set -eu",
  'test -f scripts/check.sh || { echo "no script" >&2; exit 11; }',
  'test ! -e src/base.txt || { echo "full checkout" >&2; exit 12; }',
  'test "$(git show :src/head.txt)" = head || { echo "index lacks head" >&2; exit 13; }',
  'test "$(git show "$OMA_SCM_CANDIDATE_TREE:src/base.txt")" = base || exit 14',
  'test "$(git rev-parse HEAD)" = "$OMA_SCM_MERGE_BASE" || exit 15',
  'test "$OMA_SCM_CANDIDATE_PATHS" = scripts || { echo "paths=$OMA_SCM_CANDIDATE_PATHS" >&2; exit 16; }',
  'echo "checked $1"',
  "",
].join("\n");

describe("scm-guard merge invariant candidate (real git)", () => {
  let repo: string;

  beforeEach(() => {
    repo = mkdtempSync(join(tmpdir(), "oma-scm-candidate-test-"));
    git(repo, "init", "-q", "-b", "main");
    write(repo, "scripts/check.sh", CHECK);
    write(repo, "src/base.txt", "base");
    git(repo, "add", "-A");
    git(repo, "commit", "-q", "-m", "base");
    git(repo, "checkout", "-q", "-b", "feature");
    write(repo, "src/head.txt", "head");
    git(repo, "add", "-A");
    git(repo, "commit", "-q", "-m", "head");
    git(repo, "checkout", "-q", "main");
  });

  afterEach(() => {
    rmSync(repo, { recursive: true, force: true });
  });

  const scm = (extra: Record<string, unknown> = {}) => ({
    scm: {
      merge_invariants: [
        {
          name: "merge-result",
          command: "bash scripts/check.sh {{branch}}",
          base_branches: ["main"],
          ...extra,
        },
      ],
    },
  });

  function worktrees(): string[] {
    return git(repo, "worktree", "list", "--porcelain")
      .split("\n")
      .filter((line) => line.startsWith("worktree "));
  }

  it("runs the invariant in a checkout-free candidate and removes it", async () => {
    const result = await blockMergeInvariant("git merge feature", repo, scm());
    expect(result).toEqual({
      type: "context",
      additionalContext:
        '[oma scm-guard] SCM merge invariant "merge-result" passed: bash scripts/check.sh feature (exit 0)',
    });
    expect(worktrees()).toHaveLength(1);
  });

  it("writes only declared candidate_paths", async () => {
    const result = await blockMergeInvariant(
      "git merge feature",
      repo,
      scm({
        command:
          'test -f src/base.txt && test ! -e scripts/check.sh && test "$OMA_SCM_CANDIDATE_PATHS" = src',
        candidate_paths: ["src"],
      }),
    );
    expect(result?.type).toBe("context");
    expect(worktrees()).toHaveLength(1);
  });

  it("blocks a conflicting merge without running the invariant", async () => {
    git(repo, "checkout", "-q", "feature");
    write(repo, "src/base.txt", "feature side");
    git(repo, "commit", "-q", "-am", "feature edit");
    git(repo, "checkout", "-q", "main");
    write(repo, "src/base.txt", "main side");
    git(repo, "commit", "-q", "-am", "main edit");

    const result = await blockMergeInvariant("git merge feature", repo, scm());
    expect(result?.type).toBe("block");
    expect((result as { reason: string }).reason).toContain("conflicts");
    expect(worktrees()).toHaveLength(1);
  });

  it("blocks with the command, exit detail, and cleans up when the check fails", async () => {
    const result = await blockMergeInvariant(
      "git merge feature",
      repo,
      scm({ command: "echo broken >&2; exit 3" }),
    );
    expect(result?.type).toBe("block");
    expect((result as { reason: string }).reason).toContain("broken");
    expect(worktrees()).toHaveLength(1);
  });
});
