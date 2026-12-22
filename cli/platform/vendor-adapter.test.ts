/**
 * Regression — antigravity is a homeOnly vendor: agy never reads a
 * project-scoped `.gemini/antigravity-cli/` (settings live in HOME, workspace
 * hooks in `.agents/hooks.json`), so installVendorAdaptations must NOT
 * materialize one.
 */

import { existsSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const fakeHome = { dir: "" };

vi.mock("node:os", async (importOriginal) => {
  const actual = await importOriginal<typeof import("node:os")>();
  return { ...actual, homedir: () => fakeHome.dir || actual.homedir() };
});

import { installVendorAdaptations } from "./vendor-adapter.js";

const repoRoot = join(dirname(fileURLToPath(import.meta.url)), "..", "..");
const AGY_PROJECT_REL = join(".gemini", "antigravity-cli");

describe("installVendorAdaptations — antigravity homeOnly", () => {
  let installRoot: string;

  beforeEach(() => {
    installRoot = mkdtempSync(join(tmpdir(), "oma-vendor-adapter-"));
    fakeHome.dir = mkdtempSync(join(tmpdir(), "oma-fake-home-"));
  });

  afterEach(() => {
    rmSync(installRoot, { recursive: true, force: true });
    rmSync(fakeHome.dir, { recursive: true, force: true });
    fakeHome.dir = "";
  });

  it("does not create a project .gemini/antigravity-cli/ install", () => {
    installVendorAdaptations(repoRoot, installRoot, ["antigravity"]);
    expect(existsSync(join(installRoot, AGY_PROJECT_REL))).toBe(false);
  });
});

describe("installVendorAdaptations — Qwen native agents", () => {
  let installRoot: string;

  beforeEach(() => {
    installRoot = mkdtempSync(join(tmpdir(), "oma-qwen-vendor-adapter-"));
  });

  afterEach(() => {
    rmSync(installRoot, { recursive: true, force: true });
  });

  it("installs Qwen Code project subagents during vendor reconciliation", () => {
    installVendorAdaptations(repoRoot, installRoot, ["qwen"]);

    const backendAgent = join(
      installRoot,
      ".qwen",
      "agents",
      "backend-engineer.md",
    );
    expect(existsSync(backendAgent)).toBe(true);
  });
});
