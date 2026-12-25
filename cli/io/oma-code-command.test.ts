/**
 * Windows has no process.execve: the command starts the program directly
 * there, and Node prints no experimental warning.
 */

import { spawnSync } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";

const ENTRY = join(import.meta.dirname, "..", "oma-code.ts");

describe.skipIf(process.platform !== "win32")(
  "the oma-code command on Windows",
  () => {
    let home: string;

    beforeEach(() => {
      home = mkdtempSync(join(tmpdir(), "oma-code-command-"));
    });
    afterEach(() => {
      rmSync(home, { recursive: true, force: true });
    });

    it("starts the program without an experimental warning", () => {
      // Node itself is a program that every system has.
      const result = spawnSync(process.execPath, [ENTRY, "--version"], {
        encoding: "utf8",
        env: { ...process.env, OMA_HOME: home, OMA_CODE_BIN: process.execPath },
      });

      expect(result.stdout.trim()).toBe(process.version);
      expect(result.stderr).not.toContain("process.execve");
    });
  },
);
