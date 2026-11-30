import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { expect, it } from "vitest";
import { excludeGitIgnoredPaths } from "./exclude-git-ignored-paths.mjs";

it("excludes ignored extras while retaining tracked and unignored paths", () => {
  const root = mkdtempSync(join(tmpdir(), "oma-emit-drift-ignore-"));
  try {
    execFileSync("git", ["init", "--quiet"], { cwd: root });
    mkdirSync(join(root, "skills"));
    writeFileSync(join(root, ".gitignore"), ".DS_Store\n");
    writeFileSync(join(root, "skills", ".gitignore"), "*.local\n!keep.local\n");

    const paths = [
      join("skills", ".DS_Store"),
      join("skills", "scratch file.local"),
      join("skills", "keep.local"),
      join("skills", "tracked.local"),
    ];
    for (const path of paths) writeFileSync(join(root, path), "");
    execFileSync("git", ["add", "-f", "--", "skills/tracked.local"], {
      cwd: root,
    });

    const visiblePaths = [
      join("skills", "keep.local"),
      join("skills", "tracked.local"),
    ];
    expect(excludeGitIgnoredPaths(root, paths)).toEqual(visiblePaths);
    expect(excludeGitIgnoredPaths(root, visiblePaths)).toEqual(visiblePaths);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});
