import type { TextResult } from "./compare-texts.js";
import {
  MIN_TASKS,
  type SkillUtilityReport,
  UTILITY_FAIL_LIFT,
  UTILITY_WARN_LIFT,
} from "./types.js";

// --- Serialization ---

/** The report as JSON, with every number rounded to four digits. */
export function serializeSkillUtilityReport(
  report: SkillUtilityReport,
): string {
  return JSON.stringify(
    {
      ok:
        report.coverage === "ok" &&
        report.decision === "pass" &&
        report.negativeTransferCoverage?.status !== "insufficient",
      skill: report.skill,
      taskCount: report.taskCount,
      skippedFiles: report.skippedFiles,
      coverage: report.coverage,
      decision: report.decision,
      baselineScore: report.baselineScore,
      treatmentScore: report.treatmentScore,
      utilityLift: report.utilityLift,
      utilityStdDev: report.utilityStdDev,
      repeatability: report.repeatability,
      findings: report.findings.map((finding) => ({
        taskId: finding.taskId,
        baseline: finding.baseline,
        treatment: finding.treatment,
        lift: finding.lift,
        trials: finding.trials ?? 1,
        liftStdDev: finding.liftStdDev ?? 0,
        routing: finding.routing,
      })),
      texts: report.texts,
      draft: report.draft,
      models: report.models,
      usage: report.usage,
      routing: report.routing,
      negativeTransfer: report.negativeTransfer,
      negativeTransferCoverage: report.negativeTransferCoverage,
      isolation: report.isolation,
      isolationVendor: report.isolationVendor,
    },
    (_, value) =>
      typeof value === "number" ? Number(value.toFixed(4)) : value,
    2,
  );
}

// --- Rendering ---

/** Why a measured lift is not a pass. */
function warnReason(report: SkillUtilityReport): string {
  if (report.utilityLift < UTILITY_WARN_LIFT)
    return `Low lift (< ${(UTILITY_WARN_LIFT * 100).toFixed(0)}%). Skill shows marginal improvement.`;
  if (report.repeatability?.status === "single-trial")
    return "One run per task cannot show that the lift repeats. Use --trials 3 or more.";
  if (report.repeatability?.status === "unstable")
    return "The interval includes zero, so the lift may be chance. Use more tasks or trials.";
  return "The skill made a task of another skill worse.";
}

function percent(value: number): string {
  return `${(value * 100).toFixed(1)}%`;
}

function interval(ci: { lower: number; upper: number } | null): string {
  return ci ? `[${percent(ci.lower)}, ${percent(ci.upper)}]` : "n/a";
}

/** One row per text; tasks of several domains get a column each. */
function renderTexts({ texts = [], draft }: SkillUtilityReport): void {
  const [first] = texts;
  if (!first?.runs) return;
  const domains = Object.keys(first.domains);
  const rows = [
    [
      "text",
      "passed",
      ...(domains.length > 1 ? domains : []),
      "tokens",
      "cost/run",
      "time/run",
    ],
    ...texts.map((result) => [
      result.text,
      `${result.passed}/${result.runs}`,
      ...(domains.length > 1
        ? domains.map((name) => {
            const { passed, runs } = result.domains[name] ?? {
              passed: 0,
              runs: 0,
            };
            return `${passed}/${runs}`;
          })
        : []),
      result.tokens.toLocaleString("en-US"),
      result.costUsd === null ? "unknown" : `$${result.costUsd.toFixed(4)}`,
      result.seconds === null ? "unknown" : `${result.seconds.toFixed(0)} s`,
    ]),
  ];
  const widths = (rows[0] ?? []).map((_, column) =>
    Math.max(...rows.map((row) => row[column]?.length ?? 0)),
  );
  console.log("");
  for (const [text = "", ...cells] of rows)
    console.log(
      `  ${[text.padEnd(widths[0] ?? 0), ...cells.map((cell, index) => cell.padStart(widths[index + 1] ?? 0))].join("  ")}`,
    );
  if (!draft) return;
  const tokens = (name: TextResult["text"]) =>
    texts.find(({ text }) => text === name)?.tokens ?? 0;
  const change = 1 - tokens("draft") / Math.max(1, tokens("current"));
  console.log(
    `  draft - current: ${percent(draft.difference)}  95% CI: ${interval(draft.differenceCi95)}  text ${percent(Math.abs(change))} ${change >= 0 ? "shorter" : "longer"}  (${draft.path})`,
  );
}

export function renderSkillUtilityReport(report: SkillUtilityReport): void {
  console.log(`\nSkill utility eval  (skill: ${report.skill})`);
  console.log(`  tasks: ${report.taskCount}`);
  if (report.models) console.log(`  model: ${report.models.join(", ")}`);
  const transferCoverage = report.negativeTransferCoverage;
  if (transferCoverage && transferCoverage.status !== "not-requested") {
    console.log(
      `  negative-transfer coverage: ${transferCoverage.status} (${transferCoverage.scored}/${transferCoverage.expected})${transferCoverage.scope ? ` [${transferCoverage.scope}]` : ""}`,
    );
  }
  if (report.isolation && report.isolation !== "n/a") {
    const vendorTag = report.isolationVendor
      ? ` [${report.isolationVendor}]`
      : "";
    const lowConfidence =
      report.isolation === "enforced"
        ? ""
        : "  ⚠ low-confidence (baseline may be contaminated)";
    console.log(`  isolation: ${report.isolation}${vendorTag}${lowConfidence}`);
  }
  console.log("");

  if (report.skippedFiles.length > 0) {
    console.log(
      `  skipped files: ${report.skippedFiles.length} (malformed or invalid schema)`,
    );
  }

  if (report.coverage === "insufficient") {
    console.log(
      `  INSUFFICIENT COVERAGE — fewer than ${MIN_TASKS} tasks found.`,
    );
    console.log(
      `  Add task fixtures to .agents/eval/${report.skill}/ and rollouts to _rollouts/.`,
    );
    renderTexts(report);
    return;
  }

  console.log(
    `  baseline: ${percent(report.baselineScore)}  treatment: ${percent(report.treatmentScore)}`,
  );
  console.log(
    `  utilityLift: ${percent(report.utilityLift)}  (stddev: ${percent(report.utilityStdDev)})`,
  );
  const rep = report.repeatability ?? {
    trials: 1,
    liftCi95: null,
    withinTaskStdDev: null,
    status: "single-trial" as const,
  };
  const within =
    rep.withinTaskStdDev === null ? "n/a" : percent(rep.withinTaskStdDev);
  console.log(
    `  repeatability: ${rep.status}  trials: ${rep.trials}  lift 95% CI: ${interval(rep.liftCi95)}  within-task stddev: ${within}`,
  );
  if (report.usage) {
    const u = report.usage;
    const cost = (value: number, status: string): string =>
      status === "unknown"
        ? "unknown"
        : `$${value.toFixed(4)}${status === "partial" ? "+" : ""}`;
    console.log(
      `  usage: arms ${u.dispatches} dispatches, ${u.inputTokens} in / ${u.outputTokens} out, ${cost(u.costUsd, u.status)}` +
        `; judge ${u.judge.dispatches} dispatches, ${cost(u.judge.costUsd, u.judge.status)}`,
    );
  }
  if (report.routing) {
    const r = report.routing;
    const misrouted = Object.entries(r.misroutedTo)
      .map(([name, count]) => `${name}×${count}`)
      .join(", ");
    console.log(
      `  routing: ${r.status}  activated ${r.activated}/${r.measured} (${(r.activationRate * 100).toFixed(0)}%)  misrouted ${r.misrouted}${misrouted ? ` [${misrouted}]` : ""}  none ${r.none}  unparsed ${r.unparsed}  catalog ${r.catalogSize}`,
    );
  }

  renderTexts(report);

  const tag = report.decision.toUpperCase();
  console.log(`\n  [${tag}]`);

  if (report.decision === "fail") {
    console.log(
      `  No measurable lift (≤ ${(UTILITY_FAIL_LIFT * 100).toFixed(0)}%). Skill does not improve task outcomes.`,
    );
  } else if (report.decision === "warn") {
    console.log(`  ${warnReason(report)}`);
  } else {
    console.log(
      `  Skill shows positive utility lift ≥ ${(UTILITY_WARN_LIFT * 100).toFixed(0)}%.`,
    );
  }

  if (report.findings.length > 0) {
    if (report.findings.every(({ treatment }) => treatment === 1)) {
      const without = report.findings.filter(({ baseline }) => baseline === 1);
      console.log(
        `  No room left: all ${report.findings.length} tasks pass with the skill, ${without.length} of them also without it.\n  A better text cannot show on these tasks. Add harder ones.`,
      );
    }
    console.log("\n  Per-task findings:");
    for (const f of report.findings) {
      const liftSign = f.lift >= 0 ? "+" : "";
      console.log(
        `    ${f.taskId}: baseline=${Number(f.baseline.toFixed(3))} treatment=${Number(f.treatment.toFixed(3))} lift=${liftSign}${f.lift.toFixed(3)}`,
      );
    }
  }

  if (report.negativeTransfer.length > 0) {
    console.log("\n  Negative transfer:");
    for (const nt of report.negativeTransfer) {
      console.log(
        `    ${nt.otherSkill} [${nt.domain}]: delta=${nt.delta.toFixed(3)}`,
      );
    }
  }

  console.log(
    `\n  Thresholds: fail ≤ ${(UTILITY_FAIL_LIFT * 100).toFixed(0)}%, warn < ${(UTILITY_WARN_LIFT * 100).toFixed(0)}%`,
  );
}
