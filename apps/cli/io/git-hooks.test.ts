import { execFileSync, spawnSync } from "node:child_process";
import {
  chmodSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  statSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import {
  CO_AUTHORS_ALLOW_FILE,
  COMMIT_MSG_USER_HOOKS_DIR,
  ensureCoAuthorGuardHook,
  OMA_HOOKS_DIR,
} from "./git-hooks.js";

const created: string[] = [];

function makeRepo(): string {
  const dir = mkdtempSync(join(tmpdir(), "oma-git-hooks-"));
  created.push(dir);
  execFileSync("git", ["init", "--quiet", "-b", "main"], {
    cwd: dir,
    stdio: ["ignore", "ignore", "ignore"],
  });
  execFileSync("git", ["config", "user.email", "dev@example.com"], {
    cwd: dir,
  });
  execFileSync("git", ["config", "user.name", "Dev"], { cwd: dir });
  return dir;
}

function writeConfig(
  repo: string,
  co_author: Record<string, unknown> | null,
): void {
  mkdirSync(join(repo, ".agents"), { recursive: true });
  const block =
    co_author === null
      ? ""
      : `  co_author:\n${Object.entries(co_author)
          .map(([k, v]) => `    ${k}: ${typeof v === "string" ? `"${v}"` : v}`)
          .join("\n")}\n`;
  writeFileSync(
    join(repo, ".agents", "oma-config.yaml"),
    `language: en\nscm:\n  conventional_commits: true\n${block}`,
  );
}

/** The pass of a project's first `oma install`; every other pass has no option. */
const firstInstall = (repo: string) =>
  ensureCoAuthorGuardHook(repo, { firstInstall: true });

/** `core.hooksPath` as git reads it; undefined while it is unset. */
function hooksPath(repo: string): string | undefined {
  const res = spawnSync("git", ["config", "core.hooksPath"], {
    cwd: repo,
    encoding: "utf-8",
  });
  return res.status === 0 ? res.stdout.trimEnd() : undefined;
}

/** Commit `file` with `message`; returns git's exit status and stderr. */
function tryCommit(
  repo: string,
  file: string,
  message: string,
): { status: number | null; stderr: string } {
  writeFileSync(join(repo, file), `${file}\n`);
  execFileSync("git", ["add", "--", file], { cwd: repo });
  const res = spawnSync("git", ["commit", "-m", message], {
    cwd: repo,
    encoding: "utf-8",
  });
  return { status: res.status, stderr: res.stderr ?? "" };
}

afterEach(() => {
  vi.restoreAllMocks();
  for (const dir of created.splice(0)) {
    rmSync(dir, { recursive: true, force: true });
  }
});

describe("ensureCoAuthorGuardHook", () => {
  it("skips a directory that is not a git repository", () => {
    const dir = mkdtempSync(join(tmpdir(), "oma-git-hooks-plain-"));
    created.push(dir);
    writeConfig(dir, { enabled: true, email: "bot@example.com" });

    const result = ensureCoAuthorGuardHook(dir);

    expect(result.status).toBe("skipped");
    expect(result.reason).toBe("not a git repository");
    expect(existsSync(join(dir, OMA_HOOKS_DIR, "commit-msg"))).toBe(false);
  });

  it("skips when scm.co_author is disabled", () => {
    const repo = makeRepo();
    writeConfig(repo, { enabled: false, email: "bot@example.com" });

    const result = ensureCoAuthorGuardHook(repo);

    expect(result.status).toBe("skipped");
    expect(result.reason).toBe("scm.co_author disabled");
  });

  it("skips when enforce_hook is false", () => {
    const repo = makeRepo();
    writeConfig(repo, {
      enabled: true,
      email: "bot@example.com",
      enforce_hook: false,
    });

    const result = ensureCoAuthorGuardHook(repo);

    expect(result.status).toBe("skipped");
    expect(result.reason).toBe("scm.co_author.enforce_hook is false");
  });

  // Execute bits: a hook without them is present but inert. Windows has no
  // POSIX mode bits (git for Windows runs hooks regardless).
  it("makes the written commit-msg hook executable", {
    skip: process.platform === "win32",
  }, () => {
    const repo = makeRepo();
    writeConfig(repo, { enabled: true, email: "bot@example.com" });

    ensureCoAuthorGuardHook(repo);

    const hook = join(repo, OMA_HOOKS_DIR, "commit-msg");
    expect(statSync(hook).mode & 0o111).not.toBe(0);
  });

  it("writes a hook, seeds the allowlist, and claims core.hooksPath", () => {
    const repo = makeRepo();
    writeConfig(repo, { enabled: true, email: "bot@example.com" });

    const result = firstInstall(repo);

    expect(result.status).toBe("written");
    expect(result.warning).toBeUndefined();

    const hook = join(repo, OMA_HOOKS_DIR, "commit-msg");
    expect(existsSync(hook)).toBe(true);

    const allow = readFileSync(
      join(repo, OMA_HOOKS_DIR, CO_AUTHORS_ALLOW_FILE),
      "utf-8",
    );
    expect(allow).toContain("Dev <dev@example.com>");
    expect(hooksPath(repo)).toBe(OMA_HOOKS_DIR);
  });

  it("is idempotent and does not overwrite an edited allowlist", () => {
    const repo = makeRepo();
    writeConfig(repo, { enabled: true, email: "bot@example.com" });
    firstInstall(repo);

    const allowPath = join(repo, OMA_HOOKS_DIR, CO_AUTHORS_ALLOW_FILE);
    writeFileSync(allowPath, "Someone <someone@example.com>\n");

    const result = ensureCoAuthorGuardHook(repo);

    expect(result.status).toBe("unchanged");
    expect(result.warning).toBeUndefined();
    expect(result.written).toEqual([]);
    expect(readFileSync(allowPath, "utf-8")).toBe(
      "Someone <someone@example.com>\n",
    );
  });

  it("accepts an absolute core.hooksPath pointing at the oma hooks directory", () => {
    const repo = makeRepo();
    writeConfig(repo, { enabled: true, email: "bot@example.com" });
    execFileSync(
      "git",
      ["config", "core.hooksPath", join(repo, OMA_HOOKS_DIR)],
      {
        cwd: repo,
      },
    );

    const result = ensureCoAuthorGuardHook(repo);

    expect(result.warning).toBeUndefined();
  });

  it("warns instead of hijacking a core.hooksPath owned by another tool", () => {
    const repo = makeRepo();
    writeConfig(repo, { enabled: true, email: "bot@example.com" });
    execFileSync("git", ["config", "core.hooksPath", ".husky"], { cwd: repo });

    const result = firstInstall(repo);

    expect(result.status).toBe("written");
    expect(result.warning).toContain(".husky");
    // The foreign setting is left exactly as the other tool wrote it.
    expect(hooksPath(repo)).toBe(".husky");
  });

  // Set to nothing is a value too: git runs no hook files then.
  it("keeps an empty core.hooksPath", () => {
    const repo = makeRepo();
    writeConfig(repo, { enabled: true, email: "bot@example.com" });
    execFileSync("git", ["config", "core.hooksPath", ""], { cwd: repo });

    const result = firstInstall(repo);

    expect(result.warning).toContain("the guard is not active");
    expect(hooksPath(repo)).toBe("");
  });

  it("points a husky user at the authored hook, not the generated shim", () => {
    const repo = makeRepo();
    writeConfig(repo, { enabled: true, email: "bot@example.com" });
    // husky sets core.hooksPath to its shim directory; `.husky/_/commit-msg` is
    // regenerated on every husky install, so edits there do not survive.
    execFileSync("git", ["config", "core.hooksPath", ".husky/_"], {
      cwd: repo,
    });

    const result = ensureCoAuthorGuardHook(repo);

    expect(result.warning).toContain(".husky/commit-msg");
    expect(result.warning).not.toContain(".husky/_/commit-msg");
  });

  it("warns instead of disabling a pre-existing .git/hooks/commit-msg", () => {
    const repo = makeRepo();
    writeConfig(repo, { enabled: true, email: "bot@example.com" });
    const legacy = join(repo, ".git", "hooks", "commit-msg");
    writeFileSync(legacy, "#!/bin/sh\nexit 0\n");

    const result = firstInstall(repo);

    expect(result.warning).toContain("already exists");
    expect(hooksPath(repo)).toBeUndefined();
  });

  // core.hooksPath replaces .git/hooks wholesale, so claiming it silently
  // disables every hook installed there — pre-commit framework's pre-commit,
  // git-lfs's pre-push/post-checkout — not just a commit-msg hook.
  it("leaves core.hooksPath unset when .git/hooks has other active hooks", () => {
    const repo = makeRepo();
    writeConfig(repo, { enabled: true, email: "bot@example.com" });
    const marker = join(repo, "PRE_COMMIT_RAN");
    const preCommit = join(repo, ".git", "hooks", "pre-commit");
    writeFileSync(preCommit, `#!/bin/sh\ntouch "${marker}"\n`);
    chmodSync(preCommit, 0o755);

    const result = firstInstall(repo);

    expect(result.status).toBe("written");
    expect(result.warning).toContain("pre-commit");
    expect(result.warning).toContain("|| exit 1");
    expect(hooksPath(repo)).toBeUndefined();

    expect(tryCommit(repo, "m.txt", "chore: still hooked").status).toBe(0);
    expect(existsSync(marker)).toBe(true);
  });

  // A hand-installed hook is often a symlink into the repo (`ln -s
  // ../../scripts/pre-push .git/hooks/pre-push`); git follows it, so it is
  // just as active as a regular file and must not be shadowed either.
  // File symlinks need elevated privileges on Windows.
  it("treats a symlinked .git/hooks entry as an active hook", {
    skip: process.platform === "win32",
  }, () => {
    const repo = makeRepo();
    writeConfig(repo, { enabled: true, email: "bot@example.com" });
    const marker = join(repo, "LINKED_PRE_COMMIT_RAN");
    const script = join(repo, "pre-commit.sh");
    writeFileSync(script, `#!/bin/sh\ntouch "${marker}"\n`);
    chmodSync(script, 0o755);
    symlinkSync(script, join(repo, ".git", "hooks", "pre-commit"));

    const result = firstInstall(repo);

    expect(result.warning).toContain("pre-commit");
    expect(hooksPath(repo)).toBeUndefined();

    expect(tryCommit(repo, "m.txt", "chore: still hooked").status).toBe(0);
    expect(existsSync(marker)).toBe(true);
  });

  it("sees the hooks of the clone from a linked worktree", () => {
    const repo = makeRepo();
    tryCommit(repo, "m.txt", "chore: first");
    const tree = join(repo, "tree");
    execFileSync("git", ["worktree", "add", "--quiet", tree], {
      cwd: repo,
      stdio: "ignore",
    });
    writeConfig(tree, { enabled: true, email: "bot@example.com" });
    writeFileSync(join(repo, ".git", "hooks", "pre-commit"), "#!/bin/sh\n");

    expect(firstInstall(tree).warning).toContain("(pre-commit)");
    expect(hooksPath(tree)).toBeUndefined();
  });

  // Regression: `oma update` set core.hooksPath in a clone whose hooks hk runs.
  // The manager had installed nothing in .git/hooks yet, and git would have
  // ignored what it installs there later.
  it.each([
    "hk.pkl",
    ".config/hk.pkl",
    ".husky/pre-commit",
    "lefthook.yml",
    ".lefthook-local.toml",
    ".config/lefthook.yaml",
    ".pre-commit-config.yaml",
  ])("leaves core.hooksPath unset for the hook manager of %s", (config) => {
    const repo = makeRepo();
    writeConfig(repo, { enabled: true, email: "bot@example.com" });
    mkdirSync(dirname(join(repo, config)), { recursive: true });
    writeFileSync(join(repo, config), "");

    const result = firstInstall(repo);

    expect(result.warning).toContain("manages the hooks of this repository");
    expect(result.warning).toContain(`sh ${OMA_HOOKS_DIR}/commit-msg`);
    expect(hooksPath(repo)).toBeUndefined();
  });

  it("finds the hook manager above a project in a subfolder", () => {
    const repo = makeRepo();
    const project = join(repo, "apps", "web");
    writeConfig(project, { enabled: true, email: "bot@example.com" });
    writeFileSync(join(repo, "hk.pkl"), "");

    expect(firstInstall(project).warning).toContain("hk.pkl manages");
    expect(hooksPath(repo)).toBeUndefined();
  });

  it.each(["hk.pkl", ".husky/commit-msg"])(
    "says nothing when %s already runs the guard",
    (config) => {
      const repo = makeRepo();
      writeConfig(repo, { enabled: true, email: "bot@example.com" });
      mkdirSync(dirname(join(repo, config)), { recursive: true });
      writeFileSync(
        join(repo, config),
        `sh ${OMA_HOOKS_DIR}/commit-msg "$1" || exit 1\n`,
      );

      expect(firstInstall(repo).warning).toBeUndefined();
      expect(hooksPath(repo)).toBeUndefined();
    },
  );

  it("leaves core.hooksPath unset after the first install", () => {
    const repo = makeRepo();
    writeConfig(repo, { enabled: true, email: "bot@example.com" });
    firstInstall(repo);
    execFileSync("git", ["config", "--unset", "core.hooksPath"], { cwd: repo });

    const result = ensureCoAuthorGuardHook(repo);

    expect(result.warning).toContain(
      `git config core.hooksPath ${OMA_HOOKS_DIR}`,
    );
    expect(hooksPath(repo)).toBeUndefined();
  });

  // Earlier releases set it in clones whose hooks were installed later.
  it("names the hooks that core.hooksPath turns off, and changes nothing", () => {
    const repo = makeRepo();
    writeConfig(repo, { enabled: true, email: "bot@example.com" });
    firstInstall(repo);
    writeFileSync(join(repo, ".git", "hooks", "pre-commit"), "#!/bin/sh\n");

    const result = ensureCoAuthorGuardHook(repo);

    expect(result.warning).toContain("(pre-commit)");
    expect(result.warning).toContain("git config --unset core.hooksPath");
    expect(hooksPath(repo)).toBe(OMA_HOOKS_DIR);
  });
});

describe("the installed hook, enforced by git", () => {
  it("rejects a Co-authored-by address that is not allowed", () => {
    const repo = makeRepo();
    writeConfig(repo, { enabled: true, email: "bot@example.com" });
    firstInstall(repo);

    const { status, stderr } = tryCommit(
      repo,
      "a.txt",
      "feat: thing\n\nCo-authored-by: Bot <typo@example.com>",
    );

    expect(status).not.toBe(0);
    expect(stderr).toContain("typo@example.com");
    expect(stderr).toContain("not on the allowlist");
  });

  it("accepts the address configured in oma-config.yaml", () => {
    const repo = makeRepo();
    writeConfig(repo, { enabled: true, email: "bot@example.com" });
    firstInstall(repo);

    const { status } = tryCommit(
      repo,
      "b.txt",
      "feat: thing\n\nCo-Authored-By: Bot <BOT@example.com>",
    );

    expect(status).toBe(0);
  });

  it("accepts an address listed in the allowlist", () => {
    const repo = makeRepo();
    writeConfig(repo, { enabled: true, email: "bot@example.com" });
    firstInstall(repo);
    writeFileSync(
      join(repo, OMA_HOOKS_DIR, CO_AUTHORS_ALLOW_FILE),
      "Real Person <real@example.com>\n",
    );

    const { status } = tryCommit(
      repo,
      "c.txt",
      "feat: thing\n\nCo-authored-by: Real Person <real@example.com>",
    );

    expect(status).toBe(0);
  });

  it("rejects only the bad address when several trailers are present", () => {
    const repo = makeRepo();
    writeConfig(repo, { enabled: true, email: "bot@example.com" });
    firstInstall(repo);

    const { status, stderr } = tryCommit(
      repo,
      "d.txt",
      [
        "feat: thing",
        "",
        "Co-authored-by: Bot <bot@example.com>",
        "Co-authored-by: Nobody <nobody@example.com>",
      ].join("\n"),
    );

    expect(status).not.toBe(0);
    expect(stderr).toContain("nobody@example.com");
    expect(stderr).not.toContain("rejected: bot@example.com");
  });

  // The escape hatch oma prints when another tool owns core.hooksPath. Runners
  // like husky execute their hook file without `set -e`, so a bare call to the
  // guard prints the rejection and then has its exit code discarded by the next
  // command — the guard looks installed while permitting every bad address.
  // `|| exit 1` is what makes the suggested wiring actually work.
  it("propagates a rejection through the wiring oma tells users to add", () => {
    const repo = makeRepo();
    writeConfig(repo, { enabled: true, email: "bot@example.com" });
    const legacy = join(repo, ".git", "hooks", "commit-msg");
    writeFileSync(
      legacy,
      // `exit 0` stands in for the next hook in the chain succeeding.
      `#!/bin/sh\nsh ${OMA_HOOKS_DIR}/commit-msg "$1" || exit 1\nexit 0\n`,
    );
    chmodSync(legacy, 0o755);

    const result = ensureCoAuthorGuardHook(repo);
    expect(result.warning).toContain("|| exit 1");

    const { status, stderr } = tryCommit(
      repo,
      "f.txt",
      "feat: thing\n\nCo-authored-by: Bot <typo@example.com>",
    );

    expect(status).not.toBe(0);
    expect(stderr).toContain("typo@example.com");
  });

  it("would swallow the rejection without `|| exit 1` — why the snippet has it", () => {
    const repo = makeRepo();
    writeConfig(repo, { enabled: true, email: "bot@example.com" });
    const legacy = join(repo, ".git", "hooks", "commit-msg");
    writeFileSync(
      legacy,
      `#!/bin/sh\nsh ${OMA_HOOKS_DIR}/commit-msg "$1"\nexit 0\n`,
    );
    chmodSync(legacy, 0o755);
    ensureCoAuthorGuardHook(repo);

    const { status } = tryCommit(
      repo,
      "g.txt",
      "feat: thing\n\nCo-authored-by: Bot <typo@example.com>",
    );

    // Documents the trap rather than endorsing it: the bad address commits.
    expect(status).toBe(0);
  });

  it("leaves a commit without any trailer alone", () => {
    const repo = makeRepo();
    writeConfig(repo, { enabled: true, email: "bot@example.com" });
    firstInstall(repo);

    const { status } = tryCommit(repo, "e.txt", "chore: no trailer");

    expect(status).toBe(0);
  });
});

// The managed hook is rewritten verbatim whenever its content drifts, so a
// commitlint call pasted into it vanishes on the next `oma update`. User checks
// live in commit-msg.d/ instead, which oma never writes.
describe("user hooks in commit-msg.d", () => {
  function writeUserHook(repo: string, name: string, body: string): string {
    const dir = join(repo, OMA_HOOKS_DIR, COMMIT_MSG_USER_HOOKS_DIR);
    mkdirSync(dir, { recursive: true });
    const file = join(dir, name);
    writeFileSync(file, body);
    chmodSync(file, 0o755);
    return file;
  }

  it("rejects the commit when a user hook fails, with its output", () => {
    const repo = makeRepo();
    writeConfig(repo, { enabled: true, email: "bot@example.com" });
    firstInstall(repo);
    writeUserHook(
      repo,
      "10-subject",
      `#!/bin/sh\ngrep -q '^feat' "$1" || { echo "subject must start with feat" >&2; exit 1; }\n`,
    );

    const rejected = tryCommit(repo, "h.txt", "chore: wrong type");
    expect(rejected.status).not.toBe(0);
    expect(rejected.stderr).toContain("subject must start with feat");

    const accepted = tryCommit(repo, "i.txt", "feat: right type");
    expect(accepted.status).toBe(0);
  });

  it("survives a regenerated managed hook and ignores non-executable files", () => {
    const repo = makeRepo();
    writeConfig(repo, { enabled: true, email: "bot@example.com" });
    firstInstall(repo);
    writeUserHook(repo, "10-deny", "#!/bin/sh\nexit 1\n");
    const inert = join(
      repo,
      OMA_HOOKS_DIR,
      COMMIT_MSG_USER_HOOKS_DIR,
      "README.md",
    );
    writeFileSync(inert, "not a hook\n");

    // Simulate drift + update: the managed file is rewritten, the user dir is not.
    writeFileSync(
      join(repo, OMA_HOOKS_DIR, "commit-msg"),
      "#!/bin/sh\nexit 0\n",
    );
    expect(ensureCoAuthorGuardHook(repo).status).toBe("written");

    expect(
      tryCommit(repo, "j.txt", "chore: blocked by user hook").status,
    ).not.toBe(0);

    rmSync(join(repo, OMA_HOOKS_DIR, COMMIT_MSG_USER_HOOKS_DIR, "10-deny"));
    // Only the non-executable README remains; it must not be run as a hook.
    expect(tryCommit(repo, "k.txt", "chore: passes again").status).toBe(0);
  });

  it("still runs the co-author guard after the user hooks pass", () => {
    const repo = makeRepo();
    writeConfig(repo, { enabled: true, email: "bot@example.com" });
    firstInstall(repo);
    writeUserHook(repo, "10-ok", "#!/bin/sh\nexit 0\n");

    const { status, stderr } = tryCommit(
      repo,
      "l.txt",
      "feat: thing\n\nCo-authored-by: Bot <typo@example.com>",
    );

    expect(status).not.toBe(0);
    expect(stderr).toContain("not on the allowlist");
  });
});
