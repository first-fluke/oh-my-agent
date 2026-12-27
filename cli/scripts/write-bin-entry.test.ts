import { spawnSync } from "node:child_process";
import { mkdtempSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
  BUNDLE_FILE,
  HOOK_BUNDLE_FILE,
  writeBinEntry,
} from "./write-bin-entry.mjs";

describe("write-bin-entry", () => {
  const roots: string[] = [];

  afterEach(() => {
    for (const root of roots) rmSync(root, { recursive: true, force: true });
    roots.length = 0;
  });

  /** The bundle of the hooks says what it is asked, and only knows "run". */
  const HOOK_BUNDLE = `export function runInstalledHook(words) {
    console.log("asked for", ...words);
    return words[0] === "run";
  }`;

  function setup(bundleSource: string): { root: string; entry: string } {
    const root = mkdtempSync(join(tmpdir(), "oma-bin-entry-"));
    roots.push(root);
    writeFileSync(join(root, "package.json"), '{"type":"module"}\n');
    writeFileSync(join(root, BUNDLE_FILE), bundleSource);
    writeFileSync(join(root, HOOK_BUNDLE_FILE), HOOK_BUNDLE);
    return { root, entry: writeBinEntry(root) };
  }

  function run(entry: string, root: string, args: string[] = []) {
    const env: NodeJS.ProcessEnv = {
      ...process.env,
      // Keep the default cache dir (os.tmpdir()) inside this test's root.
      TMPDIR: root,
      TEMP: root,
      TMP: root,
    };
    delete env.NODE_COMPILE_CACHE;
    delete env.NODE_DISABLE_COMPILE_CACHE;
    return spawnSync(process.execPath, [entry, ...args], {
      encoding: "utf8",
      env,
    });
  }

  it("runs the sibling bundle with the entry's argv and exit code", () => {
    const { root, entry } = setup(
      [
        "console.log(JSON.stringify({ argv1: process.argv[1], args: process.argv.slice(2) }));",
        "process.exitCode = 3;",
      ].join("\n"),
    );

    const result = run(entry, root, ["doctor", "--json"]);

    expect(result.stderr).toBe("");
    expect(result.status).toBe(3);
    expect(JSON.parse(result.stdout)).toEqual({
      argv1: entry,
      args: ["doctor", "--json"],
    });
  });

  it.each([
    [["hook", "run", "--vendor", "claude"], "asked for run --vendor claude"],
    [["hook", "probe"], "asked for probe\nmain"],
    [["hook"], "asked for\nmain"],
    [["hook:probe"], "main"],
    [["-g", "hook", "run"], "main"],
    [["update"], "main"],
    [[], "main"],
  ])("loads the whole CLI for %j unless it is a hook", (args, output) => {
    const { root, entry } = setup('console.log("main")');

    expect(run(entry, root, args).stdout.trim()).toBe(output);
  });

  it("enables the compile cache before the bundle loads", () => {
    const { root, entry } = setup(
      [
        'import module from "node:module";',
        "console.log(module.getCompileCacheDir?.() ?? '');",
      ].join("\n"),
    );

    const result = run(entry, root);

    expect(result.status).toBe(0);
    expect(result.stdout.trim()).toContain("node-compile-cache");
  });

  it("writes an executable entry", {
    skip: process.platform === "win32",
  }, () => {
    const { entry } = setup("");
    expect(statSync(entry).mode & 0o111).not.toBe(0);
  });
});
