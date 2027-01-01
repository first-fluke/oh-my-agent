import { join } from "node:path";
import { z } from "zod";
import { recallMaxAgeMs } from "../../../.agents/hooks/core/agentmemory-client.ts";
import { getHeadCommit } from "../io/git.js";
import { hasPrivateFile, readPrivate, writeHubJson } from "../io/hub-files.js";
import { cursorsSchema } from "./hub-outbox.js";
import {
  digest,
  opaque,
  sameScope,
  snapshotSchema,
  stream,
} from "./hub-protocol.js";
import type { HubTarget } from "./hub-target.js";

const stateSchema = z.strictObject({
  tag: opaque,
  acks: cursorsSchema,
  view: snapshotSchema.optional(),
  failures: z.number().int().nonnegative(),
  retryAt: z.number().int().nonnegative(),
  quarantined: z.boolean(),
  closeConflict: opaque.optional(),
  refreshedAt: z.number().int().nonnegative().optional(),
});
export type HubState = z.infer<typeof stateSchema>;

export function readHubState(target: HubTarget): HubState {
  const file = join(target.directory, "state.json");
  if (!hasPrivateFile(file, 1024 * 1024))
    return {
      tag: target.tag,
      acks: {},
      failures: 0,
      retryAt: 0,
      quarantined: false,
    };
  const state = stateSchema.parse(JSON.parse(readPrivate(file, 1024 * 1024)));
  if (
    state.tag !== target.tag ||
    (state.view && !sameScope(state.view.scope, target.scope))
  )
    throw new Error("Wrong hub destination");
  return state;
}

export function saveHubState(target: HubTarget, state: HubState) {
  writeHubJson(join(target.directory, "state.json"), state);
}

// Remote evidence has no session identifier, authority or ability to write
// to L1. A stale checkpoint excludes its entire writer, even after a rewind.
export function sharedEvidence(target: HubTarget, state: HubState) {
  const view = state.view;
  if (state.quarantined || !view || view.closed) return [];
  const now = Date.now();
  const ttl = recallMaxAgeMs();
  const fresh = (at: number) => at <= now && (ttl === null || now - at <= ttl);
  const entries = view.entries.filter((e) => e.device !== target.device);
  const head = entries.length ? getHeadCommit(target.projectDir) : null;
  const excluded = new Set<string>();
  for (const e of entries) {
    if (
      e.summary.kind === "work.checkpoint" &&
      (!fresh(e.at) || !("base" in e.summary) || e.summary.base !== head)
    )
      excluded.add(stream(e));
  }
  return entries
    .filter(
      (e) =>
        fresh(e.at) &&
        !excluded.has(stream(e)) &&
        (!("base" in e.summary) || !e.summary.base || e.summary.base === head),
    )
    .sort(
      (a, b) =>
        Number(b.summary.kind === "work.checkpoint") -
          Number(a.summary.kind === "work.checkpoint") ||
        b.at - a.at ||
        stream(a).localeCompare(stream(b)),
    )
    .map(({ device, writer, at, summary }) => {
      const { kind, ...payload } = summary;
      return {
        writer: digest(device, writer),
        ts: new Date(at).toISOString(),
        kind,
        payload,
      };
    });
}
