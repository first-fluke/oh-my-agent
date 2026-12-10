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
import { migrateRemoveParallelTasksTemplate } from "./043-remove-parallel-tasks-template.js";

const tempRoots: string[] = [];

afterEach(() => {
  for (const root of tempRoots) rmSync(root, { recursive: true, force: true });
  tempRoots.length = 0;
});

const templates = (root: string) =>
  join(root, ".agents", "skills", "oma-orchestration", "templates");

function project(files: Record<string, string>): string {
  const root = mkdtempSync(join(tmpdir(), "oma-migrate-043-"));
  tempRoots.push(root);
  mkdirSync(templates(root), { recursive: true });
  for (const [name, body] of Object.entries(files))
    writeFileSync(join(templates(root), name), body);
  return root;
}

const SHIPPED = `# Example parallel tasks file
# Usage: ./parallel-run.sh tasks-example.yaml

tasks:
  - agent: backend
    task: "Implement JWT authentication with register and login endpoints"
    workspace: ./backend

  - agent: frontend
    task: "Create login and registration forms with validation"
    workspace: ./frontend

  - agent: mobile
    task: "Build authentication screens for iOS and Android"
    workspace: ./mobile
`;
const ACTION =
  "skills/oma-orchestration/templates/tasks-example.yaml (removed retired template; `parallel-run.sh` and `oma agent parallel` are gone, use `oma agent spawn`)";

describe("migrateRemoveParallelTasksTemplate (043)", () => {
  it("removes the shipped template with its emptied folder and is then a no-op", () => {
    const root = project({ "tasks-example.yaml": SHIPPED });

    expect(migrateRemoveParallelTasksTemplate.up(root)).toEqual([ACTION]);
    expect(existsSync(templates(root))).toBe(false);
    expect(migrateRemoveParallelTasksTemplate.up(root)).toEqual([]);
  });

  it("removes a CRLF checkout of the shipped template", () => {
    const root = project({
      "tasks-example.yaml": SHIPPED.replace(/\n/g, "\r\n"),
    });

    expect(migrateRemoveParallelTasksTemplate.up(root)).toEqual([ACTION]);
  });

  it("keeps the other files in the folder", () => {
    const root = project({
      "tasks-example.yaml": SHIPPED,
      "my-task.md": "mine\n",
    });

    expect(migrateRemoveParallelTasksTemplate.up(root)).toEqual([ACTION]);
    expect(existsSync(join(templates(root), "tasks-example.yaml"))).toBe(false);
    expect(existsSync(join(templates(root), "my-task.md"))).toBe(true);
  });

  it("keeps a project's own file that reuses the name", () => {
    const root = project({
      "tasks-example.yaml": "# Our release tasks\ntasks:\n  - agent: qa\n",
    });

    expect(migrateRemoveParallelTasksTemplate.up(root)).toEqual([]);
    expect(existsSync(join(templates(root), "tasks-example.yaml"))).toBe(true);
  });

  it("preserves edits that retain the exact shipped header", () => {
    const edited = SHIPPED.replace("./backend", "./team-api");
    const root = project({ "tasks-example.yaml": edited });

    expect(migrateRemoveParallelTasksTemplate.up(root)).toEqual([]);
    expect(
      readFileSync(join(templates(root), "tasks-example.yaml"), "utf-8"),
    ).toBe(edited);
  });

  it("does nothing when the template is absent", () => {
    const root = mkdtempSync(join(tmpdir(), "oma-migrate-043-"));
    tempRoots.push(root);

    expect(migrateRemoveParallelTasksTemplate.up(root)).toEqual([]);
  });
});
