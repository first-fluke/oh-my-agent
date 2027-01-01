import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { Command } from "commander";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { beginAgentRun, finishAgentRun } from "../../state/agent-results.js";
import { reviewsSessionId } from "../../state/reviews-verifier.js";
import { createCommandSurface } from "../../utils/command-surface.js";
import { registerVerify } from "./command.js";

const SID = "20261225-101500";

describe("oma verify reviews", () => {
  let root: string;

  beforeEach(() => {
    root = mkdtempSync(join(tmpdir(), "oma-verify-reviews-"));
    mkdirSync(join(root, ".agents/results"), { recursive: true });
    writeFileSync(join(root, "app.ts"), "export const answer = 42;\n");
    writeFileSync(
      join(root, `.agents/results/reviews-${SID}.json`),
      JSON.stringify({
        plan: { due: false, why: "one task" },
        verify: { due: true, why: "always" },
        refine: { due: false, why: "31 changed lines" },
        flow: { due: false, why: "only the API changed" },
        release: { due: false, why: "no migration" },
      }),
    );
  });

  afterEach(() => {
    rmSync(root, { recursive: true, force: true });
  });

  /** Run the registered command in a child whose project root is `root`. */
  const run = (...args: string[]) => {
    const entry = resolve("commands/verify/command.ts");
    const argv = ["bun", "oma", "verify", "reviews", ...args];
    return spawnSync(
      "bun",
      [
        "-e",
        `import { Command } from "commander"; import { registerVerify } from ${JSON.stringify(entry)}; process.chdir(${JSON.stringify(root)}); const program = new Command(); registerVerify(program); await program.parseAsync(${JSON.stringify(argv)});`,
      ],
      { encoding: "utf8", timeout: 30_000 },
    );
  };

  it("is registered beside verify judge", () => {
    const program = new Command("oma").exitOverride();
    registerVerify(program);
    const surface = createCommandSurface(program);
    expect(
      surface.normalize(["verify", "reviews", "--session-id", SID, "--json"]),
    ).toEqual(["verify", "reviews", "--session-id", SID, "--json"]);
    expect(surface.describePath("verify reviews")).toBe("verify reviews");
  });

  it("exits 1 and names the review that did not run", () => {
    const child = run("--session-id", SID, "--no-emit");

    expect(child.error).toBeUndefined();
    expect(child.status).toBe(1);
    expect(child.stdout).toContain("no qa-reviewer run with task id verify");
    expect(child.stdout).toContain("not due: 31 changed lines");
    expect(child.stderr).toContain(
      `Reviews gate FAILED for session ${SID}: 0 of 1 due reviews have a finished run of their own.`,
    );
    expect(child.stderr).toContain("remediation:");
  });

  it("exits 0 when each due review ran", () => {
    const started = beginAgentRun({
      root,
      workspace: root,
      agentId: "qa-reviewer",
      taskId: "verify",
      sessionId: reviewsSessionId(SID),
      vendor: "native",
    });
    finishAgentRun(root, started.runId, 0, {
      status: "completed",
      changedFiles: [],
      unresolved: [],
      artifacts: [],
      verificationSkipped: "review by reading the diff and the outputs",
    });

    const child = run("--session-id", SID);

    expect(child.error).toBeUndefined();
    expect(child.status).toBe(0);
    expect(child.stdout).toContain(
      `Reviews gate passed for session ${SID}: 1 of 1 due reviews have a finished run of their own.`,
    );
    expect(child.stdout).toContain(`run ${started.runId}`);
  });
});
