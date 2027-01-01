import { existsSync, mkdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { getCoordinationStorePath } from "../io/memory.js";
import { atomicWriteFileSync } from "../utils/safe-write.js";
import { type AgentRun, listAgentRuns } from "./agent-results.js";
import {
  deriveMeta,
  eventsPath,
  getActiveSid,
  metaPath,
  type OmaEvent,
  readEvents,
  readIndex,
  type SessionMeta,
} from "./events.js";
import { runtimeStateDir } from "./project-runtime.js";
import { loadSessionPlan, type SessionPlan } from "./task-contract.js";

export const PROJECTED_MARKER = "<!-- oma-projected -->";

export interface CoordinationSessionProjection {
  id: string;
  workflow?: string;
  status: "RUNNING" | "COMPLETED" | "FAILED";
  currentPhase?: string;
  gatesPassed: number;
  updatedAt: string;
}

export interface CoordinationTaskProjection {
  taskId: string;
  agent: string;
  status: string;
  title: string;
  runId?: string;
  changedFiles: string[];
}

export interface CoordinationSnapshot {
  session: CoordinationSessionProjection;
  tasks: CoordinationTaskProjection[];
  recentEvents: OmaEvent[];
}

export interface SyncedCoordinationViews {
  sessionId: string;
  sessionPath: string;
  taskBoardPath: string;
  updatedDefaultTaskBoard: boolean;
}

function readJsonSafe<T>(filePath: string): T | null {
  if (!existsSync(filePath)) return null;
  try {
    return JSON.parse(readFileSync(filePath, "utf-8")) as T;
  } catch {
    return null;
  }
}

function readSessionMeta(
  projectDir: string,
  sid: string,
  events: OmaEvent[],
): SessionMeta | null {
  const fromDisk = readJsonSafe<SessionMeta>(metaPath(projectDir, sid));
  if (fromDisk && typeof fromDisk === "object" && fromDisk.sid) {
    return fromDisk;
  }
  if (events.length > 0) {
    return deriveMeta(sid, events);
  }
  return null;
}

function loadPlanForProjection(
  projectDir: string,
  sid: string,
): SessionPlan | null {
  try {
    const plan = loadSessionPlan(projectDir, sid);
    if (plan) return plan;
  } catch {
    // Ignore invalid/unreadable plan files during best-effort projection.
  }

  const fallbackPaths = [
    join(projectDir, ".agents", "state", "agent-plans", `plan-${sid}.json`),
    join(runtimeStateDir(projectDir, "agent-plans"), `plan-${sid}.json`),
    join(projectDir, ".agents", "results", `plan-${sid}.json`),
  ];
  for (const filePath of fallbackPaths) {
    const parsed = readJsonSafe<SessionPlan>(filePath);
    if (parsed && Array.isArray(parsed.tasks)) {
      return parsed;
    }
  }
  return null;
}

function listRunsSafe(projectDir: string): AgentRun[] {
  try {
    return listAgentRuns(projectDir);
  } catch {
    return [];
  }
}

function resolveProjectionSid(
  projectDir: string,
  explicitSid?: string,
  runs?: AgentRun[],
): string | null {
  const trimmed = explicitSid?.trim();
  if (trimmed) return trimmed;

  try {
    const activeSid = getActiveSid(readIndex(projectDir));
    if (activeSid) return activeSid;
  } catch {
    // Fall back to agent runs if L1 index cannot be read.
  }

  const allRuns = runs ?? listRunsSafe(projectDir);
  const latestRun = allRuns.at(-1);
  return latestRun?.sessionId ?? null;
}

function mapSessionStatus(
  meta: SessionMeta | null,
  tasks: CoordinationTaskProjection[],
): "RUNNING" | "COMPLETED" | "FAILED" {
  if (meta) {
    if (meta.status === "completed") return "COMPLETED";
    if (meta.status === "failed") return "FAILED";
    return "RUNNING";
  }
  if (tasks.some((task) => task.status === "running")) return "RUNNING";
  if (tasks.some((task) => task.status === "failed")) return "FAILED";
  if (tasks.length > 0 && tasks.every((task) => task.status === "completed")) {
    return "COMPLETED";
  }
  return "RUNNING";
}

function latestTimestamp(
  meta: SessionMeta | null,
  events: OmaEvent[],
  runs: AgentRun[],
): string {
  const candidates: string[] = [];
  if (meta?.createdAt) candidates.push(meta.createdAt);
  const lastEvent = events.at(-1);
  if (lastEvent?.ts) candidates.push(lastEvent.ts);
  for (const run of runs) {
    if (run.finishedAt) candidates.push(run.finishedAt);
    else if (run.startedAt) candidates.push(run.startedAt);
  }
  if (candidates.length === 0) return new Date().toISOString();
  return candidates.sort().at(-1) ?? new Date().toISOString();
}

function sanitizeCell(value: string): string {
  return value.replaceAll("|", "\\|").replace(/\r?\n/g, " ").trim();
}

function safeFilenameSegment(sid: string): string {
  const cleaned = sid.replace(/[^a-zA-Z0-9._-]/g, "_");
  if (!cleaned || cleaned === "." || cleaned === "..") {
    throw new Error(`Invalid session ID for coordination view: ${sid}`);
  }
  return cleaned;
}

function canWriteProjectedFile(filePath: string): boolean {
  if (!existsSync(filePath)) return true;
  try {
    const content = readFileSync(filePath, "utf-8");
    return content.includes(PROJECTED_MARKER);
  } catch {
    return false;
  }
}

export function hasProjectionSources(
  projectDir: string,
  sessionId: string,
): boolean {
  if (!sessionId.trim()) return false;
  try {
    if (
      existsSync(eventsPath(projectDir, sessionId)) ||
      existsSync(metaPath(projectDir, sessionId))
    ) {
      return true;
    }
  } catch {
    // Ignore invalid sessionId for path lookup.
  }

  return [
    join(
      projectDir,
      ".agents",
      "state",
      "agent-plans",
      `plan-${sessionId}.json`,
    ),
    join(runtimeStateDir(projectDir, "agent-plans"), `plan-${sessionId}.json`),
    join(
      runtimeStateDir(projectDir, "agent-plans"),
      "sessions",
      `${sessionId}.json`,
    ),
    join(projectDir, ".agents", "results", `plan-${sessionId}.json`),
  ].some((filePath) => existsSync(filePath));
}

export function deriveCoordinationSnapshot(
  projectDir: string,
  explicitSid?: string,
): CoordinationSnapshot | null {
  const allRuns = listRunsSafe(projectDir);
  const sid = resolveProjectionSid(projectDir, explicitSid, allRuns);
  if (!sid) return null;

  let events: OmaEvent[] = [];
  let meta: SessionMeta | null = null;
  try {
    events = readEvents(projectDir, sid);
    meta = readSessionMeta(projectDir, sid, events);
  } catch {
    events = [];
    meta = null;
  }

  const sessionRuns = allRuns.filter((run) => run.sessionId === sid);
  const plan = loadPlanForProjection(projectDir, sid);

  if (!meta && events.length === 0 && sessionRuns.length === 0 && !plan) {
    return null;
  }

  const taskMap = new Map<string, CoordinationTaskProjection>();

  if (plan) {
    for (const planTask of plan.tasks) {
      const titleCandidate =
        (typeof planTask.title === "string" ? planTask.title : undefined) ??
        planTask.task ??
        planTask.description ??
        planTask.id;
      taskMap.set(planTask.id, {
        taskId: planTask.id,
        agent: planTask.agent ?? "unassigned",
        status: "pending",
        title: titleCandidate,
        changedFiles: [],
      });
    }
  }

  for (const run of sessionRuns) {
    const existing = taskMap.get(run.taskId);
    taskMap.set(run.taskId, {
      taskId: run.taskId,
      agent: run.agentId,
      status: run.status,
      title: existing?.title ?? run.taskId,
      runId: run.runId,
      changedFiles: [...run.changedFiles],
    });
  }

  const tasks = [...taskMap.values()];
  const status = mapSessionStatus(meta, tasks);
  const updatedAt = latestTimestamp(meta, events, sessionRuns);

  return {
    session: {
      id: sid,
      ...(meta?.workflow ? { workflow: meta.workflow } : {}),
      status,
      ...(meta?.currentPhase ? { currentPhase: meta.currentPhase } : {}),
      gatesPassed: meta?.gatesPassedBy.length ?? 0,
      updatedAt,
    },
    tasks,
    recentEvents: events.slice(-10),
  };
}

export function renderSessionProjectionMarkdown(
  snapshot: CoordinationSnapshot,
): string {
  const { session, tasks, recentEvents } = snapshot;
  const completedCount = tasks.filter((t) => t.status === "completed").length;
  const failedCount = tasks.filter((t) => t.status === "failed").length;
  const lines = [
    PROJECTED_MARKER,
    `# Session: ${session.id}`,
    "",
    `session-id: ${session.id}`,
    `Status: ${session.status}`,
    `Workflow: ${session.workflow ?? "n/a"}`,
    `Phase: ${session.currentPhase ?? "n/a"}`,
    `Gates Passed: ${session.gatesPassed}`,
    `Updated: ${session.updatedAt}`,
    "",
    "## Summary",
    `- Total Tasks: ${tasks.length}`,
    `- Completed: ${completedCount}`,
    `- Failed: ${failedCount}`,
  ];

  if (recentEvents.length > 0) {
    lines.push("", "## Recent Events");
    for (const event of recentEvents) {
      const detail =
        typeof event.payload?.phase === "string"
          ? ` (${event.payload.phase})`
          : typeof event.payload?.workflow === "string"
            ? ` (${event.payload.workflow})`
            : "";
      lines.push(`- ${event.ts} \`${event.kind}\`${detail}`);
    }
  }

  lines.push("");
  return lines.join("\n");
}

export function renderTaskBoardProjectionMarkdown(
  snapshot: CoordinationSnapshot,
): string {
  const lines = [
    PROJECTED_MARKER,
    "# Task Board",
    `## Session: ${snapshot.session.id}`,
    "",
    "| Agent | Status | Task |",
    "|-------|--------|------|",
  ];

  for (const task of snapshot.tasks) {
    const label =
      task.title && task.title !== task.taskId
        ? `${task.taskId}: ${task.title}`
        : task.taskId;
    lines.push(
      `| ${sanitizeCell(task.agent)} | ${sanitizeCell(task.status)} | ${sanitizeCell(label)} |`,
    );
  }

  lines.push("");
  return lines.join("\n");
}

export function syncCoordinationViews(
  projectDir: string,
  sessionId?: string,
): SyncedCoordinationViews | null {
  const snapshot = deriveCoordinationSnapshot(projectDir, sessionId);
  if (!snapshot) return null;

  const memoriesDir = getCoordinationStorePath(projectDir);
  mkdirSync(memoriesDir, { recursive: true });

  const safeSid = safeFilenameSegment(snapshot.session.id);
  const sessionPath = join(memoriesDir, `session-projected-${safeSid}.md`);
  const taskBoardPath = join(memoriesDir, `task-board-${safeSid}.md`);
  const defaultTaskBoardPath = join(memoriesDir, "task-board.md");

  const sessionMarkdown = renderSessionProjectionMarkdown(snapshot);
  const taskBoardMarkdown = renderTaskBoardProjectionMarkdown(snapshot);

  if (canWriteProjectedFile(sessionPath)) {
    atomicWriteFileSync(sessionPath, sessionMarkdown);
  }
  if (canWriteProjectedFile(taskBoardPath)) {
    atomicWriteFileSync(taskBoardPath, taskBoardMarkdown);
  }

  let updatedDefaultTaskBoard = false;
  if (canWriteProjectedFile(defaultTaskBoardPath)) {
    atomicWriteFileSync(defaultTaskBoardPath, taskBoardMarkdown);
    updatedDefaultTaskBoard = true;
  }

  return {
    sessionId: snapshot.session.id,
    sessionPath,
    taskBoardPath,
    updatedDefaultTaskBoard,
  };
}
