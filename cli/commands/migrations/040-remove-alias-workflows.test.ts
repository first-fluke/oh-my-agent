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
import { migrateRemoveAliasWorkflows } from "./040-remove-alias-workflows.js";

const tempRoots: string[] = [];

afterEach(() => {
  for (const root of tempRoots) rmSync(root, { recursive: true, force: true });
  tempRoots.length = 0;
});

function project(files: Record<string, string>): string {
  const root = mkdtempSync(join(tmpdir(), "oma-migrate-040-"));
  tempRoots.push(root);
  const dir = join(root, ".agents", "workflows");
  mkdirSync(dir, { recursive: true });
  for (const [name, body] of Object.entries(files))
    writeFileSync(join(dir, name), body);
  return root;
}

const workflow = (root: string, name: string) =>
  join(root, ".agents", "workflows", name);

const ORCHESTRATE_ALIAS =
  "---\nname: orchestrate\ndescription: Deprecated alias of work. Plans or loads tasks, dispatches parallel specialist agents, and verifies results\n---\n";
const RALPH_ALIAS =
  "---\nname: ralph\ndescription: Deprecated alias of oma-mode. Repeats work until an independent judge passes every completion criterion\n---\n";

describe("migrateRemoveAliasWorkflows (040)", () => {
  it("removes both shipped aliases and is then a no-op", () => {
    const root = project({
      "orchestrate.md": ORCHESTRATE_ALIAS,
      "ralph.md": RALPH_ALIAS,
      "work.md": "---\nname: work\n---\n",
    });

    expect(migrateRemoveAliasWorkflows.up(root)).toEqual([
      "workflows/orchestrate.md (removed retired workflow; use /work)",
      "workflows/ralph.md (removed retired workflow; use /oma-mode)",
    ]);
    expect(existsSync(workflow(root, "orchestrate.md"))).toBe(false);
    expect(existsSync(workflow(root, "ralph.md"))).toBe(false);
    expect(existsSync(workflow(root, "work.md"))).toBe(true);
    expect(migrateRemoveAliasWorkflows.up(root)).toEqual([]);
  });

  // A project that skipped releases still holds the full pre-alias workflow.
  it.each([
    [
      "orchestrate.md",
      "---\nname: orchestrate\ndescription: Automated parallel agent execution that spawns CLI subagents via native dispatch or `oma agent spawn`, coordinates through durable file state, monitors progress, and runs verification\n---\n",
    ],
    [
      "orchestrate.md",
      "---\ndescription: Automated CLI-based parallel agent execution — spawn subagents via Gemini CLI, coordinate through MCP Memory, monitor progress, and run verification\n---\n",
    ],
    [
      "ralph.md",
      "---\nname: ralph\ndescription: Ralph - persistent self-referential execution loop wrapping ultrawork with a spawned independent judge\n---\n",
    ],
  ])("removes an earlier shipped version of %s", (name, body) => {
    const root = project({ [name]: body });

    expect(migrateRemoveAliasWorkflows.up(root)).toHaveLength(1);
    expect(existsSync(workflow(root, name))).toBe(false);
  });

  it.each([
    [
      "orchestrate.md",
      "---\nname: orchestrate\ndescription: Run the nightly data pipeline stages in order\n---\n",
    ],
    [
      "ralph.md",
      "---\nname: ralph\ndescription: Notes for the ralph service on-call rotation\n---\n",
    ],
  ])("leaves a project workflow named %s in place", (name, body) => {
    const root = project({ [name]: body });

    expect(migrateRemoveAliasWorkflows.up(root)).toEqual([]);
    expect(existsSync(workflow(root, name))).toBe(true);
  });

  it("does nothing when neither workflow is present", () => {
    const root = mkdtempSync(join(tmpdir(), "oma-migrate-040-"));
    tempRoots.push(root);

    expect(migrateRemoveAliasWorkflows.up(root)).toEqual([]);
  });
});
