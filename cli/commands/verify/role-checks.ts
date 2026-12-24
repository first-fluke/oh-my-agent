import { readFileSync } from "node:fs";
import { basename } from "node:path";
import type { VerifyCheck } from "../../types/index.js";
import { createCheck } from "./check-utils.js";
import { latestReport, type VerifySelection } from "./run-selection.js";

const QA_VERDICT = /\b(?:PASS|WARNING|FAIL|NOT_ASSESSED)\b/;

/** A QA task ends in a report with a verdict; without one it did not happen. */
export function checkQaReport(
  workspace: string,
  selection: VerifySelection = {},
): VerifyCheck {
  const report = latestReport(workspace, "qa", selection);
  if (!report)
    return createCheck("QA Report", "fail", "No QA report in .agents/results/");
  return QA_VERDICT.test(readFileSync(report, "utf-8"))
    ? createCheck("QA Report", "pass", `${basename(report)} names a verdict`)
    : createCheck(
        "QA Report",
        "fail",
        `${basename(report)} names no verdict (PASS, WARNING, FAIL or NOT_ASSESSED)`,
      );
}
