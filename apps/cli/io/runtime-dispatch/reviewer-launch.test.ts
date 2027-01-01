import { execFileSync } from "node:child_process";
import {
  mkdirSync,
  mkdtempSync,
  realpathSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
  hasReviewMode,
  reviewerEnv,
  reviewerGap,
  reviewerLaunch,
} from "./reviewer-launch.js";

/** What the CLIs would print; no test starts one. */
const says = vi.hoisted(() => ({ version: "", servers: "" }));

vi.mock("node:child_process", async (original) => {
  const real = await original<typeof import("node:child_process")>();
  const answer = (command: string, args: string[], options: object) => {
    if (command === "git") return real.execFileSync(command, args, options);
    const isVersion =
      args[0] === "--version" ||
      (args[2] === "/c" && Boolean(args[3]?.includes("--version")));
    return isVersion ? says.version : says.servers;
  };
  return { ...real, execFileSync: vi.fn(answer) };
});

const VENDORS = ["codex", "claude", "qwen", "grok"];
const platform = Object.getOwnPropertyDescriptor(process, "platform");

let project: string;

const git = (cwd: string, ...args: string[]) =>
  execFileSync("git", args, { cwd, encoding: "utf-8" });

function useProvider(name: string) {
  mkdirSync(join(project, ".agents"), { recursive: true });
  writeFileSync(
    join(project, ".agents/oma-config.yaml"),
    `providers:\n  code_intelligence: ${name}\n`,
  );
}

function setPlatform(value: NodeJS.Platform) {
  Object.defineProperty(process, "platform", { ...platform, value });
}

const launchArgs = (vendor: string, cwd = project) =>
  reviewerLaunch(vendor, vendor, cwd).args;

/** The value after each `flag`. */
const valuesOf = (args: string[], flag: string) =>
  args.flatMap((arg, at) => (arg === flag ? [args[at + 1] ?? ""] : []));

beforeEach(() => {
  project = realpathSync(mkdtempSync(join(tmpdir(), "oma-reviewer-")));
  git(project, "init", "-q");
  // Git answers with forward slashes on every system.
  project = git(project, "rev-parse", "--show-toplevel").trim();
  useProvider("oma-code");
  says.version = "99.0.0";
  says.servers = "[]";
  setPlatform("linux");
});

afterEach(() => {
  vi.unstubAllEnvs();
  if (platform) Object.defineProperty(process, "platform", platform);
  rmSync(project, { recursive: true, force: true });
});

describe("reviewerLaunch", () => {
  it.each(["antigravity", "toString", "__proto__"])(
    "knows no review mode of %s",
    (vendor) => {
      expect(hasReviewMode(vendor)).toBe(false);
      expect(() => launchArgs(vendor)).toThrow("has no review mode");
    },
  );

  it.each(VENDORS)(
    "starts %s without an option that approves everything",
    (vendor) => {
      expect(hasReviewMode(vendor)).toBe(true);
      expect(launchArgs(vendor).join(" ")).not.toMatch(
        /yolo|full-auto|bypass|skip-permissions|always-approve|danger/i,
      );
    },
  );

  it.each([
    ["codex", "codex-cli 0.162.9", "Codex 0.163.0"],
    ["claude", "2.1.322 (Claude Code)", "Claude Code 2.1.323"],
    ["qwen", "0.21.4", "Qwen Code 0.21.5"],
    ["grok", "grok 1.0.113 (d45bc0d81417)", "Grok 1.0.114"],
    // The installer's Grok also has a number of its own.
    ["grok", "grok 2.0.9 (d45bc0d81417, public 1.0.113)", "Grok 1.0.114"],
    ["claude", "no version here", "Claude Code 2.1.323"],
  ])("refuses %s when it says %j", (vendor, version, needed) => {
    says.version = `${version}\n`;

    expect(() => launchArgs(vendor)).toThrow(
      `needs ${needed} or later, and \`${vendor} --version\` says "${version}". Update it first.`,
    );
  });

  it.each([
    ["codex", "codex-cli 0.163.0"],
    ["claude", "2.1.323 (Claude Code)"],
    ["qwen", "0.21.5"],
    ["grok", "grok 1.0.114 (d45bc0d81417)"],
    ["grok", "grok 2.0.12 (d45bc0d81417, public 1.0.114) [unified]"],
  ])("starts %s when it says %j", (vendor, version) => {
    says.version = version;

    expect(launchArgs(vendor)).not.toHaveLength(0);
  });

  it("starts no review without an answer of the CLI", () => {
    vi.mocked(execFileSync).mockImplementationOnce(() => {
      throw Object.assign(new Error("Command failed"), {
        stderr: "error: unreadable settings\n",
      });
    });
    expect(() => launchArgs("claude")).toThrow(
      "No review without `claude --version`, which failed: error: unreadable settings",
    );

    says.servers = "No servers";
    expect(() => launchArgs("codex")).toThrow(
      /^No review without `codex mcp list --json .*`, which failed: .*JSON/,
    );
  });

  it("ends a CLI that does not answer, also when it ignores SIGTERM", () => {
    launchArgs("codex");

    const limit = { timeout: 30_000, killSignal: "SIGKILL" };
    expect(execFileSync).toHaveBeenCalledWith(
      "codex",
      ["--version"],
      expect.objectContaining(limit),
    );
    expect(execFileSync).toHaveBeenCalledWith(
      "codex",
      expect.arrayContaining(["mcp", "list"]),
      expect.objectContaining(limit),
    );
  });

  it("opens the whole repository to a review of a subfolder", () => {
    const folder = join(project, "packages", "web");
    mkdirSync(folder, { recursive: true });

    expect(valuesOf(launchArgs("claude", folder), "--add-dir")).toEqual([
      project,
    ]);
    expect(
      valuesOf(launchArgs("qwen", folder), "--include-directories"),
    ).toEqual([project]);
  });

  it("closes the repository and its Git data for the commands of claude", () => {
    git(project, "config", "user.name", "t");
    git(project, "config", "user.email", "t@example.com");
    git(project, "commit", "-q", "--allow-empty", "-m", "first");
    const worktree = `${project}/linked`;
    git(project, "worktree", "add", "-q", worktree);

    for (const folder of [project, worktree]) {
      const [settings = ""] = valuesOf(
        launchArgs("claude", folder),
        "--settings",
      );
      expect(JSON.parse(settings).sandbox).toEqual({
        enabled: true,
        autoAllowBashIfSandboxed: true,
        allowUnsandboxedCommands: false,
        // A linked worktree keeps its commits in the main checkout.
        filesystem: { denyWrite: [folder, `${project}/.git`] },
      });
    }
  });

  it("has no sandbox for claude and grok on Windows, and says so", () => {
    expect(VENDORS.map(reviewerGap)).toEqual(VENDORS.map(() => undefined));

    setPlatform("win32");

    expect(VENDORS.filter(reviewerGap)).toEqual(["claude", "grok"]);
    // Claude's settings would refuse every PowerShell command there.
    expect(launchArgs("claude")).not.toContain("--settings");
    expect(valuesOf(launchArgs("grok"), "--allow")).not.toContain("Bash");
    expect(valuesOf(launchArgs("grok"), "--allow")).toEqual(
      expect.arrayContaining(["Bash(git diff *)", "Bash(git status *)"]),
    );
  });

  it("invokes .cmd npm shims through cmd.exe /d /s /c on Windows", () => {
    const bin = join(project, "npm-bin");
    mkdirSync(bin, { recursive: true });
    const shim = join(bin, "codex.cmd");
    writeFileSync(shim, "@echo off\r\n");
    setPlatform("win32");
    vi.stubEnv("PATH", bin);
    vi.stubEnv("PATHEXT", ".COM;.EXE;.BAT;.CMD");
    vi.stubEnv("ComSpec", "C:\\Windows\\System32\\cmd.exe");
    vi.mocked(execFileSync).mockClear();

    launchArgs("codex");

    expect(execFileSync).toHaveBeenCalledWith(
      "C:\\Windows\\System32\\cmd.exe",
      ["/d", "/s", "/c", `""${shim}" ^^^"--version^^^""`],
      expect.objectContaining({
        windowsVerbatimArguments: true,
        windowsHide: true,
      }),
    );
    expect(execFileSync).toHaveBeenCalledWith(
      "C:\\Windows\\System32\\cmd.exe",
      [
        "/d",
        "/s",
        "/c",
        expect.stringContaining(`"${shim}" ^^^"mcp^^^" ^^^"list^^^"`),
      ],
      expect.objectContaining({
        windowsVerbatimArguments: true,
        windowsHide: true,
      }),
    );
  });
});

describe("the MCP tools of a reviewer", () => {
  const tools = [
    "code_search",
    "code_files",
    "code_symbols",
    "code_body",
    "code_definition",
    "code_references",
    "code_diagnostics",
    "code_status",
  ];
  const server = { command: "oma-code", args: ["mcp"] };

  it("are those of the code provider that only read", () => {
    const claude = launchArgs("claude");
    expect(valuesOf(claude, "--allowedTools")).toEqual([
      tools.map((tool) => `mcp__oma-code__${tool}`).join(","),
    ]);
    expect(
      valuesOf(claude, "--mcp-config").map((it) => JSON.parse(it)),
    ).toEqual([{ mcpServers: { "oma-code": server } }]);
    expect(claude).toContain("--strict-mcp-config");

    const qwen = launchArgs("qwen");
    expect(valuesOf(qwen, "--allowed-mcp-server-names")).toEqual(["oma-code"]);
    expect(valuesOf(qwen, "--mcp-config").map((it) => JSON.parse(it))).toEqual([
      {
        mcpServers: {
          "oma-code": { ...server, trust: true, includeTools: tools },
        },
      },
    ]);

    expect(valuesOf(launchArgs("grok"), "--allow")).toEqual([
      "Bash",
      ...tools.map((tool) => `MCPTool(oma-code__${tool})`),
    ]);
    for (const vendor of VENDORS)
      expect(reviewerLaunch(vendor, vendor, project).env).toEqual({});
  });

  it.each(["gortex", "serena"])(
    "opens native search for %s in isolated reviews",
    (provider) => {
      useProvider(provider);

      const claude = launchArgs("claude");
      expect(claude).toContain("--strict-mcp-config");
      expect(claude).not.toContain("--mcp-config");
      expect(claude).not.toContain("--allowedTools");
      const qwen = launchArgs("qwen");
      expect(valuesOf(qwen, "--allowed-mcp-server-names")).toEqual(["none"]);
      expect(qwen).not.toContain("--mcp-config");
      const grok = launchArgs("grok");
      expect(valuesOf(grok, "--disallowed-tools")[0]).toMatch(
        /,use_tool,CallMcpTool$/,
      );
      expect(grok.join(" ")).not.toContain("MCPTool");

      const open = { OMA_CODE_INTELLIGENCE_UNAVAILABLE: "1" };
      expect(reviewerEnv(project)).toEqual(open);
      for (const vendor of VENDORS)
        expect(reviewerLaunch(vendor, vendor, project).env).toEqual(open);
    },
  );

  it("leave out every server that codex has listed", () => {
    says.servers = '[{"name":"my notes"},{"name":"oma-code"}]';
    const off = ["--disable", "apps", "--disable", "plugins"];

    const code = `"oma-code"={command="oma-code",args=["mcp"],enabled_tools=${JSON.stringify(tools)}}`;
    expect(launchArgs("codex")).toEqual([
      "-c",
      'sandbox_mode="read-only"',
      ...off,
      "-c",
      `mcp_servers={"my notes"={enabled=false},${code}}`,
    ]);

    useProvider("gortex");
    expect(launchArgs("codex").at(-1)).toBe(
      'mcp_servers={"my notes"={enabled=false},"oma-code"={enabled=false}}',
    );
    says.servers = "[]";
    expect(launchArgs("codex").slice(-4)).toEqual(off);
  });

  it("leave out every other server of grok", () => {
    const denied = valuesOf(launchArgs("grok"), "--deny").flatMap((rule) => {
      const [, glob] = /^MCPTool\((.*)\)$/.exec(rule) ?? [];
      return glob
        ? new RegExp(`^${glob.replace("[!", "[^").replace("*", ".*")}$`)
        : [];
    });
    const isDenied = (tool: string) => denied.some((it) => it.test(tool));

    for (const other of ["notes", "oma-notes", "oma-codex", "oma_x", "o", "z"])
      expect([other, isDenied(`${other}__run`)]).toEqual([other, true]);
    // Grok also compares the second spelling with a deny rule.
    for (const spelling of ["oma-code__code_search", "oma__code-code_search"])
      expect([spelling, isDenied(spelling)]).toEqual([spelling, false]);
  });
});
