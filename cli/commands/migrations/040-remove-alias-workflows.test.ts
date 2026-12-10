import {
  existsSync,
  lstatSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { migrateRemoveAliasWorkflows } from "./040-remove-alias-workflows.js";
import { runMigrationsWithStatus } from "./index.js";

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

// Wrappers the link step left behind in fullstack-starter and sajubom, whose
// `vendors:` list has no claude: no oma:generated marker, YAML-wrapped
// description, workflow already removed.
const CLAUDE_ORCHESTRATE_ROUTER =
  "---\nname: orchestrate\ndescription: Automated CLI-based parallel agent execution that spawns subagents\n  via Gemini CLI, coordinates through MCP Memory, monitors progress, and runs\n  verification\ndisable-model-invocation: true\n---\n\n# /orchestrate\n\nRead and follow `.agents/workflows/orchestrate.md` step by step.\n";
const CLAUDE_RALPH_ROUTER =
  "---\nname: ralph\ndescription: Ralph - persistent self-referential execution loop wrapping\n  ultrawork with independent verifier verification\ndisable-model-invocation: true\n---\n\n# /ralph\n\nRead and follow `.agents/workflows/ralph.md` step by step.\n";

function write(root: string, rel: string, body: string): string {
  const path = join(root, rel);
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, body);
  return path;
}

const present = (path: string) =>
  lstatSync(path, { throwIfNoEntry: false }) !== undefined;

describe("migrateRemoveAliasWorkflows (040) — vendor wrappers", () => {
  it("removes the unmarked Claude routers of both retired workflows", () => {
    const root = project({});
    write(
      root,
      ".claude/skills/orchestrate/SKILL.md",
      CLAUDE_ORCHESTRATE_ROUTER,
    );
    write(root, ".claude/skills/ralph/SKILL.md", CLAUDE_RALPH_ROUTER);
    const work = write(
      root,
      ".claude/skills/work/SKILL.md",
      CLAUDE_ORCHESTRATE_ROUTER.replaceAll("orchestrate", "work"),
    );

    expect(migrateRemoveAliasWorkflows.up(root)).toEqual([
      ".claude/skills/orchestrate (removed wrapper of retired workflow; use /work)",
      ".claude/skills/ralph (removed wrapper of retired workflow; use /oma-mode)",
    ]);
    expect(existsSync(join(root, ".claude/skills/orchestrate"))).toBe(false);
    expect(existsSync(join(root, ".claude/skills/ralph"))).toBe(false);
    expect(existsSync(work)).toBe(true);
    expect(migrateRemoveAliasWorkflows.up(root)).toEqual([]);
  });

  // The consumers' case: update runs with a vendor selection without claude.
  it("removes them when the run's vendor selection excludes the vendor", () => {
    const root = project({ "orchestrate.md": ORCHESTRATE_ALIAS });
    const wrapper = write(
      root,
      ".claude/skills/orchestrate/SKILL.md",
      CLAUDE_ORCHESTRATE_ROUTER,
    );

    const status = runMigrationsWithStatus(root, { vendors: ["codex"] }, [
      migrateRemoveAliasWorkflows,
    ]);

    expect(status.failures).toEqual([]);
    expect(existsSync(workflow(root, "orchestrate.md"))).toBe(false);
    expect(existsSync(wrapper)).toBe(false);
  });

  it("removes the marked wrapper and CRLF copies in other vendor trees", () => {
    const root = project({});
    const marked =
      "---\nname: ralph\ndescription: Deprecated alias of oma-mode. Repeats work until an independent judge passes every completion criterion\n---\n<!-- oma:generated -->\n\nRead and follow `.agents/workflows/ralph.md` step by step.\n";
    const codex = write(root, ".codex/skills/ralph/SKILL.md", marked);
    const qwen = write(
      root,
      ".qwen/skills/orchestrate/SKILL.md",
      CLAUDE_ORCHESTRATE_ROUTER.replaceAll("\n", "\r\n"),
    );

    expect(migrateRemoveAliasWorkflows.up(root)).toHaveLength(2);
    expect(existsSync(codex)).toBe(false);
    expect(existsSync(qwen)).toBe(false);
  });

  it.runIf(process.platform !== "win32")(
    "removes links that point at the removed workflow or its legacy wrapper",
    () => {
      const root = project({});
      const fileLink = join(root, ".claude/skills/orchestrate/SKILL.md");
      mkdirSync(dirname(fileLink), { recursive: true });
      symlinkSync("../../../.agents/workflows/orchestrate.md", fileLink);
      const dirLink = join(root, ".codex/skills/ralph");
      mkdirSync(dirname(dirLink), { recursive: true });
      symlinkSync("../../.agents/skills/ralph", dirLink);

      expect(migrateRemoveAliasWorkflows.up(root)).toHaveLength(2);
      expect(present(fileLink)).toBe(false);
      expect(present(dirname(fileLink))).toBe(false);
      expect(present(dirLink)).toBe(false);
    },
  );

  it.each([
    [
      "a skill with its own instructions",
      "---\nname: orchestrate\ndescription: Orchestrate the release train\n---\n\n# /orchestrate\n\nRun `make release` and watch the pipeline.\n",
    ],
    [
      "a wrapper with edited permissions",
      CLAUDE_ORCHESTRATE_ROUTER.replace(
        "disable-model-invocation: true",
        "disable-model-invocation: false",
      ),
    ],
    [
      "a generated-looking wrapper with added notes",
      `${CLAUDE_ORCHESTRATE_ROUTER}\nAlso page the on-call engineer.\n`,
    ],
    [
      "a wrapper for a different workflow",
      CLAUDE_ORCHESTRATE_ROUTER.replace(
        "workflows/orchestrate.md",
        "workflows/deploy.md",
      ),
    ],
    [
      "a skill named differently in its frontmatter",
      CLAUDE_ORCHESTRATE_ROUTER.replace("name: orchestrate", "name: conductor"),
    ],
    ["a file without frontmatter", "# /orchestrate\n"],
  ])("keeps a user's own orchestrate skill: %s", (_label, body) => {
    const root = project({});
    const own = write(root, ".claude/skills/orchestrate/SKILL.md", body);

    expect(migrateRemoveAliasWorkflows.up(root)).toEqual([]);
    expect(readFileSync(own, "utf-8")).toBe(body);
  });

  it("keeps the user's other files beside a removed wrapper", () => {
    const root = project({});
    const wrapper = write(
      root,
      ".claude/skills/ralph/SKILL.md",
      CLAUDE_RALPH_ROUTER,
    );
    const notes = write(root, ".claude/skills/ralph/notes.md", "mine\n");

    expect(migrateRemoveAliasWorkflows.up(root)).toHaveLength(1);
    expect(existsSync(wrapper)).toBe(false);
    expect(readFileSync(notes, "utf-8")).toBe("mine\n");
  });

  it("keeps a wrapper whose workflow is the project's own", () => {
    const root = project({
      "orchestrate.md":
        "---\nname: orchestrate\ndescription: Run the nightly data pipeline stages in order\n---\n",
    });
    const wrapper = write(
      root,
      ".claude/skills/orchestrate/SKILL.md",
      CLAUDE_ORCHESTRATE_ROUTER,
    );

    expect(migrateRemoveAliasWorkflows.up(root)).toEqual([]);
    expect(existsSync(wrapper)).toBe(true);
  });

  it.runIf(process.platform !== "win32")(
    "keeps links that point somewhere else",
    () => {
      const root = project({});
      write(root, "docs/orchestrate.md", "# mine\n");
      const fileLink = join(root, ".claude/skills/orchestrate/SKILL.md");
      mkdirSync(dirname(fileLink), { recursive: true });
      symlinkSync("../../../docs/orchestrate.md", fileLink);
      mkdirSync(join(root, "shared/ralph"), { recursive: true });
      const dirLink = join(root, ".codex/skills/ralph");
      mkdirSync(dirname(dirLink), { recursive: true });
      symlinkSync("../../shared/ralph", dirLink);

      expect(migrateRemoveAliasWorkflows.up(root)).toEqual([]);
      expect(present(fileLink)).toBe(true);
      expect(present(dirLink)).toBe(true);
    },
  );
});
