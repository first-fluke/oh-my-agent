import { existsSync, readdirSync, readFileSync } from "node:fs";
import { basename, join } from "node:path";
import { recallFacts } from "./agentmemory-client.ts";
import { writeInjectLog } from "./inject-log.ts";
import {
  getActiveSid,
  type OmaEvent,
  readEvents,
  readIndex,
  setLastSession,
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
import { type MemoryFact, renderStateSnapshot } from "./vendor-renderer.ts";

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
  const prompt = (promptText ?? "").trim();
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

/**
 * The session that the persistent workflow of this chat opened, or null. The
 * index names one active session per project, which can be another chat's.
 * `named` says whether a snapshot has told the agent about it.
 */
function readChatWorkflow(
  projectDir: string,
  vendorSid: string,
): { sid: string; named: boolean } | null {
  const stateDir = join(projectDir, ".agents", "state");
  if (!existsSync(stateDir)) return null;
  const states = readdirSync(stateDir)
    .filter((file) => file.endsWith(`-state-${vendorSid}.json`))
    .flatMap((file) => {
      try {
        const { activatedAt, omaSid } = JSON.parse(
          readFileSync(join(stateDir, file), "utf-8"),
        ) as ModeState;
        return omaSid ? [{ activatedAt, omaSid }] : [];
      } catch {
        return []; // a corrupt state file: the workflow is not enforced either
      }
    })
    .sort((a, b) => (a.activatedAt < b.activatedAt ? 1 : -1));
  for (const { omaSid } of states) {
    const kinds = readEvents(projectDir, omaSid).map((event) => event.kind);
    if (kinds.includes("session.ended")) continue;
    return { sid: omaSid, named: kinds.includes("boundary") };
  }
  return null;
}

export async function onBoundary(
  projectDir: string,
  vendor: Vendor,
  vendorSid: string,
  promptText?: string,
  forced = false,
  /** Host to record when it differs from the dialect `vendor` (HandlerCtx.host). */
  host?: string,
): Promise<string | null> {
  const recorded = host ?? vendor;
  const idx = readIndex(projectDir);
  const previous = idx.lastSession;
  const boundary =
    !previous ||
    previous.vendor !== recorded ||
    previous.vendorSid !== vendorSid;
  const statelessTurnFlush = vendor === "kiro" && vendorSid === "unknown";
  const own = readChatWorkflow(projectDir, vendorSid);

  // The session this chat continues. `forced` = post-compaction SessionStart:
  // the session id is unchanged (no boundary), but the snapshot was just
  // compacted out of context — re-emit.
  const resumed =
    boundary || statelessTurnFlush || forced
      ? own?.named
        ? own.sid
        : getActiveSid(idx)
      : null;
  // The workflow that starts with this prompt, boundary or not: its commands
  // take the session id, so the agent has to know it.
  const opened = own && !own.named ? own.sid : null;
  const sids = [...new Set([resumed, opened])].filter((sid) => sid !== null);

  for (const sid of sids) {
    await emitEvent(projectDir, sid, {
      kind: "boundary",
      vendor: recorded,
      vendorSid,
      payload: {
        reason:
          sid !== resumed
            ? "workflow-started"
            : !boundary
              ? statelessTurnFlush
                ? "stateless-vendor-turn"
                : "post-compact-rehydration"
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
  }
  setLastSession(projectDir, recorded, vendorSid);

  const snapshots: string[] = [];
  for (const sid of sids) {
    const recentEvents = readEvents(projectDir, sid).slice(-10);
    // L2/L3 rehydration: recall enriched facts from AgentMemory for this working
    // context. Best-effort — returns [] when the daemon is down or recall times
    // out, so the snapshot degrades to local L1 events only (design D33/D34).
    const recallQuery =
      sid === resumed
        ? buildRecallQuery(projectDir, recentEvents, promptText)
        : "";
    const facts: MemoryFact[] = recallQuery
      ? await recallFacts(recallQuery, 5, projectDir)
      : [];
    const rendered = renderStateSnapshot({
      vendor,
      sid,
      // The workflow texts name this reason: it marks the sid to record under.
      reason:
        sid === own?.sid ? "workflow of this chat" : "vendor/session boundary",
      recentEvents,
      facts,
    });

    // D52: forensic inject audit trail (best-effort, redacted, user-only perms).
    writeInjectLog(projectDir, sid, {
      boundaryAt: new Date().toISOString(),
      fromVendor: previous?.vendor ?? null,
      fromVendorSid: previous?.vendorSid ?? null,
      toVendor: vendor,
      toVendorSid: vendorSid,
      recallQuery: recallQuery || null,
      facts,
      rendered,
    });
    snapshots.push(rendered);
  }

  return snapshots.join("\n\n") || null;
}

// ── Pure handler (canonical ABI) ─────────────────────────────

/**
 * Pure decision function — the single logic source for state-boundary injection.
 *
 * Returns a `context` HandlerResult when a boundary snapshot should be injected
 * or this chat starts a workflow, or `null` when neither is the case (same
 * session, no active L1 sid).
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
