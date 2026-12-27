/**
 * The generated oma-hook.sh when oma itself cannot be found: fail-open for
 * every event, except a pre-tool merge/push shell command in a project that
 * declares `scm.merge_invariants`, which is denied (exit 2 + reason) so the
 * declared gate cannot silently disappear with the CLI.
 *
 * Runs the real script under bash (Git Bash on Windows) and under sh, with a
 * minimal PATH and a scratch HOME so no installed oma is reachable.
 */

import { spawnSync } from "node:child_process";
import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  renameSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { delimiter, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { resolveGitBash } from "../../../.agents/hooks/core/merge-invariants.ts";
import {
  ensureGlobalHookWrapper,
  generateOmaHookWrapper,
  globalHookWrapperPath,
  isOmaWrapperScript,
  MISSING_OMA_MERGE_INVARIANT_REASON,
  removeOldVendorWrapper,
} from "./oma-hook-wrapper.js";

const bash =
  (process.platform === "win32" ? resolveGitBash().bash : "/bin/bash") ?? "";
/** Its first line asks for sh, and some hosts start it with bash. */
const shells = [bash, bash.replace(/bash(?=(?:\.exe)?$)/, "sh")].filter(
  existsSync,
);

const DECLARED = [
  "scm:",
  "  default_branch: main",
  "  merge_invariants:",
  "    - name: merge-result",
  "      base_branches:",
  "        - main",
  "      command: bash scripts/pre-merge-check.sh <PR number or branch>",
  "",
].join("\n");

function payload(command: string, tool = "Bash") {
  return JSON.stringify({
    hook_event_name: "PreToolUse",
    tool_name: tool,
    tool_input: { command },
  });
}

describe.each(shells)(
  "oma-hook wrapper without any oma, run by %s",
  (shell) => {
    let dir: string;
    let wrapper: string;

    beforeEach(() => {
      dir = mkdtempSync(join(tmpdir(), "oma-wrapper-invariant-"));
      mkdirSync(join(dir, ".agents"));
      wrapper = join(dir, "oma-hook.sh");
      writeFileSync(wrapper, generateOmaHookWrapper(), { mode: 0o755 });
    });

    afterEach(() => {
      rmSync(dir, { recursive: true, force: true });
    });

    function declare(content = DECLARED) {
      writeFileSync(join(dir, ".agents", "oma-config.yaml"), content);
    }

    /** Minimal PATH and a scratch HOME: no installed oma is reachable. */
    function minimalEnv(): Record<string, string> {
      const root = process.env.SystemRoot ?? "C:\\Windows";
      const base: Record<string, string> =
        process.platform === "win32"
          ? { Path: `${root}\\System32`, SystemRoot: root }
          : { PATH: "/usr/bin:/bin" };
      return {
        ...base,
        HOME: dir,
        USERPROFILE: dir,
        OMA_BIN: join(dir, "missing-oma"),
      };
    }

    function run(
      stdin: string,
      args: string[],
      extraEnv: Record<string, string> = {},
    ) {
      return spawnSync(shell, [wrapper, ...args], {
        cwd: dir,
        input: stdin,
        encoding: "utf-8",
        env: { ...minimalEnv(), ...extraEnv },
      });
    }

    const claude = ["--vendor", "claude", "--event", "PreToolUse"];
    const codex = ["--vendor", "codex", "--event", "PreToolUse"];

    it.each([
      ["gh pr merge", "gh pr merge 42 --squash"],
      ["git merge", "git merge feature"],
      ["git -C push", "cd app && git -C ../repo push origin main"],
      ["gh api merge", "gh api -X PUT repos/o/r/pulls/42/merge"],
    ])(
      "denies %s when merge_invariants are declared (claude)",
      (_, command) => {
        declare();
        const result = run(payload(command), claude);
        expect(result.status).toBe(2);
        expect(result.stderr.trim()).toBe(MISSING_OMA_MERGE_INVARIANT_REASON);
        expect(JSON.parse(result.stdout)).toEqual({
          hookSpecificOutput: {
            hookEventName: "PreToolUse",
            permissionDecision: "deny",
            permissionDecisionReason: MISSING_OMA_MERGE_INVARIANT_REASON,
          },
        });
      },
    );

    it("denies a merge through the Codex registration too", () => {
      declare();
      const result = run(payload("gh pr merge 7"), codex);
      expect(result.status).toBe(2);
      expect(result.stderr).toContain("scm.merge_invariants");
      expect(result.stderr).toContain("OMA_BIN");
    });

    it("finds the project config through CLAUDE_PROJECT_DIR", () => {
      declare();
      const elsewhere = mkdtempSync(join(tmpdir(), "oma-wrapper-cwd-"));
      try {
        const result = spawnSync(shell, [wrapper, ...claude], {
          cwd: elsewhere,
          input: payload("git merge feature"),
          encoding: "utf-8",
          env: { ...minimalEnv(), CLAUDE_PROJECT_DIR: dir },
        });
        expect(result.status).toBe(2);
      } finally {
        rmSync(elsewhere, { recursive: true, force: true });
      }
    });

    it.each([
      ["a non-merge command", payload("git status && git commit -m 'push'")],
      ["a commit message mentioning push", payload('git commit -m "fix push"')],
      [
        "a non-shell tool",
        JSON.stringify({ tool_name: "Read", tool_input: { file_path: "a" } }),
      ],
    ])("stays fail-open for %s", (_, stdin) => {
      declare();
      const result = run(stdin, claude);
      expect(result.status).toBe(0);
      expect(result.stdout).toBe("");
      expect(result.stderr).toBe("");
    });

    it("stays fail-open for non-pre-tool events", () => {
      declare();
      const result = run(payload("git merge feature"), [
        "--vendor",
        "claude",
        "--event",
        "PostToolUse",
      ]);
      expect(result.status).toBe(0);
      expect(result.stdout).toBe("");
    });

    it.each([
      ["no config", null],
      ["a commented-out declaration", "scm:\n  # merge_invariants:\n"],
      ["an empty list", "scm:\n  merge_invariants: []\n"],
    ])("stays fail-open with %s", (_, content) => {
      if (content !== null) declare(content);
      const result = run(payload("gh pr merge 42"), claude);
      expect(result.status).toBe(0);
      expect(result.stdout).toBe("");
    });

    it("hands merges to oma (and stays exit 0) when oma is found", () => {
      declare();
      const fakeOma = join(dir, "fake-oma");
      writeFileSync(
        fakeOma,
        '#!/usr/bin/env bash\nread -r line; echo "oma got: $* $line"\nexit 1\n',
        { mode: 0o755 },
      );
      const result = run(payload("gh pr merge 42"), claude, {
        OMA_BIN: fakeOma,
      });
      expect(result.status).toBe(0);
      expect(result.stdout).toContain(
        "oma got: hook run --vendor claude --event PreToolUse",
      );
      expect(result.stdout).toContain("gh pr merge 42");
    });
  },
);

describe.each(shells)(
  "oma-hook wrapper with an npm oma, run by %s",
  (shell) => {
    let dir: string;
    let prefix: string;
    let wrapper: string;
    const stdin = payload("git commit -m 'a b' && ls");

    beforeEach(() => {
      dir = mkdtempSync(join(tmpdir(), "oma-wrapper-npm-"));
      prefix = join(dir, "npm");
      mkdirSync(join(prefix, "node_modules", "oh-my-agent", "bin"), {
        recursive: true,
      });
      wrapper = join(dir, "oma-hook.sh");
      writeFileSync(wrapper, generateOmaHookWrapper(), { mode: 0o755 });
      // The script npm writes; it must stay unused when cli.js lies beside it.
      writeFileSync(
        join(prefix, "oma"),
        [
          "#!/bin/sh",
          `basedir=$(dirname "$(echo "$0" | sed -e 's,\\\\,/,g')")`,
          'if [ -x "$basedir/node" ]; then',
          '  exec "$basedir/node"  "$basedir/node_modules/oh-my-agent/bin/cli.js" "$@"',
          "else",
          '  echo "sh script ran"',
          "fi",
          "",
        ].join("\n"),
        { mode: 0o755 },
      );
      writeFileSync(
        join(prefix, "node_modules", "oh-my-agent", "bin", "cli.js"),
        [
          'let stdin = "";',
          'process.stdin.setEncoding("utf-8");',
          'process.stdin.on("data", (chunk) => (stdin += chunk));',
          'process.stdin.on("end", () => {',
          '  console.log("ARGS " + JSON.stringify(process.argv.slice(2)));',
          '  console.log("STDIN " + JSON.stringify(stdin));',
          "  process.exit(3);",
          "});",
          "",
        ].join("\n"),
      );
    });

    afterEach(() => {
      rmSync(dir, { recursive: true, force: true });
    });

    function run(args: string[], env: Record<string, string> = {}) {
      return spawnSync(shell, [wrapper, ...args], {
        cwd: dir,
        input: stdin,
        encoding: "utf-8",
        env: {
          ...process.env,
          HOME: dir,
          USERPROFILE: dir,
          OMA_BIN: join(prefix, "oma"),
          ...env,
        },
      });
    }

    const args = [
      "--vendor",
      "claude",
      "--event",
      "PreToolUse",
      "--matcher",
      "Bash(git:*)",
    ];

    it("starts Node with the file beside oma, with the same arguments and stdin", () => {
      const result = run(args);

      expect(result.status).toBe(0);
      expect(result.stdout).toContain(
        'ARGS ["hook","run","--vendor","claude","--event","PreToolUse","--matcher","Bash(git:*)"]',
      );
      expect(result.stdout).toContain(`STDIN ${JSON.stringify(stdin)}`);
      expect(result.stdout).not.toContain("sh script ran");
    });

    function front(version: string, script: string) {
      writeFileSync(wrapper, generateOmaHookWrapper(undefined, "0.3.4"));
      const home = join(dir, "oma home");
      const versions = join(home, "tools", "oma-code");
      mkdirSync(join(versions, version), { recursive: true });
      writeFileSync(join(versions, "hook-v1"), `${version}\n`);
      writeFileSync(
        join(versions, version, "oma-code"),
        `#!/bin/sh\n${script}`,
        {
          mode: 0o755,
        },
      );
      return { OMA_HOME: home, OMA_CODE_BIN: "" };
    }

    it("emits no extra checks or processes for a 0.3.3 pin", () => {
      const previous = generateOmaHookWrapper(undefined, "0.3.3");
      expect(previous).not.toContain("hook-v1");
      writeFileSync(wrapper, previous);
      expect(isOmaWrapperScript(wrapper)).toBe(true);
    });

    it("gives the pinned program the original command and stdin", () => {
      const env = front("0.3.4", 'echo "$1 $3 $4 $5 $6 $7 $8 $9"\ncat\n');
      const result = run(args, env);
      expect(result.stderr).toBe("");
      expect(result.status).toBe(0);
      expect(result.stdout).toMatch(
        /^hook .*cli\.js hook run --vendor claude --event PreToolUse/,
      );
      expect(result.stdout).toContain(stdin);
      expect(result.stdout).not.toContain("ARGS");
    });

    it("passes an unsupported command through once without consuming stdin", () => {
      const result = run(args, front("0.3.4", "exit 2\n"));
      expect(result.status).toBe(0);
      expect(result.stderr).toBe("");
      expect(result.stdout.match(/ARGS /g)).toHaveLength(1);
      expect(result.stdout).toContain(`STDIN ${JSON.stringify(stdin)}`);
    });

    it("never probes older tools, custom paths, missing tools or unrelated events", () => {
      const trap = "echo unexpected\n";
      const old = front("0.3.3", trap);
      expect(run(args, old).stdout).toContain("ARGS");
      const env = front("0.3.4", trap);
      const versions = join(env.OMA_HOME, "tools", "oma-code");
      const override = join(versions, "0.3.3", "oma-code");
      expect(run(args, { ...env, OMA_CODE_BIN: override }).stdout).toContain(
        "ARGS",
      );
      expect(
        run(["--vendor", "claude", "--event", "Stop"], env).stdout,
      ).toContain("ARGS");
      expect(
        run(["--vendor", "kiro", "--event", "PreToolUse"], env).stdout,
      ).toContain("ARGS");
      rmSync(join(versions, "0.3.4", "oma-code"));
      expect(run(args, env).stdout).toContain("ARGS");
    });

    it("prefers node.exe beside oma", () => {
      writeFileSync(
        join(prefix, "node.exe"),
        '#!/bin/sh\necho "node.exe ran"\n',
        {
          mode: 0o755,
        },
      );

      const result = run(args);

      expect(result.status).toBe(0);
      expect(result.stdout).toContain("node.exe ran");
      expect(result.stdout).not.toContain("ARGS");
    });

    it("starts Node when OMA_BIN uses forward slashes", () => {
      const result = run(args, {
        OMA_BIN: `${prefix.replaceAll("\\", "/")}/oma`,
      });

      expect(result.status).toBe(0);
      expect(result.stdout).toContain('ARGS ["hook","run"');
      expect(result.stdout).not.toContain("sh script ran");
    });

    it("finds the oma of npm on the PATH, also in a folder with spaces", () => {
      const spaced = join(dir, "npm of a user");
      renameSync(prefix, spaced);

      const result = run(args, {
        OMA_BIN: "",
        PATH: [spaced, process.env.PATH].join(delimiter),
      });

      expect(result.stderr).toBe("");
      expect(result.status).toBe(0);
      expect(result.stdout).toContain('ARGS ["hook","run"');
      expect(result.stdout).not.toContain("sh script ran");
    });

    it("calls oma itself when there is no Node", () => {
      const result = run(args, { PATH: "" });

      expect(result.status).toBe(0);
      expect(result.stdout).toContain("sh script ran");
    });

    it("does not take the node shortcut for a non-oma executable beside node_modules", () => {
      const custom = join(prefix, "fake-oma");
      writeFileSync(custom, '#!/bin/sh\necho "custom executable ran"\n', {
        mode: 0o755,
      });

      const result = run(args, { OMA_BIN: custom });

      expect(result.status).toBe(0);
      expect(result.stdout).toContain("custom executable ran");
      expect(result.stdout).not.toContain("ARGS");
    });

    it("does not take the node shortcut for a custom script named oma", () => {
      writeFileSync(
        join(prefix, "oma"),
        '#!/bin/sh\necho "custom oma script ran"\n',
        { mode: 0o755 },
      );

      const result = run(args);

      expect(result.status).toBe(0);
      expect(result.stdout).toContain("custom oma script ran");
      expect(result.stdout).not.toContain("ARGS");
    });

    it("does not take the node shortcut when oma is a symlink", {
      skip: process.platform === "win32",
    }, () => {
      const target = join(dir, "real-oma");
      writeFileSync(target, '#!/bin/sh\necho "symlinked oma ran"\n', {
        mode: 0o755,
      });
      rmSync(join(prefix, "oma"));
      symlinkSync(target, join(prefix, "oma"));

      const result = run(args);

      expect(result.status).toBe(0);
      expect(result.stdout).toContain("symlinked oma ran");
      expect(result.stdout).not.toContain("ARGS");
    });

    it("splits mixed forward and backslash separators at the last separator", () => {
      const script = generateOmaHookWrapper();
      expect(script).toContain(`\${__oma_bin%[/\\\\]*}`);
      expect(script).toContain(`\${__oma_bin##*[/\\\\]}`);

      // On stdin, because the wrapper is a file too: some versions of Git for
      // Windows turn two backslashes of an argument into one.
      const probe = spawnSync(shell, ["-s"], {
        encoding: "utf-8",
        input: [
          'for p in "C:/Users/a\\npm\\oma" "C:\\Users\\a/npm\\oma" "C:\\Users\\a\\npm/oma"; do',
          `  printf "%s|%s\\n" "\${p%[/\\\\]*}" "\${p##*[/\\\\]}"`,
          "done",
          "",
        ].join("\n"),
      });
      expect(probe.status).toBe(0);
      expect(probe.stdout.trim().split("\n")).toEqual([
        "C:/Users/a\\npm|oma",
        "C:\\Users\\a/npm|oma",
        "C:\\Users\\a\\npm|oma",
      ]);
    });

    it("starts Node when OMA_BIN mixes forward and backslashes on Windows", {
      skip: process.platform !== "win32",
    }, () => {
      const mixed = `${prefix.replaceAll("\\", "/")}\\oma`;
      const result = run(args, { OMA_BIN: mixed });

      expect(result.status).toBe(0);
      expect(result.stdout).toContain('ARGS ["hook","run"');
      expect(result.stdout).not.toContain("sh script ran");
    });
  },
);

describe("isOmaWrapperScript and removeOldVendorWrapper", () => {
  let dir: string;

  beforeEach(() => {
    dir = mkdtempSync(join(tmpdir(), "oma-wrapper-verify-"));
  });

  afterEach(() => {
    rmSync(dir, { recursive: true, force: true });
  });

  it("recognizes unmodified current wrappers with or without OMA_HOME (including quotes and CRLF)", () => {
    const projectWrapper = join(dir, "project.sh");
    const globalWrapper = join(dir, "global.sh");
    const crlfWrapper = join(dir, "crlf.sh");
    writeFileSync(projectWrapper, generateOmaHookWrapper());
    writeFileSync(
      globalWrapper,
      generateOmaHookWrapper("/Users/O'Brien $1/.oma"),
    );
    writeFileSync(
      crlfWrapper,
      generateOmaHookWrapper("C:\\Users\\Jane Doe\\.oma").replaceAll(
        "\n",
        "\r\n",
      ),
    );

    expect(isOmaWrapperScript(projectWrapper)).toBe(true);
    expect(isOmaWrapperScript(globalWrapper)).toBe(true);
    expect(isOmaWrapperScript(crlfWrapper)).toBe(true);
  });

  it("rejects user-modified wrappers even when OMA markers remain", () => {
    const modified = join(dir, "modified.sh");
    writeFileSync(
      modified,
      `${generateOmaHookWrapper("/home/u/.oma")}# user custom line\n`,
    );
    expect(isOmaWrapperScript(modified)).toBe(false);
  });

  it("rejects symlinks pointing at an OMA wrapper", {
    skip: process.platform === "win32",
  }, () => {
    const target = join(dir, "real.sh");
    const link = join(dir, "link.sh");
    writeFileSync(target, generateOmaHookWrapper());
    symlinkSync(target, link);
    expect(isOmaWrapperScript(link)).toBe(false);
  });

  it("removes unmodified vendor duplicates, prunes empty dirs, and preserves custom files", () => {
    const omaHome = join(dir, "oma-home");
    const shared = ensureGlobalHookWrapper(omaHome);
    expect(shared).toBe(globalHookWrapperPath(omaHome));

    const emptyVendorHooks = join(dir, "claude", "hooks");
    mkdirSync(emptyVendorHooks, { recursive: true });
    writeFileSync(
      join(emptyVendorHooks, "oma-hook.sh"),
      generateOmaHookWrapper(omaHome),
    );
    expect(removeOldVendorWrapper(emptyVendorHooks)).toBe(true);
    expect(existsSync(emptyVendorHooks)).toBe(false);

    const sharedVendorHooks = join(dir, "grok", "hooks");
    mkdirSync(sharedVendorHooks, { recursive: true });
    writeFileSync(
      join(sharedVendorHooks, "oma-hook.sh"),
      generateOmaHookWrapper(omaHome),
    );
    writeFileSync(join(sharedVendorHooks, "oma-hooks.json"), "{}");
    expect(removeOldVendorWrapper(sharedVendorHooks)).toBe(true);
    expect(existsSync(join(sharedVendorHooks, "oma-hook.sh"))).toBe(false);
    expect(existsSync(join(sharedVendorHooks, "oma-hooks.json"))).toBe(true);

    const modifiedVendorHooks = join(dir, "cursor", "hooks");
    mkdirSync(modifiedVendorHooks, { recursive: true });
    const modifiedText = `${generateOmaHookWrapper(omaHome)}echo custom\n`;
    writeFileSync(join(modifiedVendorHooks, "oma-hook.sh"), modifiedText);
    expect(removeOldVendorWrapper(modifiedVendorHooks)).toBe(false);
    expect(
      readFileSync(join(modifiedVendorHooks, "oma-hook.sh"), "utf-8"),
    ).toBe(modifiedText);
  });
});
