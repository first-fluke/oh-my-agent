/**
 * scm-guard asks a real git repository what a broad `git add` or
 * `git commit -a` would stage, and refuses only when a likely-secret file is
 * among the new or changed ones.
 */

import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterAll, beforeAll, describe, expect, it } from "vitest";
import { run } from "../../../.agents/hooks/core/scm-guard.ts";

let repo: string;

function write(path: string, content: string): void {
  mkdirSync(dirname(join(repo, path)), { recursive: true });
  writeFileSync(join(repo, path), content);
}

beforeAll(() => {
  repo = mkdtempSync(join(tmpdir(), "oma-scm-staging-"));
  const git = (...args: string[]) =>
    execFileSync(
      "git",
      [
        "-c",
        "user.name=t",
        "-c",
        "user.email=t@example.com",
        "-c",
        "commit.gpgsign=false",
        ...args,
      ],
      { cwd: repo, stdio: "ignore" },
    );
  git("init", "-q");
  write(".gitignore", "*.log\n");
  write("app/.env.production", "A=1");
  write("app/a.ts", "a");
  write("certs/old.pem", "k");
  git("add", "-A");
  git("commit", "-q", "-m", "base");
  // A tracked match changed, a new match appeared, a tracked match went away.
  write("app/.env.production", "A=2");
  write("app/.env.schema", "A=");
  write("app/b.ts", "b");
  write("my app/.env", "A=1");
  rmSync(join(repo, "certs/old.pem"));
});

afterAll(() => {
  rmSync(repo, { recursive: true, force: true });
});

async function reasonFor(command: string): Promise<string | null> {
  const result = await run(
    { kind: "pre_tool", toolName: "Bash", toolInput: { command }, cwd: repo },
    { vendor: "claude", cwd: repo },
  );
  return result?.type === "block" ? result.reason : null;
}

describe("scm-guard — what a command would stage (real git)", () => {
  it.each([
    "git -C app add .env",
    "git -c k=v add .env",
    "git stage .env",
    "(cd app && git add .env)",
    'git -C "my app" add .',
    "git add app",
    "git add -A app",
    "git add -A",
    "git add .",
    "git add -u",
    "cd certs && git add -A",
    "cd app && git add . > /dev/null 2>&1",
    "git commit -am x",
    "git commit -a -m 'x y'",
    // Words in front of git, or quotes around it, still stage the file.
    "sudo git add .env",
    "echo x | xargs git add .env",
    "if true; then git add .env; fi",
    "bash -c 'git add .env'",
    "echo 'git add .env' | sh",
    "cd app && git add -f .env",
    "git add b.ts .env a.ts",
    // Quoting that hides where the text ends.
    "echo it\\'s; git add .env; echo 'x'",
    "echo hi # don't\ngit add .env; echo 'x'",
    "cat > notes.md <<EOF\necho the user's file\nEOF\ngit add .env && echo 'ok'",
    "git commit -m \"$(cat <<'EOF'\nmsg\nEOF\n)\" && git add .env",
  ])("blocks %s", async (command) => {
    expect(await reasonFor(command)).toContain(".env");
  });

  it.each([
    // Deleting a secret, or a folder without one.
    "git add certs",
    "git add -A certs",
    "cd certs && git add .",
    // Named files and excluded matches.
    "cd app && git add b.ts",
    "git add app/.env.schema",
    "git add . ':!app/.env.production' ':!my app/.env'",
    // Not staging, or only text about it.
    "git commit -m x",
    "git commit -m 'fix -a flag'",
    "git commit --amend --no-edit",
    'git commit -m "see git add .env"',
    'grep -n "git add .env" README.md',
    "echo 'never run git add .env' >> NOTES.md",
    'git log --grep "git add .env"',
    "git commit -m \"$(cat <<'EOF'\nrefuse it\n\ngit add .env is blocked.\nEOF\n)\"",
    // Only the shell knows the path.
    "cd $DIR && git add .",
    // Confirmed by the user.
    "OMA_SCM_ALLOW_SECRETS=1 git commit -am x",
    "OMA_SCM_ALLOW_SECRETS=1 git -C app add .",
  ])("allows %s", async (command) => {
    expect(await reasonFor(command)).toBeNull();
  });
});
