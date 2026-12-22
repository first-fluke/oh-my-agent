/** Values a cron field matches, in order; null when it matches every value. */
export type CronField = number[] | null;

const FIELDS = [
  { name: "minute", min: 0, max: 59 },
  { name: "hour", min: 0, max: 23 },
  { name: "day-of-month", min: 1, max: 31 },
  { name: "month", min: 1, max: 12 },
  { name: "day-of-week", min: 0, max: 7 },
] as const;

function parseField(
  field: string,
  { name, min, max }: (typeof FIELDS)[number],
): CronField {
  const weekday = name === "day-of-week";
  const values = new Set<number>();
  for (const part of field.split(",")) {
    const match = /^(?:(\d+)|(?:\*|(\d+)-(\d+))(?:\/(\d+))?)$/.exec(part);
    const low = Number(match?.[1] ?? match?.[2] ?? min);
    const high = Number(match?.[1] ?? match?.[3] ?? max);
    const step = Number(match?.[4] ?? 1);
    if (!match || low < min || high > max || low > high || step < 1)
      throw new Error(
        `cron field ${name}: "${part}" out of bounds [${min},${max}] or not a number, range or step`,
      );
    // Sunday is both 0 and 7.
    for (let value = low; value <= high; value += step)
      values.add(weekday ? value % 7 : value);
  }
  return values.size === (weekday ? 7 : max - min + 1)
    ? null
    : [...values].sort((a, b) => a - b);
}

/** Validate a 5-field cron expression and expand each field to its values. */
export function parseCron(
  expr: string,
): [
  minute: CronField,
  hour: CronField,
  dayOfMonth: CronField,
  month: CronField,
  dayOfWeek: CronField,
] {
  const fields = expr.trim().split(/\s+/);
  if (fields.length !== 5)
    throw new Error(
      `cron expression must have exactly 5 fields, got ${fields.length}: "${expr}"`,
    );
  return FIELDS.map((range, i) =>
    parseField(fields[i] as string, range),
  ) as ReturnType<typeof parseCron>;
}
