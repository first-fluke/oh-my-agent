import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { migrateRemoveRetiredWorkflows } from "./042-remove-retired-workflows.js";

const tempRoots: string[] = [];

afterEach(() => {
  for (const root of tempRoots) rmSync(root, { recursive: true, force: true });
  tempRoots.length = 0;
});

function project(files: Record<string, string>): string {
  const root = mkdtempSync(join(tmpdir(), "oma-migrate-042-"));
  tempRoots.push(root);
  const dir = join(root, ".agents", "workflows");
  mkdirSync(dir, { recursive: true });
  for (const [name, body] of Object.entries(files))
    writeFileSync(join(dir, name), body);
  return root;
}

const workflow = (root: string, name: string) =>
  join(root, ".agents", "workflows", name);

const body = (description: string) =>
  `---\ndescription: ${description}\n---\n\nRun \`/orchestrate\` next.\n`;

// Historical official workflow, Git blob 960c93646.
const SHIPPED = readFileSync(
  new URL("./__fixtures__/042-coordinate.stock.md", import.meta.url),
  "utf-8",
);

describe("migrateRemoveRetiredWorkflows (042)", () => {
  it.each([SHIPPED, SHIPPED.replace(/\n/g, "\r\n")])(
    "removes only stock content and is idempotent",
    (content) => {
      const root = project({ "coordinate.md": content, "work.md": "keep" });
      expect(migrateRemoveRetiredWorkflows.up(root)).toEqual([
        "workflows/coordinate.md (removed retired workflow; use /work)",
      ]);
      expect(existsSync(workflow(root, "coordinate.md"))).toBe(false);
      expect(existsSync(workflow(root, "work.md"))).toBe(true);
      expect(migrateRemoveRetiredWorkflows.up(root)).toEqual([]);
    },
  );

  it("preserves a body-only edit with the original frontmatter", () => {
    const content = `${SHIPPED}\nTeam-specific release sign-off checklist.\n`;
    const root = project({ "coordinate.md": content });
    expect(migrateRemoveRetiredWorkflows.up(root)).toEqual([]);
    expect(readFileSync(workflow(root, "coordinate.md"), "utf-8")).toBe(
      content,
    );
  });

  it.each([
    ["setup.md", "Set up the local Postgres and seed data for this service"],
    ["exec-plan.md", "How the finance team executes the quarterly plan"],
    ["coordinate.md", "Coordinate the release train across the three apps"],
    ["pdf.md", "Render invoices to PDF with the billing service"],
  ])("leaves a project workflow named %s in place", (name, description) => {
    const root = project({ [name]: body(description) });

    expect(migrateRemoveRetiredWorkflows.up(root)).toEqual([]);
    expect(existsSync(workflow(root, name))).toBe(true);
  });

  it("does nothing when no workflows directory exists", () => {
    const root = mkdtempSync(join(tmpdir(), "oma-migrate-042-"));
    tempRoots.push(root);

    expect(migrateRemoveRetiredWorkflows.up(root)).toEqual([]);
  });
});
