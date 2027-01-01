import { expect, it } from "vitest";
import { validateEventEnvelope } from "../../../.agents/hooks/core/event-contract.ts";
import { projectHandoff, rankHandoffs } from "./handoff-projection.js";
import { deriveHandoffScope } from "./handoff-scope.js";

const input = {
  profile: "0",
  namespace: "local",
  projectId: "deleted",
  sid: "s",
  commonDir: "/work/.git",
  origin: null,
  branch: "one",
  explicit: "issue:1",
};
const handoff = deriveHandoffScope(input);
const event = {
  sid: "s",
  ts: "2026-10-02T00:00:00.000Z",
  eventId: "old-event",
  writerPid: 10,
  kind: "decision.made",
  handoff,
  payload: {
    subject: "db",
    decision: "Postgres",
    rationale: "token=secureToken999",
    transcript: "private",
    diff: "patch",
  },
};
it("exports only the allowed fields and removes secrets", () => {
  const projected = projectHandoff(event);
  expect(projected?.payload).toEqual({
    subject: "db",
    decision: "Postgres",
    rationale: "token=[REDACTED]",
  });
  expect(JSON.stringify(projected)).not.toMatch(/private|patch|secureToken999/);
  expect(projectHandoff({ ...event, kind: "workflow.phase" })).toBeNull();
  expect(
    projectHandoff({
      ...event,
      payload: { ...event.payload, agentId: "child", runId: "child-run" },
    }),
  ).toBeNull();
});
it("removes whole quoted values and short bearer credentials before export", () => {
  const projected = projectHandoff({
    ...event,
    payload: {
      ...event.payload,
      subject: 'API_KEY="longvalue part-two" Bearer short',
      decision: 'PASSWORD: "short phrase" https://user:pass@host',
    },
  });
  expect(projected?.payload?.subject).toContain("[REDACTED]");
  expect(JSON.stringify(projected)).not.toMatch(
    /part-two|short|phrase|user:pass/,
  );
});
it("orders exact work, explicit issue, promoted fact and drops foreign and unscoped events", () => {
  const make = (
    eventId: string,
    change: Partial<typeof input>,
    promoted = false,
  ) => ({
    ...event,
    eventId,
    handoff: deriveHandoffScope({ ...input, ...change }),
    payload: { ...event.payload, promoted },
  });
  const promoted = make("fact", { explicit: "issue:3" }, true);
  const compatible = make("issue", { branch: "two" });
  const legacy = { ...event, handoff: undefined };
  expect(validateEventEnvelope(legacy)).toEqual([]);
  expect(
    rankHandoffs(handoff, [
      legacy,
      make("fork", { commonDir: "/other" }, true),
      make("no", { explicit: "pr:1" }),
      promoted,
      compatible,
      event,
      event,
    ]).map((e) => e.eventId),
  ).toEqual(["old-event", "issue", "fact"]);
});
it("rejects malformed scopes and unsupported failure claims", () => {
  expect(
    validateEventEnvelope({
      ...event,
      handoff: { ...handoff, work: "../escape" },
    }),
  ).not.toEqual([]);
  expect(
    validateEventEnvelope({
      ...event,
      kind: "attempt.failed",
      payload: { cause: "timeout" },
    }),
  ).toHaveLength(2);
  expect(
    validateEventEnvelope({ ...event, kind: "work.checkpoint", payload: {} }),
  ).not.toEqual([]);
});
