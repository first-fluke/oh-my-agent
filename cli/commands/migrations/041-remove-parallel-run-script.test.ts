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
import { migrateRemoveParallelRunScript } from "./041-remove-parallel-run-script.js";

const tempRoots: string[] = [];

afterEach(() => {
  for (const root of tempRoots) rmSync(root, { recursive: true, force: true });
  tempRoots.length = 0;
});

function project(files: Record<string, string>): string {
  const root = mkdtempSync(join(tmpdir(), "oma-migrate-041-"));
  tempRoots.push(root);
  const dir = join(root, ".agents", "skills", "oma-orchestration", "scripts");
  mkdirSync(dir, { recursive: true });
  for (const [name, body] of Object.entries(files))
    writeFileSync(join(dir, name), body);
  return root;
}

const script = (root: string, name: string) =>
  join(root, ".agents", "skills", "oma-orchestration", "scripts", name);

const SHIPPED_WRAPPER =
  '#!/bin/bash\n# parallel-run.sh - Wrapper for oma agent parallel\n# Usage: ./parallel-run.sh <tasks-file.yaml> [--vendor <vendor>]\n#        ./parallel-run.sh --inline "backend:task1" "frontend:task2" ...\n\nexec oma agent parallel "$@"\n';

describe("migrateRemoveParallelRunScript (041)", () => {
  it("removes the shipped wrapper, keeps its siblings, and is then a no-op", () => {
    const root = project({
      "parallel-run.sh": SHIPPED_WRAPPER,
      "spawn-agent.sh": '#!/bin/bash\nexec oma agent spawn "$@"\n',
      "verify.sh": "#!/bin/bash\n",
    });

    expect(migrateRemoveParallelRunScript.up(root)).toEqual([
      "skills/oma-orchestration/scripts/parallel-run.sh (removed retired script; `oma agent parallel` is gone, use `oma agent spawn`)",
    ]);
    expect(existsSync(script(root, "parallel-run.sh"))).toBe(false);
    expect(existsSync(script(root, "spawn-agent.sh"))).toBe(true);
    expect(existsSync(script(root, "verify.sh"))).toBe(true);
    expect(migrateRemoveParallelRunScript.up(root)).toEqual([]);
  });

  // A project that skipped releases still holds an earlier shipped version.
  it.each([
    [
      "the colon spelling",
      '#!/bin/bash\n# parallel-run.sh - Wrapper for oma agent:parallel\n\nexec oma agent:parallel "$@"\n',
    ],
    [
      "the original full script",
      "#!/bin/bash\n# parallel-run.sh - Run multiple sub-agents in parallel\n# Usage: ./parallel-run.sh <tasks-file.yaml> [--vendor <vendor>]\n\nset -e\n",
    ],
  ])("removes an earlier shipped version: %s", (_label, body) => {
    const root = project({ "parallel-run.sh": body });

    expect(migrateRemoveParallelRunScript.up(root)).toHaveLength(1);
    expect(existsSync(script(root, "parallel-run.sh"))).toBe(false);
  });

  it("leaves a project script of the same name in place", () => {
    const root = project({
      "parallel-run.sh":
        "#!/bin/bash\n# Runs our integration suites side by side.\nmake -j4 integration\n",
    });

    expect(migrateRemoveParallelRunScript.up(root)).toEqual([]);
    expect(existsSync(script(root, "parallel-run.sh"))).toBe(true);
  });

  it("does nothing when the script is absent", () => {
    const root = mkdtempSync(join(tmpdir(), "oma-migrate-041-"));
    tempRoots.push(root);

    expect(migrateRemoveParallelRunScript.up(root)).toEqual([]);
  });
});
