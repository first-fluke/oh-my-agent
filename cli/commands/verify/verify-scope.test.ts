import * as child_process from "node:child_process";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const mockFsFunctions = vi.hoisted(() => ({
  existsSync: vi.fn(),
  readFileSync: vi.fn(),
  writeFileSync: vi.fn(),
  unlinkSync: vi.fn(),
  openSync: vi.fn(),
  statSync: vi.fn(),
  mkdirSync: vi.fn(),
  readdirSync: vi.fn(),
}));

vi.mock("node:fs", async () => {
  return {
    default: mockFsFunctions,
    ...mockFsFunctions,
  };
});

vi.mock("node:child_process", () => ({
  execSync: vi.fn(),
  execFileSync: vi.fn(),
}));

vi.mock("@clack/prompts", () => ({
  log: { error: vi.fn(), info: vi.fn() },
  intro: vi.fn(),
  outro: vi.fn(),
  note: vi.fn(),
}));

vi.mock("picocolors", () => ({
  default: {
    green: (s: string) => s,
    red: (s: string) => s,
    yellow: (s: string) => s,
    dim: (s: string) => s,
    bold: (s: string) => s,
    bgCyan: (s: string) => s,
    white: (s: string) => s,
  },
}));

import { checkScopeViolation } from "../verify/report.js";

const mockExecFileSync = child_process.execFileSync as ReturnType<typeof vi.fn>;

/** `git diff` lists these files; nothing else answers, so none are new. */
function diffLists(...files: string[]): void {
  mockExecFileSync.mockImplementation((_git: string, args: string[]) =>
    args[0] === "diff" ? files.join("\0") : "",
  );
}

describe("checkScopeViolation", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    // Default: findLatestPlan finds a plan file in results/
    mockFsFunctions.readdirSync.mockReturnValue(["plan-session1.json"]);
  });

  afterEach(() => {
    vi.restoreAllMocks();
  });

  it("should skip when no plan file exists", () => {
    mockFsFunctions.existsSync.mockReturnValue(false);
    mockFsFunctions.readdirSync.mockReturnValue([]);

    const result = checkScopeViolation("/workspace", "backend");

    expect(result.status).toBe("skip");
    expect(result.message).toBe("No plan file found");
  });

  it("should skip when plan file is invalid JSON", () => {
    mockFsFunctions.existsSync.mockReturnValue(true);
    mockFsFunctions.readdirSync.mockReturnValue(["plan-session1.json"]);
    mockFsFunctions.readFileSync.mockReturnValue("not-json");

    const result = checkScopeViolation("/workspace", "backend");

    expect(result.status).toBe("skip");
    expect(result.message).toBe("Invalid plan file");
  });

  it("should skip when no tasks match the agent type", () => {
    mockFsFunctions.existsSync.mockReturnValue(true);
    mockFsFunctions.readFileSync.mockReturnValue(
      JSON.stringify({
        tasks: [{ agent: "frontend", scope: ["src/components/"] }],
      }),
    );

    const result = checkScopeViolation("/workspace", "backend");

    expect(result.status).toBe("skip");
    expect(result.message).toBe("No tasks for this agent");
  });

  it("should skip when tasks have no scope defined", () => {
    mockFsFunctions.existsSync.mockReturnValue(true);
    mockFsFunctions.readFileSync.mockReturnValue(
      JSON.stringify({
        tasks: [{ agent: "backend", title: "Build API" }],
      }),
    );

    const result = checkScopeViolation("/workspace", "backend");

    expect(result.status).toBe("skip");
    expect(result.message).toBe("No scope defined in plan");
  });

  it("should pass when no files changed", () => {
    mockFsFunctions.existsSync.mockReturnValue(true);
    mockFsFunctions.readFileSync.mockReturnValue(
      JSON.stringify({
        tasks: [{ agent: "backend", scope: ["src/api/"] }],
      }),
    );
    diffLists();

    const result = checkScopeViolation("/workspace", "backend");

    expect(result.status).toBe("pass");
    expect(result.message).toBe("No files changed");
  });

  it("should pass when all changed files are in scope", () => {
    mockFsFunctions.existsSync.mockReturnValue(true);
    mockFsFunctions.readFileSync.mockReturnValue(
      JSON.stringify({
        tasks: [{ agent: "backend", scope: ["src/api/", "migrations/"] }],
      }),
    );
    diffLists("src/api/routes.ts", "migrations/001.sql");

    const result = checkScopeViolation("/workspace", "backend");

    expect(result.status).toBe("pass");
    expect(result.message).toBe("All 2 files in scope");
  });

  it("should fail when files are out of scope", () => {
    mockFsFunctions.existsSync.mockReturnValue(true);
    mockFsFunctions.readFileSync.mockReturnValue(
      JSON.stringify({
        tasks: [{ agent: "backend", scope: ["src/api/"] }],
      }),
    );
    diffLists("src/api/routes.ts", "src/components/Button.tsx");

    const result = checkScopeViolation("/workspace", "backend");

    expect(result.status).toBe("fail");
    expect(result.message).toContain("1 out-of-scope");
    expect(result.message).toContain("src/components/Button.tsx");
  });

  it("should report multiple violations", () => {
    mockFsFunctions.existsSync.mockReturnValue(true);
    mockFsFunctions.readFileSync.mockReturnValue(
      JSON.stringify({
        tasks: [{ agent: "frontend", scope: ["src/components/"] }],
      }),
    );
    diffLists(
      "src/components/Card.tsx",
      "src/api/auth.ts",
      "migrations/002.sql",
    );

    const result = checkScopeViolation("/workspace", "frontend");

    expect(result.status).toBe("fail");
    expect(result.message).toContain("2 out-of-scope");
    expect(result.message).toContain("+1");
  });

  it("should merge scope from multiple tasks for same agent", () => {
    mockFsFunctions.existsSync.mockReturnValue(true);
    mockFsFunctions.readFileSync.mockReturnValue(
      JSON.stringify({
        tasks: [
          { agent: "backend", scope: ["src/api/"] },
          { agent: "backend", scope: ["src/services/"] },
        ],
      }),
    );
    diffLists("src/api/routes.ts", "src/services/auth.ts");

    const result = checkScopeViolation("/workspace", "backend");

    expect(result.status).toBe("pass");
    expect(result.message).toBe("All 2 files in scope");
  });

  it("should handle git diff failure (not a git repo)", () => {
    mockFsFunctions.existsSync.mockReturnValue(true);
    mockFsFunctions.readFileSync.mockReturnValue(
      JSON.stringify({
        tasks: [{ agent: "backend", scope: ["src/api/"] }],
      }),
    );
    mockExecFileSync.mockImplementation(() => {
      throw new Error("not a git repo");
    });

    const result = checkScopeViolation("/workspace", "backend");

    expect(result.status).toBe("pass");
    expect(result.message).toBe("No files changed");
  });

  it("falls back to --cached when the HEAD diff fails", () => {
    mockFsFunctions.existsSync.mockReturnValue(true);
    mockFsFunctions.readFileSync.mockReturnValue(
      JSON.stringify({
        tasks: [{ agent: "backend", scope: ["src/api/"] }],
      }),
    );
    mockExecFileSync
      .mockImplementationOnce(() => {
        throw new Error("ambiguous argument HEAD");
      })
      .mockReturnValueOnce("src/api/routes.ts");

    const result = checkScopeViolation("/workspace", "backend");

    expect(result.status).toBe("pass");
    expect(result.message).toBe("All 1 files in scope");
    expect(mockExecFileSync).toHaveBeenNthCalledWith(
      2,
      "git",
      ["diff", "--name-only", "-z", "--cached"],
      expect.objectContaining({ cwd: "/workspace" }),
    );
  });

  it("should match agent type case-insensitively", () => {
    mockFsFunctions.existsSync.mockReturnValue(true);
    mockFsFunctions.readFileSync.mockReturnValue(
      JSON.stringify({
        tasks: [{ agent: "Backend", scope: ["src/api/"] }],
      }),
    );
    diffLists("src/api/routes.ts");

    const result = checkScopeViolation("/workspace", "backend");

    expect(result.status).toBe("pass");
  });
});
