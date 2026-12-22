import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { detectWorkspace } from "./workspaces.js";

describe("detectWorkspace", () => {
  const tempRoots: string[] = [];
  const originalCwd = process.cwd();

  function makeTempRoot(): string {
    const root = mkdtempSync(join(tmpdir(), "oma-ws-"));
    tempRoots.push(root);
    return root;
  }

  afterEach(() => {
    process.chdir(originalCwd);
    for (const root of tempRoots) {
      rmSync(root, { recursive: true, force: true });
    }
    tempRoots.length = 0;
  });

  it("returns '.' when no workspace config or candidate exists", () => {
    const root = makeTempRoot();
    process.chdir(root);
    expect(detectWorkspace("frontend")).toBe(".");
  });

  it("picks candidate directories for frontend when no monorepo config", () => {
    const root = makeTempRoot();
    mkdirSync(join(root, "frontend"), { recursive: true });
    process.chdir(root);
    expect(detectWorkspace("frontend")).toBe("frontend");
  });

  it("prefers apps/web over bare frontend in candidate list", () => {
    const root = makeTempRoot();
    mkdirSync(join(root, "apps", "web"), { recursive: true });
    mkdirSync(join(root, "frontend"), { recursive: true });
    process.chdir(root);
    expect(detectWorkspace("frontend")).toBe("apps/web");
  });

  it("ignores packages that only a monorepo config names", () => {
    const root = makeTempRoot();
    mkdirSync(join(root, "packages", "dashboard"), { recursive: true });
    writeFileSync(
      join(root, "pnpm-workspace.yaml"),
      "packages:\n  - packages/*\n",
    );
    process.chdir(root);
    expect(detectWorkspace("frontend")).toBe(".");
  });
});
