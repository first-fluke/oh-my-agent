/**
 * Pure in-process tests for the code-intelligence-guard handler's `run()` —
 * no subprocess spawn. While a code-intelligence provider is configured, the
 * guard refuses the Grep / Glob tools and shell commands that only search the
 * project. A command that does other work too runs, with a hint. The guard fails
 * open everywhere else.
 */

import { execFileSync } from "node:child_process";
import {
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, sep } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { run } from "../../../.agents/hooks/core/code-intelligence-guard.ts";
import { resolveHookConfig } from "../commands/hook/hook-config.js";
import { placeOmaCode } from "./fake-oma-code.js";

let projectDir: string;
let externalDir: string;
let omaHome: string;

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

/** What becomes of a command. `EXT` stands for a folder outside of the project. */
async function answer(command: string): Promise<"refused" | "hint" | "runs"> {
  const external = externalDir.split(sep).join("/");
  const result = await runShell(command.replaceAll("EXT", external));
  if (!result) return "runs";
  return result.type === "block" ? "refused" : "hint";
}

/** A project in git with two parts, docs, and folders that git ignores. */
function writeShop(): void {
  writeConfig("providers:\n  code_intelligence: oma-code\n");
  execFileSync("git", ["init", "-q", projectDir]);
  for (const [path, text] of [
    [".gitignore", "node_modules/\ndist/\n"],
    ["web/package.json", "{}"],
    ["web/src/cart.ts", "total"],
    ["api/cart.py", "total"],
    ["docs/cart.md", "total"],
    ["scripts/check.sh", "grep -rn total web"],
    ["node_modules/lib/index.js", "total"],
    ["dist/bundle.js", "total"],
  ] as const) {
    mkdirSync(dirname(join(projectDir, path)), { recursive: true });
    writeFileSync(join(projectDir, path), text);
  }
  mkdirSync(join(externalDir, "logs/app"), { recursive: true });
}

beforeEach(() => {
  projectDir = mkdtempSync(join(tmpdir(), "oma-ci-guard-"));
  externalDir = mkdtempSync(join(tmpdir(), "oma-ci-external-"));
  omaHome = join(externalDir, "oma-home");
  vi.stubEnv("OMA_HOME", omaHome);
  placeOmaCode(omaHome);
});

afterEach(() => {
  vi.unstubAllEnvs();
  rmSync(projectDir, { recursive: true, force: true });
  rmSync(externalDir, { recursive: true, force: true });
});

describe("code-intelligence-guard run() — a search in a shell command", () => {
  beforeEach(writeShop);

  it.each([
    "rg -n total web/src",
    "rg -n 'a total' .",
    "ag total web",
    "fd -e ts cart",
    "rg --files | grep cart",
    "echo | rg --files",
    "grep -rn total docs",
    "grep -Rin total web",
    "grep --recursive total .",
    "egrep -r 'a|b' web",
    "/usr/bin/grep -r total .",
    "find . -name '*.ts' | sort",
    "find web -type d -iname '*src*'",
    "find . -path '*/src/*'",
    "git grep -n total",
    "git -C web --no-pager grep -n total",
    "FOO=1 rg total",
    "sudo rg total",
    "env -i rg total",
    "timeout 10 rg total web",
    // What stands around it only prepares, announces or shows it.
    "cd web && grep -rn total src | head -20",
    "echo web; rg total web; echo api; rg total api | sort | uniq -c",
    "command -v rg >/dev/null && rg total web 2>/dev/null || grep -rn total web",
    "find web -name '*.ts' | xargs -n 1 grep -n total",
    "find web -name '*.ts' -exec grep -l total {} +",
    "rg total web > /dev/null 2>&1",
    // These words do no work.
    'grep -rn total "$(pwd)"',
    'rg total "$PWD/web"',
    "echo $((1 + 2)); rg total web",
    "find -L web -name '*.ts'",
    "find -f EXT/logs -f web -name '*.ts'",
    "find -D stat web -name '*.ts'",
    // In a loop, in a condition, in a group.
    "for d in web api; do grep -rn total $d; done",
    "if grep -rq total web; then echo yes; fi",
    "(cd web && rg total) | head",
    "case $x in a) rg total;; esac",
    // A shell runs what it reads.
    "bash -c 'grep -rn total web'",
    "bash <<'E'\ngrep -r total .\nE",
    "sh <<'E'\ncd web\nrg total\nE",
  ])("refuses a command that only searches: %s", async (command) => {
    expect(await answer(command)).toBe("refused");
  });

  it.each([
    "cd web && npm test && grep -rn total src",
    "grep -rn total web/src; npm test",
    "npm test 2>&1 | tail -5; rg total web",
    "sed -i 's/total/sum/' web/src/cart.ts && grep -rn total web",
    "cat web/package.json; grep -rn total web/src | head",
    "cat > sum.py <<'E'\nprint(1)\nE\npython sum.py; rg -n total api",
    "rg total web; cat > EXT/s.py <<'E'\nprint(1)\nE",
    "echo notes > notes.txt; rg total web",
    "ls || rg total",
    "git ls-files | rg total web",
    "cat web/src/cart.ts | grep -r total",
    // The other search is a legal one, and a refusal would cost it too.
    "rg total node_modules && rg total web",
    // The work stands inside of a word.
    'OUT=$(npm test 2>&1); echo "$OUT" | tail -5; grep -rn total web',
    'echo "$(npm run build)"; rg total web',
    "export X=$(make build) && rg total web",
    '[ "$(npm run lint | wc -l)" -gt 0 ] && rg total web',
    "X=`npm test`; rg total web",
    "n=$((1 + $(npm test | wc -l))); rg total web",
    "X=($(npm test)); rg total web",
    "for f in $(npm run -s list); do echo $f; done; rg total web",
    "echo <(npm test); rg total web",
    "case $(npm test) in ok) rg total web;; esac",
    // Only the shell knows the folder, so it can be in the project.
    'grep -rn total "$(git rev-parse --show-toplevel)"',
    "ls; pushd $UNKNOWN_FOLDER && rg total",
  ])("lets it run with a hint when it does more: %s", async (command) => {
    expect(await answer(command)).toBe("hint");
  });

  it.each([
    "cat web/src/cart.ts",
    "ls -la web",
    "git diff",
    "find . -type d",
    "find . -maxdepth 1 -type f",
    "npm install ripgrep",
    "rg --version",
    "fd --help",
    "command -v rg",
    // A filter on what a program or a file gives.
    "git log --oneline | grep total",
    "npm test 2>&1 | grep -E 'fail|pass'",
    "git ls-files | rg -i -C 3 'a|b' 2>&1 | head",
    "git ls-files | rg api > out.txt",
    "bun run lint 2>&1 | rg -v -e warning",
    "rg total < web/src/cart.ts",
    // Named files.
    "grep -n total web/src/cart.ts",
    'for f in web/src/*.ts; do grep -n total "$f"; done',
    "git diff --name-only | xargs grep -n total",
    // Another program gets the answer.
    "grep -rl total web/src | xargs sed -i 's/total/sum/g'",
    "find . -name '*.log' -delete",
    "find . -name '*.orig' -exec rm {} +",
    "find web -name '*.ts' | xargs wc -l",
    "fd -e ts -x wc -l",
    "wc -l $(rg -l total web)",
    'FILES=$(grep -rl total web); echo "$FILES"',
    // A file gets it.
    "rg -l total web > list.txt",
    "rg -n total web | head -5 > out.txt",
    "(rg total web) > out.txt",
    "rg -n total web | tee out.txt",
    // Text that only mentions a search.
    "echo rg",
    'echo "next: rg -n total web"',
    "git log --grep=fix",
    "git commit -m 'Use rg instead of grep -r'",
    'git commit -m "Say \\"no\\"; rg total web finds nothing"',
    "npm test # then rg total web",
    "cat > notes.md <<'E'\ngrep -r total web\nE",
    "sh scripts/check.sh",
    // Outside of the project, or ignored by git.
    "grep -rn 'error\\|fail' EXT/logs",
    "(cd EXT/logs && grep -rn total .)",
    "cd EXT/logs && rg total",
    'cd EXT/logs && rg total "$PWD/app"',
    "git -C EXT/logs grep total",
    "LOGS=EXT/logs; grep -rn total $LOGS/app",
    "for d in EXT/logs EXT/other; do rg total $d; done",
    "find -L EXT/logs -name '*.log'",
    "find -E EXT/logs -regex '.*log'",
    "find -H -O3 EXT/logs -name '*.log'",
    "find -E -f EXT/logs EXT/other -name '*.log'",
    "find -D stat EXT/logs -name '*.log'",
    "rg total EXT/not-there-yet > EXT/out.txt",
    "npm run build && ! grep -rq localhost dist",
  ])("says nothing about %s", async (command) => {
    expect(await answer(command)).toBe("runs");
  });

  it.each([
    ["rg a web; rg b web; rg c web; rg d web", "refused", 1],
    ["npm test; rg a web; rg b api; rg c docs", "hint", 1],
    ["rg a dist; rg b dist; rg c dist", "runs", 1],
    ["rg a dist; rg b web; rg c api; rg d docs", "hint", 2],
  ])("asks git no more than it has to: %s", async (command, become, times) => {
    const trace = join(externalDir, "trace.txt");
    vi.stubEnv("GIT_TRACE", trace);
    expect(await answer(command)).toBe(become);
    const starts = readFileSync(trace, "utf8").match(/built-in: git ls-files/g);
    expect(starts).toHaveLength(times);
  });

  it("names the tools in the hint, only for the agent", async () => {
    const result = await runShell("npm test && grep -rn total web");
    expect(result).toEqual({
      type: "context",
      quiet: true,
      additionalContext: expect.stringMatching(
        /`grep` in this command .*oma-code.*`code_search`.*`code_files`/,
      ),
    });
  });
});

describe("code-intelligence-guard run() — oma-code configured", () => {
  beforeEach(() => {
    writeConfig("providers:\n  code_intelligence: oma-code\n");
  });

  it.each([
    [
      "Grep",
      () => runTool("Grep", { pattern: "foo" }),
      ["`code_search`", "`code_symbols`"],
    ],
    ["Glob", () => runTool("Glob", { pattern: "**/*.ts" }), ["`code_files`"]],
    [
      "a shell search",
      () => runShell("rg foo cli"),
      ["`code_search`", "`code_files`"],
    ],
  ])("denies %s and names what replaces it", async (_kind, search, tools) => {
    const result = await search();
    expect(result?.type).toBe("block");
    const { reason } = result as { reason: string };
    for (const part of [
      ...tools,
      "oma-code",
      "ignored paths",
      "outside this project",
      "that search is fine",
      "git ls-files",
      "grep -n",
    ])
      expect(reason).toContain(part);
  });

  it("lets native search pass while the program is not installed", async () => {
    rmSync(omaHome, { recursive: true });
    expect(await runTool("Grep", { pattern: "foo" })).toBeNull();
    expect(await runShell("rg foo cli")).toBeNull();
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
      expect((result as { reason: string }).reason).toContain("`rg`");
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
    "rg -C 3 /api/users",
    "rg foo $NO_SUCH_VARIABLE",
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
    expect(await runTool("mcp__oma-code__code_search", {})).toBeNull();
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

describe("code-intelligence-guard run() — gating", () => {
  it("fails open when no provider is configured", async () => {
    expect(await runTool("Grep", { pattern: "foo" })).toBeNull();
    expect(await runShell("rg foo")).toBeNull();
  });

  it("guards with Serena tools only while Serena is available", async () => {
    writeConfig("providers:\n  code_intelligence: serena\n");
    vi.stubEnv("PATH", externalDir);
    mkdirSync(join(externalDir, "serena"));
    expect(await runTool("Grep", { pattern: "foo" })).toBeNull();
    expect(await runShell("rg foo")).toBeNull();

    const program = process.platform === "win32" ? "serena.exe" : "serena";
    vi.stubEnv("PATH", projectDir);
    writeFileSync(join(projectDir, program), "", { mode: 0o755 });
    expect(await runTool("Grep", { pattern: "foo" })).toMatchObject({
      type: "block",
      reason: expect.stringMatching(/Serena.*`search_for_pattern`/),
    });
    expect(await runTool("Glob", { pattern: "*.go" })).toMatchObject({
      type: "block",
      reason: expect.stringMatching(/Serena.*`find_file`.*`git ls-files`/),
    });
    expect(await runShell("rg foo")).toMatchObject({
      type: "block",
      reason: expect.stringMatching(
        /Serena.*`search_for_pattern`.*`find_file`/,
      ),
    });
    expect(await runShell("git ls-files")).toBeNull();
    expect(await runTool("mcp__serena__search_for_pattern")).toBeNull();
    vi.stubEnv("OMA_CODE_INTELLIGENCE_UNAVAILABLE", "1");
    expect(await runTool("Glob", { pattern: "*.go" })).toBeNull();
    expect(await runShell("rg foo")).toBeNull();
  });

  it("names Gortex when it is the provider", async () => {
    writeConfig("providers:\n  code_intelligence: gortex\n");
    const result = await runTool("Grep", { pattern: "foo" });
    expect(result?.type).toBe("block");
    expect((result as { reason: string }).reason).toContain("Gortex");
  });

  it("is disabled by providers.code_intelligence_guard: off", async () => {
    writeConfig(
      "providers:\n  code_intelligence: oma-code\n  code_intelligence_guard: off\n",
    );
    expect(await runTool("Grep", { pattern: "foo" })).toBeNull();
    expect(await runShell("rg foo")).toBeNull();
  });

  it("lets oma-config.local.yaml turn the guard off", async () => {
    writeConfig("providers:\n  code_intelligence: oma-code\n");
    writeConfig(
      "providers:\n  code_intelligence_guard: off\n",
      "oma-config.local.yaml",
    );
    expect(await runTool("Grep", { pattern: "foo" })).toBeNull();
  });

  it("fails open when OMA_CODE_INTELLIGENCE_UNAVAILABLE=1 is set", async () => {
    writeConfig("providers:\n  code_intelligence: oma-code\n");
    vi.stubEnv("OMA_CODE_INTELLIGENCE_UNAVAILABLE", "1");
    expect(await runTool("Grep", { pattern: "foo" })).toBeNull();
    expect(await runShell("rg foo cli")).toBeNull();
  });
});

describe("code-intelligence-guard run() — excluded search scope", () => {
  beforeEach(() => {
    writeConfig("providers:\n  code_intelligence: oma-code\n");
    execFileSync("git", ["init", "-q", projectDir]);
    writeFileSync(
      join(projectDir, ".gitignore"),
      "node_modules/\n.venv/\n/third-party/\n",
    );
    for (const path of [
      "node_modules/pkg",
      ".venv/lib",
      "third-party/ours",
      "third-party/external",
      "packages/custom-env",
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

  it("asks git, and does not go by the names of directories", async () => {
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
    writeConfig("providers:\n  code_intelligence: oma-code\n");
    mkdirSync(join(projectDir, "src"), { recursive: true });
    mkdirSync(join(externalDir, "d"), { recursive: true });
  });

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
    // A redirection hides nothing.
    ['echo hi > EXT/log.txt; grep -rln "x y" EXT'],
    ['grep -rln "x y" EXT > EXT/out.txt'],
  ])("says nothing about %j", async (text) => {
    expect(await answer(text)).toBe("runs");
  });

  it.each([
    // A project search in front of the block, behind it, or behind a separator.
    ["rg foo src; cat > EXT/s.py <<'PY'\nprint(1)\nPY"],
    ["cat > EXT/s.py <<'PY'\nprint(1)\nPY\nrg foo src"],
    ["cat > EXT/s.py <<'PY'\nprint(1)\nPY\necho hi && rg foo src"],
    ["cat > EXT/s.py <<'PY'\nprint(1)\nPY\necho hi; rg foo src"],
    ["cat > EXT/s.py <<'PY'\nprint(1)\nPY\necho hi | rg foo src"],
    ["cat > x <<'E'\nprint(1)\nE\ncd src && rg foo"],
    ["cd src > EXT/log && rg foo"],
    // Everything that makes the guard give up on the path.
    ["cat > EXT/s.py <<'PY'\nprint(1)\nPY\ngrep -rln \"x y\" $NO_SUCH_FOLDER"],
    ["cat > EXT/s.py <<'PY'\nprint(1)\nPY\ngrep -rln \"x y\" `pwd`"],
    ["cat > EXT/s.py <<'PY'\nprint(1)\nPY\npushd src && rg foo"],
  ])("still finds the search in %j", async (text) => {
    expect(await answer(text)).toBe("hint");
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
