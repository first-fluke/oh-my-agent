/**
 * oh-my-agent — whether the code-intelligence provider can answer.
 *
 * The Serena bridge (`oma bridge`) records here when the shared daemon cannot
 * be used. The prompt primer and the PreToolUse guard read it to fail open
 * instead of blocking native search while the provider is not there. One file
 * under `$OMA_HOME/state/`, keyed by provider and project root.
 *
 * `oma-code` has no server that can be down: it only has to be installed.
 */

import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { findOmaCode } from "./oma-code.ts";
import { omaHome } from "./oma-home.ts";

/** A marker older than this no longer fails the guard open. */
export const UNAVAILABLE_TTL_MS = 15 * 60 * 1000;

export type CodeIntelligenceProvider = "serena" | "gortex" | "oma-code";

type Markers = Record<string, { at: number; reason: string }>;

export function unavailableMarkerPath(): string {
  return join(omaHome(), "state", "code-intelligence-unavailable.json");
}

/**
 * Case-folded on Windows, where the bridge and the hooks can reach the same
 * directory through differently cased paths.
 */
function markerKey(
  projectDir: string,
  provider: CodeIntelligenceProvider,
): string {
  const dir = resolve(projectDir);
  return `${provider}:${process.platform === "win32" ? dir.toLowerCase() : dir}`;
}

/** Markers within the TTL. A missing or corrupted file holds none. */
function readMarkers(now: number): Markers {
  try {
    const parsed: unknown = JSON.parse(
      readFileSync(unavailableMarkerPath(), "utf-8"),
    );
    return Object.fromEntries(
      Object.entries(parsed as Markers).filter(
        ([, marker]) =>
          typeof marker?.at === "number" &&
          now - marker.at <= UNAVAILABLE_TTL_MS,
      ),
    );
  } catch {
    return {};
  }
}

/** Best-effort: a marker that cannot be written only costs the fail-open. */
function writeMarkers(markers: Markers): void {
  try {
    const path = unavailableMarkerPath();
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, JSON.stringify(markers, null, 2));
  } catch {
    // See above.
  }
}

/** Record that the provider's tools cannot answer for this project. */
export function recordCodeIntelligenceUnavailable(
  projectDir: string,
  provider: CodeIntelligenceProvider,
  reason: string,
  now: number = Date.now(),
): void {
  writeMarkers({
    ...readMarkers(now),
    [markerKey(projectDir, provider)]: { at: now, reason },
  });
}

/** Clear this project's marker for one provider. */
export function clearCodeIntelligenceUnavailable(
  projectDir: string,
  provider: CodeIntelligenceProvider,
): void {
  const markers = readMarkers(Date.now());
  const key = markerKey(projectDir, provider);
  if (!markers[key]) return;
  delete markers[key];
  writeMarkers(markers);
}

/**
 * True when the provider is marked unavailable within the TTL, when `oma-code`
 * is not installed, or when `OMA_CODE_INTELLIGENCE_UNAVAILABLE=1` is set.
 */
export function isCodeIntelligenceUnavailable(
  projectDir: string,
  provider: CodeIntelligenceProvider,
  now: number = Date.now(),
): boolean {
  if (process.env.OMA_CODE_INTELLIGENCE_UNAVAILABLE === "1") return true;
  return provider === "oma-code"
    ? findOmaCode() === undefined
    : markerKey(projectDir, provider) in readMarkers(now);
}
