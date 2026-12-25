import {
  existsSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
  readOnlyInstructions,
  saveReadOnlyReport,
  stoppedClaim,
} from "./read-only-report.js";

const CLAIM = "OMA_RESULT_JSON: {}";
const answer = `## Review Result: PASS\n\n${CLAIM}\n`;
const result = { type: "result", is_error: false, result: answer };

describe("the report of a read-only agent", () => {
  let artifactRoot: string;
  let file: string;
  const save = (vendor: string, log: string) =>
    saveReadOnlyReport(
      {
        agentId: "qa",
        taskId: "verify",
        runId: "run-1",
        sessionId: "s1-reviews",
        artifactRoot,
      },
      vendor,
      log,
    );

  beforeEach(() => {
    artifactRoot = mkdtempSync(join(tmpdir(), "oma-read-only-report-"));
    file = join(
      artifactRoot,
      ".agents/results/result-qa-verify-run-1-s1-reviews.md",
    );
  });
  afterEach(() => rmSync(artifactRoot, { recursive: true, force: true }));

  it.each([
    ["claude", JSON.stringify(result)],
    ["qwen", JSON.stringify([{ type: "system" }, result])],
    [
      "codex",
      [
        { type: "thread.started", thread_id: "thread-1" },
        {
          type: "item.completed",
          item: { type: "agent_message", text: answer },
        },
      ]
        .map((event) => JSON.stringify(event))
        .join("\n"),
    ],
    ["grok", answer],
  ])("is the answer of %s, under the name of every report", (vendor, log) => {
    expect(save(vendor, log)).toBe(`Report: ${file}`);
    expect(readFileSync(file, "utf8")).toBe("## Review Result: PASS\n");
  });

  it("does not exist when the answer holds only the claim", () => {
    expect(save("grok", `${CLAIM}\n`)).toMatch(/^No report/);
    expect(existsSync(file)).toBe(false);
  });

  it("stays in the log when the folder cannot be written", () => {
    writeFileSync(join(artifactRoot, ".agents"), "");

    expect(save("grok", answer)).toMatch(/^The report is only in the log: /);
  });
});

describe("a read-only agent", () => {
  it("knows that only its last message arrives, and which commands are refused", () => {
    const [codex, grok] = ["codex", "grok"].map(readOnlyInstructions);
    expect(codex).toContain("Your last message is saved as the report");
    expect(codex).not.toContain("refused");
    expect(grok).toBe(
      `${codex} You can read files and run commands that change nothing, such as \`git diff\`, \`git show\`, \`git log\` and \`git status\`. A command that writes a file, also with \`>\`, is refused and can end the review.`,
    );
  });

  it("leaves the reason behind when Grok ends it early", () => {
    const log =
      "permission required: Execute `rm b.txt` was not run, as a headless run cannot ask for approval\n";
    expect(stoppedClaim("grok", log)).toMatchObject({
      status: "partial",
      unresolved: ["Grok stopped at a command that a reviewer may not run."],
    });
    expect(stoppedClaim("grok", answer)).toBeUndefined();
    expect(stoppedClaim("claude", log)).toBeUndefined();
  });
});
