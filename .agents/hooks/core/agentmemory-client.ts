import { type HandoffScope, isEventRecord } from "./event-contract.ts";
import { redactSecrets } from "./inject-log.ts";
import { currentMemoryAdapter } from "./memory-adapter.ts";

export interface RecalledFact {
  text: string;
  source?: string;
  score?: number;
}

// Process-local counts only. Queries, owners and recalled text never become labels.
const counts = {
  skipped: 0,
  timeout: 0,
  auth: 0,
  scope: 0,
  age: 0,
  score: 0,
  injected: 0,
};
export function recordRecallTelemetry(
  reason: keyof typeof counts,
  count = 1,
): void {
  counts[reason] += count;
}
export function recallTelemetry() {
  return { ...counts };
}

export const RECALL_TIMEOUT_MS = 200;
const expired = new WeakSet<AbortSignal>();

// Adapter startup and the transport can both finish after the same deadline.
export function recordRecallTimeout(signal: AbortSignal): void {
  if (expired.has(signal)) return;
  expired.add(signal);
  recordRecallTelemetry("timeout");
}

/** The same cancellation signal covers adapter startup and the search request. */
export async function withRecallDeadline<T>(
  run: (signal: AbortSignal) => Promise<T>,
  fallback: T,
  timeoutMs = RECALL_TIMEOUT_MS,
): Promise<T> {
  const controller = new AbortController();
  const deadline = Promise.withResolvers<T>();
  const timer = setTimeout(
    () => {
      recordRecallTimeout(controller.signal);
      deadline.resolve(fallback);
      controller.abort();
    },
    Math.min(timeoutMs, RECALL_TIMEOUT_MS),
  );
  try {
    return await Promise.race([deadline.promise, run(controller.signal)]);
  } finally {
    clearTimeout(timer);
  }
}

/** A non-positive override disables TTL. Unknown timestamps retain their legacy behavior. */
export function recallMaxAgeMs(
  env: NodeJS.ProcessEnv = process.env,
): number | null {
  const days = Number(env.OMA_RECALL_MAX_AGE_DAYS ?? 30);
  return days <= 0 ? null : (Number.isFinite(days) ? days : 30) * 86400000;
}

function timestamp(
  entry: Record<string, unknown>,
  observation: Record<string, unknown>,
): number | null {
  for (const record of [observation, entry]) {
    for (const value of [
      record.timestamp,
      record.created_at,
      record.createdAt,
    ]) {
      if (typeof value === "number" && Number.isFinite(value))
        return value < 1e12 ? value * 1000 : value;
      if (typeof value === "string" && Number.isFinite(Date.parse(value)))
        return Date.parse(value);
    }
  }
  return null;
}

/** Extract a short list of prompt terms, relative file names and symbols. */
export function safeRecallQuery(raw: string): string {
  const clean = redactSecrets(raw.slice(0, 1024), [
    /-----BEGIN [^-]*PRIVATE KEY-----[\s\S]*/g,
    /\b[\w-]*(?:token|password|passwd|api[_-]?key|secret|access[_-]?key)["']?\s*[:=]\s*(?:"[^"]*"|'[^']*'|\S+)/gi,
    /["'](?:[A-Za-z]:|~)?[/\\][^"']*["']/g,
    /\b(?:Bearer\s+|github_pat_|sk-|gh[pousr]_)\S+/gi,
    /\S*:\/\/\S+|\S+@\S+/g,
  ]).replace(/\[REDACTED\]/g, "");
  const terms = new Set<string>();
  for (const word of clean.split(/\s+/)) {
    if (/^(?:[A-Za-z]:|~)?[/\\]|(?:^|[/\\])\.env\b/i.test(word)) continue;
    const base = word.split(/[/\\]/).at(-1) ?? "";
    for (const match of base.match(/[\p{L}\p{N}_][\p{L}\p{N}_.-]*/gu) ?? []) {
      if (match.length > 48 || /^[a-f0-9]{24,}$/i.test(match)) continue;
      terms.add(match);
      if (terms.size >= 12) break;
    }
    if (terms.size >= 12) break;
  }
  return [...terms].join(" ").slice(0, 256);
}

function words(text: string): Set<string> {
  return new Set(text.toLowerCase().match(/[\p{L}\p{N}_-]+/gu));
}

// BM25-only hybrid search uses reciprocal rank, while the fallback returns
// raw keyword scores. Require memory-layer evidence below the legacy floor.
const MAX_CANDIDATES = 100;
function normalizedRank(score: number): boolean {
  const rank = 61 / score - 60;
  return (
    rank >= 1 &&
    rank <= MAX_CANDIDATES &&
    Math.abs(rank - Math.round(rank)) < 1e-6
  );
}

/** One parser and ranking policy for both the CLI and boundary readers. */
export function parseSearchResults(
  body: unknown,
  k: number,
  nowMs = Date.now(),
  query = "",
  env: NodeJS.ProcessEnv = process.env,
): Array<RecalledFact & { score: number }> {
  if (typeof body === "string") {
    try {
      body = JSON.parse(body);
    } catch {
      return [];
    }
  }
  if (!isEventRecord(body) || !Array.isArray(body.results) || k <= 0) return [];
  const maxAgeMs = recallMaxAgeMs(env);
  const floor = Number(env.OMA_RECALL_MIN_SCORE);
  const terms = words(query);
  const ranked = [];
  for (const entry of body.results.slice(0, MAX_CANDIDATES)) {
    if (!isEventRecord(entry) || !isEventRecord(entry.observation)) continue;
    const obs = entry.observation;
    const score = entry.score;
    const at = timestamp(entry, obs);
    if (maxAgeMs !== null && at !== null && at < nowMs - maxAgeMs) {
      recordRecallTelemetry("age");
      continue;
    }
    const facts = Array.isArray(obs.facts)
      ? obs.facts
          .filter((item): item is string => typeof item === "string")
          .join("; ")
      : "";
    const text = [obs.narrative, facts, obs.title]
      .find((item): item is string => typeof item === "string" && !!item.trim())
      ?.trim();
    if (!text) continue;
    const tokens = words(text.slice(0, 4096));
    const overlap = [...terms].filter((term) => tokens.has(term)).length;
    const id = typeof obs.id === "string" ? obs.id : "";
    const memory =
      entry.layer === "memory" ||
      id.startsWith("mem_") ||
      obs.sessionId === "memory" ||
      entry.sessionId === "memory";
    if (
      typeof score !== "number" ||
      !Number.isFinite(score) ||
      entry.layer === "observation" ||
      id.startsWith("obs_") ||
      (Number.isFinite(floor)
        ? score < floor
        : score < 1 &&
          !(memory && score > 0 && (normalizedRank(score) || overlap > 0)))
    ) {
      recordRecallTelemetry("score");
      continue;
    }
    const source = typeof obs.type === "string" ? obs.type : undefined;
    ranked.push({ fact: { text, source, score }, at: at ?? 0, overlap, id });
  }
  ranked.sort(
    (a, b) =>
      b.overlap - a.overlap || b.at - a.at || b.fact.score - a.fact.score,
  );
  const seen = new Set<string>();
  const ids = new Set<string>();
  const results = [];
  for (const { fact, id } of ranked) {
    const key = fact.text.toLowerCase().replace(/\s+/g, " ");
    if (seen.has(key) || (id && ids.has(id))) continue;
    seen.add(key);
    ids.add(id);
    results.push(fact);
    if (results.length >= k) break;
  }
  return results;
}

/** Bound optional context injection even while selecting the adapter. */
export async function recallFacts(
  query: string,
  k = 5,
  projectDir: string = process.cwd(),
  handoff?: HandoffScope,
): Promise<RecalledFact[]> {
  const adapter = currentMemoryAdapter();
  if (!query.trim() || !adapter) {
    recordRecallTelemetry("skipped");
    return [];
  }
  try {
    return await withRecallDeadline(
      (signal) => adapter.recall(query, k, projectDir, handoff, signal),
      [],
    );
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
