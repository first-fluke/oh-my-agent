import * as p from "@clack/prompts";
import pc from "picocolors";
import type { JudgeVerificationResult } from "../../state/judge-verifier.js";
import type { VerifyResult } from "../../types/index.js";

export function printVerifyError(message: string): void {
  p.log.error(message);
}

export function renderVerifyReport(result: VerifyResult): void {
  console.clear();
  p.intro(pc.bgCyan(pc.white(` 🔍 Verify: ${result.agent} agent `)));
  p.note(pc.dim(result.workspace), "Workspace");

  const rows = result.checks.map((check) => {
    let statusIcon: string;
    switch (check.status) {
      case "pass":
        statusIcon = pc.green("PASS");
        break;
      case "fail":
        statusIcon = pc.red("FAIL");
        break;
      case "warn":
        statusIcon = pc.yellow("WARN");
        break;
      default:
        statusIcon = pc.dim("SKIP");
    }
    const name = check.name.padEnd(26);
    const status = statusIcon.padEnd(6);
    const message = (check.message || "-").slice(0, 27).padEnd(27);
    return `│ ${name} │ ${status} │ ${message} │`;
  });

  const table = [
    "┌────────────────────────────┬────────┬─────────────────────────────┐",
    `│ ${pc.bold("Check")}                        │ ${pc.bold("Status")} │ ${pc.bold("Details")}                     │`,
    "├────────────────────────────┼────────┼─────────────────────────────┤",
    ...rows,
    "└────────────────────────────┴────────┴─────────────────────────────┘",
  ].join("\n");

  console.log(table);
  console.log();

  // The table truncates messages; findings need their file and line.
  for (const check of result.checks) {
    if (!check.details?.length) continue;
    p.note(check.details.join("\n"), check.name);
  }

  const { passed, failed, warned } = result.summary;
  const summaryText = `${pc.green(`${passed} passed`)}, ${pc.red(`${failed} failed`)}, ${pc.yellow(`${warned} warnings`)}`;
  if (failed > 0) {
    p.outro(pc.red(`❌ Verification failed: ${summaryText}`));
  } else {
    p.outro(pc.green(`✅ Verification passed: ${summaryText}`));
  }
}

/**
 * Plain lines, not a table: the workflow copies the `warning:` lines into its
 * final report verbatim.
 */
export function renderJudgeVerification(result: JudgeVerificationResult): void {
  const target = `session ${result.sessionId}${result.iteration === null ? "" : ` iteration ${result.iteration}`}`;
  if (result.ok) {
    const source =
      result.mode === "inline-fallback"
        ? "inline fallback on record"
        : `bound to ${result.judge?.agentId} run ${result.judge?.runId}`;
    console.log(
      `Judge gate passed for ${target}: ${result.report} (verdict ${result.verdict}), ${source}.`,
    );
  } else {
    console.error(`Judge gate FAILED for ${target}:`);
    for (const problem of result.problems) console.error(`  - ${problem}`);
    if (result.remediation)
      console.error(`  remediation: ${result.remediation}`);
  }
  for (const warning of result.warnings) console.log(`warning: ${warning}`);
}
