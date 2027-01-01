/**
 * A tool call reaches `oma hook run` once per registration: the global
 * install's hook yields to the project's own, and nothing else is dropped, so
 * scm-guard sees every parallel call.
 *
 * These cases drive the generated wrapper → source CLI → real handler chain.
 */

import { spawn } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { generateOmaHookWrapper } from "../platform/hooks-composer.js";

const REPO_ROOT = join(__dirname, "..", "..", "..");
const SOURCE_CLI = join(REPO_ROOT, "apps/cli", "cli.ts");
const HOOK_ARGS = [
  "--vendor",
  "claude",
  "--event",
  "PreToolUse",
  "--matcher",
  "Bash|Grep|Glob",
];

let root: string;
let project: string;
let projectWrapper: string;
let globalWrapper: string;
let fakeOma: string;

function writeWrapper(dir: string, omaHome?: string): string {
  mkdirSync(dir, { recursive: true });
  const path = join(dir, "oma-hook.sh");
  writeFileSync(path, generateOmaHookWrapper(omaHome), { mode: 0o755 });
  return path;
}

function payload(command: string, toolUseId: string): string {
  return JSON.stringify({
    session_id: "dedup-e2e",
    hook_event_name: "PreToolUse",
    tool_name: "Bash",
    tool_use_id: toolUseId,
    tool_input: { command },
    cwd: project,
  });
}

function runWrapper(
  wrapper: string,
  input: string,
): Promise<{ status: number | null; stdout: string }> {
  return new Promise((resolve, reject) => {
    const child = spawn("bash", [wrapper, ...HOOK_ARGS], {
      cwd: project,
      env: {
        ...process.env,
        OMA_BIN: fakeOma,
        OMA_SOURCE_CLI: SOURCE_CLI,
        OMA_NO_AGENTMEMORY: "1",
        OMA_SKIP_VERSION_CHECK: "1",
      },
    });
    let stdout = "";
    child.stdout.on("data", (chunk: Buffer) => {
      stdout += chunk.toString();
    });
    child.on("error", reject);
    child.on("close", (status) => resolve({ status, stdout: stdout.trim() }));
    child.stdin.end(input);
  });
}

const denied = (stdout: string) =>
  stdout.includes('"permissionDecision":"deny"');

beforeEach(() => {
  root = mkdtempSync(join(tmpdir(), "oma-hook-dedup-e2e-"));
  project = join(root, "project");
  mkdirSync(project);
  projectWrapper = writeWrapper(join(project, ".claude", "hooks"));
  globalWrapper = writeWrapper(
    join(root, "home", ".claude", "hooks"),
    join(root, "home", ".oma"),
  );
  fakeOma = join(root, "oma");
  writeFileSync(fakeOma, '#!/bin/sh\nexec bun "$OMA_SOURCE_CLI" "$@"\n', {
    mode: 0o755,
  });
});

afterEach(() => {
  rmSync(root, { recursive: true, force: true });
});

describe.skipIf(process.platform === "win32")("oma hook dedup (e2e)", () => {
  it("guards every parallel tool call, the same one included", async () => {
    const [readme, secret, repeat] = await Promise.all([
      runWrapper(projectWrapper, payload("git add README.md", "toolu_A")),
      runWrapper(projectWrapper, payload("git add .env", "toolu_B")),
      runWrapper(projectWrapper, payload("git add .env", "toolu_B")),
    ]);
    expect([readme, secret, repeat].map((r) => r.status)).toEqual([0, 0, 0]);
    expect(readme.stdout).toBe("");
    expect(denied(secret.stdout)).toBe(true);
    expect(denied(repeat.stdout)).toBe(true);
  });

  it("runs the global hook only where the project has none", async () => {
    const input = payload("git add .env", "toolu_dup");
    const alone = await runWrapper(globalWrapper, input);
    expect(denied(alone.stdout)).toBe(true);

    writeFileSync(
      join(project, ".claude", "settings.json"),
      JSON.stringify({ hooks: { PreToolUse: [{ command: projectWrapper }] } }),
    );
    const [own, global] = await Promise.all([
      runWrapper(projectWrapper, input),
      runWrapper(globalWrapper, input),
    ]);
    expect(denied(own.stdout)).toBe(true);
    expect(global).toEqual({ status: 0, stdout: "" });
  });
});
