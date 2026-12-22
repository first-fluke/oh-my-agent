import * as p from "@clack/prompts";
import pc from "picocolors";
import type { JudgeVerificationResult } from "../../state/judge-verifier.js";
import type { VerifyResult } from "../../types/index.js";

export function printVerifyError(message: string): void {
  p.log.error(message);
}

const COLORS = {
  pass: pc.green,
  fail: pc.red,
  warn: pc.yellow,
  skip: pc.dim,
};

export function renderVerifyReport(result: VerifyResult): void {
  console.log(`Verify ${result.agent} in ${result.workspace}`);
  for (const { status, name, message, details = [] } of result.checks) {
    const label = COLORS[status](status.toUpperCase());
    console.log(`${label}  ${name}${message ? `: ${message}` : ""}`);
    for (const detail of details) console.log(`      ${detail}`);
  }
  const { passed, failed, warned } = result.summary;
  console.log(`${passed} passed, ${failed} failed, ${warned} warnings`);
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
