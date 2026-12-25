/**
 * Pure in-process tests for the code-intelligence-guard handler's `run()` —
 * no subprocess spawn. The guard denies native code search (Grep / Glob tools
 * and recursive shell search) while a code-intelligence provider is
 * configured, and fails open everywhere else.
 */

import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, sep } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
  detectNativeSearchCommand,
  run,
} from "../../.agents/hooks/core/code-intelligence-guard.ts";
import {
  clearCodeIntelligenceUnavailable,
  recordCodeIntelligenceUnavailable,
  UNAVAILABLE_TTL_MS,
} from "../../.agents/hooks/core/code-intelligence-unavailable.ts";
import { resolveHookConfig } from "../commands/hook/hook-config.js";
import { placeOmaCode } from "./fake-oma-code.js";

let projectDir: string;
let externalDir: string;

function writeConfig(yaml: string, file = "oma-config.yaml"): void {
  mkdirSync(join(projectDir, ".agents"), { recursive: true });
  writeFileSync(join(projectDir, ".agents", file), yaml);
}

function runTool(toolName: string, toolInput: Record<string, unknown> = {}) {
  return run(
    { kind: "pre_tool", toolName, toolInput, cwd: projectDir },
    {
      vendor: "claude",
      cwd: projectDir,
      config: resolveHookConfig(projectDir).config,
    },
  );
}

function runShell(command: string, toolName = "Bash") {
  return runTool(toolName, { command });
}

beforeEach(() => {
  projectDir = mkdtempSync(join(tmpdir(), "oma-ci-guard-"));
  externalDir = mkdtempSync(join(tmpdir(), "oma-ci-external-"));
  vi.stubEnv("OMA_HOME", join(externalDir, "oma-home"));
});

afterEach(() => {
  vi.unstubAllEnvs();
  rmSync(projectDir, { recursive: true, force: true });
  rmSync(externalDir, { recursive: true, force: true });
});

describe("detectNativeSearchCommand — shell command classification", () => {
  it.each([
    ["rg foo cli", "rg"],
    ["rg -n 'foo bar' .", "rg"],
    ["ag pattern src", "ag"],
    ["fd -e ts hook", "fd"],
    ["grep -r foo .", "grep"],
    ["grep -rn foo cli", "grep"],
    ["grep -Rin foo cli", "grep"],
    ["grep --recursive foo .", "grep"],
    ["egrep -r 'a|b' src", "egrep"],
    ["find . -name '*.ts'", "find"],
    ["find cli -type d -iname '*hook*'", "find"],
    ["find . -path '*/hooks/*'", "find"],
    ["git grep -n foo", "git grep"],
    ["cd /repo && rg foo", "rg"],
    ["ls; grep -r foo src", "grep"],
    ["FOO=1 rg foo", "rg"],
    ["/usr/bin/grep -r foo .", "grep"],
    ["sudo rg foo", "rg"],
    ["env -i rg foo", "rg"],
    // A pipe does not make these filters.
    ["git ls-files | rg api src", "rg"],
    ["git ls-files | rg -e api src", "rg"],
    ['git ls-files | rg "<div" src', "rg"],
    ["echo | rg --files", "rg"],
    ["git ls-files | fd api", "fd"],
    ["cat a.txt | grep -r foo", "grep"],
    ["ls || rg foo", "rg"],
    ["rg --version && rg foo", "rg"],
    // A shell runs what it reads.
    ["bash <<'E'\ngrep -r foo .\nE", "grep"],
  ])("flags %s", (command, expected) => {
    expect(detectNativeSearchCommand(command)).toBe(expected);
  });

  it.each([
    "cat file.ts",
    "ls -la src",
    "grep foo file.ts",
    "grep -n foo file.ts",
    "cat log.txt | grep ERROR",
    "ps aux | grep node",
    "git status | grep modified",
    "find . -type d",
    "find . -maxdepth 1 -type f",
    "git diff",
    "git log --grep=fix",
    "bun run test",
    "echo rg",
    "npm install ripgrep",
    "git ls-files | rg api",
    "cat src/a.ts | rg api",
    "git ls-files | rg -i -C 3 'a|b' 2>&1 | head",
    "git ls-files | rg api > out.txt",
    "bun run lint 2>&1 | rg -v -e warning",
    "rg --version",
    "fd --help",
    // The block is input: its lines are no commands.
    "cat > x <<'E'\ngrep -r foo .\nE",
  ])("passes %s", (command) => {
    expect(detectNativeSearchCommand(command)).toBeNull();
  });
});

describe("code-intelligence-guard run() — serena configured", () => {
  beforeEach(() => {
    writeConfig("providers:\n  code_intelligence: serena\n");
  });

  it("denies the native Grep tool and points at Serena REPL searches", async () => {
    const result = await runTool("Grep", { pattern: "foo" });
    expect(result?.type).toBe("block");
    const reason = (result as { reason: string }).reason;
    expect(reason).toContain("`serena_repl`");
    expect(reason).toContain("`s.fs.search_for_pattern`");
    expect(reason).toContain("`s.lsp.find_symbol`");
    expect(reason).toContain("Serena");
    expect(reason).toContain("ignored paths");
    expect(reason).toContain("outside this project");
    expect(reason).toContain("git ls-files");
    expect(reason).toContain("grep -n");
  });

  it("denies the native Glob tool and points at Serena REPL file lookup", async () => {
    const result = await runTool("Glob", { pattern: "**/*.ts" });
    expect(result?.type).toBe("block");
    const reason = (result as { reason: string }).reason;
    expect(reason).toContain("`serena_repl`");
    expect(reason).toContain("`s.fs.find_file`");
  });

  it("denies antigravity run_command recursive search via CommandLine", async () => {
    const result = await runTool("run_command", {
      CommandLine: "rg foo cli",
    });
    expect(result?.type).toBe("block");
    expect((result as { reason: string }).reason).toContain(
      "shell search `rg`",
    );
  });

  it("denies recursive shell search across shell tool names", async () => {
    for (const tool of ["Bash", "run_shell_command", "Shell", "execute_bash"]) {
      const result = await runShell("rg foo cli", tool);
      expect(result?.type, tool).toBe("block");
      const reason = (result as { reason: string }).reason;
      expect(reason).toContain("`rg`");
      expect(reason).toContain("`serena_repl`");
      expect(reason).toContain("`s.fs.search_for_pattern`");
      expect(reason).toContain("`s.fs.find_file`");
    }
  });

  it.each([
    "rg foo EXT/repo 2>/dev/null",
    "grep -rn foo EXT/repo 2>&1 | head -20",
    "rg foo EXT/repo &>/dev/null",
    "cd EXT/repo && rg foo src",
    "cd EXT/repo && grep -rn foo src 2>/dev/null | head",
    "rg -C 3 foo EXT/repo",
    "rg foo $HOME",
    // biome-ignore lint/suspicious/noTemplateCurlyInString: a literal shell expansion
    "rg foo ${HOME}",
  ])(
    "does not block an external search over shell syntax: %s",
    async (command) => {
      mkdirSync(join(externalDir, "repo", "src"), { recursive: true });
      const external = externalDir.split(sep).join("/");
      expect(await runShell(command.replace("EXT", external))).toBeNull();
    },
  );

  it.each([
    "rg foo cli 2>/dev/null",
    "rg foo /tmp > out.txt",
    "rg -C 3 /api/users",
    "rg foo $(git rev-parse --show-toplevel)",
    "git grep foo",
    "cd cli && rg foo .",
    "cd - && rg foo src",
  ])("still blocks project or unresolvable searches: %s", async (command) => {
    expect((await runShell(command))?.type).toBe("block");
  });

  it("allows a search of named files, not of a folder", async () => {
    mkdirSync(join(projectDir, "src"), { recursive: true });
    writeFileSync(join(projectDir, "src/a.ts"), "api\n");
    writeFileSync(join(projectDir, "src/b.ts"), "api\n");
    expect(await runShell("rg api src/a.ts")).toBeNull();
    expect(await runShell("rg -n api src/a.ts src/b.ts")).toBeNull();
    expect(await runShell("cd src && rg api a.ts")).toBeNull();
    expect(await runShell("rg api src/a.ts | rg -v test")).toBeNull();
    expect((await runShell("rg api src"))?.type).toBe("block");
    expect((await runShell("rg api src/a.ts src"))?.type).toBe("block");
    expect((await runShell("rg api --ignore-file src/a.ts"))?.type).toBe(
      "block",
    );
  });

  it("allows non-search shell commands and non-recursive grep", async () => {
    expect(await runShell("cat cli/cli.ts")).toBeNull();
    expect(await runShell("git status | grep modified")).toBeNull();
    expect(await runShell("grep -n foo cli/cli.ts")).toBeNull();
  });

  it("ignores tools outside the search / shell set", async () => {
    expect(await runTool("Read", { file_path: "/x" })).toBeNull();
    expect(await runTool("Edit", { file_path: "/x" })).toBeNull();
    expect(await runTool("mcp__serena__serena_repl", {})).toBeNull();
  });

  it("ignores non pre_tool events", async () => {
    expect(
      await run(
        { kind: "prompt", prompt: "rg foo", cwd: projectDir },
        {
          vendor: "claude",
          cwd: projectDir,
          config: resolveHookConfig(projectDir).config,
        },
      ),
    ).toBeNull();
  });
});

describe("code-intelligence-guard run() — oma-code configured", () => {
  beforeEach(() => {
    writeConfig("providers:\n  code_intelligence: oma-code\n");
  });

  it.each([
    ["Grep", () => runTool("Grep", { pattern: "foo" }), "`code_search`"],
    ["Glob", () => runTool("Glob", { pattern: "**/*.ts" }), "`code_files`"],
    ["a shell search", () => runShell("rg foo cli"), "`code_search`"],
  ])("names the tool that replaces %s", async (_kind, search, tool) => {
    placeOmaCode(join(externalDir, "oma-home"));
    const result = await search();
    expect(result?.type).toBe("block");
    const { reason } = result as { reason: string };
    expect(reason).toContain(tool);
    expect(reason).toContain("oma-code");
    expect(reason).not.toContain("Serena");
  });

  it("lets native search pass while the program is not installed", async () => {
    expect(await runTool("Grep", { pattern: "foo" })).toBeNull();
    expect(await runShell("rg foo cli")).toBeNull();
  });
});

describe("code-intelligence-guard run() — gating", () => {
  it("fails open when no provider is configured", async () => {
    expect(await runTool("Grep", { pattern: "foo" })).toBeNull();
    expect(await runShell("rg foo")).toBeNull();
  });

  it("detects serena via .serena/project.yml", async () => {
    mkdirSync(join(projectDir, ".serena"), { recursive: true });
    writeFileSync(join(projectDir, ".serena", "project.yml"), "name: t\n");
    expect((await runTool("Grep", { pattern: "foo" }))?.type).toBe("block");
  });

  it("names Gortex when it is the provider", async () => {
    writeConfig("providers:\n  code_intelligence: gortex\n");
    const result = await runTool("Grep", { pattern: "foo" });
    expect(result?.type).toBe("block");
    expect((result as { reason: string }).reason).toContain("Gortex");
  });

  it("is disabled by providers.code_intelligence_guard: off", async () => {
    writeConfig(
      "providers:\n  code_intelligence: serena\n  code_intelligence_guard: off\n",
    );
    expect(await runTool("Grep", { pattern: "foo" })).toBeNull();
    expect(await runShell("rg foo")).toBeNull();
  });

  it("lets oma-config.local.yaml turn the guard off", async () => {
    writeConfig("providers:\n  code_intelligence: serena\n");
    writeConfig(
      "providers:\n  code_intelligence_guard: off\n",
      "oma-config.local.yaml",
    );
    expect(await runTool("Grep", { pattern: "foo" })).toBeNull();
  });

  it("fails open when provider unavailability marker is active and re-enables after clear or TTL", async () => {
    writeConfig("providers:\n  code_intelligence: serena\n");

    recordCodeIntelligenceUnavailable(projectDir, "gortex", "other provider");
    expect((await runTool("Grep", { pattern: "foo" }))?.type).toBe("block");

    recordCodeIntelligenceUnavailable(projectDir, "serena", "daemon crashed");
    expect(await runTool("Grep", { pattern: "foo" })).toBeNull();
    expect(await runTool("Glob", { pattern: "**/*.ts" })).toBeNull();
    expect(await runShell("rg foo cli")).toBeNull();

    clearCodeIntelligenceUnavailable(projectDir, "serena");
    expect((await runTool("Grep", { pattern: "foo" }))?.type).toBe("block");

    recordCodeIntelligenceUnavailable(
      projectDir,
      "serena",
      "stale failure",
      Date.now() - UNAVAILABLE_TTL_MS - 1_000,
    );
    expect((await runTool("Grep", { pattern: "foo" }))?.type).toBe("block");
  });

  it("fails open when OMA_CODE_INTELLIGENCE_UNAVAILABLE=1 is set", async () => {
    writeConfig("providers:\n  code_intelligence: serena\n");
    vi.stubEnv("OMA_CODE_INTELLIGENCE_UNAVAILABLE", "1");
    expect(await runTool("Grep", { pattern: "foo" })).toBeNull();
    expect(await runShell("rg foo cli")).toBeNull();
  });
});

describe("code-intelligence-guard run() — excluded search scope", () => {
  beforeEach(() => {
    writeConfig("providers:\n  code_intelligence: serena\n");
    mkdirSync(join(projectDir, ".serena"));
    writeFileSync(
      join(projectDir, ".serena/project.yml"),
      "ignore_all_files_in_gitignore: true\nignored_paths:\n  - third-party/\n  - '**/custom-env/**'\n  # reference\n  - \"/vendor/**\"\nname: t\n",
    );
    execFileSync("git", ["init", "-q", projectDir]);
    writeFileSync(join(projectDir, ".gitignore"), "node_modules/\n.venv/\n");
    for (const path of [
      "node_modules/pkg",
      ".venv/lib",
      "third-party/ours",
      "third-party/external",
      "packages/custom-env",
      "vendor/lib",
      "src",
    ]) {
      mkdirSync(join(projectDir, path), { recursive: true });
      writeFileSync(join(projectDir, path, "file.ts"), "");
    }
  });

  it.each([
    "rg foo node_modules/pkg",
    "rg -n 'foo|bar' .venv/lib",
    "rg --glob '*.ts' foo third-party",
    "rg -e foo -e bar third-party node_modules",
    "rg --files node_modules",
    "grep -Rin foo .venv",
    "find third-party -name '*.ts'",
    "fd -e py foo node_modules/pkg",
    "rg foo vendor/lib",
    "grep -rn foo --include '*.ts' .venv",
    "rg foo node_modules | head -20",
    "rg foo node_modules && rg bar third-party",
    "cd packages && rg foo ../node_modules",
  ])("allows searches confined to excluded roots: %s", async (command) => {
    expect(await runShell(command)).toBeNull();
  });

  it.each(["Grep", "Glob"])("allows %s with an excluded path", async (tool) => {
    expect(
      await runTool(tool, { path: "third-party", pattern: "foo" }),
    ).toBeNull();
    expect(
      await runTool(tool, {
        path: join(projectDir, "node_modules/pkg"),
        pattern: "foo",
      }),
    ).toBeNull();
  });

  it("allows an anchored Glob pattern below an excluded root", async () => {
    expect(
      await runTool("Glob", { pattern: "node_modules/**/*.ts" }),
    ).toBeNull();
  });

  it.each([
    "rg node_modules src",
    "rg foo node_modules src",
    "rg foo node_modules && rg bar src",
    "rg foo src | grep node_modules",
    "rg -g node_modules foo src",
    "rg -e node_modules src",
    "rg -f node_modules/patterns src",
    "rg foo node_modules/../src",
    "rg foo node_modules-other",
    "rg foo uv",
    "rg foo packages/custom-env",
    "rg foo",
    "rg --files",
    "grep -rE foo src node_modules",
    "fd -f foo src node_modules",
    "find . -path '*/node_modules/*'",
  ])("keeps project searches guarded: %s", async (command) => {
    expect((await runShell(command))?.type).toBe("block");
  });

  it("does not treat a content pattern as a search path", async () => {
    expect((await runTool("Grep", { pattern: "node_modules/foo" }))?.type).toBe(
      "block",
    );
    expect(
      (await runTool("Glob", { pattern: "**/node_modules/*.ts" }))?.type,
    ).toBe("block");
    expect(
      (
        await runTool("Glob", {
          path: "node_modules",
          pattern: "../src/**/*.ts",
        })
      )?.type,
    ).toBe("block");
  });

  it("uses provider configuration, not dependency directory names", async () => {
    writeFileSync(join(projectDir, ".gitignore"), "");
    expect((await runShell("rg foo node_modules"))?.type).toBe("block");
    expect((await runShell("rg foo .venv"))?.type).toBe("block");
  });

  it("recognizes a virtualenv's own gitignore instead of its directory name", async () => {
    writeFileSync(join(projectDir, ".gitignore"), "");
    mkdirSync(join(projectDir, "python-env"));
    writeFileSync(
      join(projectDir, "python-env/.gitignore"),
      "# Created by uv\n*\n",
    );
    expect(await runShell("rg --hidden --no-ignore foo python-env")).toBeNull();
    writeFileSync(join(projectDir, "python-env/.gitignore"), "*\n!ours.py\n");
    writeFileSync(join(projectDir, "python-env/ours.py"), "");
    expect((await runShell("rg foo python-env"))?.type).toBe("block");
  });

  it.each([
    'ignored_paths: ["third-party/", "!third-party/ours/"]\n',
    "ignored_paths: *shared\n",
    "ignored_paths: []\nother:\n  - third-party\n",
  ])("does not guess from other Serena rules: %s", async (yaml) => {
    writeFileSync(join(projectDir, ".serena/project.yml"), yaml);
    expect((await runShell("rg foo third-party"))?.type).toBe("block");
  });

  it("reads an inline ignored_paths list", async () => {
    writeFileSync(
      join(projectDir, ".serena/project.yml"),
      "ignored_paths: ['vendor', third-party]\n",
    );
    expect(await runShell("rg foo third-party vendor")).toBeNull();
  });

  it("keeps a tracked file in an ignored directory guarded", async () => {
    execFileSync("git", ["add", "-f", "node_modules/pkg/file.ts"], {
      cwd: projectDir,
    });
    expect((await runShell("rg foo node_modules"))?.type).toBe("block");
    expect(await runShell("rg foo .venv")).toBeNull();
  });

  it("honors gitignore re-inclusions", async () => {
    writeFileSync(
      join(projectDir, ".gitignore"),
      "third-party/*\n!third-party/ours/\n",
    );
    writeFileSync(
      join(projectDir, ".serena/project.yml"),
      "ignored_paths: []\n",
    );
    expect((await runShell("rg foo third-party/ours"))?.type).toBe("block");
    expect((await runShell("rg foo third-party"))?.type).toBe("block");
    expect(await runShell("rg foo third-party/external")).toBeNull();
  });

  it("allows explicit paths outside the provider project, including uv caches", async () => {
    const cache = join(externalDir, "uv", "archive-v0");
    mkdirSync(cache, { recursive: true });
    expect(await runShell(`rg foo ${cache.split(sep).join("/")}`)).toBeNull();
    expect(
      await runTool("Grep", { pattern: "foo", path: "/external/packages" }),
    ).toBeNull();
  });
});

describe("code-intelligence-guard run() — input blocks and redirections", () => {
  beforeEach(() => {
    writeConfig("providers:\n  code_intelligence: serena\n");
    mkdirSync(join(projectDir, "src"), { recursive: true });
    mkdirSync(join(externalDir, "d"), { recursive: true });
  });

  function shell(text: string): string {
    return text.replaceAll("EXT", externalDir.split(sep).join("/"));
  }

  it.each([
    // A block is input, so the search behind it stays an external search.
    ["cat > EXT/s.py <<'PY'\nprint(1)\nPY\ngrep -rln \"x y\" EXT"],
    ['cat > EXT/s.py <<PY\nprint(1)\nPY\ngrep -rln "x y" EXT'],
    ['cat > EXT/s.py <<"PY"\nprint(1)\nPY\ngrep -rln "x y" EXT'],
    ['cat > EXT/s.py <<-PY\nprint(1)\n\tPY\ngrep -rln "x y" EXT'],
    // Two blocks in one command.
    [
      "cat > EXT/a <<'A'\nfirst\nA\ncat > EXT/b <<'B'\nsecond\nB\ngrep -rln \"x y\" EXT",
    ],
    // The block only writes a report whose lines look like a search.
    ["cat > EXT/report.md <<'E'\ngrep -r foo src\nE"],
    ["cat > EXT/report.md <<'E'\nrun grep -r foo src to see\nE"],
    // A redirection in a part that is neither the search nor cd.
    ['echo hi > EXT/log.txt; grep -rln "x y" EXT'],
  ])("allows %j", async (text) => {
    expect(await runShell(shell(text))).toBeNull();
  });

  it.each([
    // A project search in front of the block, behind it, or behind a separator.
    ["rg foo src; cat > EXT/s.py <<'PY'\nprint(1)\nPY"],
    ["cat > EXT/s.py <<'PY'\nprint(1)\nPY\nrg foo src"],
    ["cat > EXT/s.py <<'PY'\nprint(1)\nPY\necho hi && rg foo src"],
    ["cat > EXT/s.py <<'PY'\nprint(1)\nPY\necho hi; rg foo src"],
    ["cat > EXT/s.py <<'PY'\nprint(1)\nPY\necho hi | rg foo src"],
    ["cat > x <<'E'\nprint(1)\nE\ncd src && rg foo"],
    // A redirection in the part with the search, or with cd.
    ['grep -rln "x y" EXT > EXT/out.txt'],
    ["cd src > EXT/log && rg foo"],
    // A shell runs what it reads.
    ["bash <<'E'\nrg foo src\nE"],
    ["sh <<'E'\ncd src\nrg foo\nE"],
    // Everything else that makes the guard give up.
    ["cat > EXT/s.py <<'PY'\nprint(1)\nPY\ngrep -rln \"x y\" $EXT"],
    ["cat > EXT/s.py <<'PY'\nprint(1)\nPY\ngrep -rln \"x y\" `pwd`"],
    ["cat > EXT/s.py <<'PY'\nprint(1)\nPY\npushd src && rg foo"],
  ])("still refuses %j", async (text) => {
    expect((await runShell(shell(text)))?.type).toBe("block");
  });
});

it("leaves git-ignored paths to native search with Gortex too", async () => {
  writeConfig("providers:\n  code_intelligence: gortex\n");
  execFileSync("git", ["init", "-q", projectDir]);
  writeFileSync(join(projectDir, ".gitignore"), "build/\n");
  for (const path of ["build", "src"]) {
    mkdirSync(join(projectDir, path));
    writeFileSync(join(projectDir, path, "file.ts"), "");
  }
  expect(await runShell("rg foo build")).toBeNull();
  expect((await runShell("rg foo build src"))?.type).toBe("block");
});
