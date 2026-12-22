import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { describeArtifact, noteArtifactDiff, readArtifacts } from "./notes.js";
import type { UpdateUI } from "./ui.js";

// The assertions compare plain text.
vi.mock("picocolors", () => ({
  default: new Proxy({}, { get: () => (value: string) => value }),
}));

const tempRoots: string[] = [];

afterEach(() => {
  for (const root of tempRoots) {
    rmSync(root, { recursive: true, force: true });
  }
  tempRoots.length = 0;
});

function makeProject(skills: string[], workflows: string[]): string {
  const root = mkdtempSync(join(tmpdir(), "oma-artifacts-"));
  tempRoots.push(root);

  const skillsDir = join(root, ".agents", "skills");
  mkdirSync(skillsDir, { recursive: true });
  for (const s of skills) {
    mkdirSync(join(skillsDir, s), { recursive: true });
  }
  // ignored entries
  mkdirSync(join(skillsDir, "_shared"), { recursive: true });
  writeFileSync(join(skillsDir, "_version.json"), "{}");

  const workflowsDir = join(root, ".agents", "workflows");
  mkdirSync(workflowsDir, { recursive: true });
  for (const w of workflows) {
    writeFileSync(join(workflowsDir, `${w}.md`), "# wf");
  }
  // composite workflow dir: should be ignored
  mkdirSync(join(workflowsDir, "ralph"), { recursive: true });

  return root;
}

describe("readArtifacts", () => {
  it("lists oma-* skill dirs and *.md workflows, ignoring internal entries", () => {
    const root = makeProject(
      ["oma-frontend", "oma-backend"],
      ["plan", "review"],
    );

    expect(readArtifacts(root)).toEqual({
      skills: ["oma-backend", "oma-frontend"],
      workflows: ["plan", "review"],
    });
  });

  it("returns empty arrays when directories do not exist", () => {
    const root = mkdtempSync(join(tmpdir(), "oma-artifacts-empty-"));
    tempRoots.push(root);

    expect(readArtifacts(root)).toEqual({ skills: [], workflows: [] });
  });
});

describe("noteArtifactDiff", () => {
  const ui = () => ({ note: vi.fn() }) as never as UpdateUI;

  it("names added and removed skills and workflows", () => {
    const root = makeProject(["oma-backend", "oma-new"], ["plan", "deepsec"]);
    const target = ui();

    noteArtifactDiff(target, root, {
      skills: ["oma-backend", "oma-old"],
      workflows: ["plan", "ralph"],
    });

    expect(target.note).toHaveBeenCalledWith(
      [
        "+ Skills",
        "  oma-new",
        "- Skills oma-old",
        "+ Workflows",
        "  deepsec",
        "- Workflows ralph",
      ].join("\n"),
      "What's new",
    );
  });

  it("stays silent when nothing changed", () => {
    const root = makeProject(["oma-backend"], ["plan"]);
    const target = ui();

    noteArtifactDiff(target, root, readArtifacts(root));

    expect(target.note).not.toHaveBeenCalled();
  });
});

describe("describeArtifact", () => {
  function describeWorkflow(content: string): string {
    const root = makeProject([], ["plan"]);
    writeFileSync(join(root, ".agents", "workflows", "plan.md"), content);
    return describeArtifact(root, "workflows", "plan");
  }

  it("shows the first sentence of the description", () => {
    expect(
      describeWorkflow(
        "---\ndescription: First sentence here. Second sentence ignored.\n---\n\n# body\n",
      ),
    ).toBe("  plan: First sentence here.");
  });

  it("shortens a very long sentence", () => {
    const line = describeWorkflow(
      `---\ndescription: ${"a".repeat(150)}\n---\n`,
    );
    expect(line).toBe(`  plan: ${"a".repeat(97)}...`);
  });

  it("shows the name alone without a description", () => {
    expect(describeWorkflow("# no frontmatter\n")).toBe("  plan");
    expect(describeArtifact("/nonexistent", "skills", "oma-x")).toBe("  oma-x");
  });

  it("reads a skill from its SKILL.md", () => {
    const root = makeProject(["oma-test"], []);
    writeFileSync(
      join(root, ".agents", "skills", "oma-test", "SKILL.md"),
      "---\ndescription: Skill summary.\n---\n",
    );
    expect(describeArtifact(root, "skills", "oma-test")).toBe(
      "  oma-test: Skill summary.",
    );
  });
});
