import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
  canProjectSource,
  isLinkedWorktree,
} from "../platform/skills-installer/persistent-source.js";
import { createPersistentFixture } from "./persistent-fixture.js";

function git(cwd: string, ...args: string[]): void {
  const env = { ...process.env };
  delete env.GIT_DIR;
  delete env.GIT_COMMON_DIR;
  delete env.GIT_WORK_TREE;
  delete env.GIT_INDEX_FILE;
  execFileSync(
    "git",
    [
      "-c",
      "user.name=Fixture",
      "-c",
      "user.email=fixture@example.invalid",
    ].concat(args),
    { cwd, env, stdio: "ignore" },
  );
}

describe("createPersistentFixture", () => {
  let scratch: string;
  beforeEach(() => {
    scratch = mkdtempSync(join(process.cwd(), ".oma-persistent-fixture-"));
  });
  afterEach(() => {
    rmSync(scratch, { recursive: true, force: true });
  });

  // Regression: fixtures created as plain directories under the checkout
  // failed the global-projection tests whenever the checkout was a linked
  // worktree, which made the pre-push hook fail there.
  it("is projectable even when the surrounding checkout is a linked worktree", () => {
    const main = join(scratch, "main");
    const linked = join(scratch, "linked");
    mkdirSync(main);
    git(main, "init", "--quiet");
    git(main, "commit", "--quiet", "--allow-empty", "-m", "fixture");
    git(main, "worktree", "add", "--quiet", "--detach", linked, "HEAD");
    const plain = mkdtempSync(join(linked, "plain-"));
    expect(isLinkedWorktree(plain)).toBe(true);

    const fixture = createPersistentFixture("fixture-", linked);

    expect(isLinkedWorktree(fixture)).toBe(false);
    expect(
      canProjectSource(
        fixture,
        join(scratch, "home", ".agents"),
        fixture,
        true,
      ),
    ).toBe(true);
  });

  it("defaults to a root under the current checkout", () => {
    const fixture = createPersistentFixture(".oma-persistent-fixture-default-");
    try {
      expect(isLinkedWorktree(fixture)).toBe(false);
    } finally {
      rmSync(fixture, { recursive: true, force: true });
    }
  });
});
