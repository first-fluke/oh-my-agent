/**
 * oh-my-agent — code-intelligence unavailability marker.
 *
 * One schema and one writer for every producer and consumer. The Serena bridge
 * (`oma bridge`) records here when the shared daemon cannot be used, and the
 * prompt primer / PreToolUse guard read it to fail open instead of blocking
 * native search while the provider is not there. The bridge used to write its
 * own shape (`{provider, reason, recordedAt}`), which the guard could not read,
 * so a session without Serena stayed blocked from Grep/Glob/rg.
 *
 * Two locations, one rule:
 *   - an OMA project (`.agents/` holds an install marker) keeps the marker in
 *     `<project>/.agents/state/code-intelligence-unavailable.json`;
 *   - anything else — a global install driving a repo oma does not own — keeps
 *     it under `$OMA_HOME/state/`, so a failing bridge never creates
 *     `.agents/state/` inside a repository that is not an OMA project.
 */

import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { hasOmaInstall } from "./fs-utils.ts";
import { omaHome } from "./oma-home.ts";

/** A marker older than this no longer fails the guard open. */
export const UNAVAILABLE_TTL_MS = 15 * 60 * 1000;

export type CodeIntelligenceProvider = "serena" | "gortex";

export interface UnavailableEntry {
  at: number;
  reason: string;
}

export interface UnavailableState {
  providers: Partial<Record<CodeIntelligenceProvider, UnavailableEntry>>;
}

/** Global file shape: one entry per project root, so projects never leak. */
interface GlobalUnavailableState {
  projects: Record<string, UnavailableState>;
}

const PROJECT_MARKER_REL = join(
  ".agents",
  "state",
  "code-intelligence-unavailable.json",
);

/** Marker path inside an OMA project. */
export function projectMarkerPath(projectDir: string): string {
  return join(projectDir, PROJECT_MARKER_REL);
}

/** Marker path for projects oma does not own; null when OMA_HOME is unusable. */
export function globalMarkerPath(): string | null {
  try {
    return join(omaHome(), "state", "code-intelligence-unavailable.json");
  } catch {
    return null;
  }
}

/**
 * Key a project root inside the global file. Case-folded on Windows, where the
 * bridge and the hooks can reach the same directory through differently cased
 * paths.
 */
function projectKey(projectDir: string): string {
  const dir = resolve(projectDir);
  return process.platform === "win32" ? dir.toLowerCase() : dir;
}

function readJson(path: string): unknown {
  try {
    return JSON.parse(readFileSync(path, "utf-8"));
  } catch {
    // Missing or corrupted — treat as "nothing recorded".
    return undefined;
  }
}

function writeJson(path: string, value: unknown): void {
  try {
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, JSON.stringify(value, null, 2));
  } catch {
    // Best-effort: a marker that cannot be written only costs the fail-open.
  }
}

function removeFile(path: string): void {
  try {
    rmSync(path, { force: true });
  } catch {
    // Best-effort cleanup.
  }
}

function providersOf(value: unknown): UnavailableState["providers"] {
  if (!value || typeof value !== "object") return {};
  const providers = (value as { providers?: unknown }).providers;
  if (!providers || typeof providers !== "object" || Array.isArray(providers))
    return {};
  return { ...(providers as UnavailableState["providers"]) };
}

function readProjectState(projectDir: string): UnavailableState {
  return { providers: providersOf(readJson(projectMarkerPath(projectDir))) };
}

function readGlobalState(): GlobalUnavailableState {
  const path = globalMarkerPath();
  const parsed = path ? readJson(path) : undefined;
  const projects =
    parsed && typeof parsed === "object"
      ? (parsed as { projects?: unknown }).projects
      : undefined;
  if (!projects || typeof projects !== "object" || Array.isArray(projects))
    return { projects: {} };
  const state: GlobalUnavailableState = { projects: {} };
  for (const [key, value] of Object.entries(projects)) {
    state.projects[key] = { providers: providersOf(value) };
  }
  return state;
}

/** Drop entries that are malformed or past the TTL. */
function pruneProviders(
  providers: UnavailableState["providers"],
  now: number,
): UnavailableState["providers"] {
  const next: UnavailableState["providers"] = {};
  for (const [key, entry] of Object.entries(providers)) {
    if (
      !entry ||
      typeof entry.at !== "number" ||
      now - entry.at > UNAVAILABLE_TTL_MS
    )
      continue;
    next[key as CodeIntelligenceProvider] = entry;
  }
  return next;
}

function entryFor(
  projectDir: string,
  provider: CodeIntelligenceProvider,
): UnavailableEntry | undefined {
  const local = readProjectState(projectDir).providers[provider];
  if (local) return local;
  if (hasOmaInstall(projectDir)) return undefined;
  return readGlobalState().projects[projectKey(projectDir)]?.providers[
    provider
  ];
}

/**
 * Records a short-lived unavailability marker for a code-intelligence provider
 * (e.g. the shared Serena daemon could not be started) so hooks fail open
 * instead of deadlocking on tools that are not there.
 */
export function recordCodeIntelligenceUnavailable(
  projectDir: string,
  provider: CodeIntelligenceProvider,
  reason: string,
  now: number = Date.now(),
): void {
  if (hasOmaInstall(projectDir)) {
    const state: UnavailableState = {
      providers: pruneProviders(readProjectState(projectDir).providers, now),
    };
    state.providers[provider] = { at: now, reason };
    writeJson(projectMarkerPath(projectDir), state);
    return;
  }

  const path = globalMarkerPath();
  if (!path) return;
  const global = readGlobalState();
  const key = projectKey(projectDir);
  const state: UnavailableState = {
    providers: pruneProviders(global.projects[key]?.providers ?? {}, now),
  };
  state.providers[provider] = { at: now, reason };
  global.projects[key] = state;
  writeJson(path, global);
}

/**
 * Clears the unavailability marker for a single provider, or removes this
 * project's markers entirely when `provider` is omitted. Other providers'
 * entries are always kept.
 */
export function clearCodeIntelligenceUnavailable(
  projectDir: string,
  provider?: CodeIntelligenceProvider,
): void {
  const projectPath = projectMarkerPath(projectDir);
  if (provider) {
    const state = readProjectState(projectDir);
    if (state.providers[provider]) {
      delete state.providers[provider];
      if (Object.keys(state.providers).length === 0) removeFile(projectPath);
      else writeJson(projectPath, state);
    }
  } else {
    removeFile(projectPath);
  }

  const globalPath = globalMarkerPath();
  if (!globalPath) return;
  const global = readGlobalState();
  const key = projectKey(projectDir);
  const entry = global.projects[key];
  if (!entry) return;
  if (provider) {
    delete entry.providers[provider];
    if (Object.keys(entry.providers).length === 0) delete global.projects[key];
  } else {
    delete global.projects[key];
  }
  if (Object.keys(global.projects).length === 0) removeFile(globalPath);
  else writeJson(globalPath, global);
}

/**
 * Returns true when the given provider is marked unavailable within TTL
 * (15 minutes) or `OMA_CODE_INTELLIGENCE_UNAVAILABLE=1` is set.
 */
export function isCodeIntelligenceUnavailable(
  projectDir: string,
  provider: CodeIntelligenceProvider,
  now: number = Date.now(),
): boolean {
  if (process.env.OMA_CODE_INTELLIGENCE_UNAVAILABLE === "1") return true;
  const entry = entryFor(projectDir, provider);
  if (!entry || typeof entry.at !== "number") return false;
  return now - entry.at <= UNAVAILABLE_TTL_MS;
}
