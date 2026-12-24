import { execFileSync } from "node:child_process";
import {
  mkdirSync,
  mkdtempSync,
  renameSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { subDays } from "date-fns";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
  getCommits,
  getDefaultBranch,
  getShippingStreak,
  isPartialClone,
} from "./git.js";

const WINDOW = { since: "7 days ago", label: "7d", days: 7 };

describe("retro/git.ts", () => {
  let repo: string;
  const git = (args: string[], date = new Date()) =>
    execFileSync("git", args, {
      cwd: repo,
      stdio: "ignore",
      env: {
        ...process.env,
        GIT_AUTHOR_NAME: "Grace | Hopper",
        GIT_AUTHOR_EMAIL: "g@example.com",
        GIT_COMMITTER_NAME: "Grace",
        GIT_COMMITTER_EMAIL: "g@example.com",
        GIT_AUTHOR_DATE: date.toISOString(),
        GIT_COMMITTER_DATE: date.toISOString(),
      },
    });
  const commit = (message: string, date?: Date) => {
    git(["add", "."]);
    git(
      ["-c", "commit.gpgsign=false", "commit", "--allow-empty", "-m", message],
      date,
    );
  };

  beforeEach(() => {
    repo = mkdtempSync(join(tmpdir(), "oma-retro-git-"));
    git(["init", "--quiet", "-b", "main"]);
  });
  afterEach(() => {
    rmSync(repo, { recursive: true, force: true });
  });

  it("reads commits with their files, binaries and new names", () => {
    mkdirSync(join(repo, "src"));
    writeFileSync(join(repo, "src", "a.ts"), "one\ntwo\nthree\nfour\n");
    writeFileSync(join(repo, "logo.png"), Buffer.from([0, 1, 2, 0]));
    commit("feat: add | pipe");
    mkdirSync(join(repo, "src", "lib"));
    renameSync(join(repo, "src", "a.ts"), join(repo, "src", "lib", "a.ts"));
    commit("refactor: move");

    const [move, add] = getCommits(repo, WINDOW, "main");

    expect(move?.files).toEqual([
      { file: "src/lib/a.ts", binary: false, insertions: 0, deletions: 0 },
    ]);
    expect(add).toMatchObject({
      author: "Grace | Hopper",
      subject: "feat: add | pipe",
      aiAssisted: false,
      files: [
        { file: "logo.png", binary: true, insertions: 0, deletions: 0 },
        { file: "src/a.ts", binary: false, insertions: 4, deletions: 0 },
      ],
    });
  });

  // Git gets missing contents from the clone's origin, commit by commit. This
  // origin is gone, so a command that needs one fails.
  it("reads the files of a partial clone without old contents", () => {
    writeFileSync(join(repo, "old.ts"), "one\ntwo\nthree\nfour\n");
    commit("feat: add");
    renameSync(join(repo, "old.ts"), join(repo, "new.ts"));
    writeFileSync(join(repo, "new.ts"), "one\ntwo\nthree\n");
    commit("refactor: move");
    git(["config", "uploadpack.allowFilter", "true"]);
    const partial = join(repo, "partial");
    git(["clone", "--filter=blob:none", pathToFileURL(repo).href, partial]);
    git(["-C", partial, "remote", "set-url", "origin", join(repo, "gone")]);

    expect(isPartialClone(repo)).toBe(false);
    expect(isPartialClone(partial)).toBe(true);
    expect(
      getCommits(partial, WINDOW, "main", false).map(({ files }) =>
        files.map(({ file }) => file),
      ),
    ).toEqual([["new.ts", "old.ts"], ["old.ts"]]);
  });

  it("marks a commit with AI co-authors once, however many it has", () => {
    commit(
      "feat: x\n\nCo-authored-by: Claude <noreply@anthropic.com>\nCo-authored-by: Copilot <copilot@github.com>",
    );
    commit("feat: y\n\nMentions copilot, but no trailer.");
    expect(
      getCommits(repo, WINDOW, "main").map(({ aiAssisted }) => aiAssisted),
    ).toEqual([false, true]);
  });

  it("counts consecutive days up to today or yesterday", () => {
    const now = new Date();
    expect(getShippingStreak(repo, "main")).toBe(0);
    for (const ago of [4, 2, 1]) commit(`feat: ${ago}`, subDays(now, ago));
    expect(getShippingStreak(repo, "main")).toBe(2);
    commit("feat: today", now);
    expect(getShippingStreak(repo, "main")).toBe(3);
  });

  it("falls back to origin/main without an origin HEAD", () => {
    commit("feat: x");
    expect(getDefaultBranch(repo)).toBe("origin/main");
    git([
      "symbolic-ref",
      "refs/remotes/origin/HEAD",
      "refs/remotes/origin/develop",
    ]);
    expect(getDefaultBranch(repo)).toBe("origin/develop");
  });
});
