import pc from "picocolors";
import {
  eventPayloadText,
  type OmaEvent,
  type SessionMeta,
} from "../../state/events.js";
import type { InjectLogView } from "./inject-log.js";
import type {
  archiveStateSessions,
  purgeStateSessions,
  repairStateSessions,
} from "./maintenance.js";
import type {
  collectArchivedState,
  collectGlobalState,
  collectState,
  viewSession,
} from "./sessions.js";

/** A counted list, or nothing when it is empty. */
const listed = (title: string, items: string[] = []) =>
  items.length > 0
    ? [`${title}: ${items.length}`, ...items.map((item) => `  ${item}`)]
    : [];

const sessionLines = (
  sessions: Array<{ sid: string; meta: SessionMeta; notes: unknown[] }>,
) =>
  sessions.length > 0
    ? sessions.map(({ sid, meta, notes }) =>
        [
          `  ${sid} ${meta.workflow || "(unknown)"} ${meta.status}`,
          ...notes.filter(Boolean).map((note) => pc.dim(String(note))),
        ].join(" "),
      )
    : ["  (none)"];

export function renderStateList(view: ReturnType<typeof collectState>): string {
  const active = Object.entries(view.index.active).map(
    ([category, sid]) => `  ${category}: ${sid}`,
  );
  return [
    pc.bold("OMA state sessions"),
    ...(active.length > 0 ? ["", pc.bold("Active"), ...active] : []),
    "",
    pc.bold("Sessions"),
    ...sessionLines(
      view.sessions.map((meta) => ({
        sid: meta.sid,
        meta,
        notes: [meta.currentPhase],
      })),
    ),
  ].join("\n");
}

export function renderGlobalStateList(
  view: ReturnType<typeof collectGlobalState>,
): string {
  return [
    pc.bold(`OMA profile ${view.profile} sessions across projects`),
    "",
    ...sessionLines(
      view.sessions.map(({ sid, meta, context }) => ({
        sid,
        meta,
        notes: [meta.currentPhase, context.projectDir],
      })),
    ),
  ].join("\n");
}

export function renderArchivedStateList(
  view: ReturnType<typeof collectArchivedState>,
): string {
  return [
    pc.bold("OMA archived state sessions"),
    ...sessionLines(
      view.sessions.map(({ sid, meta, bucket }) => ({
        sid,
        meta,
        notes: [bucket, meta.createdAt ?? "(unknown)"],
      })),
    ),
  ].join("\n");
}

export function renderSweepResult(
  result:
    | ReturnType<typeof purgeStateSessions>
    | ReturnType<typeof archiveStateSessions>,
): string {
  const [action, done] =
    "archived" in result
      ? ["archive", result.archived.map(({ sid, to }) => `${sid} -> ${to}`)]
      : ["purge", result.purged];
  return [
    pc.bold(`OMA state ${action}${result.dryRun ? " preview" : ""}`),
    `cutoff: ${result.cutoff}`,
    `${action}d: ${done.length}`,
    ...done.map((line) => `  ${line}`),
    ...listed("skipped active", result.skippedActive),
    ...listed("skipped open", result.skippedOpen),
  ].join("\n");
}

export function renderRepairResult(
  result: ReturnType<typeof repairStateSessions>,
): string {
  return [
    pc.bold(`OMA state repair${result.dryRun ? " preview" : ""}`),
    ...(result.unchanged ? ["no repairs needed"] : []),
    ...listed("repaired meta", result.repairedMeta),
    ...listed(
      "quarantined event lines",
      result.quarantinedEvents.map(
        (entry) => `${entry.sid}: ${entry.invalidLines} -> ${entry.badPath}`,
      ),
    ),
    ...listed(
      "removed stale active pointers",
      result.removedActive.map((entry) => `${entry.category}: ${entry.sid}`),
    ),
    ...listed(
      "reassigned active pointers",
      result.reassignedActive.map(
        (entry) => `${entry.category}: ${entry.from} -> ${entry.to}`,
      ),
    ),
  ].join("\n");
}

export function renderSessionView({
  meta,
  events,
  archived,
  archivePath,
}: ReturnType<typeof viewSession>): string {
  const text = (event: OmaEvent, key: string) =>
    eventPayloadText(event, key, "(none)");
  const section = (
    title: string,
    kind: string,
    line: (event: OmaEvent) => string,
  ) => {
    const matching = events.filter((event) => event.kind.startsWith(kind));
    return matching.length > 0
      ? ["", pc.bold(title), ...matching.map((event) => `  ${line(event)}`)]
      : [];
  };
  return [
    pc.bold(`OMA session ${meta.sid}`),
    `workflow: ${meta.workflow || "(unknown)"}`,
    `status: ${meta.status}`,
    `phase: ${meta.currentPhase || "(none)"}`,
    `archived: ${archived ? "yes" : "no"}`,
    `events: ${events.length}`,
    ...(archivePath ? [`archivePath: ${archivePath}`] : []),
    ...section("Gates", "gate.", (e) => `${e.kind} ${text(e, "gate")} ${e.ts}`),
    ...section(
      "Decisions",
      "decision.made",
      (e) => `${text(e, "subject")} -> ${text(e, "decision")} ${e.ts}`,
    ),
    ...section(
      "Missing Decisions",
      "decision.missing",
      (e) => `${text(e, "workflow")}/${text(e, "checkpoint")} ${e.ts}`,
    ),
    "",
    pc.bold("Events"),
    ...events.map((event) => `  ${event.ts} ${event.kind} ${event.eventId}`),
  ].join("\n");
}

export function renderInjectLogView(view: InjectLogView): string {
  return (
    view.content ??
    [
      pc.bold(`OMA inject logs ${view.sid}`),
      ...(view.entries.length > 0
        ? view.entries.map((entry) => `  ${entry.file}`)
        : ["  (none)"]),
    ].join("\n")
  );
}
