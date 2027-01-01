/**
 * Executes the command test-filter rewrites, through real bash and the real
 * filter-test-output.sh. The in-process run() tests only inspect the string;
 * these catch rewrites that are syntactically broken shell — a trailing
 * `# comment` swallowing the subshell's closing paren, a heredoc terminator
 * turned into `EOF)` — which turned a passing test command into exit 2.
 */

import { spawnSync } from "node:child_process";
import { copyFileSync, mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterAll, beforeAll, describe, expect, it } from "vitest";

const tf = await import("../../../.agents/hooks/core/test-filter.ts");

const FILTER_SOURCE = join(
  __dirname,
  "../../../.agents/hooks/core/filter-test-output.sh",
);

let projectDir: string;

beforeAll(() => {
  projectDir = mkdtempSync(join(tmpdir(), "oma-test-filter-exec-"));
  const hooksDir = join(projectDir, ".agents", "hooks", "core");
  mkdirSync(hooksDir, { recursive: true });
  copyFileSync(FILTER_SOURCE, join(hooksDir, "filter-test-output.sh"));
});

afterAll(() => {
  rmSync(projectDir, { recursive: true, force: true });
});

async function rewrite(command: string): Promise<string> {
  const result = await tf.run(
    {
      kind: "pre_tool",
      toolName: "Bash",
      toolInput: { command },
      cwd: projectDir,
    },
    { vendor: "claude", cwd: projectDir },
  );
  if (result?.type !== "mutate") {
    throw new Error(`command was not rewritten: ${JSON.stringify(result)}`);
  }
  return result.updatedInput.command as string;
}

function exec(command: string, shell = "bash") {
  return spawnSync(shell, ["-c", command], {
    cwd: projectDir,
    encoding: "utf-8",
    timeout: 10_000,
  });
}

const execBash = (command: string) => exec(command);

const hasZsh = spawnSync("zsh", ["-c", "true"]).status === 0;

// The hook rewrites a command that starts with a test runner, so each case
// defines a shell function with such a name and calls it.
// The rewrite is Bash-only and never applied on win32 (#618).
describe("test-filter rewrite executes under bash", {
  skip: process.platform === "win32",
}, () => {
  it("keeps working when the command ends with a # comment", async () => {
    const result = execBash(
      await rewrite(
        "vitest() { echo vitest-output; }\nvitest # run the vitest suite",
      ),
    );
    expect(result.stderr).not.toContain("syntax error");
    expect(result.status).toBe(0);
    expect(result.stdout).toContain("vitest-output");
  });

  it("keeps working when the command ends with a heredoc", async () => {
    const result = execBash(
      await rewrite(
        "vitest() { command cat; }\nvitest <<'EOF'\nheredoc body\nEOF",
      ),
    );
    expect(result.stderr).not.toContain("syntax error");
    expect(result.stderr).not.toContain("here-document");
    expect(result.status).toBe(0);
    expect(result.stdout).toContain("heredoc body");
  });

  it("propagates the test command's own exit code through the filter", async () => {
    const result = execBash(
      await rewrite('vitest() { echo "1 failed"; }\nvitest; exit 7'),
    );
    expect(result.status).toBe(7);
    expect(result.stdout).toContain("1 failed");
  });

  it("still filters passing lines and keeps failures", async () => {
    const result = execBash(
      await rewrite(
        "vitest() { printf '%s\\n' ' ✓ passes quietly' 'FAIL src/a.test.ts'; }\nvitest",
      ),
    );
    expect(result.status).toBe(0);
    expect(result.stdout).not.toContain("passes quietly");
    expect(result.stdout).toContain("FAIL src/a.test.ts");
  });

  for (const shell of ["bash", "zsh"]) {
    it(`leaves ${shell} in the folder of the command, with its exit code`, {
      skip: shell === "zsh" && !hasZsh,
    }, async () => {
      mkdirSync(join(projectDir, "web dir"), { recursive: true });
      const rewritten = await rewrite(
        "npm() { return 5; }\ncd 'web dir' && npm test",
      );
      const script = `${rewritten}\necho "code=$? in=\${PWD##*/}"`;
      const result = exec(script, shell);
      expect(result.stderr).toBe("");
      expect(result.stdout).toContain("code=5 in=web dir");
    });
  }
});
