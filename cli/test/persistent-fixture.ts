import { execFileSync } from "node:child_process";
import { mkdtempSync } from "node:fs";
import { join } from "node:path";

/**
 * Create a fixture root that global projections accept as an install source.
 *
 * `canProjectSource()` refuses OS temp roots and linked Git worktrees, so the
 * fixture lives under the checkout. The checkout itself may be a linked
 * worktree (`git worktree add`, an Orca workspace), and a bare directory inside
 * it would inherit that answer. Making the fixture its own repository gives the
 * same result in a main checkout, a linked worktree, and CI.
 */
export function createPersistentFixture(
  prefix: string,
  parent: string = process.cwd(),
): string {
  const root = mkdtempSync(join(parent, prefix));
  // Hooks export GIT_DIR and friends; they would point `git init` at the
  // surrounding repository instead of the fixture.
  const env = { ...process.env };
  delete env.GIT_DIR;
  delete env.GIT_COMMON_DIR;
  delete env.GIT_WORK_TREE;
  delete env.GIT_INDEX_FILE;
  execFileSync("git", ["init", "--quiet", root], { env, stdio: "ignore" });
  return root;
}
