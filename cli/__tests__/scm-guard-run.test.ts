/**
 * Pure in-process tests for the scm-guard handler's `run()` — no subprocess
 * spawn. scm-guard blocks `git add` of files matching oma-scm's
 * `forbidden_patterns` (minus `allowed_exceptions`), fail-open everywhere else.
 */

import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("node:fs", () => ({
  // No project config on disk → handler uses its embedded default patterns.
  existsSync: vi.fn(() => false),
  readFileSync: vi.fn(() => ""),
  mkdtempSync: vi.fn(() => "/tmp/oma-scm-invariant-test"),
  rmSync: vi.fn(() => undefined),
}));

vi.mock("node:child_process", () => ({
  execFileSync: vi.fn(),
  spawnSync: vi.fn(),
}));

const guard = await import("../../.agents/hooks/core/scm-guard.ts");
const childProcess = await import("node:child_process");

function runWith(command: string, toolName = "Bash") {
  return guard.run(
    {
      kind: "pre_tool",
      toolName,
      toolInput: { command },
      cwd: "/tmp/project",
    },
    { vendor: "claude", cwd: "/tmp/project" },
  );
}

describe("scm-guard run() — blocks secret staging", () => {
  it("blocks `git add .env`", async () => {
    const result = await runWith("git add .env");
    expect(result?.type).toBe("block");
    expect((result as { reason: string }).reason).toContain(".env");
  });

  it("blocks secret files mixed into a multi-path add", async () => {
    const result = await runWith("git add src/app.ts config/secrets.yaml");
    expect(result?.type).toBe("block");
    expect((result as { reason: string }).reason).toContain(
      "config/secrets.yaml",
    );
  });

  it("blocks key material in compound commands", async () => {
    const result = await runWith("cd repo && git add deploy/id_rsa && ls");
    expect(result?.type).toBe("block");
  });

  it("blocks quoted paths", async () => {
    const result = await runWith(`git add "certs/server.pem"`);
    expect(result?.type).toBe("block");
  });

  it("blocks terraform state/vars files", async () => {
    for (const f of ["prod.tfvars", "terraform.tfstate", "a.tfstate.backup"]) {
      const result = await runWith(`git add ${f}`);
      expect(result?.type).toBe("block");
    }
  });

  it("blocks antigravity run_command with CommandLine", async () => {
    const result = await guard.run(
      {
        kind: "pre_tool",
        toolName: "run_command",
        toolInput: { CommandLine: "git add .env" },
        cwd: "/tmp/project",
      },
      { vendor: "antigravity", cwd: "/tmp/project" },
    );
    expect(result?.type).toBe("block");
    expect((result as { reason: string }).reason).toContain(".env");
  });

  it("blocks Windows-style backslash pathspecs (basename matching)", async () => {
    const result = await runWith("git add config\\credentials.json");
    expect(result?.type).toBe("block");
    expect((result as { reason: string }).reason).toContain(
      "config\\credentials.json",
    );
    expect((await runWith("git add deploy\\.netrc"))?.type).toBe("block");
  });

  it("blocks basename-exact patterns under a directory", async () => {
    expect((await runWith("git add dir/.npmrc"))?.type).toBe("block");
    expect((await runWith("git add dir/.netrc"))?.type).toBe("block");
  });

  it("blocks a compound command with one safe and one forbidden add", async () => {
    const result = await runWith("git add README.md && git add .env");
    expect(result?.type).toBe("block");
    expect((result as { reason: string }).reason).toContain(".env");
  });

  it("still blocks when the bypass token appears only in another segment", async () => {
    const result = await runWith(
      "echo OMA_SCM_ALLOW_SECRETS=1 && git add credentials.json",
    );
    expect(result?.type).toBe("block");
  });

  it("still blocks when the token is an argument of another command in the same segment", async () => {
    const result = await runWith(
      "echo OMA_SCM_ALLOW_SECRETS=1 git add credentials.json",
    );
    expect(result?.type).toBe("block");
  });

  it("still blocks when the token appears after the paths", async () => {
    const result = await runWith(
      "git add credentials.json OMA_SCM_ALLOW_SECRETS=1",
    );
    expect(result?.type).toBe("block");
  });

  it("bypasses only the prefixed segment, not other git add segments", async () => {
    const result = await runWith(
      "OMA_SCM_ALLOW_SECRETS=1 git add .env && git add credentials.json",
    );
    expect(result?.type).toBe("block");
    expect((result as { reason: string }).reason).toContain("credentials.json");
    expect((result as { reason: string }).reason).not.toContain(".env");
  });
});

describe("scm-guard run() — allows safe operations (fail-open)", () => {
  it("allows ordinary source files", async () => {
    expect(await runWith("git add src/app.ts README.md")).toBeNull();
  });

  it("allows template/example files (allowed_exceptions)", async () => {
    expect(await runWith("git add .env.example")).toBeNull();
    expect(await runWith("git add config/secrets.yaml.template")).toBeNull();
    expect(await runWith("git add config\\.env.example")).toBeNull();
  });

  it("allows non-add git commands even when they mention secret names", async () => {
    expect(await runWith("git diff .env")).toBeNull();
    expect(await runWith("git checkout -- .env")).toBeNull();
    expect(await runWith("git status")).toBeNull();
  });

  it("allows non-git commands entirely", async () => {
    expect(await runWith("cat .env")).toBeNull();
  });

  it("does not flag secret names outside the git add segment", async () => {
    expect(await runWith("git add src/app.ts && cat .env")).toBeNull();
  });

  it("skips option tokens (broad staging stays an agent-level rule)", async () => {
    expect(await runWith("git add -A")).toBeNull();
    expect(await runWith("git add --all")).toBeNull();
  });

  it("honours the OMA_SCM_ALLOW_SECRETS=1 bypass (documented consent path)", async () => {
    expect(await runWith("OMA_SCM_ALLOW_SECRETS=1 git add .env")).toBeNull();
    expect(
      await runWith("OMA_SCM_ALLOW_SECRETS=1 git add credentials.json"),
    ).toBeNull();
    expect(
      await runWith(
        "cd repo && OMA_SCM_ALLOW_SECRETS=1 git add config\\credentials.json",
      ),
    ).toBeNull();
    expect(
      await runWith(
        "OMA_SCM_ALLOW_SECRETS=1 git add .env && OMA_SCM_ALLOW_SECRETS=1 git add credentials.json",
      ),
    ).toBeNull();
  });

  it("ignores non-shell tools and non-pre_tool events", async () => {
    expect(await runWith("git add .env", "Read")).toBeNull();
    expect(
      await guard.run(
        { kind: "prompt", prompt: "git add .env", cwd: "/tmp/project" },
        { vendor: "claude", cwd: "/tmp/project" },
      ),
    ).toBeNull();
  });
});

describe("scm-guard merge invariants", () => {
  function runWithConfig(command: string, scm: Record<string, unknown>) {
    return guard.run(
      {
        kind: "pre_tool",
        toolName: "Bash",
        toolInput: { command },
        cwd: "/tmp/project",
      },
      { vendor: "claude", cwd: "/tmp/project", config: { scm } },
    );
  }

  beforeEach(() => {
    vi.mocked(childProcess.execFileSync).mockReset();
    vi.mocked(childProcess.spawnSync).mockReset();
  });

  it("matches merge commands and ignores unrelated git operations", () => {
    expect(
      guard
        .extractScmMergeSegments("git merge feature && git status")
        .map((segment) => segment.kind),
    ).toEqual(["git_merge"]);
    expect(guard.extractScmMergeSegments("git merge --abort").length).toBe(0);
    expect(
      guard
        .extractScmMergeSegments("git push origin main")
        .map((segment) => segment.dstBranch),
    ).toEqual(["main"]);
  });

  it("matches env-prefixed, env, and git -C merge forms", () => {
    expect(
      guard.extractScmMergeSegments("GIT_TRACE=1 git push origin main")[0],
    ).toMatchObject({ kind: "git_push", dstBranch: "main" });
    expect(
      guard.extractScmMergeSegments("git -C ../repo push origin main")[0],
    ).toMatchObject({
      kind: "git_push",
      dstBranch: "main",
      cwd: "../repo",
    });
    expect(
      guard.extractScmMergeSegments("GH_TOKEN=test gh pr merge 42")[0],
    ).toMatchObject({ kind: "gh_pr_merge", pr: "42" });
    expect(
      guard.extractScmMergeSegments("env gh pr merge 42")[0],
    ).toMatchObject({ kind: "gh_pr_merge", pr: "42" });
  });

  it("expands PR number and source branch context in invariant commands", () => {
    expect(
      guard.expandInvariantCommand(
        "bash scripts/pre-merge-check.sh <PR number or branch>",
        { OMA_SCM_PR_NUMBER: "42" },
      ),
    ).toBe("bash scripts/pre-merge-check.sh 42");
    expect(
      guard.expandInvariantCommand(
        "bash scripts/pre-merge-check.sh {{source_branch}}",
        { OMA_SCM_PUSH_SRC: "feature/topic" },
      ),
    ).toBe("bash scripts/pre-merge-check.sh feature/topic");
  });

  it("remains a no-op without merge declarations", async () => {
    expect(
      await runWithConfig("git merge feature", {
        forbidden_patterns: ["*.env"],
      }),
    ).toBeNull();
  });

  it("runs a passing invariant against a constructed merge candidate", async () => {
    vi.mocked(childProcess.execFileSync).mockImplementation((_file, args) => {
      const values = args as string[];
      if (values.includes("symbolic-ref") && values.includes("HEAD"))
        return "main";
      if (values.includes("rev-parse")) return "abc123";
      return "";
    });
    vi.mocked(childProcess.spawnSync).mockImplementation(() => ({
      pid: 1,
      output: [],
      status: 0,
      stdout: "",
      stderr: "",
      signal: null,
    }));

    expect(
      await runWithConfig("git merge feature", {
        merge_invariants: [
          {
            name: "cheap invariant",
            command: "bun run test:merge-invariant",
            base_branches: ["main"],
          },
        ],
      }),
    ).toBeNull();
  });

  it("blocks a failing invariant", async () => {
    vi.mocked(childProcess.execFileSync).mockImplementation((_file, args) => {
      const values = args as string[];
      if (values.includes("symbolic-ref") && values.includes("HEAD"))
        return "main";
      if (values.includes("rev-parse")) return "abc123";
      return "";
    });
    vi.mocked(childProcess.spawnSync).mockImplementation((command) => {
      if (command === "git") {
        return {
          pid: 1,
          output: [],
          status: 0,
          stdout: "",
          stderr: "",
          signal: null,
        };
      }
      return {
        pid: 1,
        output: [],
        status: 1,
        stdout: "",
        stderr: "invariant failed",
        signal: null,
      };
    });

    const result = await guard.blockMergeInvariant(
      "git merge feature",
      "/tmp/project",
      {
        scm: {
          merge_invariants: [
            {
              name: "cheap invariant",
              command: "bun run test:merge-invariant",
              base_branches: ["main"],
            },
          ],
        },
      },
    );
    expect(result?.type).toBe("block");
    expect((result as { reason: string }).reason).toContain("cheap invariant");
  });

  it("blocks malformed declarations when an merge command is attempted", async () => {
    const result = await runWithConfig("git merge feature", {
      merge_invariants: [{ name: "missing fields" }],
    });
    expect(result?.type).toBe("block");
  });

  it("runs an existing hk stage in the temporary candidate worktree", async () => {
    vi.mocked(childProcess.execFileSync).mockImplementation((_file, args) => {
      const values = args as string[];
      if (values.includes("symbolic-ref") && values.includes("HEAD"))
        return "main";
      if (values.includes("rev-parse")) return "abc123";
      return "";
    });
    vi.mocked(childProcess.spawnSync).mockImplementation((command, args) => ({
      pid: 1,
      output: [],
      status:
        command === "git" ||
        (command === "hk" && (args as string[]).includes("test"))
          ? 0
          : 1,
      stdout: "",
      stderr: "",
      signal: null,
    }));

    expect(
      await runWithConfig("git merge feature", {
        merge_invariants: [
          {
            name: "hk invariant",
            hk_stage: "test",
            base_branches: ["main"],
          },
        ],
      }),
    ).toBeNull();
  });

  it("blocks when an existing hk command fails", async () => {
    vi.mocked(childProcess.execFileSync).mockImplementation((_file, args) => {
      const values = args as string[];
      if (values.includes("symbolic-ref") && values.includes("HEAD"))
        return "main";
      if (values.includes("rev-parse")) return "abc123";
      return "";
    });
    vi.mocked(childProcess.spawnSync).mockReturnValue({
      pid: 1,
      output: [],
      status: 1,
      stdout: "",
      stderr: "hk step failed",
      signal: null,
    });

    const result = await runWithConfig("git merge feature", {
      merge_invariants: [
        {
          name: "hk invariant",
          hk_command: "hk check --step test --all",
          base_branches: ["main"],
        },
      ],
    });
    expect(result?.type).toBe("block");
  });

  it("supports direct push only to the configured default branch", async () => {
    vi.mocked(childProcess.execFileSync).mockImplementation((_file, args) => {
      const values = args as string[];
      if (values.includes("symbolic-ref")) return "origin/main";
      if (values.includes("rev-parse")) return "abc123";
      return "";
    });
    vi.mocked(childProcess.spawnSync).mockReturnValue({
      pid: 1,
      output: [],
      status: 0,
      stdout: "",
      stderr: "",
      signal: null,
    });

    expect(
      await runWithConfig("git push origin main", {
        default_branch: "main",
        merge_invariants: [
          {
            name: "push invariant",
            command: "bun run test:merge-invariant",
            base_branches: ["main"],
          },
        ],
      }),
    ).toBeNull();
    expect(
      await runWithConfig("git push origin release", {
        default_branch: "main",
        merge_invariants: [
          {
            name: "push invariant",
            command: "bun run test:merge-invariant",
            base_branches: ["main"],
          },
        ],
      }),
    ).toBeNull();
  });

  it("fails closed when a declared push destination has no establishable default branch", async () => {
    vi.mocked(childProcess.execFileSync).mockImplementation(() => {
      throw new Error("no origin/HEAD");
    });
    vi.mocked(childProcess.spawnSync).mockReturnValue({
      pid: 1,
      output: [],
      status: 0,
      stdout: "",
      stderr: "",
      signal: null,
    });

    const result = await runWithConfig("GIT_TRACE=1 git push origin main", {
      merge_invariants: [
        {
          name: "push invariant",
          command: "bun run test:merge-invariant",
          base_branches: ["main"],
        },
      ],
    });
    expect(result?.type).toBe("block");
    expect((result as { reason: string }).reason).toContain(
      "default branch could not be established",
    );
  });

  it("passes direct-push source branch to an invariant command", async () => {
    vi.mocked(childProcess.execFileSync).mockImplementation((_file, args) => {
      const values = args as string[];
      if (values.includes("symbolic-ref")) return "origin/main";
      if (values.includes("rev-parse")) return "abc123";
      return "";
    });
    let receivedCommand = "";
    vi.mocked(childProcess.spawnSync).mockImplementation((command) => {
      receivedCommand = String(command);
      return {
        pid: 1,
        output: [],
        status: 0,
        stdout: "",
        stderr: "",
        signal: null,
      };
    });

    await runWithConfig("git push origin feature/topic:main", {
      default_branch: "main",
      merge_invariants: [
        {
          name: "merge-result",
          command: "bash scripts/pre-merge-check.sh <PR number or branch>",
          base_branches: ["main"],
        },
      ],
    });
    expect(receivedCommand).toContain(
      "bash scripts/pre-merge-check.sh feature/topic",
    );
  });

  it("blocks force pushes and unsupported GraphQL merge endpoints", async () => {
    const force = await runWithConfig("git push --force origin main", {
      merge_invariants: [
        {
          name: "push invariant",
          command: "bun run test:merge-invariant",
          base_branches: ["main"],
        },
      ],
    });
    expect(force?.type).toBe("block");

    const graphql = await runWithConfig(
      "gh api graphql -f query=pullRequestMerge",
      {
        merge_invariants: [
          {
            name: "pr invariant",
            command: "bun run test:merge-invariant",
            base_branches: ["main"],
          },
        ],
      },
    );
    expect(graphql?.type).toBe("block");
  });

  it("matches gh REST merge endpoints and gh pr merge", () => {
    expect(
      guard.extractScmMergeSegments(
        "gh api --method PUT repos/acme/project/pulls/42/merge",
      )[0],
    ).toMatchObject({ kind: "gh_api_merge", pr: "42", repo: "acme/project" });
    expect(
      guard.extractScmMergeSegments("gh pr merge 42 --repo acme/project")[0],
    ).toMatchObject({
      kind: "gh_pr_merge",
      pr: "42",
      repo: "acme/project",
    });
  });

  it("fetches pinned PR base/head refs for a clean checkout before checking", async () => {
    vi.mocked(childProcess.execFileSync).mockImplementation((file, args) => {
      if (file === "gh") {
        return JSON.stringify({
          baseRefName: "main",
          headRefName: "feature",
          baseRefOid: "base123",
          headRefOid: "head123",
          number: 42,
          url: "https://github.com/acme/project/pull/42",
        });
      }
      const values = args as string[];
      if (values.includes("fetch")) return "";
      if (values.includes("rev-parse")) {
        if (
          values.some((value) =>
            value.startsWith("refs/oma/scm-invariant/base"),
          )
        )
          return "base123";
        if (
          values.some((value) =>
            value.startsWith("refs/oma/scm-invariant/head"),
          )
        )
          return "head123";
      }
      return "";
    });
    let receivedCommand = "";
    vi.mocked(childProcess.spawnSync).mockImplementation((command) => {
      receivedCommand = String(command);
      return {
        pid: 1,
        output: [],
        status: 0,
        stdout: "",
        stderr: "",
        signal: null,
      };
    });

    expect(
      await runWithConfig("GH_TOKEN=test gh pr merge 42 --repo acme/project", {
        merge_invariants: [
          {
            name: "pr invariant",
            command: "bash scripts/pre-merge-check.sh <PR number or branch>",
            base_branches: ["main"],
          },
        ],
      }),
    ).toBeNull();
    expect(receivedCommand).toContain("bash scripts/pre-merge-check.sh 42");
  });

  it("blocks PR merge when pinned base/head refs cannot be fetched", async () => {
    vi.mocked(childProcess.execFileSync).mockImplementation((file, _args) => {
      if (file === "gh") {
        return JSON.stringify({
          baseRefName: "main",
          headRefName: "feature",
          baseRefOid: "base123",
          headRefOid: "head123",
          number: 42,
          url: "https://github.com/acme/project/pull/42",
        });
      }
      throw new Error("fetch unavailable");
    });

    const result = await runWithConfig("env gh pr merge 42", {
      merge_invariants: [
        {
          name: "pr invariant",
          command: "bun run test:merge-invariant",
          base_branches: ["main"],
        },
      ],
    });
    expect(result?.type).toBe("block");
    expect((result as { reason: string }).reason).toContain(
      "could not be fetched",
    );
  });
});

describe("scm-guard config parsing", () => {
  it("extractYamlList parses quoted list items and stops at the next key", () => {
    const yaml = [
      "forbidden_patterns:",
      '  - "*.env"',
      "  # comment inside the list",
      '  - "id_rsa*"',
      "",
      "allowed_exceptions:",
      '  - "*.example"',
    ].join("\n");
    expect(guard.extractYamlList(yaml, "forbidden_patterns")).toEqual([
      "*.env",
      "id_rsa*",
    ]);
    expect(guard.extractYamlList(yaml, "allowed_exceptions")).toEqual([
      "*.example",
    ]);
    expect(guard.extractYamlList(yaml, "missing_key")).toBeNull();
  });
});
