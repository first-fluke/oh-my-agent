import { execFileSync, spawnSync } from "node:child_process";
import { mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { writeLauncher } from "../test/launcher.js";
import { escapeCmdBatchArg, prepareCommand } from "./windows-cmd.js";

describe("escapeCmdBatchArg", () => {
  it("quotes and double-escapes cmd.exe metacharacters", () => {
    expect(escapeCmdBatchArg("--version")).toBe('^^^"--version^^^"');
    expect(escapeCmdBatchArg("a b&echo hi")).toBe(
      '^^^"a^^^ b^^^&echo^^^ hi^^^"',
    );
    expect(escapeCmdBatchArg('say "hi"')).toBe('^^^"say^^^ \\^^^"hi\\^^^"^^^"');
    expect(escapeCmdBatchArg("C:\\dir\\")).toBe('^^^"C:\\dir\\\\^^^"');
    expect(escapeCmdBatchArg("")).toBe('^^^"^^^"');
  });

  it.each(["a\nb", "a\rb", "a\0b"])(
    "rejects control characters (%j)",
    (bad) => {
      expect(() => escapeCmdBatchArg(bad)).toThrow(/CR, LF, or NUL/);
    },
  );
});

describe("prepareCommand", () => {
  let dir: string;

  beforeEach(() => {
    dir = realpathSync(mkdtempSync(join(tmpdir(), "oma win cmd ")));
  });

  afterEach(() => {
    rmSync(dir, { recursive: true, force: true });
  });

  it("leaves commands unchanged on POSIX platforms", () => {
    expect(
      prepareCommand("codex", ["--version"], { platform: "linux" }),
    ).toEqual({
      command: "codex",
      args: ["--version"],
    });
  });

  it("keeps native .exe binaries direct without cmd.exe on win32", () => {
    const exe = join(dir, "tool.exe");
    writeFileSync(exe, "");
    const env = { PATH: dir, PATHEXT: ".EXE;.CMD;.BAT" };

    expect(
      prepareCommand("tool", ["--flag", "a b"], { env, platform: "win32" }),
    ).toEqual({
      command: exe,
      args: ["--flag", "a b"],
    });
  });

  it("wraps resolved .cmd and .bat shims in cmd.exe /d /s /c on win32", () => {
    const cmd = join(dir, "codex.cmd");
    const bat = join(dir, "check.bat");
    writeFileSync(cmd, "@echo off\r\n");
    writeFileSync(bat, "@echo off\r\n");
    const env = {
      Path: dir,
      PATHEXT: ".COM;.EXE;.BAT;.CMD",
      ComSpec: "C:\\Windows\\System32\\cmd.exe",
    };

    expect(
      prepareCommand("codex", ["--version"], { env, platform: "win32" }),
    ).toEqual({
      command: "C:\\Windows\\System32\\cmd.exe",
      args: ["/d", "/s", "/c", `""${cmd}" ^^^"--version^^^""`],
      windowsVerbatimArguments: true,
    });

    expect(
      prepareCommand("check", ["a & b"], { env, platform: "win32" }),
    ).toEqual({
      command: "C:\\Windows\\System32\\cmd.exe",
      args: ["/d", "/s", "/c", `""${bat}" ^^^"a^^^ ^^^&^^^ b^^^""`],
      windowsVerbatimArguments: true,
    });
  });

  it("resolves relative batch paths against cwd on win32", () => {
    const script = join(dir, "run.cmd");
    writeFileSync(script, "@echo off\r\n");

    const prepared = prepareCommand("./run", ["ok"], {
      cwd: dir,
      env: { PATHEXT: ".CMD" },
      platform: "win32",
    });
    expect(prepared.command).toBe("cmd.exe");
    expect(prepared.args).toEqual([
      "/d",
      "/s",
      "/c",
      `""${script}" ^^^"ok^^^""`,
    ]);
    expect(prepared.windowsVerbatimArguments).toBe(true);
  });

  it("executes a real .cmd shim with spaces and metacharacters on Windows", {
    skip: process.platform !== "win32",
  }, () => {
    const shim = writeLauncher(
      join(dir, "echo-argv"),
      "node",
      "console.log(JSON.stringify(process.argv.slice(2)));\n",
    );
    const argv = [
      "--version",
      "hello world",
      'quote "inside"',
      "a&echo INJECTED|b",
      "%PATH%",
    ];
    const prepared = prepareCommand(shim, argv, { cwd: dir });

    const out = execFileSync(prepared.command, prepared.args, {
      cwd: dir,
      encoding: "utf-8",
      ...(prepared.windowsVerbatimArguments
        ? { windowsVerbatimArguments: true }
        : {}),
    });
    expect(JSON.parse(out)).toEqual(argv);

    const spawned = spawnSync(prepared.command, prepared.args, {
      cwd: dir,
      encoding: "utf-8",
      shell: false,
      windowsVerbatimArguments: prepared.windowsVerbatimArguments,
    });
    expect(spawned.status).toBe(0);
    expect(JSON.parse(spawned.stdout)).toEqual(argv);
  });
});
