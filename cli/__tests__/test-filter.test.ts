import { join } from "node:path";
import { describe, expect, it, vi } from "vitest";
import { makePreToolOutput } from "../../.agents/hooks/core/hook-output.ts";
import { run } from "../../.agents/hooks/core/test-filter.ts";

// The filter script of this repository's own `.agents/hooks/core` is used.
const PROJECT = join(__dirname, "../..");

// The hook skips its Bash-only rewrite on Windows (#618).
const posix = { skip: process.platform === "win32" };

async function rewrite(
  toolInput: Record<string, unknown>,
  toolName = "Bash",
): Promise<Record<string, unknown> | null> {
  vi.stubEnv("OMA_HOOK_BRIDGE_DIR", "");
  try {
    const result = await run(
      { kind: "pre_tool", toolName, toolInput, cwd: PROJECT },
      { vendor: "claude", cwd: PROJECT },
    );
    return result?.type === "mutate" ? result.updatedInput : null;
  } finally {
    vi.unstubAllEnvs();
  }
}

describe("test-filter hook", () => {
  it.each([
    "vitest --run",
    "jest",
    "bun test",
    "bun run test",
    "npm test",
    "npm run test",
    "yarn test",
    "pnpm test",
    "pytest",
    "uv run pytest",
    "python -m unittest",
    "go test ./...",
    "cargo test",
    "flutter test",
    "dart test",
    "swift test",
    "dotnet test",
    "./gradlew test",
    "mvn test",
    "rspec",
    "mix test",
    "phpunit",
  ])("should detect: %s", posix, async (command) => {
    expect((await rewrite({ command }))?.command).toContain(
      ".agents/hooks/core/filter-test-output.sh",
    );
  });

  it.each([
    "npm install vitest",
    "bun add jest",
    "pip install pytest",
    "ls -la",
  ])("should NOT trigger for: %s", async (command) => {
    expect(await rewrite({ command })).toBeNull();
  });

  it("should ignore non-shell tools", async () => {
    expect(await rewrite({ file_path: "/foo/test.ts" }, "Read")).toBeNull();
  });

  // Cursor's terminal tool and Kiro's canonical shell tool.
  it.each(["Shell", "execute_bash"])(
    "should rewrite a test command run via a %s tool",
    posix,
    async (toolName) => {
      expect(
        (await rewrite({ command: "vitest --run" }, toolName))?.command,
      ).toContain("filter-test-output.sh");
    },
  );

  it("should preserve the other tool_input fields", posix, async () => {
    const updated = await rewrite({
      command: "vitest",
      timeout: 60000,
      description: "tests",
    });
    expect(updated).toMatchObject({ timeout: 60000, description: "tests" });
    const output = JSON.parse(makePreToolOutput("claude", updated ?? {}));
    expect(output.hookSpecificOutput.hookEventName).toBe("PreToolUse");
    expect(output.hookSpecificOutput.updatedInput.command).toContain("vitest");
  });
});
