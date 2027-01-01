/**
 * scm-guard merge-invariant candidates against a real git repository: the
 * merged tree comes from `git merge-tree` (no checkout), only the paths the
 * invariant needs are written, the index holds the whole merged tree, and the
 * temporary worktree is gone afterwards. `gh` is the only stub: its
 * `pr view` answer comes from `ghView`, every git call is real.
 */

import { execFileSync } from "node:child_process";
import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const gh = vi.hoisted(() => ({
  view: undefined as Record<string, unknown> | undefined,
  calls: [] as string[][],
}));

vi.mock("node:child_process", async (importOriginal) => {
  const actual = await importOriginal<typeof import("node:child_process")>();
  return {
    ...actual,
    execFileSync: ((file: string, args: string[], options: unknown) => {
      if (file !== "gh")
        return (actual.execFileSync as (...a: unknown[]) => unknown)(
          file,
          args,
          options,
        );
      gh.calls.push(args);
      if (!gh.view) throw new Error("gh unavailable");
      return JSON.stringify(gh.view);
    }) as typeof actual.execFileSync,
  };
});

const { blockMergeInvariant, INVARIANT_LOG_RELPATH } = await import(
  "../../../.agents/hooks/core/merge-invariants.ts"
);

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
    gh.view = undefined;
    gh.calls = [];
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

  describe("gh pr merge", () => {
    /** A PR view as gh reports it: main's tip and feature's tip. */
    function prView(headRefOid = git(repo, "rev-parse", "feature")) {
      return {
        baseRefName: "main",
        headRefName: "feature",
        baseRefOid: git(repo, "rev-parse", "main"),
        headRefOid,
        number: 42,
        url: "https://github.com/acme/project/pull/42",
      };
    }

    function omaRefs(): string {
      return git(repo, "for-each-ref", "refs/oma");
    }

    function logged(): Array<Record<string, unknown>> {
      const path = join(repo, INVARIANT_LOG_RELPATH);
      if (!existsSync(path)) return [];
      return readFileSync(path, "utf8")
        .trim()
        .split("\n")
        .map((line) => JSON.parse(line) as Record<string, unknown>);
    }

    it("pins gh's OIDs from local objects without fetching", async () => {
      // No origin remote: a fetch would fail and block.
      gh.view = prView();
      const result = await blockMergeInvariant(
        "gh pr merge 42 --squash",
        repo,
        scm({
          command:
            'test "$OMA_SCM_MERGE_HEAD" = "$(git rev-parse feature)" && bash scripts/check.sh <PR number or branch>',
          candidate_paths: ["scripts"],
        }),
      );
      expect(result).toMatchObject({ type: "context" });
      expect(omaRefs()).toBe("");
      expect(worktrees()).toHaveLength(1);
      const [entry] = logged();
      expect(entry).toMatchObject({
        outcome: "passed",
        invariant: "merge-result",
      });
      expect(Object.keys(entry?.steps as object)).toEqual([
        "pr lookup",
        "pin (local objects)",
        "merge-tree",
        "candidate",
        "invariant",
        "cleanup",
      ]);
    });

    it("fetches into pinned refs when gh's head is not local, then drops them", async () => {
      const origin = mkdtempSync(join(tmpdir(), "oma-scm-origin-test-"));
      try {
        git(origin, "init", "-q", "--bare");
        git(repo, "remote", "add", "origin", origin);
        git(repo, "push", "-q", "origin", "main", "feature");
        // A PR head only origin has.
        const other = mkdtempSync(join(tmpdir(), "oma-scm-clone-test-"));
        git(other, "clone", "-q", origin, ".");
        git(other, "checkout", "-q", "feature");
        write(other, "src/remote.txt", "remote");
        git(other, "add", "-A");
        git(other, "commit", "-q", "-m", "remote head");
        git(other, "push", "-q", "origin", "HEAD:refs/pull/42/head");
        const remoteHead = git(other, "rev-parse", "HEAD");
        rmSync(other, { recursive: true, force: true });

        gh.view = prView(remoteHead);
        const result = await blockMergeInvariant(
          "gh pr merge 42",
          repo,
          scm({
            command:
              'test "$(git show "$OMA_SCM_CANDIDATE_TREE:src/remote.txt")" = remote',
          }),
        );
        expect(result).toMatchObject({ type: "context" });
        expect(omaRefs()).toBe("");
        expect(worktrees()).toHaveLength(1);
        expect(Object.keys(logged()[0]?.steps as object)).toContain("fetch");
      } finally {
        rmSync(origin, { recursive: true, force: true });
      }
    });

    it("still blocks a failing invariant on the local-object candidate", async () => {
      gh.view = prView();
      const result = await blockMergeInvariant(
        "gh pr merge 42",
        repo,
        scm({ command: "echo alembic heads diverged >&2; exit 1" }),
      );
      expect(result?.type).toBe("block");
      expect((result as { reason: string }).reason).toContain(
        "alembic heads diverged",
      );
      expect(worktrees()).toHaveLength(1);
      expect(logged()[0]).toMatchObject({ outcome: "failed", exit: 1 });
    });

    /** Command lines of live processes that contain `marker`. */
    function processesWith(marker: string): string[] {
      const lines =
        process.platform === "win32"
          ? execFileSync(
              "powershell.exe",
              [
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                "Get-CimInstance Win32_Process | ForEach-Object { $_.CommandLine }",
              ],
              { encoding: "utf8", windowsHide: true },
            )
          : execFileSync("ps", ["-eo", "args"], { encoding: "utf8" });
      return lines
        .split(/\r?\n/)
        .filter(
          (line) => line.includes(marker) && !line.includes("Win32_Process"),
        );
    }

    it("blocks when the invariant outruns the budget, stops its process tree, and cleans up", async () => {
      gh.view = prView();
      // A native grandchild of the shell (as Dahaejo's Python checker is),
      // idle so a leak costs no CPU.
      const marker = `oma-orphan-${process.pid}-${Date.now()}`;
      const result = await blockMergeInvariant(
        "gh pr merge 42",
        repo,
        scm({
          command: `node -e "setInterval(() => {}, 1000)" ${marker}; true`,
        }),
        { budgetMs: 12_000 },
      );
      expect(result?.type).toBe("block");
      const reason = (result as { reason: string }).reason;
      expect(reason).toMatch(/timed out after/);
      expect(reason).toMatch(/step times: pr lookup [\d.]+s/);
      // The cleanup reserve leaves time to remove the candidate.
      expect(reason).not.toContain("cleanup also failed");
      expect(worktrees()).toHaveLength(1);
      expect(processesWith(marker)).toEqual([]);
    }, 40_000);

    it("stops what a script started by a script left running", async () => {
      git(repo, "checkout", "-q", "feature");
      write(repo, "scripts/outer.sh", 'bash scripts/inner.sh "$1"\ntrue\n');
      write(
        repo,
        "scripts/inner.sh",
        'node -e "setInterval(() => {}, 1000)" "$1"\ntrue\n',
      );
      git(repo, "add", "-A");
      git(repo, "commit", "-q", "-m", "nested scripts");
      git(repo, "checkout", "-q", "main");
      gh.view = prView();
      const marker = `oma-orphan-${process.pid}-${Date.now()}`;
      const result = await blockMergeInvariant(
        "gh pr merge 42",
        repo,
        scm({
          command: `bash scripts/outer.sh ${marker}; true`,
          candidate_paths: ["scripts"],
        }),
        { budgetMs: 12_000 },
      );
      const reason = (result as { reason: string }).reason;
      expect(reason).toMatch(/timed out after/);
      expect(reason).not.toContain("cleanup also failed");
      expect(worktrees()).toHaveLength(1);
      expect(processesWith(marker)).toEqual([]);
    }, 40_000);

    it("blocks when the budget runs out before the candidate", async () => {
      gh.view = prView();
      const result = await blockMergeInvariant("gh pr merge 42", repo, scm(), {
        budgetMs: 1,
      });
      expect(result?.type).toBe("block");
      expect((result as { reason: string }).reason).toMatch(/budget|timed out/);
      expect(worktrees()).toHaveLength(1);
      expect(omaRefs()).toBe("");
    });
  });
});
