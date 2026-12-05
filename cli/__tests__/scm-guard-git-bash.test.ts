/**
 * Git Bash resolution and invariant command execution for scm-guard's
 * declared merge invariants. Windows runs `command` / `hk_command` through
 * Git Bash (`bash.exe -c`), never cmd.exe; POSIX keeps `shell: true`.
 *
 * Resolution is driven through injected env / exists / where so every branch
 * runs on any host. Execution tests spawn a real bash: the platform is
 * injected, so the Windows branch (`<bash> -c <command>`) runs on Linux CI
 * against /bin/bash and on Windows against the resolved Git Bash.
 */

import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
  GIT_BASH_ENV,
  GIT_BASH_SETTING,
  gitBashInstallCandidates,
  gitBashNotFoundReason,
  loadGitBashSetting,
  resolveGitBash,
  runInvariantShellCommand,
} from "../../.agents/hooks/core/scm-guard.ts";

const PF = "C:\\Program Files";
const GIT_BIN = `${PF}\\Git\\bin\\bash.exe`;
const GIT_USR = `${PF}\\Git\\usr\\bin\\bash.exe`;
const WSL = "C:\\Windows\\System32\\bash.exe";

function existing(...paths: string[]) {
  const set = new Set(paths.map((path) => path.toLowerCase()));
  return (path: string) => set.has(path.toLowerCase());
}

describe("resolveGitBash", () => {
  const env = {
    ProgramFiles: PF,
    LOCALAPPDATA: "C:\\Users\\u\\AppData\\Local",
  };

  it("prefers the OMA_GIT_BASH environment variable", () => {
    const custom = "D:\\tools\\git\\bin\\bash.exe";
    const result = resolveGitBash({
      env: { ...env, [GIT_BASH_ENV]: custom },
      configured: "E:\\other\\bash.exe",
      exists: existing(custom, "E:\\other\\bash.exe", GIT_BIN),
      where: () => `${GIT_BIN}\r\n`,
    });
    expect(result.bash).toBe(custom);
  });

  it("uses the scm.git_bash setting when the env var is unset", () => {
    const configured = "E:\\PortableGit\\bin\\bash.exe";
    const result = resolveGitBash({
      env,
      configured: `"${configured}"`,
      exists: existing(configured, GIT_BIN),
      where: () => `${GIT_BIN}\r\n`,
    });
    expect(result.bash).toBe(configured);
  });

  it("falls through a configured path that does not exist to where.exe", () => {
    const result = resolveGitBash({
      env: { ...env, [GIT_BASH_ENV]: "Z:\\missing\\bash.exe" },
      exists: existing(GIT_BIN),
      where: () => `${GIT_BIN}\r\n`,
    });
    expect(result.bash).toBe(GIT_BIN);
    expect(result.searched[0]).toContain("Z:\\missing\\bash.exe");
    expect(result.searched).toContain("where.exe bash");
  });

  it("skips the WSL launcher from where.exe and maps usr\\bin to the Git launcher", () => {
    const result = resolveGitBash({
      env,
      exists: existing(WSL, GIT_USR, GIT_BIN),
      where: () => `${WSL}\r\n${GIT_USR}\r\n`,
    });
    expect(result.bash).toBe(GIT_BIN);
  });

  it("keeps usr\\bin\\bash.exe when no bin\\bash.exe launcher exists", () => {
    const result = resolveGitBash({
      env,
      exists: existing(GIT_USR),
      where: () => `${GIT_USR}\n`,
    });
    expect(result.bash).toBe(GIT_USR);
  });

  it("falls back to known Git for Windows install locations", () => {
    const local = "C:\\Users\\u\\AppData\\Local\\Programs\\Git\\bin\\bash.exe";
    const result = resolveGitBash({
      env,
      exists: existing(local),
      where: () => {
        throw new Error("where.exe: no match");
      },
    });
    expect(result.bash).toBe(local);
    expect(result.searched).toContain(GIT_BIN);
  });

  it("returns null with every searched location when nothing exists", () => {
    const result = resolveGitBash({
      env: { ...env, [GIT_BASH_ENV]: "Z:\\missing\\bash.exe" },
      configured: "Y:\\missing\\bash.exe",
      exists: () => false,
      where: () => `${WSL}\r\n`,
    });
    expect(result.bash).toBeNull();
    expect(result.searched).toEqual([
      `Z:\\missing\\bash.exe (${GIT_BASH_ENV} environment variable)`,
      `Y:\\missing\\bash.exe (${GIT_BASH_SETTING} setting)`,
      "where.exe bash",
      ...gitBashInstallCandidates(env),
    ]);
  });

  it("reads Windows env names case-insensitively (PROGRAMFILES from Git Bash)", () => {
    const candidates = gitBashInstallCandidates({
      PROGRAMFILES: "D:\\Apps",
      localappdata: "C:\\Users\\u\\AppData\\Local",
    });
    expect(candidates[0]).toBe("D:\\Apps\\Git\\bin\\bash.exe");
    expect(candidates).not.toContain(GIT_BIN);
    expect(candidates).toContain(
      "C:\\Users\\u\\AppData\\Local\\Programs\\Git\\bin\\bash.exe",
    );
    const custom = "D:\\tools\\bash.exe";
    expect(
      resolveGitBash({
        env: { oma_git_bash: custom },
        exists: existing(custom),
        where: () => "",
      }).bash,
    ).toBe(custom);
  });

  it("lists default, x86, per-user and scoop install candidates", () => {
    const candidates = gitBashInstallCandidates({
      "ProgramFiles(x86)": "C:\\Program Files (x86)",
      LOCALAPPDATA: "C:\\Users\\u\\AppData\\Local",
      USERPROFILE: "C:\\Users\\u",
    });
    expect(candidates[0]).toBe(GIT_BIN);
    expect(candidates).toContain("C:\\Program Files (x86)\\Git\\bin\\bash.exe");
    expect(candidates).toContain(
      "C:\\Users\\u\\AppData\\Local\\Programs\\Git\\bin\\bash.exe",
    );
    expect(candidates).toContain(
      "C:\\Users\\u\\scoop\\apps\\git\\current\\bin\\bash.exe",
    );
  });
});

describe("loadGitBashSetting", () => {
  let dir: string | undefined;
  afterEach(() => {
    if (dir) rmSync(dir, { recursive: true, force: true });
    dir = undefined;
  });

  it("reads scm.git_bash from the parsed hook config", () => {
    expect(
      loadGitBashSetting("/nowhere", {
        scm: { git_bash: " D:\\Git\\bin\\bash.exe " },
      }),
    ).toBe("D:\\Git\\bin\\bash.exe");
    expect(loadGitBashSetting("/nowhere", { scm: {} })).toBeUndefined();
  });

  it.each([
    ["double-quoted (escaped)", String.raw`"D:\\PortableGit\\bin\\bash.exe"`],
    ["single-quoted", String.raw`'D:\PortableGit\bin\bash.exe'`],
    ["plain", String.raw`D:\PortableGit\bin\bash.exe`],
  ])(
    "reads a %s scm.git_bash from oma-config.yaml without a parsed config",
    (_, value) => {
      dir = mkdtempSync(join(tmpdir(), "oma-git-bash-setting-"));
      mkdirSync(join(dir, ".agents"));
      writeFileSync(
        join(dir, ".agents", "oma-config.yaml"),
        [
          "language: en",
          "scm:",
          "  default_branch: main",
          `  git_bash: ${value} # pinned`,
          "other:",
          "  git_bash: ignored",
        ].join("\n"),
      );
      expect(loadGitBashSetting(dir)).toBe("D:\\PortableGit\\bin\\bash.exe");
    },
  );
});

/** A real bash for the Windows branch: /bin/bash on POSIX, Git Bash on Windows. */
const realBash =
  process.platform === "win32" ? resolveGitBash().bash : "/bin/bash";

describe("runInvariantShellCommand", () => {
  // POSIX syntax cmd.exe cannot run: test brackets, $VAR, $(...), &&.
  const posixCommand =
    '[ "$OMA_SCM_PR_NUMBER" = 42 ] && printf "ok-%s" "$(echo $OMA_SCM_PR_NUMBER)"';

  it.skipIf(!realBash || !existsSync(realBash))(
    "runs the expanded command through the resolved bash on Windows",
    () => {
      const ran = runInvariantShellCommand(posixCommand, {
        cwd: tmpdir(),
        env: { ...process.env, OMA_SCM_PR_NUMBER: "42" },
        platform: "win32",
        gitBash: () => ({ bash: realBash, searched: [] }),
      });
      expect("checked" in ran).toBe(true);
      if (!("checked" in ran)) return;
      expect(ran.checked.status).toBe(0);
      expect(ran.checked.stdout).toBe("ok-42");
    },
  );

  it.skipIf(!realBash || !existsSync(realBash))(
    "reports a failing Windows invariant's exit status",
    () => {
      const ran = runInvariantShellCommand("echo nope >&2; exit 3", {
        cwd: tmpdir(),
        env: { ...process.env },
        platform: "win32",
        gitBash: () => ({ bash: realBash, searched: [] }),
      });
      if (!("checked" in ran)) throw new Error("expected a run");
      expect(ran.checked.status).toBe(3);
      expect(String(ran.checked.stderr).trim()).toBe("nope");
    },
  );

  it.skipIf(process.platform === "win32")(
    "keeps the POSIX shell path on macOS/Linux",
    () => {
      const ran = runInvariantShellCommand(posixCommand, {
        cwd: tmpdir(),
        env: { ...process.env, OMA_SCM_PR_NUMBER: "42" },
        platform: process.platform,
        gitBash: () => {
          throw new Error("Git Bash must not be resolved off Windows");
        },
      });
      if (!("checked" in ran)) throw new Error("expected a run");
      expect(ran.checked.status).toBe(0);
      expect(ran.checked.stdout).toBe("ok-42");
    },
  );

  it("fails closed with an actionable diagnostic when no bash is found", () => {
    const searched = ["where.exe bash", GIT_BIN];
    const ran = runInvariantShellCommand("bash scripts/pre-merge-check.sh 42", {
      cwd: tmpdir(),
      env: {},
      invariantName: "merge-result",
      platform: "win32",
      gitBash: () => ({ bash: null, searched }),
    });
    expect("blocked" in ran).toBe(true);
    if (!("blocked" in ran)) return;
    expect(ran.blocked).toBe(gitBashNotFoundReason("merge-result", searched));
    expect(ran.blocked).toContain("invariant command bash not found");
    expect(ran.blocked).toContain('"merge-result"');
    expect(ran.blocked).toContain(`Searched: where.exe bash; ${GIT_BIN}.`);
    expect(ran.blocked).toContain(GIT_BASH_ENV);
    expect(ran.blocked).toContain(GIT_BASH_SETTING);
    expect(ran.blocked).toContain(".agents/oma-config.yaml");
  });
});
