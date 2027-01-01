/**
 * Pure in-process tests for the scm-guard handler's `run()` — no subprocess
 * spawn. scm-guard blocks `git add` of files matching oma-scm's
 * `forbidden_patterns` (minus `allowed_exceptions`), fail-open everywhere else.
 */

import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("node:fs", () => ({
  // No config in ctx → handler uses its embedded default patterns.
  existsSync: vi.fn(() => false),
  readFileSync: vi.fn(() => ""),
  mkdtempSync: vi.fn(() => "/tmp/oma-scm-invariant-test"),
  rmSync: vi.fn(() => undefined),
  mkdirSync: vi.fn(() => undefined),
  appendFileSync: vi.fn(() => undefined),
}));

vi.mock("node:child_process", () => ({
  execFileSync: vi.fn(),
  spawnSync: vi.fn(),
}));

const guard = await import("../../../.agents/hooks/core/scm-guard.ts");
const merge = await import("../../../.agents/hooks/core/merge-invariants.ts");
const childProcess = await import("node:child_process");
const fs = await import("node:fs");

/**
 * Mock spawnSync for invariant commands. The candidate's own tree lookup
 * (`git merge-tree --write-tree` / `git rev-parse <sha>^{tree}`) answers
 * with a tree id so the candidate builds; everything else goes to `impl`.
 */
function mockSpawn(
  impl: (file: string, args?: readonly string[]) => unknown,
): void {
  vi.mocked(childProcess.spawnSync).mockImplementation(((
    file: string,
    args?: readonly string[],
  ) => {
    const values = (args ?? []) as string[];
    if (
      file === "git" &&
      (values.includes("merge-tree") ||
        values.some((value) => value.endsWith("^{tree}")))
    )
      return {
        pid: 1,
        output: [],
        status: 0,
        stdout: "a1b2c3d4\n",
        stderr: "",
        signal: null,
      };
    return impl(file, args);
  }) as never);
}

/** The context a passing merge invariant reports (one line per invariant). */
function passed(name: string, command: string) {
  return {
    type: "context",
    additionalContext: `[oma scm-guard] SCM merge invariant "${name}" passed: ${command} (exit 0)`,
  };
}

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

  // These cases mock the POSIX `shell: true` path; pin it so a Windows host
  // does not take the Git Bash branch (covered by its own suite below).
  const hostPlatform = process.platform;
  beforeEach(() => {
    vi.mocked(childProcess.execFileSync).mockReset();
    vi.mocked(childProcess.spawnSync).mockReset();
    Object.defineProperty(process, "platform", { value: "linux" });
  });

  afterEach(() => {
    Object.defineProperty(process, "platform", { value: hostPlatform });
  });

  it("matches merge commands and ignores unrelated git operations", () => {
    expect(
      merge
        .extractScmMergeSegments("git merge feature && git status")
        .map((segment) => segment.kind),
    ).toEqual(["git_merge"]);
    expect(merge.extractScmMergeSegments("git merge --abort")).toHaveLength(0);
    expect(
      merge
        .extractScmMergeSegments("git push origin main")
        .map((segment) => segment.dstBranch),
    ).toEqual(["main"]);
  });

  it("matches env-prefixed, env, and git -C merge forms", () => {
    expect(
      merge.extractScmMergeSegments("GIT_TRACE=1 git push origin main")[0],
    ).toMatchObject({ kind: "git_push", dstBranch: "main" });
    expect(
      merge.extractScmMergeSegments("git -C ../repo push origin main")[0],
    ).toMatchObject({
      kind: "git_push",
      dstBranch: "main",
      cwd: "../repo",
    });
    expect(
      merge.extractScmMergeSegments("GH_TOKEN=test gh pr merge 42")[0],
    ).toMatchObject({ kind: "gh_pr_merge", pr: "42" });
    expect(
      merge.extractScmMergeSegments("env gh pr merge 42")[0],
    ).toMatchObject({ kind: "gh_pr_merge", pr: "42" });
  });

  it("expands PR number and source branch context in invariant commands", () => {
    expect(
      merge.expandInvariantCommand(
        "bash scripts/pre-merge-check.sh <PR number or branch>",
        { OMA_SCM_PR_NUMBER: "42" },
      ),
    ).toBe("bash scripts/pre-merge-check.sh 42");
    expect(
      merge.expandInvariantCommand(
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
    mockSpawn(() => ({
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
    ).toEqual(passed("cheap invariant", "bun run test:merge-invariant"));
  });

  it("blocks a failing invariant", async () => {
    vi.mocked(childProcess.execFileSync).mockImplementation((_file, args) => {
      const values = args as string[];
      if (values.includes("symbolic-ref") && values.includes("HEAD"))
        return "main";
      if (values.includes("rev-parse")) return "abc123";
      return "";
    });
    mockSpawn((command) => {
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

    const result = await merge.blockMergeInvariant(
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
    mockSpawn((command, args) => ({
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
    ).toEqual(
      passed("hk invariant", "hk check --step test --all --no-progress"),
    );
  });

  it("blocks when an existing hk command fails", async () => {
    vi.mocked(childProcess.execFileSync).mockImplementation((_file, args) => {
      const values = args as string[];
      if (values.includes("symbolic-ref") && values.includes("HEAD"))
        return "main";
      if (values.includes("rev-parse")) return "abc123";
      return "";
    });
    mockSpawn(() => ({
      pid: 1,
      output: [],
      status: 1,
      stdout: "",
      stderr: "hk step failed",
      signal: null,
    }));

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
    mockSpawn(() => ({
      pid: 1,
      output: [],
      status: 0,
      stdout: "",
      stderr: "",
      signal: null,
    }));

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
    ).toEqual(passed("push invariant", "bun run test:merge-invariant"));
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
    mockSpawn(() => ({
      pid: 1,
      output: [],
      status: 0,
      stdout: "",
      stderr: "",
      signal: null,
    }));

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
    mockSpawn((command) => {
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

  describe("force pushes", () => {
    const scm = {
      default_branch: "main",
      merge_invariants: [
        {
          name: "push invariant",
          command: "bun run test:merge-invariant",
          base_branches: ["main"],
        },
      ],
    };

    function mockOnBranch(branch: string) {
      vi.mocked(childProcess.execFileSync).mockImplementation((_file, args) => {
        const values = (args ?? []) as string[];
        if (values.includes("symbolic-ref") && values.includes("HEAD"))
          return branch;
        if (values.includes("rev-parse")) return "abc123";
        return "";
      });
      mockSpawn(() => ({
        pid: 1,
        output: [],
        status: 0,
        stdout: "",
        stderr: "",
        signal: null,
      }));
    }

    it("lets --force-with-lease to a feature branch pass", async () => {
      mockOnBranch("feature/topic");
      expect(
        await runWithConfig(
          "git push --force-with-lease origin feature/topic",
          scm,
        ),
      ).toBeNull();
      expect(
        await runWithConfig("git push --force-with-lease origin", scm),
      ).toBeNull();
      expect(childProcess.spawnSync).not.toHaveBeenCalled();
    });

    it("blocks --force to the default branch", async () => {
      mockOnBranch("feature/topic");
      for (const command of [
        "git push --force origin main",
        "git push -f origin HEAD:refs/heads/main",
      ]) {
        const result = await runWithConfig(command, scm);
        expect(result?.type).toBe("block");
        expect((result as { reason: string }).reason).toContain(
          "force/force-with-lease",
        );
      }
    });

    it("blocks a refspec-less force push while HEAD is on the default branch", async () => {
      mockOnBranch("main");
      const result = await runWithConfig("git push --force origin", scm);
      expect(result?.type).toBe("block");
      expect((result as { reason: string }).reason).toContain(
        "force/force-with-lease",
      );
    });

    it("gates a refspec-less push while HEAD is on the default branch", async () => {
      mockOnBranch("main");
      expect(await runWithConfig("git push origin", scm)).toEqual(
        passed("push invariant", "bun run test:merge-invariant"),
      );
    });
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
      merge.extractScmMergeSegments(
        "gh api --method PUT repos/acme/project/pulls/42/merge",
      )[0],
    ).toMatchObject({ kind: "gh_api_merge", pr: "42", repo: "acme/project" });
    expect(
      merge.extractScmMergeSegments("gh pr merge 42 --repo acme/project")[0],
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
    mockSpawn((command) => {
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
    ).toEqual(passed("pr invariant", "bash scripts/pre-merge-check.sh 42"));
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

describe("scm-guard merge invariants — pass diagnostics and log", () => {
  const hostPlatform = process.platform;
  const scm = {
    merge_invariants: [
      {
        name: "merge-result",
        command: "bash scripts/pre-merge-check.sh <PR number or branch>",
        base_branches: ["main"],
      },
    ],
  };

  function mockRun(status: number, stdout = "") {
    vi.mocked(childProcess.execFileSync).mockImplementation((_file, args) => {
      const values = (args ?? []) as string[];
      if (values.includes("symbolic-ref") && values.includes("HEAD"))
        return "main";
      if (values.includes("rev-parse")) return "abc123";
      return "";
    });
    mockSpawn((file) => ({
      pid: 1,
      output: [],
      status: file === "git" ? 0 : status,
      stdout: file === "git" ? "" : stdout,
      stderr: "",
      signal: null,
    }));
  }

  function logged(): Record<string, unknown>[] {
    return vi
      .mocked(fs.appendFileSync)
      .mock.calls.filter(([path]) =>
        String(path)
          .replace(/\\/g, "/")
          .endsWith(".agents/state/scm-merge-invariants.jsonl"),
      )
      .map(([, data]) => JSON.parse(String(data)));
  }

  beforeEach(() => {
    vi.mocked(childProcess.execFileSync).mockReset();
    vi.mocked(childProcess.spawnSync).mockReset();
    vi.mocked(fs.appendFileSync).mockClear();
    Object.defineProperty(process, "platform", { value: "linux" });
  });

  afterEach(() => {
    Object.defineProperty(process, "platform", { value: hostPlatform });
  });

  it("reports one passed line with the expanded command and exit 0", async () => {
    mockRun(0, "[merge-guard] passed.\n");
    const result = await merge.blockMergeInvariant(
      "git merge feature",
      "/tmp/project",
      { scm },
    );
    expect(result).toEqual(
      passed("merge-result", "bash scripts/pre-merge-check.sh feature"),
    );
    expect(logged()).toEqual([
      expect.objectContaining({
        invariant: "merge-result",
        base: "main",
        command: "bash scripts/pre-merge-check.sh feature",
        exit: 0,
        outcome: "passed",
      }),
    ]);
  });

  it("logs a failed invariant with its exit status", async () => {
    mockRun(1, "[merge-guard] two Alembic heads\n");
    const result = await merge.blockMergeInvariant(
      "git merge feature",
      "/tmp/project",
      { scm },
    );
    expect(result?.type).toBe("block");
    expect(logged()).toEqual([
      expect.objectContaining({
        invariant: "merge-result",
        command: "bash scripts/pre-merge-check.sh feature",
        exit: 1,
        outcome: "failed",
      }),
    ]);
  });

  it("still blocks secret staging in the same command after a pass", async () => {
    mockRun(0);
    const result = await guard.run(
      {
        kind: "pre_tool",
        toolName: "Bash",
        toolInput: { command: "git add .env && git merge feature" },
        cwd: "/tmp/project",
      },
      { vendor: "claude", cwd: "/tmp/project", config: { scm } },
    );
    expect(result?.type).toBe("block");
    expect((result as { reason: string }).reason).toContain(".env");
  });

  it("returns the pass context from run() when nothing else blocks", async () => {
    mockRun(0);
    const result = await guard.run(
      {
        kind: "pre_tool",
        toolName: "Bash",
        toolInput: { command: "git add README.md && git merge feature" },
        cwd: "/tmp/project",
      },
      { vendor: "claude", cwd: "/tmp/project", config: { scm } },
    );
    expect(result).toEqual(
      passed("merge-result", "bash scripts/pre-merge-check.sh feature"),
    );
  });

  it("fails closed instead of throwing when evaluation crashes", async () => {
    vi.mocked(childProcess.execFileSync).mockImplementation((_file, args) => {
      const values = (args ?? []) as string[];
      if (values.includes("symbolic-ref") && values.includes("HEAD"))
        return "main";
      if (values.includes("rev-parse")) return "abc123";
      return "";
    });
    mockSpawn(() => ({
      pid: 1,
      output: [],
      status: 0,
      stdout: "",
      stderr: "",
      signal: null,
    }));
    vi.mocked(fs.mkdtempSync).mockImplementationOnce(() => {
      throw new Error("EBUSY: resource busy or locked");
    });
    const result = await merge.blockMergeInvariant(
      "git merge feature",
      "/tmp/project",
      { scm },
    );
    expect(result?.type).toBe("block");
    expect((result as { reason: string }).reason).toContain("EBUSY");
  });

  it("blocks after a pass when the candidate worktree cannot be removed", async () => {
    mockRun(0);
    vi.mocked(fs.existsSync).mockImplementation((path) =>
      String(path).includes("oma-scm-invariant-"),
    );
    try {
      const result = await merge.blockMergeInvariant(
        "git merge feature",
        "/tmp/project",
        { scm },
      );
      expect(result?.type).toBe("block");
      const reason = (result as { reason: string }).reason;
      expect(reason).toContain("candidate cleanup failed");
      expect(reason).toContain("git worktree remove --force");
    } finally {
      vi.mocked(fs.existsSync).mockImplementation(() => false);
    }
  });

  it("blocks when the invariant command times out", async () => {
    vi.mocked(childProcess.execFileSync).mockImplementation((_file, args) => {
      const values = (args ?? []) as string[];
      if (values.includes("symbolic-ref") && values.includes("HEAD"))
        return "main";
      if (values.includes("rev-parse")) return "abc123";
      return "";
    });
    mockSpawn(() => ({
      pid: 1,
      output: [],
      status: null,
      stdout: "",
      stderr: "",
      signal: "SIGTERM",
      error: Object.assign(new Error("spawnSync /bin/sh ETIMEDOUT"), {
        code: "ETIMEDOUT",
      }),
    }));
    const result = await merge.blockMergeInvariant(
      "git merge feature",
      "/tmp/project",
      { scm },
    );
    expect(result?.type).toBe("block");
    expect((result as { reason: string }).reason).toContain("timed out");
  });

  it("blocks a merge-tree conflict before writing any candidate", async () => {
    mockRun(0);
    vi.mocked(childProcess.spawnSync).mockImplementation(((file: string) => ({
      pid: 1,
      output: [],
      status: file === "git" ? 1 : 0,
      stdout: file === "git" ? "a1b2c3d4\n" : "",
      stderr: "",
      signal: null,
    })) as never);
    vi.mocked(fs.mkdtempSync).mockClear();
    const result = await merge.blockMergeInvariant(
      "git merge feature",
      "/tmp/project",
      { scm },
    );
    expect(result?.type).toBe("block");
    expect((result as { reason: string }).reason).toContain("conflicts");
    expect(fs.mkdtempSync).not.toHaveBeenCalled();
  });

  it("blocks when the budget is already spent", async () => {
    mockRun(0);
    const result = await merge.blockMergeInvariant(
      "git merge feature",
      "/tmp/project",
      { scm },
      { budgetMs: 0 },
    );
    expect(result?.type).toBe("block");
    expect((result as { reason: string }).reason).toMatch(/budget|timed out/);
  });

  it("builds no candidate when no invariant applies to the merge base", async () => {
    vi.mocked(childProcess.execFileSync).mockImplementation((_file, args) => {
      const values = (args ?? []) as string[];
      if (values.includes("symbolic-ref") && values.includes("HEAD"))
        return "feature/topic";
      if (values.includes("rev-parse")) return "abc123";
      return "";
    });
    mockSpawn(() => ({
      pid: 1,
      output: [],
      status: 0,
      stdout: "",
      stderr: "",
      signal: null,
    }));
    vi.mocked(fs.mkdtempSync).mockClear();
    expect(
      await merge.blockMergeInvariant("git merge origin/main", "/tmp/project", {
        scm,
      }),
    ).toBeNull();
    expect(fs.mkdtempSync).not.toHaveBeenCalled();
    expect(childProcess.spawnSync).not.toHaveBeenCalled();
  });

  it("gates `git push origin HEAD` from the default branch", async () => {
    vi.mocked(childProcess.execFileSync).mockImplementation((_file, args) => {
      const values = (args ?? []) as string[];
      if (values.includes("symbolic-ref") && values.includes("HEAD"))
        return "main";
      if (values.includes("rev-parse")) return "abc123";
      return "";
    });
    mockSpawn(() => ({
      pid: 1,
      output: [],
      status: 0,
      stdout: "",
      stderr: "",
      signal: null,
    }));
    const config = { scm: { ...scm, default_branch: "main" } };
    expect(
      await merge.blockMergeInvariant(
        "git push origin HEAD",
        "/tmp/project",
        config,
      ),
    ).toEqual(passed("merge-result", "bash scripts/pre-merge-check.sh HEAD"));
    expect(
      (
        await merge.blockMergeInvariant(
          "git push origin HEAD:refs/heads/main",
          "/tmp/project",
          config,
        )
      )?.type,
    ).toBe("context");
  });
});

describe("scm-guard merge invariants — invariant command shell", () => {
  const realPlatform = process.platform;
  const GIT_BIN = "C:\\Program Files\\Git\\bin\\bash.exe";
  const GIT_USR = "C:\\Program Files\\Git\\usr\\bin\\bash.exe";
  const config = {
    scm: {
      merge_invariants: [
        {
          name: "merge-result",
          command: "bash scripts/pre-merge-check.sh <PR number or branch>",
          base_branches: ["main"],
        },
      ],
    },
  };

  function setPlatform(platform: NodeJS.Platform) {
    Object.defineProperty(process, "platform", { value: platform });
  }

  function mockGit(whereOutput: string | null) {
    vi.mocked(childProcess.execFileSync).mockImplementation((file, args) => {
      const values = (args ?? []) as string[];
      if (file === "where.exe") {
        if (whereOutput === null) throw new Error("INFO: no match");
        return whereOutput;
      }
      if (values.includes("symbolic-ref") && values.includes("HEAD"))
        return "main";
      if (values.includes("rev-parse")) return "abc123";
      return "";
    });
    mockSpawn(() => ({
      pid: 1,
      output: [],
      status: 0,
      stdout: "",
      stderr: "",
      signal: null,
    }));
  }

  /** spawnSync calls other than the candidate's own `git merge`. */
  function invariantSpawns() {
    return vi
      .mocked(childProcess.spawnSync)
      .mock.calls.filter(([file]) => file !== "git");
  }

  beforeEach(() => {
    vi.mocked(childProcess.execFileSync).mockReset();
    vi.mocked(childProcess.spawnSync).mockReset();
    vi.mocked(fs.existsSync).mockImplementation(() => false);
  });

  afterEach(() => {
    setPlatform(realPlatform);
    vi.mocked(fs.existsSync).mockImplementation(() => false);
    delete process.env.OMA_GIT_BASH;
  });

  it("runs the expanded command through Git Bash on Windows, not cmd.exe", async () => {
    setPlatform("win32");
    mockGit(`C:\\Windows\\System32\\bash.exe\r\n${GIT_USR}\r\n`);
    vi.mocked(fs.existsSync).mockImplementation((path) =>
      [GIT_BIN, GIT_USR, "C:\\Windows\\System32\\bash.exe"].includes(
        String(path),
      ),
    );

    expect(
      await merge.blockMergeInvariant(
        "git merge feature",
        "/tmp/project",
        config,
      ),
    ).toEqual(
      passed("merge-result", "bash scripts/pre-merge-check.sh feature"),
    );
    const calls = invariantSpawns();
    expect(calls).toHaveLength(1);
    const [file, args, options] = calls[0] as unknown as [
      string,
      string[],
      Record<string, unknown>,
    ];
    expect(file).toBe(GIT_BIN);
    // The shell names its process group first, so a timeout can stop it.
    expect(args).toEqual([
      "-c",
      'echo "oma-invariant-shell-group:$$" >&2; bash scripts/pre-merge-check.sh feature',
    ]);
    expect(options.shell).toBeUndefined();
    expect(options.cwd).toBe("/tmp/oma-scm-invariant-test");
    // A run that did not time out stops nothing.
    expect(calls.some(([file]) => file === "powershell.exe")).toBe(false);
  });

  it("stops the shell's process group and leaves time for cleanup when Git Bash times out", async () => {
    setPlatform("win32");
    mockGit(`${GIT_BIN}\r\n`);
    vi.mocked(fs.existsSync).mockImplementation(
      (path) => String(path) === GIT_BIN,
    );
    const done = {
      pid: 1,
      output: [],
      status: 0,
      stdout: "",
      stderr: "",
      signal: null,
    };
    let runs = 0;
    mockSpawn((file) => {
      if (file !== GIT_BIN) return done;
      runs += 1;
      if (runs > 1) return { ...done, stdout: "501\n502\n" };
      return {
        ...done,
        pid: 4242,
        status: null,
        stderr: "oma-invariant-shell-group:77\npartial output\n",
        signal: "SIGTERM",
        error: Object.assign(new Error("spawnSync ETIMEDOUT"), {
          code: "ETIMEDOUT",
        }),
      };
    });

    const result = await merge.blockMergeInvariant(
      "git merge feature",
      "/tmp/project",
      config,
      { budgetMs: 1_200 },
    );
    expect((result as { reason: string }).reason).toContain("timed out");
    const [, list, kill, ...rest] = invariantSpawns() as unknown as Array<
      [string, string[], { timeout: number }]
    >;
    expect(rest).toEqual([]);
    expect(list?.[0]).toBe(GIT_BIN);
    expect(list?.[1].at(-1)).toBe("77");
    expect(kill?.[0]).toBe("taskkill.exe");
    expect(kill?.[1]).toEqual(["/T", "/F", "/PID", "501", "/PID", "502"]);
    // Stopping may use two thirds of what is left; the rest is for cleanup.
    expect(list?.[2].timeout).toBeLessThanOrEqual(800);
    expect(kill?.[2].timeout).toBeLessThanOrEqual(800);
  });

  it("finds the shell by its launcher when it timed out before naming its group", async () => {
    setPlatform("win32");
    mockGit(`${GIT_USR}\r\n`);
    vi.mocked(fs.existsSync).mockImplementation((path) =>
      [GIT_BIN, GIT_USR].includes(String(path)),
    );
    mockSpawn((file) =>
      file === GIT_BIN
        ? {
            pid: 4242,
            output: [],
            status: null,
            stdout: "",
            stderr: "",
            signal: "SIGTERM",
            error: Object.assign(new Error("spawnSync ETIMEDOUT"), {
              code: "ETIMEDOUT",
            }),
          }
        : {
            pid: 1,
            output: [],
            status: 0,
            stdout: "",
            stderr: "",
            signal: null,
          },
    );

    const result = await merge.blockMergeInvariant(
      "git merge feature",
      "/tmp/project",
      config,
    );
    expect(result?.type).toBe("block");
    expect((result as { reason: string }).reason).toContain("timed out");
    const kill = invariantSpawns().find(([file]) => file === "powershell.exe");
    expect(kill).toBeDefined();
    const script = ((kill?.[1] ?? []) as string[]).at(-1) ?? "";
    expect(script).toContain("ParentProcessId=4242 AND Name='bash.exe'");
    expect(script).toContain("taskkill.exe /T /F /PID");
  });

  /** One hk stage (`test`) declared as a merge invariant. */
  const hkStageConfig = {
    scm: {
      merge_invariants: [
        { name: "hk invariant", hk_stage: "test", base_branches: ["main"] },
      ],
    },
  };

  /** What spawnSync returns for a check that hit its timeout. */
  function timedOut(pid: number) {
    return {
      pid,
      output: [],
      status: null,
      stdout: "",
      stderr: "",
      signal: "SIGTERM",
      error: Object.assign(new Error("spawnSync hk ETIMEDOUT"), {
        code: "ETIMEDOUT",
      }),
    };
  }

  it("stops the programs below hk when an hk stage times out on Windows", async () => {
    setPlatform("win32");
    mockGit(null);
    mockSpawn((file) =>
      file === "hk"
        ? timedOut(4242)
        : {
            pid: 1,
            output: [],
            status: 0,
            stdout: "",
            stderr: "",
            signal: null,
          },
    );

    const result = await merge.blockMergeInvariant(
      "git merge feature",
      "/tmp/project",
      hkStageConfig,
      { budgetMs: 1_200 },
    );
    expect(result?.type).toBe("block");
    expect((result as { reason: string }).reason).toContain("timed out");
    const kills = invariantSpawns() as unknown as Array<
      [string, string[], { timeout: number }]
    >;
    const kill = kills.find(([file]) => file === "powershell.exe");
    expect(kill).toBeDefined();
    const script = kill?.[1].at(-1) ?? "";
    // Whatever hk started, so no program name narrows the search.
    expect(script).toContain("ParentProcessId=4242");
    expect(script).not.toContain("Name=");
    expect(script).toContain("taskkill.exe /T /F /PID");
    // A reused PID must not match a process older than the hk run.
    expect(script).toContain("CreationDate -ge");
    // Stopping may use two thirds of what is left; the rest is for cleanup.
    expect(kill?.[2].timeout).toBeLessThanOrEqual(800);
  });

  it("stops nothing when an hk stage finishes in time on Windows", async () => {
    setPlatform("win32");
    mockGit(null);
    mockSpawn((file) => ({
      pid: file === "hk" ? 4242 : 1,
      output: [],
      status: 0,
      stdout: "",
      stderr: "",
      signal: null,
    }));

    const result = await merge.blockMergeInvariant(
      "git merge feature",
      "/tmp/project",
      hkStageConfig,
    );
    expect(result?.type).toBe("context");
    const calls = invariantSpawns();
    expect(calls).toHaveLength(1);
    expect(calls[0]?.[0]).toBe("hk");
    expect(calls.some(([file]) => file === "powershell.exe")).toBe(false);
  });

  it("still stops the process group of a timed-out hk stage on macOS/Linux", async () => {
    setPlatform("linux");
    mockGit(null);
    mockSpawn((file) =>
      file === "hk"
        ? timedOut(777)
        : {
            pid: 1,
            output: [],
            status: 0,
            stdout: "",
            stderr: "",
            signal: null,
          },
    );
    const kill = vi.spyOn(process, "kill").mockImplementation(() => true);
    try {
      const result = await merge.blockMergeInvariant(
        "git merge feature",
        "/tmp/project",
        hkStageConfig,
      );
      expect(result?.type).toBe("block");
      expect(kill).toHaveBeenCalledWith(-777, "SIGKILL");
      // The group is stopped; the Windows fallback stays unused.
      expect(
        invariantSpawns().some(([file]) => file === "powershell.exe"),
      ).toBe(false);
      const [, , options] = invariantSpawns()[0] as unknown as [
        string,
        string[],
        Record<string, unknown>,
      ];
      expect(options.detached).toBe(true);
    } finally {
      kill.mockRestore();
    }
  });

  it("honours scm.git_bash before where.exe", async () => {
    setPlatform("win32");
    mockGit(`${GIT_BIN}\r\n`);
    const pinned = "D:\\PortableGit\\bin\\bash.exe";
    vi.mocked(fs.existsSync).mockImplementation((path) =>
      [GIT_BIN, pinned].includes(String(path)),
    );

    await merge.blockMergeInvariant("git merge feature", "/tmp/project", {
      scm: { ...config.scm, git_bash: pinned },
    });
    expect(invariantSpawns()[0]?.[0]).toBe(pinned);
  });

  it("blocks with searched locations when no Git Bash exists on Windows", async () => {
    setPlatform("win32");
    process.env.OMA_GIT_BASH = "Z:\\missing\\bash.exe";
    mockGit(null);

    const result = await merge.blockMergeInvariant(
      "git merge feature",
      "/tmp/project",
      config,
    );
    expect(result?.type).toBe("block");
    const reason = (result as { reason: string }).reason;
    expect(reason).toContain("invariant command bash not found");
    expect(reason).toContain("Z:\\missing\\bash.exe (OMA_GIT_BASH");
    expect(reason).toContain("where.exe bash");
    expect(reason).toContain("Git\\bin\\bash.exe");
    expect(reason).toContain("scm.git_bash");
    expect(invariantSpawns()).toHaveLength(0);
  });

  it("keeps shell: true and never resolves Git Bash on macOS/Linux", async () => {
    setPlatform("linux");
    mockGit(`${GIT_BIN}\r\n`);

    await merge.blockMergeInvariant(
      "git merge feature",
      "/tmp/project",
      config,
    );
    const calls = invariantSpawns();
    expect(calls).toHaveLength(1);
    const [file, options] = calls[0] as unknown as [
      string,
      Record<string, unknown>,
    ];
    expect(file).toBe("bash scripts/pre-merge-check.sh feature");
    expect(options.shell).toBe(true);
    // Its own process group, so a timeout can stop the shell's children.
    expect(options.detached).toBe(true);
    expect(
      vi
        .mocked(childProcess.execFileSync)
        .mock.calls.some(([command]) => command === "where.exe"),
    ).toBe(false);
  });

  it("kills the timed-out invariant's whole process group on macOS/Linux", async () => {
    setPlatform("linux");
    mockGit(null);
    mockSpawn(() => ({
      pid: 777,
      output: [],
      status: null,
      stdout: "",
      stderr: "",
      signal: "SIGTERM",
      error: Object.assign(new Error("spawnSync /bin/sh ETIMEDOUT"), {
        code: "ETIMEDOUT",
      }),
    }));
    const kill = vi.spyOn(process, "kill").mockImplementation(() => true);
    try {
      const result = await merge.blockMergeInvariant(
        "git merge feature",
        "/tmp/project",
        config,
      );
      expect(result?.type).toBe("block");
      expect(kill).toHaveBeenCalledWith(-777, "SIGKILL");
    } finally {
      kill.mockRestore();
    }
  });

  it("never signals process group 1 or 0 for a timed-out invariant", async () => {
    setPlatform("linux");
    mockGit(null);
    const kill = vi.spyOn(process, "kill").mockImplementation(() => true);
    try {
      for (const pid of [0, 1]) {
        mockSpawn(() => ({
          pid,
          output: [],
          status: null,
          stdout: "",
          stderr: "",
          signal: "SIGTERM",
          error: Object.assign(new Error("spawnSync /bin/sh ETIMEDOUT"), {
            code: "ETIMEDOUT",
          }),
        }));
        const result = await merge.blockMergeInvariant(
          "git merge feature",
          "/tmp/project",
          config,
        );
        expect(result?.type).toBe("block");
      }
      // kill(-1) would signal every process the user may signal.
      expect(kill).not.toHaveBeenCalled();
    } finally {
      kill.mockRestore();
    }
  });

  it("reports the checker's stdout when a failing invariant writes no stderr", async () => {
    setPlatform("linux");
    mockGit(null);
    mockSpawn((file) => ({
      pid: 1,
      output: [],
      status: file === "git" ? 0 : 1,
      stdout: file === "git" ? "" : "[merge-guard] two Alembic heads\n",
      stderr: "",
      signal: null,
    }));

    const result = await merge.blockMergeInvariant(
      "git merge feature",
      "/tmp/project",
      config,
    );
    expect((result as { reason: string }).reason).toContain(
      "[merge-guard] two Alembic heads",
    );
  });

  it("keeps the stdout verdict when stderr only carries a tool warning", async () => {
    setPlatform("linux");
    mockGit(null);
    mockSpawn((file) => ({
      pid: 1,
      output: [],
      status: file === "git" ? 0 : 1,
      stdout: file === "git" ? "" : "[merge-guard] FAILED: 2 Alembic heads\n",
      stderr:
        file === "git"
          ? ""
          : "warning: `--no-sync` has no effect when used outside of a project\n",
      signal: null,
    }));

    const reason = (
      (await merge.blockMergeInvariant(
        "git merge feature",
        "/tmp/project",
        config,
      )) as { reason: string }
    ).reason;
    expect(reason).toContain("--no-sync");
    expect(reason).toContain("[merge-guard] FAILED: 2 Alembic heads");
    expect(reason).toContain("(exit 1)");
  });
});

describe("scm-guard config parsing", () => {
  it("extractMergeInvariants reads block-list base_branches and candidate_paths", () => {
    const yaml = [
      "scm:",
      "  merge_invariants:",
      "    - name: merge-result",
      "      base_branches:",
      "        - main",
      "      command: bash scripts/pre-merge-check.sh <PR number or branch>",
      "      candidate_paths:",
      "        - scripts",
      '        - "pyproject.toml"',
      "    - name: inline",
      '      command: "true"',
      '      base_branches: ["main", "release"]',
      "      candidate_paths: [scripts]",
      "agents: {}",
    ].join("\n");
    expect(merge.extractMergeInvariants(yaml)).toEqual([
      {
        name: "merge-result",
        baseBranches: ["main"],
        command: "bash scripts/pre-merge-check.sh <PR number or branch>",
        candidatePaths: ["scripts", "pyproject.toml"],
        invalidReason: undefined,
      },
      {
        name: "inline",
        command: "true",
        baseBranches: ["main", "release"],
        candidatePaths: ["scripts"],
        invalidReason: undefined,
      },
    ]);
  });

  it("rejects a non-list candidate_paths in parsed config", () => {
    expect(
      merge.loadMergeInvariants("/tmp/project", {
        scm: {
          merge_invariants: [
            {
              name: "bad",
              command: "true",
              base_branches: ["main"],
              candidate_paths: "scripts",
            },
          ],
        },
      })[0]?.invalidReason,
    ).toContain("candidate_paths");
  });
});

describe("scm-guard merge invariant deadline", () => {
  it("keeps a cleanup reserve out of work timeouts and records step laps", () => {
    let clock = 1_000;
    const deadline = merge.createInvariantDeadline(20_000, () => clock);
    expect(deadline.workRemaining()).toBe(20_000 - merge.CLEANUP_RESERVE_MS);
    expect(deadline.workTimeout()).toBe(20_000 - merge.CLEANUP_RESERVE_MS);
    expect(deadline.workTimeout(5_000)).toBe(5_000);
    clock += 1_900;
    deadline.lap("pr lookup");
    clock += 2_600;
    deadline.lap("fetch");
    clock += 14_000;
    // Inside the reserve: no work time left, cleanup still has the rest.
    expect(deadline.workRemaining()).toBe(0);
    expect(deadline.workTimeout()).toBe(1);
    expect(deadline.timeout(10_000)).toBe(1_500);
    deadline.lap("invariant");
    expect(deadline.steps()).toEqual({
      "pr lookup": 1_900,
      fetch: 2_600,
      invariant: 14_000,
    });
    expect(deadline.summary()).toBe(
      "pr lookup 1.9s, fetch 2.6s, invariant 14.0s",
    );
  });
});

describe("scm-guard PR merge pinning", () => {
  const BASE = "a".repeat(40);
  const HEAD = "b".repeat(40);
  const hostPlatform = process.platform;

  beforeEach(() => {
    vi.mocked(childProcess.execFileSync).mockReset();
    vi.mocked(childProcess.spawnSync).mockReset();
    Object.defineProperty(process, "platform", { value: "linux" });
  });

  afterEach(() => {
    Object.defineProperty(process, "platform", { value: hostPlatform });
  });

  function mockPr(local: boolean): string[][] {
    const gitCalls: string[][] = [];
    vi.mocked(childProcess.execFileSync).mockImplementation((file, args) => {
      if (file === "gh")
        return JSON.stringify({
          baseRefName: "main",
          headRefName: "feature",
          baseRefOid: BASE,
          headRefOid: HEAD,
          number: 42,
          url: "https://github.com/acme/project/pull/42",
        });
      const values = args as string[];
      gitCalls.push(values);
      if (values.includes("rev-parse") && values.includes(`${BASE}^{commit}`)) {
        if (!local) throw new Error("fatal: bad revision");
        return `${BASE}\n${HEAD}\n`;
      }
      if (values.some((v) => v.startsWith("refs/oma/scm-invariant/base")))
        return BASE;
      if (values.some((v) => v.startsWith("refs/oma/scm-invariant/head")))
        return HEAD;
      return "";
    });
    return gitCalls;
  }

  let invariantEnv: Record<string, string | undefined> = {};
  function mockInvariant(): void {
    mockSpawn((_file, _args) => ({
      pid: 1,
      output: [],
      status: 0,
      stdout: "",
      stderr: "",
      signal: null,
    }));
    const impl = vi.mocked(childProcess.spawnSync).getMockImplementation();
    vi.mocked(childProcess.spawnSync).mockImplementation(((
      file: string,
      args: unknown,
      options: { env?: Record<string, string | undefined> },
    ) => {
      // POSIX invariants use spawnSync(command, options) with shell: true.
      const spawnOptions = (Array.isArray(args) ? options : args) as
        | { env?: Record<string, string | undefined> }
        | undefined;
      if (file !== "git") invariantEnv = spawnOptions?.env ?? {};
      return (impl as (...a: unknown[]) => unknown)(file, args, options);
    }) as never);
  }

  const config = {
    scm: {
      merge_invariants: [
        {
          name: "pr invariant",
          command: "bash scripts/pre-merge-check.sh <PR number or branch>",
          base_branches: ["main"],
        },
      ],
    },
  };

  it("uses gh's OIDs without fetching or pinned refs when both are local commits", async () => {
    const gitCalls = mockPr(true);
    mockInvariant();
    const result = await merge.blockMergeInvariant(
      "gh pr merge 42",
      "/tmp/project",
      config,
    );
    expect(result).toEqual(
      passed("pr invariant", "bash scripts/pre-merge-check.sh 42"),
    );
    expect(gitCalls.some((args) => args.includes("fetch"))).toBe(false);
    expect(gitCalls.some((args) => args.includes("update-ref"))).toBe(false);
    expect(invariantEnv.OMA_SCM_MERGE_BASE).toBe(BASE);
    expect(invariantEnv.OMA_SCM_MERGE_HEAD).toBe(HEAD);
    expect(invariantEnv.OMA_SCM_CANDIDATE_TREE).toBe("a1b2c3d4");
  });

  it("fetches into pinned refs and deletes them in one transaction otherwise", async () => {
    const gitCalls = mockPr(false);
    mockInvariant();
    const result = await merge.blockMergeInvariant(
      "gh pr merge 42",
      "/tmp/project",
      config,
    );
    expect(result?.type).toBe("context");
    expect(gitCalls.some((args) => args.includes("fetch"))).toBe(true);
    const deletes = gitCalls.filter((args) => args.includes("update-ref"));
    expect(deletes).toEqual([["-C", "/tmp/project", "update-ref", "--stdin"]]);
  });
});
