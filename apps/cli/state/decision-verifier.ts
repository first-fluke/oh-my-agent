import {
  isNonblankEventText,
  validateEventEnvelope,
} from "../../../.agents/hooks/core/event-contract.ts";
import {
  type MissingDecision,
  missingDecisions,
} from "../../../.agents/hooks/core/workflow-decisions.ts";
import { AGENT_DECISIONS } from "./agent-decision-catalog.js";
import {
  emitEventWithMemory,
  getActiveSid,
  readEvents,
  readIndex,
} from "./events.js";

export {
  AGENT_DECISIONS,
  listAgentDecisionSubjects,
} from "./agent-decision-catalog.js";
export { verifyAgentDecisions } from "./agent-decisions.js";

export interface RequiredDecision {
  subject: string;
  description: string;
}

export type RequiredDecisionTable = Record<
  string,
  Record<string, RequiredDecision[]>
>;

export const REQUIRED_DECISIONS: RequiredDecisionTable = {
  ultrawork: {
    "plan-approved": [
      {
        subject: "ultrawork.plan-approved",
        description:
          "Architecture and plan decision captured after PLAN_GATE approval.",
      },
    ],
    "refine-outcome": [
      {
        subject: "ultrawork.refine-outcome",
        description:
          "REFINE experiment outcome captured before shipping or skipping refinement.",
      },
    ],
  },
  work: {
    "qa-verdict": [
      {
        subject: "work.qa-verdict",
        description:
          "Verification gate verdict captured after completed agents are checked.",
      },
    ],
    "remediation-choice": [
      {
        subject: "work.remediation-choice",
        description:
          "Fix, defer or ignore for every QA finding, captured once per review round before the first fix.",
      },
    ],
  },
  plan: {
    "api-contract": [
      {
        subject: "plan.api-contract",
        description:
          "Selected endpoint and contract shape captured within existing authorization or delegated scope.",
      },
    ],
  },
  brainstorm: {
    "option-selection": [
      {
        subject: "brainstorm.option-selection",
        description:
          "Selected option and considered alternatives captured from user choice or delegated scope.",
      },
    ],
  },
  architecture: {
    "adr-complete": [
      {
        subject: "architecture.adr-complete",
        description:
          "Architecture decision and tradeoffs captured after ADR completion.",
      },
    ],
  },
  debug: {
    "root-cause": [
      {
        subject: "debug.root-cause",
        description:
          "Confirmed root cause and minimal fix scope captured after diagnosis.",
      },
    ],
  },
  review: {
    "severity-classification": [
      {
        subject: "review.severity-classification",
        description:
          "Severity of every finding and the reasons, captured once per review round.",
      },
    ],
  },
  security: {
    "execution-scope": [
      {
        subject: "security.execution-scope",
        description:
          "Authorized, limited, or declined engine/backend, budget, target scope and effects captured before consequential paid or runtime work.",
      },
    ],
    "triage-outcome": [
      {
        subject: "security.triage-outcome",
        description:
          "Finding identity and confirmed, needs_validation or rejected disposition captured with independent evidence for the current target and verdict revision.",
      },
    ],
  },
  docs: {
    "sync-patch-approval": [
      {
        subject: "docs.sync-patch-approval",
        description:
          "Documentation sync decision captured for docs auto-applied versus skipped.",
      },
    ],
  },
  video: {
    "mode-selection": [
      {
        subject: "video.mode-selection",
        description:
          "Confirmed video mode, aspect, visual track, and compositor captured before asset generation.",
      },
    ],
    "cost-confirmation": [
      {
        subject: "video.cost-confirmation",
        description:
          "Paid-cost confirmation or key-free fallback decision captured when the estimate crosses the guardrail.",
      },
    ],
  },
};

export interface DecisionVerificationResult {
  sid: string;
  workflow: string;
  checkpoint: string;
  instanceId: string;
  ok: boolean;
  required: RequiredDecision[];
  presentSubjects: string[];
  missing: RequiredDecision[];
}

export function listRequiredDecisionCheckpoints(
  workflow?: string,
): RequiredDecisionTable {
  if (!workflow) return REQUIRED_DECISIONS;
  return { [workflow]: REQUIRED_DECISIONS[workflow] ?? {} };
}

/**
 * Checks a decision before it is written, so that no second command has to. One
 * of a workflow checkpoint is refused when it does not say what it is about: no
 * check could tell it from an older one. Returns a note when the subject names a
 * workflow but none of its checkpoints, as a misspelled one does.
 */
export function checkDecision(
  payload: Record<string, unknown> | undefined,
): string | undefined {
  const subject = String(payload?.subject ?? "");
  const [workflow = "", checkpoint = ""] = subject.split(/\.(.*)/s);
  const checkpoints = REQUIRED_DECISIONS[workflow];
  if (!checkpoints) return undefined;
  if (checkpoints[checkpoint]) {
    if (isNonblankEventText(payload?.instanceId)) return undefined;
    throw new Error(
      `${subject} needs an "instanceId": what the decision is about, such as the plan revision and the review round.`,
    );
  }
  const known =
    checkpoint === "route-selection" ||
    Object.values(AGENT_DECISIONS)
      .flat()
      .some((decision) => decision.subject === subject);
  return known
    ? undefined
    : `Note: ${subject} is none of the decisions that /${workflow} asks for (${Object.keys(
        checkpoints,
      )
        .map((name) => `${workflow}.${name}`)
        .join(", ")}).`;
}

export interface RunDecisions {
  sid: string;
  workflow: string;
  ok: boolean;
  missing: MissingDecision[];
}

/** The workflows whose receipts tell which decisions a whole run needs. */
const RUN_WORKFLOWS = ["work", "ultrawork", "oma-mode"];

/** What the Stop hook asks when a run ends, for hosts where no such hook runs. */
export async function verifyRunDecisions(args: {
  projectDir: string;
  sid: string;
  workflow: string;
  emitMissing?: boolean;
}): Promise<RunDecisions> {
  const { projectDir, sid, workflow } = args;
  if (!RUN_WORKFLOWS.includes(workflow)) {
    throw new Error(
      `Pass --checkpoint and --instance. Only a run of ${RUN_WORKFLOWS.join(", ")} can be checked without them.`,
    );
  }
  const missing = missingDecisions({
    projectDir,
    sid,
    workflow,
    completed: true,
  });
  if (missing.length === 0 && readEvents(projectDir, sid).length === 0) {
    throw new Error(
      `Session ${sid} has no records. Pass the --session-id that the decisions were recorded under.`,
    );
  }
  if (args.emitMissing !== false) {
    for (const { subject, instanceId } of missing) {
      const [owner, checkpoint] = subject.split(".");
      await emitEventWithMemory(projectDir, sid, {
        kind: "decision.missing",
        payload: {
          workflow: owner,
          checkpoint,
          instanceId,
          missing: [{ subject }],
          remediation: "Record it with `oma state emit`.",
        },
      });
    }
  }
  return { sid, workflow, ok: missing.length === 0, missing };
}

export function resolveDecisionVerifierSid(args: {
  projectDir: string;
  sid?: string;
  category?: string;
}): string {
  if (args.sid) return args.sid;
  const sid = getActiveSid(readIndex(args.projectDir), args.category ?? "main");
  if (!sid) {
    throw new Error(
      "No active session found. Pass --session-id <id> or run a workflow first.",
    );
  }
  return sid;
}

export async function verifyRequiredDecisions(args: {
  projectDir: string;
  sid: string;
  workflow: string;
  checkpoint: string;
  instanceId?: string;
  emitMissing?: boolean;
}): Promise<DecisionVerificationResult> {
  const required = REQUIRED_DECISIONS[args.workflow]?.[args.checkpoint];
  if (!required) {
    throw new Error(
      `Unknown required decision checkpoint: ${args.workflow}/${args.checkpoint}`,
    );
  }
  if (!isNonblankEventText(args.instanceId)) {
    throw new Error(
      "A nonblank checkpoint instance is required. Pass --instance <id>.",
    );
  }

  const events = readEvents(args.projectDir, args.sid);
  const presentSubjects = events
    .filter(
      (event) =>
        event.kind === "decision.made" &&
        event.sid === args.sid &&
        validateEventEnvelope(event).length === 0 &&
        event.payload?.instanceId === args.instanceId,
    )
    .map((event) => event.payload?.subject)
    .filter((subject): subject is string => typeof subject === "string");
  const present = new Set(presentSubjects);
  const missing = required.filter((decision) => !present.has(decision.subject));
  const result: DecisionVerificationResult = {
    sid: args.sid,
    workflow: args.workflow,
    checkpoint: args.checkpoint,
    instanceId: args.instanceId,
    ok: missing.length === 0,
    required,
    presentSubjects,
    missing,
  };

  if (!result.ok && args.emitMissing !== false) {
    await emitEventWithMemory(args.projectDir, args.sid, {
      kind: "decision.missing",
      payload: {
        workflow: args.workflow,
        checkpoint: args.checkpoint,
        instanceId: args.instanceId,
        missing,
        remediation:
          "Emit the required decision.made event with this instanceId, subject, decision, and rationale, then rerun this verifier with the same --instance.",
      },
    });
  }

  return result;
}
