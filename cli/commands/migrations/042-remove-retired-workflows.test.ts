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

/** The description each file carried in every release that shipped it. */
const SHIPPED: Record<string, string> = {
  "setup.md":
    "Initial setup workflow — verify CLI installations, check MCP connections, configure language and agent-CLI mapping",
  "exec-plan.md":
    "Create, manage, and track execution plans as first-class repository artifacts in docs/exec-plans/",
  "coordinate.md":
    "Coordinate multiple agents for a complex multi-domain project using PM planning, parallel agent spawning, and QA review",
  "coordinate-pro.md":
    "Thorough version of coordinate - high-quality development workflow with 11 review steps out of 17",
  "pdf.md":
    "Convert PDF to Markdown using opendataloader-pdf, extracting text, tables, headings, and images with correct reading order",
  "deepsec.md":
    "Drive the `oma-deepsec` skill end-to-end. Installs `.deepsec/`, calibrates cost, runs the right scan/process/triage/revalidate/export pass, gates PRs with `process --diff`, writes custom matchers, and routes findings to follow-up specialists.",
};

describe("migrateRemoveRetiredWorkflows (042)", () => {
  it("removes every retired shipped workflow and is then a no-op", () => {
    const root = project({
      ...Object.fromEntries(
        Object.entries(SHIPPED).map(([name, description]) => [
          name,
          body(description),
        ]),
      ),
      "work.md": "---\nname: work\n---\n",
    });

    expect(migrateRemoveRetiredWorkflows.up(root)).toEqual([
      "workflows/setup.md (removed retired workflow; use `oma install` / `oma doctor`)",
      "workflows/exec-plan.md (removed retired workflow; use /plan)",
      "workflows/coordinate.md (removed retired workflow; use /work)",
      "workflows/coordinate-pro.md (removed retired workflow; use /ultrawork)",
      "workflows/pdf.md (removed retired workflow; use /convert)",
      "workflows/deepsec.md (removed retired workflow; use /security)",
    ]);
    for (const name of Object.keys(SHIPPED))
      expect(existsSync(workflow(root, name))).toBe(false);
    expect(existsSync(workflow(root, "work.md"))).toBe(true);
    expect(migrateRemoveRetiredWorkflows.up(root)).toEqual([]);
  });

  it.each([
    [
      "pdf.md",
      "Convert PDF to Markdown using opendataloader-pdf — extracts text, tables, headings, and images with correct reading order",
    ],
    [
      "deepsec.md",
      "Drive the `oma-deepsec` skill end-to-end — install `.deepsec/`, calibrate cost, run the right scan/process/triage/revalidate/export pass, gate PRs with `process --diff`, write custom matchers, and route findings to follow-up specialists.",
    ],
  ])("removes an earlier shipped version of %s", (name, description) => {
    const root = project({ [name]: body(description) });

    expect(migrateRemoveRetiredWorkflows.up(root)).toHaveLength(1);
    expect(existsSync(workflow(root, name))).toBe(false);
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
