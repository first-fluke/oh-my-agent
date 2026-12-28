import { createHash } from "node:crypto";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { basename, join } from "node:path";
import { recallFacts, recordRecallTelemetry } from "./agentmemory-client.ts";
import { redactSecrets, writeInjectLog } from "./inject-log.ts";
import { currentMemoryAdapter, type SharedEvidence } from "./memory-adapter.ts";
import {
  getActiveSid,
  type OmaEvent,
  readEvents,
  readIndex,
  type StateIndex,
  updateIndex,
  vendorHomePayload,
} from "./state-core.ts";
import { emitEvent } from "./state-emit.ts";
import type {
  HandlerCtx,
  HandlerResult,
  HookInput,
  ModeState,
  Vendor,
} from "./types.ts";
import { renderHandoffCard } from "./vendor-renderer.ts";

/**
 * Build a recall query for boundary rehydration. The current user prompt is the
 * strongest intent signal, so it leads the query; the project name plus the most
 * recent decision subjects/summaries and workflow phase supplement it for
 * continuity when the prompt is terse. Returns "" when nothing meaningful is
 * available (recall is then skipped, keeping the snapshot to local events only).
 */
export function buildRecallQuery(
  projectDir: string,
  recentEvents: OmaEvent[],
  promptText?: string,
): string {
  const terms: string[] = [];
  const prompt = redactSecrets(promptText ?? "").trim();
  // Lead with the prompt (capped) so it dominates the semantic match; the rest
  // is continuity context the search can still use within the length budget.
  if (prompt) terms.push(prompt.slice(0, 300));
  terms.push(basename(projectDir));
  // Most recent first so the freshest decisions dominate the supplement.
  for (const event of [...recentEvents].reverse()) {
    const payload = event.payload ?? {};
    const pick = (key: string): void => {
      const value = payload[key];
      if (typeof value === "string" && value.trim()) terms.push(value.trim());
    };
    if (event.kind === "decision.made") {
      pick("subject");
      pick("decision");
    } else if (event.kind === "blocker.raised") {
      pick("summary");
    } else if (event.kind === "workflow.phase") {
      pick("phase");
    }
  }
  // Cap query length so we send a focused signal, not the whole timeline.
  return terms.slice(0, 8).join(" ").slice(0, 400).trim();
}

/** An active pointer alone cannot establish which workflow this chat owns. */
function readChatWorkflow(
  projectDir: string,
  host: string,
  vendorSid: string,
): string | undefined {
  const stateDir = join(projectDir, ".agents", "state");
  if (!existsSync(stateDir)) return;
  const states = readdirSync(stateDir)
    .filter((file) => file.endsWith(`-state-${vendorSid}.json`))
    .flatMap((file) => {
      try {
        const { activatedAt, omaSid } = JSON.parse(
          readFileSync(join(stateDir, file), "utf8"),
        ) as ModeState;
        return omaSid ? [{ activatedAt, omaSid }] : [];
      } catch {
        return [];
      }
    })
    .sort((a, b) => (a.activatedAt < b.activatedAt ? 1 : -1));
  for (const { omaSid } of states) {
    try {
      const events = readEvents(projectDir, omaSid);
      const start = events.find(
        (event) => event.sid === omaSid && event.kind === "session.created",
      );
      if (
        start?.vendor === host &&
        start.vendorSid === vendorSid &&
        !events.some((event) => event.kind === "session.ended")
      )
        return omaSid;
    } catch {
      /* A stale state file may point at another checkout's SID. */
    }
  }
}

/** A legacy session has no verified work identity. Refer only to the SID. */
function legacyReference(
  projectDir: string,
  index: StateIndex,
  own?: string,
): string | undefined {
  const sid = getActiveSid(index);
  if (!sid || sid === own) return;
  try {
    const events = readEvents(projectDir, sid);
    if (events.some((event) => event.handoff || event.kind === "session.ended"))
      return;
    const start = events.find(
      (event) => event.sid === sid && event.kind === "session.created",
    );
    if (start && Date.now() - Date.parse(start.ts) < 2 * 60 * 60 * 1000)
      return sid;
  } catch {
    /* No usable local reference. */
  }
}

function key(...parts: (string | undefined)[]): string {
  return createHash("sha256")
    .update(JSON.stringify(parts))
    .digest("hex")
    .slice(0, 32);
}

function markers(index: StateIndex, chat: string) {
  const item = index.handoffCards?.[chat];
  return item &&
    Number.isSafeInteger(item.generation) &&
    Array.isArray(item.rendered)
    ? item
    : { generation: 0, rendered: [] as string[] };
}

export async function onBoundary(
  projectDir: string,
  vendor: Vendor,
  vendorSid: string,
  promptText?: string,
  forced = false,
  host?: string,
): Promise<string | null> {
  const recorded = host ?? vendor;
  const stateless = vendor === "kiro" && vendorSid === "unknown";
  const chat = key(recorded, vendorSid);
  const idx = readIndex(projectDir);
  const previous = idx.lastSession;
  const ownSid = readChatWorkflow(projectDir, recorded, vendorSid);
  const adapter = currentMemoryAdapter();
  const local = await adapter?.local?.(ownSid ?? chat).catch(() => undefined);
  const scope = local?.scope;
  const work = key(scope?.repo, scope?.work, scope?.branch);
  const binding = ownSid ? key(work, ownSid) : work;
  const current = markers(idx, chat);
  const alreadyShown = !forced && !stateless && current.rendered.includes(work);
  if (alreadyShown && current.rendered.includes(binding)) return null;

  // Resolve authoritative context before looking at the prompt. An unhealthy
  // index cannot authorize remote fallback for potentially closed work.
  let events: OmaEvent[] = [];
  let shared: SharedEvidence[] = [];
  let skipSearch = alreadyShown || (!!adapter?.local && !local);
  if (local && !alreadyShown) {
    try {
      const view = local.read();
      events = view.events;
      if (!view.closed) shared = view.shared ?? [];
      skipSearch = view.closed || view.staleHead;
    } catch {
      skipSearch = true;
    }
  }
  const legacy =
    !events.length && !shared.length && !skipSearch
      ? legacyReference(projectDir, idx, ownSid)
      : undefined;
  const priorSid = events.find((event) => event.sid !== ownSid)?.sid ?? legacy;
  const query =
    skipSearch || !promptText?.trim()
      ? ""
      : scope
        ? redactSecrets(promptText).trim().slice(0, 400)
        : buildRecallQuery(projectDir, events, promptText);
  if (!query) recordRecallTelemetry("skipped");
  const facts = query ? await recallFacts(query, 5, projectDir, scope) : [];
  let injected = 0;
  const rendered = renderHandoffCard({
    vendor: recorded,
    ownSid,
    priorSid,
    events,
    shared,
    facts,
    scope,
    onFactsRendered: (count) => {
      injected = count;
    },
  });
  // Empty startup must leave the first real prompt eligible. A compaction
  // invalidates earlier cards even if no evidence is currently available.
  if (!rendered && !forced) return null;
  let publish = false;
  updateIndex(projectDir, (index) => {
    publish = false; // Re-evaluate after any index write conflict.
    const latest = markers(index, chat);
    if (latest.generation !== current.generation) return;
    if (!forced && !stateless && latest.rendered.includes(binding)) return;
    const generation = latest.generation + Number(forced);
    const seen = forced ? [] : latest.rendered.filter((id) => id !== work);
    const cards = index.handoffCards ?? {};
    delete cards[chat];
    if (rendered && !stateless) {
      seen.push(work);
      if (ownSid) seen.push(binding);
    }
    cards[chat] = { generation, rendered: seen.slice(-16) };
    index.handoffCards = Object.fromEntries(Object.entries(cards).slice(-64));
    if (!rendered) return;
    index.lastSession = {
      vendor: recorded,
      vendorSid,
      ts: new Date().toISOString(),
    };
    publish = true;
  });
  if (!publish) return null;
  if (injected) recordRecallTelemetry("injected", injected);

  // A cross-worktree reference never receives writes or becomes active.
  const sid = ownSid ?? legacy;
  if (sid) {
    try {
      await emitEvent(projectDir, sid, {
        kind: "boundary",
        vendor: recorded,
        vendorSid,
        payload: {
          reason: forced
            ? "post-compact-rehydration"
            : stateless
              ? "stateless-vendor-turn"
              : ownSid
                ? "workflow-started"
                : previous
                  ? "vendor-session-transition"
                  : "session-created",
          fromVendor: previous?.vendor ?? null,
          fromVendorSid: previous?.vendorSid ?? null,
          toVendor: recorded,
          toVendorSid: vendorSid,
          previousSid: sid,
          ...vendorHomePayload(recorded),
        },
      });
      writeInjectLog(projectDir, sid, {
        boundaryAt: new Date().toISOString(),
        fromVendor: previous?.vendor ?? null,
        fromVendorSid: previous?.vendorSid ?? null,
        toVendor: recorded,
        toVendorSid: vendorSid,
        recallQuery: null,
        facts: [],
        rendered,
      });
    } catch {
      /* Optional diagnostics cannot invalidate the rendered card. */
    }
  }
  return rendered;
}

// ── Pure handler (canonical ABI) ─────────────────────────────

/**
 * Pure decision function — the single logic source for state-boundary injection.
 *
 * Returns a `context` HandlerResult when a boundary snapshot should be injected
 * or this chat starts a workflow, or `null` when neither is the case (same
 * session and work, or no evidence).
 * `ctx.cwd` must be the resolved git-root project directory; `ctx.sid` is the
 * vendor session id (NOT the L1 oma sid — the L1 sid is read from disk).
 */
export async function run(
  input: HookInput,
  ctx: HandlerCtx,
): Promise<HandlerResult | null> {
  if (input.kind !== "prompt") return null;

  const { vendor, host, cwd: projectDir, sid: vendorSid = "unknown" } = ctx;
  // input.kind === "prompt" is guaranteed by the guard above; the user prompt is
  // the primary recall signal for boundary rehydration. A post-compaction
  // SessionStart (source === "compact") forces re-emission: the session id is
  // unchanged, but the snapshot was just compacted out of the context window.
  const rendered = await onBoundary(
    projectDir,
    vendor,
    vendorSid,
    input.prompt,
    input.source === "compact",
    host,
  );
  if (!rendered) return null;
  return { type: "context", additionalContext: rendered };
}
