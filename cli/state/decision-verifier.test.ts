import {
  appendFileSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  rmSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
  listRequiredDecisionCheckpoints,
  resolveDecisionVerifierSid,
  verifyRequiredDecisions,
} from "./decision-verifier.js";
import {
  activateWorkflowSession,
  emitEvent,
  eventsPath,
  readEvents,
  setActiveSession,
} from "./events.js";

describe("required decision verifier", () => {
  let projectDir: string;

  beforeEach(() => {
    projectDir = mkdtempSync(join(tmpdir(), "oma-decision-verifier-"));
  });

  afterEach(() => {
    rmSync(projectDir, { recursive: true, force: true });
  });

  it("passes when the required decision.made subject exists", async () => {
    activateWorkflowSession({
      projectDir,
      sid: "oma-ultra",
      workflow: "ultrawork",
    });
    emitEvent(projectDir, "oma-ultra", {
      kind: "decision.made",
      payload: {
        subject: "ultrawork.plan-approved",
        decision: "Proceed with the scoped plan.",
        rationale: "PLAN_GATE checklist passed with user approval.",
        instanceId: "plan-v1",
      },
    });

    const result = await verifyRequiredDecisions({
      projectDir,
      sid: "oma-ultra",
      workflow: "ultrawork",
      checkpoint: "plan-approved",
      instanceId: "plan-v1",
    });

    expect(result.ok).toBe(true);
    expect(result.missing).toEqual([]);
  });

  it.each([
    { subject: "ultrawork.plan-approved" },
    { subject: "ultrawork.plan-approved", decision: "", rationale: "" },
    { subject: "ultrawork.plan-approved", decision: "  ", rationale: "\n" },
  ])("rejects an incomplete legacy decision payload: %j", async (payload) => {
    activateWorkflowSession({
      projectDir,
      sid: "oma-legacy",
      workflow: "ultrawork",
    });
    appendFileSync(
      eventsPath(projectDir, "oma-legacy"),
      `${JSON.stringify({
        eventId: "legacy-invalid-decision",
        ts: new Date().toISOString(),
        sid: "oma-legacy",
        kind: "decision.made",
        writerPid: 1,
        payload: { ...payload, instanceId: "plan-v1" },
      })}\n`,
    );
    const result = await verifyRequiredDecisions({
      projectDir,
      sid: "oma-legacy",
      workflow: "ultrawork",
      checkpoint: "plan-approved",
      instanceId: "plan-v1",
      emitMissing: false,
    });
    expect(result.ok).toBe(false);
    expect(result.presentSubjects).toEqual([]);
  });

  it("does not reuse a previous iteration's decision", async () => {
    emitEvent(projectDir, "oma-repeat", {
      kind: "decision.made",
      payload: {
        subject: "ultrawork.plan-approved",
        decision: "Apply patch one.",
        rationale: "The first patch was approved.",
        instanceId: "iteration-1:plan-v1",
      },
    });
    const result = await verifyRequiredDecisions({
      projectDir,
      sid: "oma-repeat",
      workflow: "ultrawork",
      checkpoint: "plan-approved",
      instanceId: "iteration-2:plan-v2",
    });
    expect(result.ok).toBe(false);
    // Not `.at(-1)`: both events can share a millisecond, and readEvents then
    // orders them by their random event ids.
    expect(
      readEvents(projectDir, "oma-repeat").find(
        (event) => event.kind === "decision.missing",
      )?.payload,
    ).toMatchObject({ instanceId: "iteration-2:plan-v2" });
  });

  it.each([
    { sid: "another-session" },
    { ts: "not-a-timestamp" },
    { writerPid: undefined },
  ])(
    "rejects a decision with a corrupt or mismatched envelope: %j",
    async (overrides) => {
      activateWorkflowSession({
        projectDir,
        sid: "oma-envelope",
        workflow: "ultrawork",
      });
      appendFileSync(
        eventsPath(projectDir, "oma-envelope"),
        `${JSON.stringify({
          eventId: "legacy-decision",
          ts: new Date().toISOString(),
          sid: "oma-envelope",
          kind: "decision.made",
          writerPid: 1,
          ...overrides,
          payload: {
            subject: "ultrawork.plan-approved",
            instanceId: "plan-v1",
            decision: "Apply this patch.",
            rationale: "The scope is approved.",
          },
        })}\n`,
      );
      const result = await verifyRequiredDecisions({
        projectDir,
        sid: "oma-envelope",
        workflow: "ultrawork",
        checkpoint: "plan-approved",
        instanceId: "plan-v1",
        emitMissing: false,
      });
      expect(result.ok).toBe(false);
      expect(result.presentSubjects).toEqual([]);
    },
  );

  it.each([undefined, "", "  "])(
    "requires a concrete checkpoint instance (%j)",
    async (instanceId) => {
      await expect(
        verifyRequiredDecisions({
          projectDir,
          sid: "oma-repeat",
          workflow: "ultrawork",
          checkpoint: "plan-approved",
          instanceId,
        }),
      ).rejects.toThrow(/instance/);
    },
  );

  it("lists all D62 workflow decision checkpoints", () => {
    const table = listRequiredDecisionCheckpoints();
    expect(table).toMatchObject({
      ultrawork: {
        "plan-approved": [{ subject: "ultrawork.plan-approved" }],
        "refine-outcome": [{ subject: "ultrawork.refine-outcome" }],
      },
      work: {
        "qa-verdict": [{ subject: "work.qa-verdict" }],
        "remediation-choice": [{ subject: "work.remediation-choice" }],
      },
      plan: {
        "api-contract": [{ subject: "plan.api-contract" }],
      },
      brainstorm: {
        "option-selection": [{ subject: "brainstorm.option-selection" }],
      },
      architecture: {
        "adr-complete": [{ subject: "architecture.adr-complete" }],
      },
      debug: {
        "root-cause": [{ subject: "debug.root-cause" }],
      },
      review: {
        "severity-classification": [
          { subject: "review.severity-classification" },
        ],
      },
      security: {
        "execution-scope": [{ subject: "security.execution-scope" }],
        "triage-outcome": [{ subject: "security.triage-outcome" }],
      },
      docs: {
        "sync-patch-approval": [{ subject: "docs.sync-patch-approval" }],
      },
    });
    expect(table).not.toHaveProperty("scm");
    expect(table).not.toHaveProperty("ralph");
    // Retired alias of `work`; its workflow file no longer ships.
    expect(table).not.toHaveProperty("orchestrate");
    expect(table).not.toHaveProperty("deepsec");
    expect(table.ultrawork).not.toHaveProperty("impl-plan-locked");
  });

  it("documents every required workflow decision checkpoint in the workflow assets", () => {
    const table = listRequiredDecisionCheckpoints();
    const eventSpec = readFileSync(
      new URL(
        "../../.agents/skills/_shared/runtime/event-spec.md",
        import.meta.url,
      ),
      "utf-8",
    );

    expect(eventSpec).toContain('oma state emit "decision.made"');
    expect(eventSpec).toContain("oma state verify --workflow");

    // The security workflow keeps its decisions in the findings contract.
    const securityContract =
      ".agents/skills/oma-security/resources/findings-contract.md";
    expect(
      readFileSync(
        new URL("../../.agents/workflows/security.md", import.meta.url),
        "utf-8",
      ),
    ).toContain(securityContract);

    for (const [workflow, checkpoints] of Object.entries(table)) {
      let body = readFileSync(
        new URL(`../../.agents/workflows/${workflow}.md`, import.meta.url),
        "utf-8",
      );

      expect(body, `${workflow} should reference the L1 event spec`).toContain(
        ".agents/skills/_shared/runtime/event-spec.md",
      );
      if (workflow === "security") {
        body += readFileSync(
          new URL(`../../${securityContract}`, import.meta.url),
          "utf-8",
        );
      }

      for (const [checkpoint, decisions] of Object.entries(checkpoints)) {
        expect(
          body,
          `${workflow} should verify checkpoint ${checkpoint}`,
        ).toContain(
          `oma state verify --workflow ${workflow} --checkpoint ${checkpoint}`,
        );

        for (const decision of decisions) {
          expect(
            body,
            `${workflow} should emit subject ${decision.subject}`,
          ).toContain(`"subject":"${decision.subject}"`);
        }
      }
    }
  });

  // Without the option both commands use the active session of the project: they
  // fail when a workflow opened none, and they can reach another chat's.
  it("names the session in every decision command that the shipped texts show", () => {
    const commands = ["skills", "workflows"].flatMap((folder) => {
      const dir = fileURLToPath(
        new URL(`../../.agents/${folder}/`, import.meta.url),
      );
      return readdirSync(dir, { recursive: true, encoding: "utf-8" })
        .filter((file) => file.endsWith(".md"))
        .flatMap((file) =>
          readFileSync(join(dir, file), "utf-8")
            .split("\n")
            .filter((line) =>
              /oma state (?:emit "decision\.made" '|verify --workflow )/.test(
                line,
              ),
            )
            // A route selection finds or opens its own session.
            .filter((line) => !line.includes("--category routing"))
            .map((line) => `${file}: ${line.trim()}`),
        );
    });

    expect(commands.length).toBeGreaterThan(20);
    expect(commands.filter((line) => !line.includes("--session-id {"))).toEqual(
      [],
    );
  });

  it.each(["execution-scope", "triage-outcome"])(
    "requires a current security subject for %s",
    async (checkpoint) => {
      const sid = "oma-security";
      const instanceId = "finding-1:revision-2";
      emitEvent(projectDir, sid, {
        kind: "decision.made",
        payload: {
          subject: `deepsec.${checkpoint}`,
          decision: "Reuse a prior scanner decision.",
          rationale: "This event uses the retired workflow subject.",
          instanceId,
        },
      });
      const args = {
        projectDir,
        sid,
        workflow: "security",
        checkpoint,
        instanceId,
        emitMissing: false,
      };
      expect((await verifyRequiredDecisions(args)).ok).toBe(false);

      emitEvent(projectDir, sid, {
        kind: "decision.made",
        payload: {
          subject: `security.${checkpoint}`,
          decision: "Use the recorded scope and current finding evidence.",
          rationale: "The security decision matches the current revision.",
          instanceId,
        },
      });
      expect((await verifyRequiredDecisions(args)).ok).toBe(true);
    },
  );

  it("rejects the retired deepsec workflow checkpoint", async () => {
    await expect(
      verifyRequiredDecisions({
        projectDir,
        sid: "oma-security",
        workflow: "deepsec",
        checkpoint: "execution-scope",
        instanceId: "scope-v1",
      }),
    ).rejects.toThrow(
      "Unknown required decision checkpoint: deepsec/execution-scope",
    );
  });

  it("emits decision.missing when a required decision is absent", async () => {
    activateWorkflowSession({
      projectDir,
      sid: "oma-work",
      workflow: "work",
    });

    const result = await verifyRequiredDecisions({
      projectDir,
      sid: "oma-work",
      workflow: "work",
      checkpoint: "remediation-choice",
      instanceId: "finding-1:patch-v1",
    });

    expect(result.ok).toBe(false);
    expect(result.missing).toMatchObject([
      { subject: "work.remediation-choice" },
    ]);
    const missingEvent = readEvents(projectDir, "oma-work").find(
      (event) => event.kind === "decision.missing",
    );
    expect(missingEvent).toMatchObject({
      kind: "decision.missing",
      payload: {
        workflow: "work",
        checkpoint: "remediation-choice",
      },
    });
  });

  it("can resolve the active sid by category", () => {
    activateWorkflowSession({
      projectDir,
      sid: "oma-main",
      workflow: "work",
    });
    setActiveSession(projectDir, "qa", "oma-qa");

    expect(resolveDecisionVerifierSid({ projectDir, category: "qa" })).toBe(
      "oma-qa",
    );
    expect(resolveDecisionVerifierSid({ projectDir })).toBe("oma-main");
  });

  it("names the option to pass when no session is active", () => {
    expect(() => resolveDecisionVerifierSid({ projectDir })).toThrow(
      "No active session found. Pass --session-id <id> or run a workflow first.",
    );
  });

  it("rejects unknown checkpoints", async () => {
    await expect(
      verifyRequiredDecisions({
        projectDir,
        sid: "oma-unknown",
        workflow: "ultrawork",
        checkpoint: "unknown",
      }),
    ).rejects.toThrow(/Unknown required decision checkpoint/);
  });
});
