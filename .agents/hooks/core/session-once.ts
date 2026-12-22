/**
 * oh-my-agent — once-per-session record for injected context.
 *
 * Shared by skill-injector (one key per suggested SKILL.md path) and
 * code-intelligence-primer. A session is forgotten an hour after its last
 * injection. Every failure is open: the context is injected again.
 */

import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";

const SESSION_TTL_MS = 60 * 60 * 1000;

type Sessions = Record<string, { injected: string[]; timestamp: number }>;

/** Records `keys` for the session and returns those it did not hold yet. */
export function claimForSession(
  projectDir: string,
  sessionId: string,
  keys: string[],
  now: number = Date.now(),
): string[] {
  const path = join(projectDir, ".agents", "state", "skill-sessions.json");
  let sessions: Sessions = {};
  try {
    sessions = Object.fromEntries(
      Object.entries(
        JSON.parse(readFileSync(path, "utf-8")).sessions as Sessions,
      ).filter(([, session]) => now - session.timestamp <= SESSION_TTL_MS),
    );
  } catch {
    // Missing or corrupted: nothing was injected yet.
  }
  const injected = sessions[sessionId]?.injected ?? [];
  const fresh = keys.filter((key) => !injected.includes(key));
  if (fresh.length === 0) return [];
  sessions[sessionId] = { injected: [...injected, ...fresh], timestamp: now };
  try {
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, JSON.stringify({ sessions }, null, 2));
  } catch {
    // See above.
  }
  return fresh;
}
