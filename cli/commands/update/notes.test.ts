import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
  describeArtifact,
  noteArtifactDiff,
  noteUnlistedRoleFiles,
  readArtifacts,
} from "./notes.js";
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

describe("noteUnlistedRoleFiles", () => {
  const ui = () => ({ note: vi.fn() }) as never as UpdateUI;

  beforeEach(() => {
    // The project's own settings decide; no global layer of the developer.
    vi.stubEnv("OMA_HOME", mkdtempSync(join(tmpdir(), "oma-role-files-home-")));
  });

  afterEach(() => {
    vi.unstubAllEnvs();
  });

  /** A project with one role file of claude in `.claude/agents`. */
  function makeRoleProject(vendors: string): string {
    const root = mkdtempSync(join(tmpdir(), "oma-role-files-"));
    tempRoots.push(root);
    const variants = join(root, ".agents", "agents", "variants");
    mkdirSync(variants, { recursive: true });
    writeFileSync(
      join(variants, "claude.json"),
      JSON.stringify({ vendor: "claude", destDir: ".claude/agents" }),
    );
    writeFileSync(join(root, ".agents", "oma-config.yaml"), vendors);
    mkdirSync(join(root, ".claude", "agents"), { recursive: true });
    writeFileSync(
      join(root, ".claude", "agents", "oma-backend.md"),
      "<!-- Generated by oh-my-agent CLI. Source: .agents/agents/oma-backend.md -->\nbody\n",
    );
    return root;
  }

  it("notes the role files of a host that vendors does not list, once", () => {
    const root = makeRoleProject("vendors: [cursor]\n");
    const target = ui();

    noteUnlistedRoleFiles(target, root, root);

    expect(target.note).toHaveBeenCalledTimes(1);
    expect(target.note).toHaveBeenCalledWith(
      ".claude has role files from an older OMA, but claude is not in `vendors` (.agents/oma-config.yaml), so they were not updated. Add it there and run `oma link`, or delete the files.",
      "Role files",
    );
  });

  it("stays silent when every host with role files is listed", () => {
    const root = makeRoleProject("vendors: [claude]\n");
    const target = ui();

    noteUnlistedRoleFiles(target, root, root);

    expect(target.note).not.toHaveBeenCalled();
  });

  it("stays silent for a host this run updated anyway", () => {
    const root = makeRoleProject("vendors: [cursor]\n");
    const target = ui();

    noteUnlistedRoleFiles(target, root, root, ["claude"]);

    expect(target.note).not.toHaveBeenCalled();
  });
});
