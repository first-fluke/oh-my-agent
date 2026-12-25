import {
  copyFileSync,
  existsSync,
  linkSync,
  lstatSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  renameSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { linkedFile } from "../test/link-assertions.js";
import { toPosixPath } from "../utils/fs-utils.js";
import {
  WORKFLOW_LINK_LEDGER_PATH,
  WorkflowLinkLedger,
} from "./skills-installer/workflow-link-ledger.js";
import {
  clearLegacyWorkflowLinks,
  createVendorWorkflowSymlinks,
  getInstalledWorkflowNames,
  linkSharedWorkflows,
} from "./skills-installer/workflow-links.js";

const WF = "docs";
const WF_BODY =
  "---\nname: docs\ndescription: Docs drift\ndisable-model-invocation: true\n---\n\n# /docs\n";
/** What releases before 12 generated in place of a link. */
const LEGACY_WRAPPER =
  "---\nname: docs\ndescription: Docs drift\n---\n<!-- oma:generated -->\n\nRead and follow `.agents/workflows/docs.md` step by step.\n";

function writeWorkflow(root: string, name: string, body: string): void {
  const dir = join(root, ".agents", "workflows");
  mkdirSync(dir, { recursive: true });
  writeFileSync(join(dir, `${name}.md`), body);
}

describe("getInstalledWorkflowNames", () => {
  let root: string;
  beforeEach(() => {
    root = mkdtempSync(join(tmpdir(), "oma-wf-names-"));
  });
  afterEach(() => rmSync(root, { recursive: true, force: true }));

  it("lists *.md workflow basenames", () => {
    writeWorkflow(root, "docs", WF_BODY);
    writeWorkflow(root, "scm", "---\nname: scm\ndescription: scm\n---\n");
    expect(getInstalledWorkflowNames(root).sort()).toEqual(["docs", "scm"]);
  });

  it("returns empty when no workflows dir", () => {
    expect(getInstalledWorkflowNames(root)).toEqual([]);
  });
});

describe("createVendorWorkflowSymlinks", () => {
  let root: string;
  beforeEach(() => {
    root = mkdtempSync(join(tmpdir(), "oma-wf-symlink-"));
    writeWorkflow(root, WF, WF_BODY);
    const skillDir = join(root, ".agents", "skills", "oma-docs");
    mkdirSync(skillDir, { recursive: true });
    writeFileSync(
      join(skillDir, "SKILL.md"),
      "---\nname: oma-docs\ndescription: Docs fixture\n---\n",
    );
  });
  afterEach(() => rmSync(root, { recursive: true, force: true }));

  const skillFile = (vendor: string) =>
    join(root, `.${vendor}`, "skills", WF, "SKILL.md");
  const workflowFile = () => resolve(root, ".agents", "workflows", `${WF}.md`);

  it("links <vendor>/skills/<wf>/SKILL.md directly at the workflow file", () => {
    const res = createVendorWorkflowSymlinks(root, ["claude"], [WF]);
    expect(res.created.map(toPosixPath)).toContain(`.claude/skills/${WF}`);

    const file = skillFile("claude");
    // Symlink on POSIX; hardlink fallback on unprivileged Windows.
    expect(linkedFile(file, workflowFile())).toBe(resolve(workflowFile()));
    expect(readFileSync(file, "utf-8")).toBe(WF_BODY);
  });

  it("is idempotent (second run reports already linked)", () => {
    createVendorWorkflowSymlinks(root, ["claude"], [WF]);
    const res = createVendorWorkflowSymlinks(root, ["claude"], [WF]);
    expect(res.created).toHaveLength(0);
    expect(res.skipped.map(toPosixPath)).toContain(
      `.claude/skills/${WF} (already linked)`,
    );
  });

  it("replaces a legacy directory-symlink pointing at .agents/skills/<wf>", () => {
    // Simulate the old wrapper + dir-symlink layout ("junction" needs no
    // privilege on Windows and is ignored on POSIX).
    const wrapper = join(root, ".agents", "skills", WF);
    mkdirSync(wrapper, { recursive: true });
    writeFileSync(join(wrapper, "SKILL.md"), LEGACY_WRAPPER);
    const vendorSkills = join(root, ".claude", "skills");
    mkdirSync(vendorSkills, { recursive: true });
    symlinkSync(resolve(wrapper), join(vendorSkills, WF), "junction");

    const res = createVendorWorkflowSymlinks(root, ["claude"], [WF]);
    expect(res.created.map(toPosixPath)).toContain(`.claude/skills/${WF}`);
    expect(linkedFile(skillFile("claude"), workflowFile())).toBe(
      resolve(workflowFile()),
    );
    // The legacy wrapper the junction pointed at is not touched.
    expect(existsSync(join(wrapper, "SKILL.md"))).toBe(true);
  });

  it("replaces a stale generated SKILL.md copy", () => {
    const dir = join(root, ".claude", "skills", WF);
    mkdirSync(dir, { recursive: true });
    writeFileSync(join(dir, "SKILL.md"), LEGACY_WRAPPER);

    const res = createVendorWorkflowSymlinks(root, ["claude"], [WF]);
    expect(res.created.map(toPosixPath)).toContain(`.claude/skills/${WF}`);
    expect(linkedFile(skillFile("claude"), workflowFile())).toBe(
      resolve(workflowFile()),
    );
  });

  it("never touches a user-authored real SKILL.md", () => {
    const dir = join(root, ".claude", "skills", WF);
    mkdirSync(dir, { recursive: true });
    const userBody = "---\nname: docs\n---\nmy own skill\n";
    writeFileSync(join(dir, "SKILL.md"), userBody);

    const res = createVendorWorkflowSymlinks(root, ["claude"], [WF]);
    expect(res.skipped.map(toPosixPath)).toContain(
      `.claude/skills/${WF} (real file exists)`,
    );
    expect(lstatSync(skillFile("claude")).isSymbolicLink()).toBe(false);
    expect(readFileSync(skillFile("claude"), "utf-8")).toBe(userBody);
  });

  it("skips workflows whose file is missing", () => {
    const res = createVendorWorkflowSymlinks(root, ["claude"], ["nonexistent"]);
    expect(res.created).toHaveLength(0);
    expect(res.skipped.map(toPosixPath)).toContain(
      ".claude/skills/nonexistent (disabled: workflow manifest missing, unreadable or invalid)",
    );
  });

  it("links for every host that does not read .agents/skills", () => {
    const res = createVendorWorkflowSymlinks(
      root,
      ["claude", "codex", "kiro"],
      [WF],
    );
    expect(res.created.map(toPosixPath)).toEqual([
      `.claude/skills/${WF}`,
      `.kiro/skills/${WF}`,
    ]);
    expect(linkedFile(skillFile("kiro"), workflowFile())).toBe(
      resolve(workflowFile()),
    );
    expect(existsSync(join(root, ".codex"))).toBe(false);
  });

  // Windows without symlink privilege links workflow files as hardlinks (or
  // copies across volumes). These cases seed that layout directly so they run
  // on every platform.
  describe("hardlink/copy fallback ownership", () => {
    const seedHardlink = () => {
      mkdirSync(join(root, ".claude", "skills", WF), { recursive: true });
      linkSync(workflowFile(), skillFile("claude"));
    };
    const ledgerFile = () => join(root, WORKFLOW_LINK_LEDGER_PATH);

    it("treats a live hardlink of the workflow as already linked and records it", () => {
      seedHardlink();

      const res = createVendorWorkflowSymlinks(root, ["claude"], [WF]);

      expect(res.created).toHaveLength(0);
      expect(res.skipped.map(toPosixPath)).toContain(
        `.claude/skills/${WF} (already linked)`,
      );
      expect(new WorkflowLinkLedger(root).owns(skillFile("claude"))).toBe(true);
    });

    it("relinks a recorded hardlink orphaned by a rewritten workflow file", () => {
      seedHardlink();
      createVendorWorkflowSymlinks(root, ["claude"], [WF]);
      // Atomic rewrite: new inode, the old hardlink keeps the old content.
      const next = `${WF_BODY}\nupdated\n`;
      const tmp = `${workflowFile()}.tmp`;
      writeFileSync(tmp, next);
      renameSync(tmp, workflowFile());

      const res = createVendorWorkflowSymlinks(root, ["claude"], [WF]);

      expect(res.created.map(toPosixPath)).toContain(`.claude/skills/${WF}`);
      expect(linkedFile(skillFile("claude"), workflowFile())).toBe(
        resolve(workflowFile()),
      );
      expect(readFileSync(skillFile("claude"), "utf-8")).toBe(next);
    });

    it("prunes a recorded fallback link once its workflow is gone", () => {
      seedHardlink();
      createVendorWorkflowSymlinks(root, ["claude"], [WF]);
      rmSync(workflowFile());

      createVendorWorkflowSymlinks(root, ["claude"], []);

      expect(existsSync(join(root, ".claude", "skills", WF))).toBe(false);
      expect(
        new WorkflowLinkLedger(root).owns(skillFile("claude"), workflowFile()),
      ).toBe(false);
    });

    it("keeps a recorded copy the user edited", () => {
      mkdirSync(join(root, ".claude", "skills", WF), { recursive: true });
      copyFileSync(workflowFile(), skillFile("claude"));
      const ledger = new WorkflowLinkLedger(root);
      ledger.record(skillFile("claude"), workflowFile(), "copy");
      ledger.save();
      writeFileSync(skillFile("claude"), "my edits\n");
      rmSync(workflowFile());

      createVendorWorkflowSymlinks(root, ["claude"], []);

      expect(readFileSync(skillFile("claude"), "utf-8")).toBe("my edits\n");
    });

    it("takes a copy that equals the workflow for its own without a record", () => {
      // As a clone of a project has it that was committed from Windows.
      mkdirSync(join(root, ".claude", "skills", WF), { recursive: true });
      writeFileSync(skillFile("claude"), WF_BODY.replaceAll("\n", "\r\n"));

      const res = createVendorWorkflowSymlinks(root, ["claude"], [WF]);

      expect(res.created.map(toPosixPath)).toEqual([`.claude/skills/${WF}`]);
      expect(linkedFile(skillFile("claude"), workflowFile())).toBe(
        resolve(workflowFile()),
      );
    });

    it("writes no ledger when every link is a symlink, and records a fallback copy", () => {
      createVendorWorkflowSymlinks(root, ["claude"], [WF]);
      // Where symlinks are unavailable (Windows without the privilege) the
      // fallback copy is recorded in the ledger instead.
      const fellBack = !lstatSync(skillFile("claude")).isSymbolicLink();
      expect(existsSync(ledgerFile())).toBe(fellBack);
      expect(new WorkflowLinkLedger(root).owns(skillFile("claude"))).toBe(
        fellBack,
      );
    });
  });
});

describe("linkSharedWorkflows", () => {
  let root: string;
  beforeEach(() => {
    root = mkdtempSync(join(tmpdir(), "oma-wf-shared-"));
    writeWorkflow(root, "daily", "---\nname: daily\n---\n# /daily\n");
    writeWorkflow(root, "weekly", "---\nname: weekly\n---\n# /weekly\n");
    writeSkill("oma-qa");
  });
  afterEach(() => rmSync(root, { recursive: true, force: true }));

  const shared = (...names: string[]) =>
    join(root, ".agents", "skills", ...names);
  const workflowFile = (name: string) =>
    resolve(root, ".agents", "workflows", `${name}.md`);

  function writeSkill(name: string): void {
    mkdirSync(shared(name), { recursive: true });
    writeFileSync(
      shared(name, "SKILL.md"),
      `---\nname: ${name}\ndescription: Fixture\n---\n`,
    );
  }

  it("shows each workflow beside the skills, and changes nothing again", () => {
    expect(linkSharedWorkflows(root)).toEqual({
      created: [
        join(".agents/skills", "daily"),
        join(".agents/skills", "weekly"),
      ],
      skipped: [],
    });
    for (const name of ["daily", "weekly"])
      expect(linkedFile(shared(name, "SKILL.md"), workflowFile(name))).toBe(
        workflowFile(name),
      );
    expect(linkSharedWorkflows(root).created).toEqual([]);
  });

  it("gives a workflow no entry while a skill that it needs is missing", () => {
    const entry = () => existsSync(shared("weekly"));
    writeWorkflow(
      root,
      "weekly",
      "---\nname: weekly\ndependencies: {required: [oma-qa]}\n---\n",
    );
    linkSharedWorkflows(root);
    expect(entry()).toBe(true);

    rmSync(shared("oma-qa"), { recursive: true });
    expect(linkSharedWorkflows(root).skipped).toContain(
      `${join(".agents/skills", "weekly")} (disabled: missing required skills oma-qa)`,
    );
    expect(entry()).toBe(false);

    writeSkill("oma-qa");
    linkSharedWorkflows(root);
    expect(entry()).toBe(true);
  });

  it("removes the entry of a workflow that is gone", () => {
    linkSharedWorkflows(root);
    rmSync(workflowFile("weekly"));

    linkSharedWorkflows(root);

    expect(readdirSync(shared()).sort()).toEqual(["daily", "oma-qa"]);
  });

  it("keeps a skill of the user with the name of a workflow", () => {
    writeSkill("daily");

    expect(linkSharedWorkflows(root)).toEqual({
      created: [join(".agents/skills", "weekly")],
      skipped: [`${join(".agents/skills", "daily")} (real file exists)`],
    });
    expect(readFileSync(shared("daily", "SKILL.md"), "utf-8")).toContain(
      "Fixture",
    );
  });

  it("does nothing without workflows", () => {
    rmSync(join(root, ".agents", "workflows"), { recursive: true });

    expect(linkSharedWorkflows(root)).toEqual({ created: [], skipped: [] });
    expect(readdirSync(shared())).toEqual(["oma-qa"]);
  });
});

describe("native workflows under .agents/skills/<name>/SKILL.md", () => {
  let root: string;
  const nativeBody = (name: string) =>
    `---\nname: ${name}\ndescription: Native ${name} workflow\ndisable-model-invocation: true\nmetadata:\n  oma-kind: workflow\n---\n\n# /${name}\n`;

  beforeEach(() => {
    root = mkdtempSync(join(tmpdir(), "oma-native-wf-"));
  });
  afterEach(() => rmSync(root, { recursive: true, force: true }));

  const writeNative = (name: string, body = nativeBody(name)) => {
    const dir = join(root, ".agents", "skills", name);
    mkdirSync(dir, { recursive: true });
    writeFileSync(join(dir, "SKILL.md"), body);
    return dir;
  };

  it("discovers native workflows alongside user custom .agents/workflows/*.md", () => {
    writeNative("plan");
    writeNative("oma-mode");
    writeWorkflow(root, "custom", "---\nname: custom\n---\n");

    expect(getInstalledWorkflowNames(root)).toEqual([
      "custom",
      "oma-mode",
      "plan",
    ]);
  });

  it("links native workflows into vendor dirs as directory symlinks and upgrades Stage 1 file links", () => {
    const nativeDir = writeNative("deepinit");
    // Simulate Stage 1 layout in .claude/skills/deepinit/SKILL.md -> legacy workflow file
    writeWorkflow(root, "deepinit", "---\nname: deepinit\n---\nold\n");
    const claudeDir = join(root, ".claude", "skills", "deepinit");
    mkdirSync(claudeDir, { recursive: true });
    symlinkSync(
      join(root, ".agents", "workflows", "deepinit.md"),
      join(claudeDir, "SKILL.md"),
      "file",
    );
    rmSync(join(root, ".agents", "workflows"), { recursive: true });

    const res = createVendorWorkflowSymlinks(root, ["claude"], ["deepinit"]);
    expect(res.created.map(toPosixPath)).toEqual([".claude/skills/deepinit"]);
    expect(lstatSync(claudeDir).isSymbolicLink()).toBe(true);
    expect(readFileSync(join(claudeDir, "SKILL.md"), "utf-8")).toBe(
      readFileSync(join(nativeDir, "SKILL.md"), "utf-8"),
    );

    // Idempotent on second run.
    const second = createVendorWorkflowSymlinks(root, ["claude"], ["deepinit"]);
    expect(second.created).toEqual([]);
    expect(second.skipped.map(toPosixPath)).toEqual([
      ".claude/skills/deepinit (already linked)",
    ]);
  });

  it("clearLegacyWorkflowLinks unlinks symlinks and hardlinks before cpSync without mutating .agents/workflows/", () => {
    const oldBody = "---\nname: plan\ndescription: Old\n---\nold\n";
    writeWorkflow(root, "plan", oldBody);
    writeWorkflow(root, "work", oldBody);
    // Hardlink in .agents/skills/plan/SKILL.md -> .agents/workflows/plan.md
    mkdirSync(join(root, ".agents", "skills", "plan"), { recursive: true });
    linkSync(
      join(root, ".agents", "workflows", "plan.md"),
      join(root, ".agents", "skills", "plan", "SKILL.md"),
    );
    // Symlink in .agents/skills/work/SKILL.md -> ../../workflows/work.md
    mkdirSync(join(root, ".agents", "skills", "work"), { recursive: true });
    symlinkSync(
      "../../workflows/work.md",
      join(root, ".agents", "skills", "work", "SKILL.md"),
      "file",
    );
    // User's own custom skill with the name of a workflow (`review`)
    mkdirSync(join(root, ".agents", "skills", "review"), { recursive: true });
    writeFileSync(
      join(root, ".agents", "skills", "review", "SKILL.md"),
      "---\nname: review\ndescription: My custom skill\n---\n",
    );

    const collisions = clearLegacyWorkflowLinks(root, [
      "plan",
      "work",
      "review",
    ]);

    expect(collisions).toEqual(["review"]);
    expect(
      existsSync(join(root, ".agents", "skills", "plan", "SKILL.md")),
    ).toBe(false);
    expect(
      existsSync(join(root, ".agents", "skills", "work", "SKILL.md")),
    ).toBe(false);
    // Writing new SKILL.md never mutates .agents/workflows/plan.md or work.md
    writeFileSync(
      join(root, ".agents", "skills", "plan", "SKILL.md"),
      nativeBody("plan"),
    );
    expect(
      readFileSync(join(root, ".agents", "workflows", "plan.md"), "utf-8"),
    ).toBe(oldBody);
    expect(
      readFileSync(
        join(root, ".agents", "skills", "review", "SKILL.md"),
        "utf-8",
      ),
    ).toContain("My custom skill");
  });
});
