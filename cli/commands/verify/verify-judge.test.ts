import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { Command } from "commander";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { beginAgentRun, finishAgentRun } from "../../state/agent-results.js";
import { judgeSessionId } from "../../state/judge-verifier.js";
import { createCommandSurface } from "../../utils/command-surface.js";
import { registerVerify } from "./command.js";

const SID = "20261207-120000";
const REPORT = `.agents/results/result-judge-${SID}-iter1.md`;

describe("oma verify judge", () => {
  let root: string;

  beforeEach(() => {
    root = mkdtempSync(join(tmpdir(), "oma-verify-judge-"));
    mkdirSync(join(root, ".agents/results"), { recursive: true });
    writeFileSync(join(root, "app.ts"), "export const answer = 42;\n");
  });

  afterEach(() => {
    rmSync(root, { recursive: true, force: true });
  });

  /** Run the registered command in a child whose project root is `root`. */
  const run = (...args: string[]) => {
    const entry = resolve("commands/verify/command.ts");
    const argv = ["bun", "oma", "verify", "judge", ...args];
    return spawnSync(
      "bun",
      [
        "-e",
        `import { Command } from "commander"; import { registerVerify } from ${JSON.stringify(entry)}; process.chdir(${JSON.stringify(root)}); const program = new Command(); registerVerify(program); await program.parseAsync(${JSON.stringify(argv)});`,
      ],
      {
        encoding: "utf8",
        timeout: 30_000,
        env: { ...process.env, OMA_RUNTIME_VENDOR: "claude" },
      },
    );
  };

  const judge = (): string => {
    const started = beginAgentRun({
      root,
      workspace: root,
      agentId: "qa-reviewer",
      taskId: "judge-iter1",
      sessionId: judgeSessionId(SID),
      vendor: "native",
    });
    writeFileSync(
      join(root, REPORT),
      "| C1 | PASS | exit 0 |\n\nverdict: COMPLETED\n",
    );
    finishAgentRun(root, started.runId, 0, {
      status: "completed",
      changedFiles: [],
      unresolved: [],
      artifacts: [REPORT],
      verificationSkipped:
        "judge run: each criterion's command output is recorded in the report",
    });
    return started.runId;
  };

  it("is registered beside verify agent and verify triggers", () => {
    const program = new Command("oma").exitOverride();
    registerVerify(program);
    const surface = createCommandSurface(program);
    expect(
      surface.normalize(["verify", "judge", "--session-id", SID, "--json"]),
    ).toEqual(["verify", "judge", "--session-id", SID, "--json"]);
    expect(surface.describePath("verify judge")).toBe("verify judge");
  });

  it("exits 1 and names the remediation when no judge ran", () => {
    const child = run("--session-id", SID, "--no-emit");
    expect(child.error).toBeUndefined();
    expect(child.status).toBe(1);
    expect(child.stderr).toContain(`Judge gate FAILED for session ${SID}`);
    expect(child.stderr).toContain("no judge report");
    expect(child.stderr).toContain("remediation:");
  });

  it("exits 0 and prints the same-vendor warning line for a bound judge", () => {
    const runId = judge();
    const child = run("--session-id", SID);
    expect(child.error).toBeUndefined();
    expect(child.status).toBe(0);
    const lines = child.stdout.trim().split("\n");
    expect(lines[0]).toBe(
      `Judge gate passed for session ${SID} iteration 1: ${REPORT} (verdict COMPLETED), bound to qa-reviewer run ${runId}.`,
    );
    expect(lines.filter((line) => line.startsWith("warning: "))).toEqual([
      "warning: judge qa-reviewer and implementer this session share vendor claude, with no different model recorded; the verdict is not an independent model's opinion",
    ]);
  });

  it("prints the structured result with --json and selects an iteration", () => {
    judge();
    const child = run("--session-id", SID, "--iteration", "1", "--json");
    expect(child.status).toBe(0);
    expect(JSON.parse(child.stdout)).toMatchObject({
      ok: true,
      sessionId: SID,
      iteration: 1,
      report: REPORT,
      verdict: "COMPLETED",
      mode: "independent",
    });

    const missing = run("--session-id", SID, "--iteration", "2", "--json");
    expect(missing.status).toBe(1);
    expect(JSON.parse(missing.stdout)).toMatchObject({
      ok: false,
      iteration: 2,
      report: null,
    });
  });
});
