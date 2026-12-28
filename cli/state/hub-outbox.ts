import { existsSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { z } from "zod";
import {
  isValidSid,
  ownedSessionContext,
  projectIdentity,
} from "../../.agents/hooks/core/session-storage.ts";
import {
  type OmaEvent,
  readEvents,
} from "../../.agents/hooks/core/state-core.ts";
import { readPrivate } from "../io/hub-config.js";
import { handoffWriter } from "./handoff-scope.js";
import type { HubState } from "./hub-cache.js";
import {
  digest,
  type HubRequest,
  hubSummary,
  opaque,
  updateSchema,
} from "./hub-protocol.js";
import type { HubTarget } from "./hub-target.js";
import { appendDurable } from "./memory-retry-queue.js";

const intentSchema = z.strictObject({
  tag: opaque,
  sid: z.string().max(128).refine(isValidSid),
  hash: opaque,
  otherWrites: z.number().int().nonnegative().optional(),
});
export const cursorsSchema = z.record(
  opaque,
  z.strictObject({ seq: z.number().int().positive(), id: opaque }),
);
type Cursors = z.infer<typeof cursorsSchema>;

function matches(target: HubTarget, e: OmaEvent): boolean {
  const h = e.handoff;
  const owner = projectIdentity(target.projectDir);
  return (
    !!h &&
    h.profile === target.local.profile &&
    h.repo === target.local.repo &&
    h.work === target.scope.work &&
    h.branch === target.scope.branch &&
    h.writer === handoffWriter(owner.projectId, e.sid)
  );
}

// Called inside the same session append transaction as L1. Durable intent
// order, including equal or skewed clocks, is independent for each writer.
// An orphaned intent contains no summary and cannot authorize a send.
export function journalHubEvent(
  target: HubTarget,
  e: OmaEvent,
  state: HubState,
): boolean {
  const summary = hubSummary(e);
  if (!matches(target, e) || !summary || !isValidSid(e.sid)) return false;
  const writer = digest(target.tag, e.handoff?.writer);
  // A close may follow this writer's queued updates. It must not silently
  // erase an unseen update from another writer, even after an offline retry.
  const otherWrites =
    "closed" in summary
      ? (state.view?.revision ?? 0) - (state.acks[writer]?.seq ?? 0)
      : undefined;
  const intent = { tag: target.tag, sid: e.sid, hash: digest(e), otherWrites };
  appendDurable(
    join(target.directory, `${digest(e.sid)}.jsonl`),
    JSON.stringify(intent),
  );
  return true;
}

export function pendingHubUpdates(
  target: HubTarget,
  acks: Cursors,
): HubRequest[] {
  if (!existsSync(target.directory)) return [];
  const pending: HubRequest[] = [];
  for (const file of readdirSync(target.directory)) {
    if (!/^[a-f0-9]{32}\.jsonl$/.test(file)) continue;
    const lines = readPrivate(join(target.directory, file), 2 * 1024 * 1024)
      .split("\n")
      .filter(Boolean);
    const records = lines.map((line) => intentSchema.parse(JSON.parse(line)));
    const sid = records[0]?.sid;
    if (
      !sid ||
      `${digest(sid)}.jsonl` !== file ||
      records.some((row) => row.tag !== target.tag || row.sid !== sid)
    )
      throw new Error("Invalid journal");
    const owner = ownedSessionContext(sid);
    if (
      !owner ||
      owner.projectDir !== projectIdentity(target.projectDir).projectDir
    )
      continue;
    const events = new Map(
      readEvents(target.projectDir, sid).map((e) => [digest(e), e]),
    );
    const writer = digest(target.tag, handoffWriter(owner.projectId, sid));
    const ack = acks[writer];
    const seen = new Set<string>();
    let seq = 0;
    let prev: string | null = null;
    for (const { hash, otherWrites } of records) {
      if (seen.has(hash)) continue;
      seen.add(hash);
      const e = events.get(hash);
      if (!e) continue;
      if (e.sid !== sid || !matches(target, e)) throw new Error("Invalid work");
      const id = digest(writer, e.eventId);
      seq++;
      if (ack && seq === ack.seq && id !== ack.id)
        throw new Error("Divergent journal");
      if (!ack || seq > ack.seq) {
        pending.push({
          scope: target.scope,
          ifRevision:
            otherWrites === undefined ? undefined : otherWrites + seq - 1,
          update: updateSchema.parse({
            device: target.device,
            writer,
            id,
            seq,
            prev,
            at: Date.parse(e.ts),
            summary: hubSummary(e),
          }),
        });
      }
      prev = id;
    }
    if (ack && seq < ack.seq) throw new Error("Truncated journal");
  }
  const closing = pending.find((r) => r.ifRevision !== undefined)?.update
    ?.writer;
  return closing
    ? pending.filter((r) => r.update?.writer === closing)
    : pending;
}
