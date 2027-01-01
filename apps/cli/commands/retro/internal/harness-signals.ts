import pc from "picocolors";
import {
  eventPayloadText,
  listSessionIds,
  type OmaEvent,
  readEvents,
} from "../../../state/events.js";

const SIGNAL_KINDS = ["gate.failed", "blocker.raised", "decision.missing"];

export interface HarnessSignal {
  kind: string;
  /** Grouping key: gate name, blocker code, or workflow. */
  key: string;
  count: number;
  workflows: string[];
  sids: string[];
  latestTs: string;
  latestSummary: string;
  suggestedTarget: string;
  /** One-line refine proposal for the host LLM or the user to act on. */
  suggestedAction: string;
}

const firstText = (event: OmaEvent, keys: string[]) =>
  keys.map((key) => eventPayloadText(event, key).trim()).find(Boolean) ?? "";

function suggestFor(kind: string, key: string, workflow = "workflow") {
  const file = `.agents/skills/${workflow}/SKILL.md`;
  const lessons = ".agents/skills/_shared/conditional/experiments.md";
  if (kind === "decision.missing")
    return [
      file,
      "a required decision was not emitted — re-check the workflow's `oma state emit` steps and its required-decisions list",
    ];
  if (key === "spawn.incomplete-result")
    return [
      ".agents/oma-config.yaml (agents: override)",
      "a spawned agent ended without a verified result — read the unresolved items; if one vendor recurs, pin the agent to another or use native dispatch",
    ];
  if (kind === "blocker.raised")
    return [
      lessons,
      "a blocker was raised — if evidence supports a recurring cause, record a session-scoped lesson and propose a scoped guardrail",
    ];
  if (key === "budget")
    return [
      file,
      "wall-clock budget exhausted — split the scope into smaller runs or raise --budget-minutes; if recurring, record a session-scoped lesson using the experiments.md guide",
    ];
  if (["typecheck", "test", "lint"].includes(key))
    return [
      lessons,
      `stop gate '${key}' failed — inspect evidence for a recurring cause; record a session-scoped lesson when useful and propose a skill/rule edit only if supported`,
    ];
  return [
    file,
    "a workflow gate failed — check whether the gate criteria or the phase instructions need tightening",
  ];
}

/** Group this project's failed gates, blockers and missing decisions. */
export function collectHarnessSignals(
  cwd: string,
  windowDays: number,
): HarnessSignal[] {
  const cutoff = Date.now() - windowDays * 86_400_000;
  const events = listSessionIds(cwd)
    .flatMap((sid) => readEvents(cwd, sid))
    .filter(
      (event) =>
        SIGNAL_KINDS.includes(event.kind) && Date.parse(event.ts) >= cutoff,
    );
  const groups = Map.groupBy(events, (event) =>
    JSON.stringify([
      event.kind,
      firstText(event, ["gate", "code", "workflow"]) || "unknown",
    ]),
  );
  return [...groups]
    .map(([group, members]) => {
      const [kind, key] = JSON.parse(group) as [string, string];
      const names = members.map((event) => eventPayloadText(event, "workflow"));
      const workflows = [...new Set(names.filter(Boolean))].sort();
      const latest = members.reduce((a, b) => (b.ts > a.ts ? b : a));
      const [target = "", action = ""] = suggestFor(kind, key, workflows[0]);
      return {
        kind,
        key,
        count: members.length,
        workflows,
        sids: [...new Set(members.map((event) => event.sid))].sort(),
        latestTs: latest.ts,
        latestSummary: firstText(latest, [
          "summary",
          "reason",
          "decision",
          "remediation",
        ]),
        suggestedTarget: target,
        suggestedAction: action,
      };
    })
    .sort((a, b) => b.count - a.count || a.key.localeCompare(b.key));
}

/** Render signals for the retro terminal report. */
export function fmtHarnessSignals(signals: HarnessSignal[]): string {
  return [
    ...signals.flatMap((signal) => [
      `  ${pc.yellow(signal.kind)} ${pc.bold(signal.key)}${signal.workflows.length ? ` [${signal.workflows.join(", ")}]` : ""} ×${signal.count}`,
      ...(signal.latestSummary ? [`    latest: ${signal.latestSummary}`] : []),
      `    ${pc.cyan("propose:")} ${signal.suggestedAction}`,
      `    ${pc.dim(`target: ${signal.suggestedTarget} · sessions: ${signal.sids.length}`)}`,
    ]),
    "",
    pc.dim(
      "  Proposals are evidence-backed suggestions from the L1 event trail — draft the actual edit, verify with `oma skill eval`, then apply.",
    ),
  ].join("\n");
}
