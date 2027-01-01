import { createHash } from "node:crypto";
import { z } from "zod";
import { validateEventEnvelope } from "../../../.agents/hooks/core/event-contract.ts";
import { redactHandoffText } from "../../../.agents/hooks/core/inject-log.ts";
import type { OmaEvent } from "../../../.agents/hooks/core/state-core.ts";

export const HUB_ROUTE = "/v1/sync";
export const REQUEST_LIMIT = 8192;
export const RESPONSE_LIMIT = 256 * 1024;
export const MAX_WRITERS = 32;
export const MAX_EVENTS = 4096;
export const opaque = z.string().regex(/^[a-f0-9]{32}$/);
export const originSchema = z
  .string()
  .max(160)
  .regex(
    /^https:\/\/[a-z0-9][a-z0-9-]{0,62}\.[a-z0-9][a-z0-9-]{0,62}\.ts\.net$/,
  );
export const scopeSchema = z.strictObject({
  profile: opaque,
  repo: opaque,
  work: opaque,
  branch: opaque,
});
export type HubScope = z.infer<typeof scopeSchema>;

export function digest(...values: unknown[]): string {
  return createHash("sha256")
    .update(JSON.stringify(values))
    .digest("hex")
    .slice(0, 32);
}

export function sameScope(a: HubScope, b: HubScope): boolean {
  return (
    a.profile === b.profile &&
    a.repo === b.repo &&
    a.work === b.work &&
    a.branch === b.branch
  );
}

// Only short, single-line prose. Drop an unsafe field as a unit, before
// truncation or whitespace folding can disguise a path, transcript or secret.
function clean(value: string): string {
  const redacted = "[REDACTED]";
  if (
    value.length > 512 ||
    !value.isWellFormed() ||
    /[\p{Cc}\p{Cf}\p{Zl}\p{Zp}/\\@{}<>`]|@@|-----BEGIN|diff --git|(?:^|\s)(?:prompt|assistant|user|system|transcript|diff)\s*:/iu.test(
      value,
    ) ||
    /(?:bearer|authorization|cookie|password|passwd|token|secret|api[ _-]?key|access[ _-]?key)\b["']?\s*[=: ]|\b(?:gh[pousr]_|github_pat_|sk-|xox[baprs]-|AKIA|eyJ|glpat-|npm_)\S+|[A-Za-z0-9_+=-]{28,}/iu.test(
      value,
    ) ||
    redactHandoffText(value) !== value
  )
    return redacted;
  return value.trim().slice(0, 160).toWellFormed().trim();
}

const text = z
  .string()
  .min(1)
  .max(160)
  .refine((value) => value === clean(value));
const count = z.number().int().min(0).max(100_000_000);
const base = z.string().regex(/^(?:[a-f0-9]{40}|[a-f0-9]{64})$/);
const summarySchema = z.union([
  z.strictObject({
    kind: z.literal("decision.made"),
    subject: text,
    decision: text,
    rationale: text,
  }),
  z.strictObject({
    kind: z.literal("blocker.raised"),
    summary: text,
    severity: text.optional(),
    remediation: text.optional(),
  }),
  z.strictObject({
    kind: z.literal("attempt.failed"),
    cause: text,
    resolution: text,
    gate: z.enum(["test", "lint", "typecheck"]).optional(),
    base: base.optional(),
  }),
  z.strictObject({
    kind: z.literal("work.checkpoint"),
    base,
    staged: count,
    unstaged: count,
    untracked: count,
    verification: text,
    next: text,
  }),
  z.strictObject({
    kind: z.literal("work.checkpoint"),
    closed: z.literal(true),
  }),
]);
export type HubSummary = z.infer<typeof summarySchema>;

export function hubSummary(event: OmaEvent): HubSummary | null {
  const p = event.payload ?? {};
  if (validateEventEnvelope(event).length || (p.agentId && p.runId))
    return null;
  const field = (key: string) =>
    typeof p[key] === "string" ? clean(p[key]) : undefined;
  const kind = event.kind;
  let candidate: unknown;
  switch (kind) {
    case "decision.made":
      candidate = {
        kind,
        subject: field("subject"),
        decision: field("decision"),
        rationale: field("rationale"),
      };
      break;
    case "blocker.raised":
      candidate = {
        kind,
        summary: field("summary"),
        severity: field("severity"),
        remediation: field("remediation"),
      };
      break;
    case "attempt.failed":
      candidate = {
        kind,
        cause: field("cause"),
        resolution: field("resolution"),
        gate: p.gate,
        base: p.base,
      };
      break;
    case "work.checkpoint":
      candidate =
        p.closed === true
          ? { kind, closed: true }
          : {
              kind,
              base: p.base,
              staged: p.staged,
              unstaged: p.unstaged,
              untracked: p.untracked,
              verification: field("verification"),
              next: field("next"),
            };
      break;
  }
  return summarySchema.safeParse(candidate).data ?? null;
}

export const updateSchema = z
  .strictObject({
    device: opaque,
    writer: opaque,
    id: opaque,
    seq: z.number().int().min(1).max(MAX_EVENTS),
    prev: opaque.nullable(),
    at: z.number().int().positive().max(8640000000000000),
    summary: summarySchema,
  })
  .refine((u) => (u.seq === 1) === (u.prev === null) && u.prev !== u.id);
export type HubUpdate = z.infer<typeof updateSchema>;
export const requestSchema = z
  .strictObject({
    scope: scopeSchema,
    update: updateSchema.optional(),
    ifRevision: z.number().int().min(0).max(MAX_EVENTS).optional(),
  })
  .refine(
    (r) =>
      (r.ifRevision !== undefined) ===
      (!!r.update && "closed" in r.update.summary),
  );
export type HubRequest = z.infer<typeof requestSchema>;
export const stream = (u: HubUpdate) => `${u.device}.${u.writer}`;
export const snapshotSchema = z
  .strictObject({
    scope: scopeSchema,
    revision: z.number().int().min(0).max(MAX_EVENTS),
    closed: z.boolean(),
    entries: z.array(updateSchema).max(MAX_WRITERS * 4),
  })
  .refine((view) => {
    if (view.closed) return view.entries.length === 0 && view.revision > 0;
    const keys = new Set<string>();
    const ids = new Set<string>();
    const latest = new Map<string, HubUpdate>();
    let total = 0;
    for (const u of view.entries) {
      const key = `${stream(u)}.${u.summary.kind}`;
      const newer = latest.get(stream(u));
      if (
        "closed" in u.summary ||
        u.seq > view.revision ||
        keys.has(key) ||
        (newer &&
          (newer.seq <= u.seq ||
            (newer.seq === u.seq + 1 && newer.prev !== u.id))) ||
        ids.has(u.id)
      )
        return false;
      keys.add(key);
      if (!newer) total += u.seq;
      ids.add(u.id);
      latest.set(stream(u), u);
    }
    return (
      latest.size <= MAX_WRITERS &&
      total === view.revision &&
      view.entries.length <= view.revision &&
      (view.revision === 0) === (view.entries.length === 0)
    );
  });
export type HubSnapshot = z.infer<typeof snapshotSchema>;
export const replySchema = z.strictObject({
  ack: opaque.nullable(),
  view: snapshotSchema,
});
export type HubReply = z.infer<typeof replySchema>;
