/**
 * The refactor guard on a real git project: a stop is blocked, at most
 * MAX_STOP_BLOCKS times per file, while a changed code file is over the line
 * budget. Opt-in via `refactor_guard.enabled`; fail-open everywhere else.
 */

import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
  countLines,
  isRefactorableFile,
  loadGuardConfig,
  MAX_STOP_BLOCKS,
  run,
} from "../../../.agents/hooks/core/refactor-guard.ts";
import { resolveHookConfig } from "../commands/hook/hook-config.js";

let projectDir: string;

function writeConfig(body: string): void {
  mkdirSync(join(projectDir, ".agents"), { recursive: true });
  writeFileSync(join(projectDir, ".agents", "oma-config.yaml"), body);
}

/** The config as the dispatcher hands it to the handler. */
function config() {
  return resolveHookConfig(projectDir).config;
}

function enableGuard(maxLines = 500): void {
  writeConfig(`refactor_guard:\n  enabled: true\n  max_lines: ${maxLines}\n`);
}

function writeSource(relPath: string, lines: number): void {
  const abs = join(projectDir, relPath);
  mkdirSync(join(abs, ".."), { recursive: true });
  writeFileSync(abs, `${Array(lines).fill("const x = 1;").join("\n")}\n`);
}

function git(...args: string[]): void {
  execFileSync("git", args, { cwd: projectDir, stdio: "ignore" });
}

function commitAll(): void {
  git("add", "-A");
  git("-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "init");
}

/** Block reason of a stop, or null when the stop is allowed. */
async function stop(sid = "sid-1", cwd = projectDir): Promise<string | null> {
  const result = await run(
    { kind: "stop", cwd },
    { vendor: "claude", cwd, sid, config: config() },
  );
  return result?.type === "block" ? result.reason : null;
}

beforeEach(() => {
  projectDir = mkdtempSync(join(tmpdir(), "oma-refactor-guard-"));
  git("init", "-q");
});

afterEach(() => {
  rmSync(projectDir, { recursive: true, force: true });
});

describe("refactor-guard — blocks a stop over budget", () => {
  it("counts modified, staged and untracked files, not committed ones", async () => {
    enableGuard();
    for (const name of ["committed", "modified", "staged"]) {
      writeSource(`src/${name}.ts`, 501);
    }
    commitAll();
    writeSource("src/modified.ts", 502);
    writeSource("src/staged.ts", 503);
    git("add", "src/staged.ts");
    writeSource("src/new.ts", 504);

    const reason = await stop();
    expect(reason).toContain(
      "src/modified.ts (502 lines), src/new.ts (504 lines), src/staged.ts (503 lines)",
    );
    expect(reason).not.toContain("committed.ts");
    expect(reason).toContain("refactor-engineer");
  });

  it("works before the first commit and in a project below the git root", async () => {
    enableGuard();
    writeSource("apps/api/src/big.ts", 600);
    expect(await stop("sid-1", join(projectDir, "apps", "api"))).toContain(
      "src/big.ts (600 lines)",
    );
  });

  it("honours a custom max_lines budget", async () => {
    enableGuard(100);
    writeSource("src/mid.ts", 150);
    expect(await stop()).toContain("src/mid.ts");
  });

  it("allows the stop once files fit the budget", async () => {
    enableGuard();
    writeSource("src/ok.ts", 501);
    expect(await stop()).toContain("src/ok.ts");
    writeSource("src/ok.ts", 500);
    expect(await stop()).toBeNull();
  });

  it(`gives up after ${MAX_STOP_BLOCKS} blocks per file and session`, async () => {
    enableGuard();
    writeSource("src/big.ts", 800);
    for (let i = 0; i < MAX_STOP_BLOCKS; i++) {
      expect(await stop()).toContain("src/big.ts");
    }
    expect(await stop()).toBeNull();
    expect(await stop("sid-2")).toContain("src/big.ts");
  });
});

describe("refactor-guard — opt-in gate and fail-open paths", () => {
  it.each(["language: en\n", "refactor_guard:\n  enabled: false\n"])(
    "stays silent with %j",
    async (yaml) => {
      writeConfig(yaml);
      writeSource("src/big.ts", 800);
      expect(await stop()).toBeNull();
    },
  );

  it("ignores non-code files, generated trees and deleted files", async () => {
    enableGuard();
    writeSource("src/gone.ts", 900);
    commitAll();
    rmSync(join(projectDir, "src/gone.ts"));
    writeSource("docs/huge.md", 900);
    writeSource("node_modules/pkg/index.ts", 900);
    writeSource("src/types.d.ts", 900);
    expect(await stop()).toBeNull();
  });

  it("does nothing outside a git repository", async () => {
    enableGuard();
    writeSource("src/big.ts", 800);
    rmSync(join(projectDir, ".git"), { recursive: true });
    expect(await stop()).toBeNull();
  });
});

describe("refactor-guard helpers", () => {
  it("countLines ignores a trailing newline and handles empty files", () => {
    expect(countLines("")).toBe(0);
    expect(countLines("a\nb")).toBe(2);
    expect(countLines("a\nb\n")).toBe(2);
    expect(countLines("a\r\nb\r\n")).toBe(2);
  });

  it("isRefactorableFile classifies by extension and location", () => {
    expect(isRefactorableFile("src/app.ts")).toBe(true);
    expect(isRefactorableFile("lib/main.py")).toBe(true);
    expect(isRefactorableFile("README.md")).toBe(false);
    expect(isRefactorableFile("src/gen.d.ts")).toBe(false);
    expect(isRefactorableFile("dist/app.js")).toBe(false);
    expect(isRefactorableFile("a/node_modules/x/y.ts")).toBe(false);
    expect(isRefactorableFile("../outside.ts")).toBe(false);
  });

  it("loadGuardConfig parses the refactor_guard block with defaults", () => {
    writeConfig(
      "language: en\nrefactor_guard:\n  # opt in\n  enabled: true\n  max_lines: 250\nscm:\n  conventional_commits: true\n",
    );
    expect(loadGuardConfig(config())).toEqual({
      enabled: true,
      maxLines: 250,
    });
    writeConfig("language: en\n");
    expect(loadGuardConfig(config())).toEqual({
      enabled: false,
      maxLines: 500,
    });
  });

  it("loadGuardConfig accepts the values the config template documents", () => {
    // The template annotates every key with a trailing comment; uncommenting
    // those lines verbatim used to parse as "off", so the flag looked broken.
    writeConfig(
      "refactor_guard:  # forced refactor\n  enabled: true      # opt-in — off by default\n  max_lines: 300      # line budget per file\n",
    );
    expect(loadGuardConfig(config())).toEqual({
      enabled: true,
      maxLines: 300,
    });

    // YAML 1.1 booleans and quoted scalars, matching the rest of oma-config.
    for (const truthy of ["True", "yes", "on", '"true"']) {
      writeConfig(`refactor_guard:\n  enabled: ${truthy}\n`);
      expect(loadGuardConfig(config()).enabled).toBe(true);
    }
    for (const falsy of ["False", "no", "off", "'false'"]) {
      writeConfig(`refactor_guard:\n  enabled: ${falsy}\n`);
      expect(loadGuardConfig(config()).enabled).toBe(false);
    }
  });

  it("loadGuardConfig keeps defaults for unparseable values", () => {
    // Fail closed: a typo'd key or junk value must not silently enable forced
    // refactoring, nor blow up the hook.
    writeConfig("refactor_guard:\n  enable: true\n");
    expect(loadGuardConfig(config())).toEqual({
      enabled: false,
      maxLines: 500,
    });
    writeConfig("refactor_guard:\n  enabled: maybe\n  max_lines: lots\n");
    expect(loadGuardConfig(config())).toEqual({
      enabled: false,
      maxLines: 500,
    });
  });
});
