/**
 * schedule/adapters/schtasks.ts
 *
 * SchtasksAdapter -- Windows Task Scheduler backend for oma schedule.
 *
 * upsert : schtasks /Create /TN "<label>" /TR "<absOma> schedule:run <id>"
 *          /SC <sched> ... /F  (translate cron -> schtasks schedule flags)
 * remove : schtasks /Delete /TN "<label>" /F
 * listLabels : schtasks /Query /FO CSV -> filter tasks starting with dev.oma.
 * isAvailable : process.platform === "win32"
 *
 * /TR always uses the absolute oma binary path because schtasks runs jobs
 * without a user shell; a bare "oma" would not be found in the system PATH.
 *
 * Per docs/plans/contracts/schedule-scheduler-port.md §2
 */

import { execFileSync } from "node:child_process";
import { windowsCommand } from "../command-line.js";
import { type CronField, parseCron } from "../cron.js";
import { persistentScheduleCommand } from "../invocation.js";
import type { ScheduledJobSpec, SchedulerPort } from "../port.js";
import { assertAccountHome } from "./account.js";

const WEEKDAYS = ["SUN", "MON", "TUE", "WED", "THU", "FRI", "SAT"];

function pad2(n: number): string {
  return String(n).padStart(2, "0");
}

/** The only value of a field, if it has exactly one. */
function single(field: CronField): number | undefined {
  return field?.length === 1 ? field[0] : undefined;
}

/** N when a field matches every Nth value from its minimum on. */
function everyNth(field: CronField, min: number, max: number) {
  if (!field) return 1;
  const step = (field[1] ?? min) - min;
  return step > 0 &&
    min + field.length * step > max &&
    field.every((value, i) => value === min + i * step)
    ? step
    : undefined;
}

/**
 * Translate a 5-field cron expression to schtasks /Create schedule flags.
 * Task Scheduler takes one start time and one interval, so shapes that need
 * more than that throw.
 */
export function cronToSchtasksFlags(cron: string): { scheduleArgs: string[] } {
  const [minutes, hours, days, months, weekdays] = parseCron(cron);
  const flags = (type: string, ...rest: string[]) => ({
    scheduleArgs: ["/SC", type, ...rest],
  });
  const every = (step: number) => (step > 1 ? ["/MO", String(step)] : []);
  const daily = !days && !months && !weekdays;

  const minuteStep = everyNth(minutes, 0, 59);
  if (minuteStep && !hours && daily)
    return flags("MINUTE", "/MO", String(minuteStep));

  const minute = single(minutes);
  const hour = single(hours);
  const hourStep = everyNth(hours, 0, 23);
  // An hour step that does not divide the day would drift from day to day.
  if (minute !== undefined && hourStep && 24 % hourStep === 0 && daily)
    return flags("HOURLY", ...every(hourStep), "/ST", `00:${pad2(minute)}`);

  if (minute !== undefined && hour !== undefined && !months) {
    const start = ["/ST", `${pad2(hour)}:${pad2(minute)}`];
    const day = single(days);
    const dayStep = everyNth(days, 1, 31);
    if (weekdays && !days) {
      const names = weekdays.map((value) => WEEKDAYS[value]).join(",");
      return flags("WEEKLY", "/D", names, ...start);
    }
    if (!weekdays && day !== undefined)
      return flags("MONTHLY", "/D", String(day), ...start);
    if (!weekdays && dayStep)
      return flags("DAILY", ...every(dayStep), ...start);
  }

  throw new Error(
    `SchtasksAdapter: cron expression "${cron}" cannot be translated to a ` +
      `single schtasks /Create schedule. Supported shapes: ` +
      `"*/N * * * *" (every N minutes), "M */N * * *" (every N hours, N divides 24), ` +
      `"M H * * *" (daily), "M H */N * *" (every N days), ` +
      `"M H * * D" (weekly; D may be a day, range, or comma list), "M H D * *" (monthly).`,
  );
}

/**
 * Normalize a raw schtasks CSV TaskName to the dev.oma.<id> form.
 * schtasks may return "\dev.oma.sch_abc" (backslash-prefixed root path).
 */
function normalizeTaskName(raw: string): string {
  // Strip surrounding quotes (CSV parsing)
  let name = raw.replace(/^"(.*)"$/, "$1");
  // Strip leading backslash (root task folder)
  name = name.replace(/^\\/, "");
  return name;
}

// ---------------------------------------------------------------------------
// SchtasksAdapter
// ---------------------------------------------------------------------------

export class SchtasksAdapter implements SchedulerPort {
  readonly name = "schtasks";

  async isAvailable(): Promise<boolean> {
    return process.platform === "win32";
  }

  async upsert(spec: ScheduledJobSpec): Promise<void> {
    assertAccountHome();
    const resolvedCommand = persistentScheduleCommand(spec.command);
    if (!resolvedCommand) return;

    const taskRun = windowsCommand(resolvedCommand);
    const { scheduleArgs } = cronToSchtasksFlags(spec.cron);

    // Build schtasks /Create args
    // /F = force (overwrite if exists -- idempotent upsert)
    const args = [
      "/Create",
      "/TN",
      spec.label,
      "/TR",
      taskRun,
      ...scheduleArgs,
      "/F",
    ];

    execFileSync("schtasks", args, { encoding: "utf-8" });
  }

  async remove(label: string): Promise<void> {
    assertAccountHome();
    try {
      execFileSync("schtasks", ["/Delete", "/TN", label, "/F"], {
        encoding: "utf-8",
      });
    } catch {
      // Task does not exist -- no-op
    }
  }

  async listLabels(): Promise<string[]> {
    let csv: string;
    try {
      csv = execFileSync("schtasks", ["/Query", "/FO", "CSV"], {
        encoding: "utf-8",
        stdio: ["ignore", "pipe", "ignore"],
      });
    } catch {
      return [];
    }

    const labels: string[] = [];
    const lines = csv.split(/\r?\n/);

    for (const line of lines) {
      if (!line.trim()) continue;
      // CSV format: "TaskName","Next Run Time","Status"
      // TaskName is the first comma-separated field
      const firstField = line.split(",")[0];
      if (!firstField) continue;

      const normalized = normalizeTaskName(firstField);
      if (normalized.startsWith("dev.oma.")) {
        labels.push(normalized);
      }
    }

    return labels;
  }
}
