import { existsSync, lstatSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { hasWorkflowKindFrontmatter } from "../../../.agents/hooks/core/fs-utils.js";
import { toPosixPath } from "../utils/fs-utils.js";
import { loadExecutionProtocol, normalizeAgentId } from "./agent-config.js";

const root = join(import.meta.dirname, "../../..");
const workflowPath = (name: string) =>
  join(root, ".agents", "skills", name, "SKILL.md");
describe("shared execution policy", () => {
  it("injects the common policy and result contract exactly once before the host note", () => {
    const prompt = loadExecutionProtocol("codex", root);
    expect(prompt.match(/^# Execution Policy$/gm)).toHaveLength(1);
    expect(prompt.match(/^# Agent Result Contract$/gm)).toHaveLength(1);
    expect(prompt.indexOf("## User questions")).toBeGreaterThan(
      prompt.indexOf("# Agent Result Contract"),
    );
  });
  it("keeps shipping policy copies synchronized", () => {
    for (const file of [
      "core/execution-policy.md",
      "runtime/result-contract.md",
      "core/clarification-protocol.md",
      "core/dispatch.md",
    ]) {
      expect(readFileSync(join(root, "skills/_shared", file), "utf8")).toBe(
        readFileSync(join(root, ".agents/skills/_shared", file), "utf8"),
      );
    }
  });
  // Projects receive .agents/ only, never this repository's scripts/ folder.
  it("measures context without a script that is not shipped", () => {
    const budget = readFileSync(
      join(root, ".agents/skills/_shared/core/context-loading.md"),
      "utf8",
    );
    expect(budget).not.toMatch(/\bscripts\//);
    expect(budget).toContain("`wc -c`");
  });
  // Claude Code loads a workflow as a skill. After a compaction it puts back the
  // first 5,000 tokens of a skill, about 12,000 characters of such a text, and
  // the last steps of a longer one are lost in the middle of the work.
  it("keeps every workflow short enough to outlast a compaction", () => {
    const folder = join(root, ".agents/skills");
    const workflows = readdirSync(folder, { withFileTypes: true }).filter(
      (entry) =>
        entry.isDirectory() &&
        hasWorkflowKindFrontmatter(join(folder, entry.name, "SKILL.md")),
    );
    expect(workflows.length).toBeGreaterThan(0);
    const tooLong = workflows.filter(
      (entry) =>
        readFileSync(join(folder, entry.name, "SKILL.md"), "utf8").length >
        12_000,
    );
    expect(tooLong).toEqual([]);
  });
  // Release archives pack `.agents/` directly; symlinks break Windows extraction.
  it("keeps no symlinks under .agents/", () => {
    const agentsDir = join(root, ".agents");
    const symlinks = readdirSync(agentsDir, {
      encoding: "utf8",
      recursive: true,
    }).filter((entry) => lstatSync(join(agentsDir, entry)).isSymbolicLink());
    expect(symlinks).toEqual([]);
  });
  it("does not reintroduce unconditional approval for authorized fixes or plans", () => {
    for (const workflow of ["debug", "work", "plan", "brainstorm", "design"]) {
      const body = readFileSync(workflowPath(workflow), "utf8");
      expect(body).toContain("execution-policy.md");
      expect(body).not.toMatch(
        /MUST get user confirmation|Do NOT proceed without confirmation/,
      );
    }
  });
  it("starts /debug, /plan and /brainstorm from their own skill", () => {
    for (const [workflow, skill] of [
      ["debug", "oma-debug"],
      ["plan", "oma-pm"],
      ["brainstorm", "oma-brainstorm"],
    ] as const) {
      expect(readFileSync(workflowPath(workflow), "utf8")).toContain(
        `Read \`.agents/skills/${skill}/SKILL.md\``,
      );
    }
  });
  it("keeps the form of a plan's tracker in one file of oma-pm", () => {
    const form = ".agents/skills/oma-pm/resources/tracker-template.md";
    expect(existsSync(join(root, form))).toBe(true);
    for (const workflow of ["plan", "work"]) {
      const body = readFileSync(workflowPath(workflow), "utf8");
      expect(body).toContain(form);
      expect(body).not.toContain("## Progress Notes");
    }
  });
  // A point added to one of two lists is missed by whoever reads the other.
  it("keeps the points of a review in the checklist of oma-qa", () => {
    const list = ".agents/skills/oma-qa/resources/checklist.md";
    const read = (file: string) => readFileSync(join(root, file), "utf8");
    const review = read(".agents/skills/review/SKILL.md");
    expect(review).toContain(list);
    for (const point of [/N\+1/, /injection/i, /contrast/i, /strict/i]) {
      expect(read(list)).toMatch(point);
      expect(review).not.toMatch(point);
    }
  });
  // Runs of another session or task would be counted as rounds of the review.
  it("asks for a review round where the review runs", () => {
    const asks = (workflow: string) =>
      /`oma goal cycle --session-id (\S+) --task-id ([^\s`]+)`/
        .exec(readFileSync(workflowPath(workflow), "utf8"))
        ?.slice(1);
    expect(asks("work")).toEqual(["{sessionId}", "{task.id}"]);
    expect(asks("ultrawork")).toEqual(["{sessionId}-reviews", "{id}"]);
    expect(asks("review")).toEqual(["{sessionId}-reviews", "review"]);
  });
  // Projects receive .agents/ only: a path into apps/cli/ leads nowhere there.
  it("names no source file of the CLI in the texts that projects receive", () => {
    const texts = ["skills", "rules", "agents"].flatMap((folder) =>
      readdirSync(join(root, ".agents", folder), {
        encoding: "utf8",
        recursive: true,
      })
        .filter((file) => /\.(md|ya?ml|json)$/.test(file))
        .map((file) => `.agents/${folder}/${toPosixPath(file)}`),
    );
    const config = ".agents/oma-config.yaml";
    expect(
      [config, ...texts].filter((file) =>
        /\bcli\/[\w./-]+\.ts\b/.test(readFileSync(join(root, file), "utf8")),
      ),
    ).toEqual([
      // The contract still names the test of its schema.
      ".agents/skills/_shared/runtime/result-contract.md",
    ]);
    expect(readFileSync(join(root, config), "utf8")).not.toContain(
      "apps/web/docs/",
    );
  });
  it("keeps source workflow recovery and dispatch contracts truthful", () => {
    const work = readFileSync(workflowPath("work"), "utf8");
    const dispatch = readFileSync(
      join(root, ".agents/skills/_shared/core/dispatch.md"),
      "utf8",
    );
    const ultrawork = readFileSync(workflowPath("ultrawork"), "utf8");
    const judge = readFileSync(
      join(root, ".agents/skills/oma-mode/resources/judge-protocol.md"),
      "utf8",
    );
    const omaMode = readFileSync(workflowPath("oma-mode"), "utf8");
    const openEnded = readFileSync(
      join(root, ".agents/skills/oma-mode/resources/open-ended-protocol.md"),
      "utf8",
    );
    const intelligence = readFileSync(
      join(root, ".agents/skills/_shared/core/code-intelligence.md"),
      "utf8",
    );

    expect(dispatch).toContain("--task-id {task.id}");
    // Retired aliases ship no workflow file; migration 040 removes old copies.
    for (const retired of ["orchestrate", "ralph"]) {
      expect(existsSync(join(root, `.agents/workflows/${retired}.md`))).toBe(
        false,
      );
      expect(existsSync(workflowPath(retired))).toBe(false);
    }
    // Inside Orca the cost cap does not apply; the limits must say so.
    expect(dispatch).toMatch(
      /`session\.quota_cap`.+`oma agent spawn`, for its own runs only/,
    );
    const ultraworkSpawns = ultrawork.match(/^\s*oma agent spawn .+$/gm) ?? [];
    expect(ultraworkSpawns.length).toBeGreaterThan(0);
    expect(ultraworkSpawns.every((line) => line.includes("--task-id"))).toBe(
      true,
    );
    // Without the option a reviewer starts with every right.
    expect(ultraworkSpawns.every((line) => line.endsWith(" --read-only"))).toBe(
      true,
    );
    // The first run of a session freezes its plan, and a review can change the
    // plan or become due later: none of them runs in the session of the work.
    const reviewRuns =
      ultrawork.match(/^\s*oma agent (?:begin|spawn) .+$/gm) ?? [];
    expect(reviewRuns).toHaveLength(2);
    expect(
      reviewRuns.every((line) => line.includes(" {sessionId}-reviews")),
    ).toBe(true);
    expect(work).toContain("report `partial` or `failed`, never `completed`");
    // A gate that passes ends the workflow wherever it stands, so only the last
    // step may set one.
    expect(work.indexOf("--gate typecheck`")).toBeGreaterThan(
      work.indexOf("## 8. Report"),
    );
    expect(ultrawork).not.toContain("oma goal set");
    expect(dispatch).toMatch(
      /the first, retries and exploration together \| 3, or `max_attempts`/,
    );
    expect(judge).toContain("`COMPLETED`: every criterion is PASS.");
    expect(judge).toContain("`PARTIAL`");
    // The judge gate reads these exact artifacts (apps/cli/state/judge-verifier.ts).
    expect(omaMode).toContain(
      "{sessionId}-judge --task-id judge-iter{N} -w {workspace}",
    );
    expect(omaMode).toContain(
      "oma agent begin judge judge-iter{N} {sessionId}-judge",
    );
    expect(
      omaMode.match(/oma verify judge --session-id \{sessionId\}/g),
    ).toHaveLength(2);
    expect(omaMode).toContain("judge-inline-fallback at iteration {N}");
    expect(judge).toContain(
      ".agents/results/result-judge-{sessionId}-iter{N}.md",
    );
    expect(judge).toContain("judge-inline-fallback at iteration {N}");
    expect(omaMode).toContain("open-ended-protocol.md");
    expect(omaMode).toContain("anti-ai-prose.md");
    expect(openEnded).toContain("Riskiest unknowns first");
    expect(openEnded).toContain("Build the verification harness first");
    expect(intelligence).toContain("Do not install, initialize, track");
  });
  it("keeps the rule for native search in code-intelligence.md", () => {
    const restated = ["skills", "agents"]
      .flatMap((dir) =>
        readdirSync(join(root, ".agents", dir), {
          encoding: "utf8",
          recursive: true,
        }).map((file) => `${dir}/${file.replaceAll("\\", "/")}`),
      )
      .filter(
        (file) =>
          file.endsWith(".md") &&
          file !== "skills/_shared/core/code-intelligence.md" &&
          /native search (?:is )?only/i.test(
            readFileSync(join(root, ".agents", file), "utf8").replace(
              /\s+/g,
              " ",
            ),
          ),
      );
    expect(restated).toEqual([]);
  });
  it("lets agents search the project while the provider does not answer", () => {
    const contract = readFileSync(
      join(root, ".agents/skills/_shared/core/code-intelligence.md"),
      "utf8",
    ).replace(/\s+/g, " ");
    expect(contract).toContain(
      "While the provider answers, use native search only for paths outside this project or ignored paths.",
    );
    expect(contract).toContain(
      "search project source with native tools (`rg`, `grep -rn`) as soon as the PreToolUse guard lets them through",
    );
  });
  it("names every role, and the short name that the commands take", () => {
    const dispatch = readFileSync(
      join(root, ".agents/skills/_shared/core/dispatch.md"),
      "utf8",
    );
    const roles = readdirSync(join(root, ".agents/agents"))
      .filter((file) => file.endsWith(".md"))
      .map((file) => file.replace(/\.md$/, ""));
    expect(roles.length).toBeGreaterThan(0);
    for (const role of roles) {
      expect(dispatch, role).toContain(`\`${role}\``);
      expect(normalizeAgentId(role), role).toBe(
        role === "research-explorer" ? "explore" : role.replace(/-[^-]+$/, ""),
      );
    }
  });
  // `oma agent begin` refuses each attempt above the limit, so another number
  // in a workflow leads into an error.
  it("keeps the numbers for repeated work in dispatch.md", () => {
    for (const file of [
      "skills/work/SKILL.md",
      "skills/ultrawork/SKILL.md",
      "skills/review/SKILL.md",
      "skills/oma-orchestration/SKILL.md",
    ]) {
      const body = readFileSync(join(root, ".agents", file), "utf8");
      expect(body, file).toContain("_shared/core/dispatch.md");
      expect(body, file).not.toMatch(
        /\b\d+ (?:\w+ )?(?:times|cycles|rounds|attempts)\b|\| *\d+ *\|/i,
      );
    }
  });
  // A reviewer finds its section by the id of its row, and a program finds in the
  // record by the same id whether that row was due.
  it("names the reviews of /ultrawork alike in the table, the guide and the record", () => {
    const read = (file: string) =>
      readFileSync(join(root, ".agents/skills/ultrawork", file), "utf8");
    const ultrawork = read("SKILL.md");
    const table = [
      ...ultrawork.matchAll(/^\| [A-Z]+ \| `([a-z]+)` \| ([a-z, ]+) \|/gm),
    ].map(([, id = "", reviews = ""]) => ({
      id,
      reviews: reviews.split(", "),
    }));
    expect(table.flatMap(({ reviews }) => reviews)).toHaveLength(10);

    const [, , ...sections] = read("resources/multi-review-protocol.md").split(
      /^## /m,
    );
    expect(
      sections.map((section) => ({
        id: section.split("\n", 1)[0],
        reviews: [...section.matchAll(/^- \*\*(.+?)\*\*:/gm)].map(
          ([, name = ""]) => name.toLowerCase(),
        ),
      })),
    ).toEqual(table);

    expect(ultrawork).toContain(
      "its entry is in `.agents/results/reviews-{sessionId}.json`",
    );
    const record: Record<string, unknown> = JSON.parse(
      ultrawork.match(/^```json\n([\s\S]+?)^```$/m)?.[1] ?? "{}",
    );
    expect(Object.keys(record)).toEqual(table.map(({ id }) => id));
    for (const entry of Object.values(record))
      expect(entry).toEqual({
        due: expect.any(Boolean),
        why: expect.any(String),
      });
  });
});
