/**
 * schedule/cron-nl.ts
 *
 * Natural-language interval to 5-field cron expression parser.
 *
 * Supported phrase forms:
 *   - Leading token: "^\d+[smhd]$"  (e.g. "5m", "2h", "1d", "30s")
 *   - "every <N><unit>" compact form  (e.g. "every 20m")
 *   - "every <N> <unit-word>" verbose form  (e.g. "every 5 minutes", "every 2 hours")
 *
 * Unit mapping:
 *   s  = seconds (ceiled to 1-minute minimum)
 *   m  = minutes
 *   h  = hours
 *   d  = days
 *
 * Interval to cron table (step = asterisk-slash-N):
 *   Nm  (N<=59)          ->  every N minutes
 *   Nm  (N>=60)          ->  every H hours (H = N/60)
 *   Nh  (N<=23)          ->  every N hours
 *   Nd                   ->  every N days
 *
 * Out-of-range / non-divisible values are rounded to the nearest
 * cron-expressible interval; the `rounded` field explains the change.
 *
 * Pure / deterministic -- no Date.now / Math.random.
 */

export interface ParseResult {
  /** 5-field cron expression */
  cron: string;
  /** Human-readable note when the requested interval was rounded */
  rounded?: string;
}

// ---------------------------------------------------------------------------
// Internal helpers
// ---------------------------------------------------------------------------

type Unit = "s" | "m" | "h" | "d";

interface Parsed {
  value: number;
  unit: Unit;
}

/** Normalise verbose unit words to single-char unit codes. */
function normaliseUnit(raw: string): Unit | null {
  const s = raw.toLowerCase().replace(/s$/, ""); // strip trailing 's'
  if (s === "second" || raw === "s") return "s";
  if (s === "minute" || raw === "m") return "m";
  if (s === "hour" || raw === "h") return "h";
  if (s === "day" || raw === "d") return "d";
  return null;
}

/**
 * Try to extract an interval from the input string.
 * Returns null when no recognisable pattern is found.
 */
function extractInterval(input: string): Parsed | null {
  const trimmed = input.trim();

  // Leading compact token: e.g. "5m", "2h", "1d", "30s"
  const leadMatch = /^(\d+)([smhd])(?:\s|$)/.exec(trimmed);
  if (leadMatch) {
    return { value: Number(leadMatch[1]), unit: leadMatch[2] as Unit };
  }

  // "every <N><unit>" -- compact, e.g. "every 20m"
  const compactMatch = /every\s+(\d+)([smhd])(?:\s|$)/i.exec(trimmed);
  if (compactMatch) {
    return { value: Number(compactMatch[1]), unit: compactMatch[2] as Unit };
  }

  // "every <N> <unit-word>" -- e.g. "every 5 minutes", "every 2 hours"
  const wordMatch = /every\s+(\d+)\s+([a-z]+)/i.exec(trimmed);
  if (wordMatch) {
    const unit = normaliseUnit(wordMatch[2] ?? "");
    if (unit) {
      return { value: Number(wordMatch[1]), unit };
    }
  }

  return null;
}

/** Steps cron repeats evenly: divisors of an hour and of a day. */
const CLEAN_MINUTES = [1, 2, 3, 4, 5, 6, 10, 12, 15, 20, 30, 60];
const CLEAN_HOURS = [1, 2, 3, 4, 6, 8, 12, 24];
const UNIT_MINUTES = { s: 1 / 60, m: 1, h: 60, d: 1440 };

/** The closest clean step; the smaller one on a tie. */
function nearest(value: number, steps: number[]): number {
  return steps.reduce((best, step) =>
    Math.abs(value - step) < Math.abs(value - best) ? step : best,
  );
}

/**
 * Parse a natural-language interval phrase into a 5-field cron expression.
 *
 * @throws {Error} when no interval can be derived from the input.
 */
export function parseIntervalToCron(input: string): ParseResult {
  const parsed = extractInterval(input);

  if (!parsed) {
    throw new Error(
      `Cannot derive an interval from "${input}". ` +
        'Supported forms: "5m", "2h", "every 20m", "every 5 minutes", "every 2 hours", "1d".',
    );
  }

  const { value, unit } = parsed;

  if (value <= 0) {
    throw new Error(`Interval value must be a positive integer, got ${value}.`);
  }

  let step = unit === "s" ? 1 : value;
  let to: Exclude<Unit, "s"> = unit === "s" ? "m" : unit;
  if (to === "m") {
    if (step < 60) step = nearest(step, CLEAN_MINUTES);
    if (step >= 60) {
      step = Math.round(step / 60);
      to = "h";
    }
  }
  if (to === "h") {
    if (step < 24) step = nearest(step, CLEAN_HOURS);
    if (step >= 24) {
      step = Math.round(step / 24);
      to = "d";
    }
  }

  const cron = {
    m: `*/${step} * * * *`,
    h: `0 */${step} * * *`,
    d: `0 0 */${step} * *`,
  }[to];
  if (value * UNIT_MINUTES[unit] === step * UNIT_MINUTES[to]) return { cron };
  return {
    cron,
    rounded:
      `Requested every ${value}${unit} -- cron cannot repeat that evenly; ` +
      `rounded to every ${step}${to} (${cron}).`,
  };
}
