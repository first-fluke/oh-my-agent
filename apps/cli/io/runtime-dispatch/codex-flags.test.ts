import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  realpathSync,
  rmSync,
  statSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
  CODEX_FULL_ACCESS_FLAG,
  codexWritableRoots,
  resolveCodexAutoApproveArgs,
} from "./codex-flags.js";

const SANDBOX_PREFIX = [
  "--sandbox",
  "workspace-write",
  "-c",
  "sandbox_workspace_write.network_access=true",
];

/** Codex keeps the rest of `.agents` read-only. */
const outputDirs = (project: string) => [
  join(project, ".agents", "results"),
  join(project, ".agents", "state"),
];

describe("resolveCodexAutoApproveArgs", () => {
  let base: string;
  let home: string;
  const env: NodeJS.ProcessEnv = {};
  // The default sandbox always grants the OMA state home (created on demand).
  const sandboxArgs = () => [
    ...SANDBOX_PREFIX,
    "--add-dir",
    join(home, ".oma"),
  ];

  beforeEach(() => {
    base = realpathSync(mkdtempSync(join(tmpdir(), "oma-codex-flags-")));
    home = join(base, "home");
    mkdirSync(home);
  });

  afterEach(() => {
    rmSync(base, { recursive: true, force: true });
    vi.restoreAllMocks();
  });

  it.each([
    [undefined],
    [""],
    ["--full-auto"],
    ["--sandbox workspace-write"],
    ["--sandbox=workspace-write"],
    ["-s workspace-write"],
  ])("maps %j to the workspace-write sandbox with network", (configured) => {
    const args = resolveCodexAutoApproveArgs(configured, { env, home });
    expect(args).toEqual(sandboxArgs());
    expect(args).not.toContain(CODEX_FULL_ACCESS_FLAG);
  });

  it("honors an explicit full-access flag verbatim", () => {
    expect(
      resolveCodexAutoApproveArgs(CODEX_FULL_ACCESS_FLAG, { env, home }),
    ).toEqual([CODEX_FULL_ACCESS_FLAG]);
  });

  it("splits any other configured value into argv tokens", () => {
    expect(
      resolveCodexAutoApproveArgs("--sandbox danger-full-access", {
        env,
        home,
      }),
    ).toEqual(["--sandbox", "danger-full-access"]);
  });

  it("OMA_CODEX_SANDBOX overrides the configured flag", () => {
    expect(
      resolveCodexAutoApproveArgs(undefined, {
        env: { OMA_CODEX_SANDBOX: "danger-full-access" },
        home,
      }),
    ).toEqual([CODEX_FULL_ACCESS_FLAG]);
    expect(
      resolveCodexAutoApproveArgs("--full-auto", {
        env: { OMA_CODEX_SANDBOX: "read-only" },
        home,
      }),
    ).toEqual(["--sandbox", "read-only"]);
    expect(
      resolveCodexAutoApproveArgs(CODEX_FULL_ACCESS_FLAG, {
        env: { OMA_CODEX_SANDBOX: " Workspace-Write " },
        home,
      }),
    ).toEqual(sandboxArgs());
  });

  it("falls back to the sandbox when OMA_CODEX_SANDBOX is invalid", () => {
    const warn = vi.spyOn(console, "warn").mockImplementation(() => {});
    expect(
      resolveCodexAutoApproveArgs(CODEX_FULL_ACCESS_FLAG, {
        env: { OMA_CODEX_SANDBOX: "yolo" },
        home,
      }),
    ).toEqual(sandboxArgs());
    expect(warn).toHaveBeenCalledWith(
      expect.stringContaining("OMA_CODEX_SANDBOX"),
    );
  });

  it("says that Codex cannot write a report below a linked .agents", () => {
    const warn = vi.spyOn(console, "warn").mockImplementation(() => {});
    const project = join(base, "linked");
    const shared = join(base, "shared");
    mkdirSync(project);
    mkdirSync(join(shared, "skills"), { recursive: true });
    writeFileSync(join(shared, "oma-config.yaml"), "language: en\n");
    symlinkSync(shared, join(project, ".agents"), "junction");
    const start = (mode?: string) =>
      resolveCodexAutoApproveArgs(undefined, {
        workspace: project,
        env: { OMA_CODEX_SANDBOX: mode },
        home,
      });

    start("read-only");
    start("danger-full-access");
    expect(warn).not.toHaveBeenCalled();
    start();
    expect(warn).toHaveBeenCalledExactlyOnceWith(
      expect.stringContaining(`${join(project, ".agents")} is a link`),
    );
  });

  it("grants existing writable roots with --add-dir", () => {
    mkdirSync(join(home, ".npm"));
    mkdirSync(join(home, ".bun", "install", "cache"), { recursive: true });
    mkdirSync(join(home, ".oma"));
    const args = resolveCodexAutoApproveArgs(undefined, { env, home });
    expect(args.slice(0, SANDBOX_PREFIX.length)).toEqual(SANDBOX_PREFIX);
    expect(args.slice(SANDBOX_PREFIX.length)).toEqual([
      "--add-dir",
      join(home, ".oma"),
      "--add-dir",
      join(home, ".bun", "install", "cache"),
      "--add-dir",
      join(home, ".npm"),
    ]);
  });

  it("opens the project only when it runs in the sandbox", () => {
    const workspace = join(base, "repo");
    mkdirSync(workspace);
    for (const mode of ["read-only", "danger-full-access"])
      resolveCodexAutoApproveArgs(undefined, {
        workspace,
        env: { OMA_CODEX_SANDBOX: mode },
        home,
      });
    expect(existsSync(join(workspace, ".agents"))).toBe(false);

    const args = resolveCodexAutoApproveArgs(undefined, {
      workspace,
      env,
      home,
    });
    for (const dir of outputDirs(workspace))
      expect(args[args.indexOf(dir) - 1]).toBe("--add-dir");
  });
});

describe("codexWritableRoots", () => {
  let base: string;
  let home: string;

  beforeEach(() => {
    base = realpathSync(mkdtempSync(join(tmpdir(), "oma-codex-roots-")));
    home = join(base, "home");
    mkdirSync(home);
  });

  afterEach(() => {
    rmSync(base, { recursive: true, force: true });
  });

  it("skips missing cache directories", () => {
    expect(codexWritableRoots({ env: {}, home })).toEqual([join(home, ".oma")]);
  });

  it("creates a missing OMA state home so the first state write is granted", () => {
    const stateHome = join(base, "fresh-state");
    expect(existsSync(stateHome)).toBe(false);
    expect(
      codexWritableRoots({ env: { OMA_STATE_HOME: stateHome }, home }),
    ).toEqual([stateHome]);
    expect(statSync(stateHome).isDirectory()).toBe(true);
  });

  // Windows does not store POSIX mode bits.
  it("creates the missing OMA state home privately", {
    skip: process.platform === "win32",
  }, () => {
    const stateHome = join(base, "fresh-state");
    codexWritableRoots({ env: { OMA_STATE_HOME: stateHome }, home });
    expect(statSync(stateHome).mode & 0o777).toBe(0o700);
  });

  it("uses an absolute OMA_STATE_HOME and rejects a relative one", () => {
    const stateHome = join(base, "state");
    mkdirSync(stateHome);
    mkdirSync(join(home, ".oma"));
    expect(
      codexWritableRoots({ env: { OMA_STATE_HOME: stateHome }, home }),
    ).toEqual([stateHome]);
    expect(() =>
      codexWritableRoots({ env: { OMA_STATE_HOME: "relative/state" }, home }),
    ).toThrow("OMA_STATE_HOME");
  });

  it("grants custom OMA_HOME when profiles have no separate override", () => {
    const root = join(base, "oma-home");
    expect(codexWritableRoots({ env: { OMA_HOME: root }, home })).toEqual([
      root,
    ]);
    expect(existsSync(root)).toBe(true);
  });

  /** A project with OMA in it, and a workspace below its root. */
  const createProject = () => {
    const project = join(base, "repo");
    const workspace = join(project, "apps", "api");
    mkdirSync(workspace, { recursive: true });
    mkdirSync(join(project, ".agents"));
    writeFileSync(
      join(project, ".agents", "oma-config.yaml"),
      "language: en\n",
    );
    return { project, workspace };
  };

  it("creates and grants the folders in .agents that an agent writes to", () => {
    const { project } = createProject();
    expect(codexWritableRoots({ workspace: project, env: {}, home })).toEqual([
      ...outputDirs(project),
      join(home, ".oma"),
    ]);
    for (const dir of outputDirs(project))
      expect(statSync(dir).isDirectory()).toBe(true);
  });

  it("grants the project root when the workspace is a subdirectory", () => {
    const { project, workspace } = createProject();
    expect(codexWritableRoots({ workspace, env: {}, home })).toEqual([
      project,
      ...outputDirs(project),
      join(home, ".oma"),
    ]);
  });

  it("does not repeat a root that another one covers", () => {
    const { project, workspace } = createProject();
    const roots = (stateHome: string) =>
      codexWritableRoots({
        workspace,
        env: { OMA_STATE_HOME: stateHome },
        home,
      });
    const granted = [project, ...outputDirs(project)];
    expect(roots(join(workspace, ".oma-state"))).toEqual(granted);
    expect(roots(join(project, ".oma-state"))).toEqual(granted);
    expect(roots(join(project, ".agents", "state", "home"))).toEqual(granted);
    // The project root does not cover the rest of its `.agents`.
    const inAgents = join(project, ".agents", "home");
    expect(roots(inAgents)).toEqual([...granted, inAgents]);
  });

  // Codex refuses every command when a writable root has a link in its path.
  it("grants the real folder behind a link", () => {
    const { project } = createProject();
    const elsewhere = join(base, "elsewhere");
    for (const [link, target] of [
      [join(project, ".agents", "results"), "results"],
      [join(home, ".oma"), "oma"],
      [join(home, ".cache"), "cache"],
    ] as const) {
      mkdirSync(join(elsewhere, target), { recursive: true });
      symlinkSync(join(elsewhere, target), link, "junction");
    }
    expect(codexWritableRoots({ workspace: project, env: {}, home })).toEqual([
      join(elsewhere, "results"),
      join(project, ".agents", "state"),
      join(elsewhere, "oma"),
      join(elsewhere, "cache"),
    ]);
  });

  it("grants the real project when the workspace is given through a link", () => {
    const { project, workspace } = createProject();
    const link = join(base, "link");
    symlinkSync(project, link, "junction");
    const roots = (path: string) =>
      codexWritableRoots({ workspace: path, env: {}, home });
    expect(roots(link)).toEqual(roots(project));
    expect(roots(join(link, "apps", "api"))).toEqual(roots(workspace));
  });

  it("grants the common git directory of a linked worktree", () => {
    const commonGit = join(base, "main", ".git");
    const worktreeGitDir = join(commonGit, "worktrees", "wt");
    mkdirSync(worktreeGitDir, { recursive: true });
    writeFileSync(join(worktreeGitDir, "commondir"), "../..\n");
    const worktree = join(base, "wt");
    mkdirSync(join(worktree, ".agents"), { recursive: true });
    writeFileSync(join(worktree, ".git"), `gitdir: ${worktreeGitDir}\n`);
    expect(codexWritableRoots({ workspace: worktree, env: {}, home })).toEqual([
      ...outputDirs(worktree),
      commonGit,
      join(home, ".oma"),
    ]);
  });

  it("grants a submodule's external git directory", () => {
    const moduleGitDir = join(base, "super", ".git", "modules", "lib");
    mkdirSync(moduleGitDir, { recursive: true });
    const submodule = join(base, "super", "lib");
    mkdirSync(submodule, { recursive: true });
    writeFileSync(join(submodule, ".git"), "gitdir: ../.git/modules/lib\n");
    expect(codexWritableRoots({ workspace: submodule, env: {}, home })).toEqual(
      [...outputDirs(submodule), moduleGitDir, join(home, ".oma")],
    );
  });
});
