import { currentMemoryAdapter } from "./memory-adapter.ts";

export interface RecalledFact {
  text: string;
  source?: string;
  score?: number;
}

interface SearchResult {
  score?: number;
  timestamp?: unknown;
  created_at?: unknown;
  observation?: {
    narrative?: unknown;
    facts?: unknown;
    title?: unknown;
    type?: unknown;
    timestamp?: unknown;
    created_at?: unknown;
  };
}

/**
 * Recall TTL: facts older than this many days are dropped from the snapshot so
 * stale, long-resolved decisions stop rehydrating every boundary. Default 30
 * days; set `OMA_RECALL_MAX_AGE_DAYS=0` (or a non-positive value) to disable.
 * Returns the max age in ms, or null when disabled.
 */
function recallMaxAgeMs(): number | null {
  const raw = process.env.OMA_RECALL_MAX_AGE_DAYS;
  const days = raw === undefined ? 30 : Number(raw);
  if (!Number.isFinite(days) || days <= 0) return null;
  return days * 24 * 60 * 60 * 1000;
}

/**
 * Best-effort timestamp extraction from a search result. AgentMemory's response
 * envelope is not contractually fixed across versions, so several candidate
 * field names / locations are probed. Numeric epoch seconds are normalised to
 * ms. Returns null when no parseable timestamp is present — callers then keep
 * the fact (TTL filtering is fail-open, never dropping facts of unknown age).
 */
function extractTimestampMs(entry: SearchResult): number | null {
  const obs = entry.observation ?? {};
  const candidates: unknown[] = [
    obs.timestamp,
    obs.created_at,
    entry.timestamp,
    entry.created_at,
  ];
  for (const candidate of candidates) {
    if (typeof candidate === "number" && Number.isFinite(candidate)) {
      return candidate < 1e12 ? candidate * 1000 : candidate;
    }
    if (typeof candidate === "string" && candidate.trim()) {
      const parsed = Date.parse(candidate);
      if (Number.isFinite(parsed)) return parsed;
    }
  }
  return null;
}

export function parseSearchResults(
  body: string,
  k: number,
  nowMs: number = Date.now(),
): RecalledFact[] {
  let parsed: { results?: unknown };
  try {
    parsed = JSON.parse(body) as { results?: unknown };
  } catch {
    return [];
  }
  if (!Array.isArray(parsed.results)) return [];

  const minScore = (() => {
    const raw = Number(process.env.OMA_RECALL_MIN_SCORE);
    return Number.isFinite(raw) ? raw : 1;
  })();

  const maxAgeMs = recallMaxAgeMs();
  const cutoffMs = maxAgeMs === null ? null : nowMs - maxAgeMs;

  const facts: RecalledFact[] = [];
  for (const entry of parsed.results as SearchResult[]) {
    const score = typeof entry.score === "number" ? entry.score : 0;
    // Raw `/observe` envelopes score near-zero (~0.006); enriched facts score
    // in the single digits. Drop the noise floor so the snapshot stays useful.
    if (score < minScore) continue;
    // TTL: drop facts older than the cutoff (fail-open on unknown age).
    if (cutoffMs !== null) {
      const tsMs = extractTimestampMs(entry);
      if (tsMs !== null && tsMs < cutoffMs) continue;
    }
    const obs = entry.observation ?? {};
    const narrative =
      typeof obs.narrative === "string" && obs.narrative.trim()
        ? obs.narrative.trim()
        : "";
    const factsText = Array.isArray(obs.facts)
      ? obs.facts.filter((f): f is string => typeof f === "string").join("; ")
      : "";
    const title = typeof obs.title === "string" ? obs.title.trim() : "";
    const text = narrative || factsText || title;
    if (!text) continue;
    const source = typeof obs.type === "string" ? obs.type : undefined;
    facts.push({ text, source, score });
    if (facts.length >= k) break;
  }
  return facts;
}

/**
 * Recall enriched facts for boundary rehydration through the memory provider
 * the CLI injected. Best-effort: [] on any error, never throws, never blocks L1.
 */
export async function recallFacts(
  query: string,
  k = 5,
  projectDir: string = process.cwd(),
): Promise<RecalledFact[]> {
  if (!query.trim()) return [];
  try {
    return (await currentMemoryAdapter()?.recall(query, k, projectDir)) ?? [];
  } catch {
    return [];
  }
}

/** Hand an observation to the injected provider, which owns retries. */
export async function observeWithTimeout(payload: {
  sessionId: string;
  content: string;
  source: string;
  projectDir?: string;
}): Promise<boolean> {
  try {
    return (await currentMemoryAdapter()?.observe(payload)) ?? false;
  } catch {
    return false;
  }
}
