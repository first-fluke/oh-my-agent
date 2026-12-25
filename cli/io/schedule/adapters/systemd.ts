/**
 * schedule/adapters/systemd.ts
 *
 * SystemdAdapter — Linux systemd --user backend for oma schedule.
 *
 * upsert : write ~/.config/systemd/user/<label>.service + <label>.timer
 *          then systemctl --user daemon-reload + enable --now <label>.timer
 * remove : systemctl --user disable --now <label>.timer + delete unit files
 *          + daemon-reload
 * listLabels : glob ~/.config/systemd/user/dev.oma.*.timer → strip .timer
 * isAvailable : process.platform === "linux" AND systemctl --user works
 *
 * ExecStart always uses an absolute oma binary path so systemd (which runs
 * with a minimal PATH for user units) can locate the binary.
 *
 * Per docs/plans/contracts/schedule-scheduler-port.md §2
 */

import { execFileSync } from "node:child_process";
import * as fs from "node:fs";
import { homedir } from "node:os";
import * as path from "node:path";
import { stablePathEntries } from "../../../utils/stable-node.js";
import { parseCommand, systemdCommand } from "../command-line.js";
import { type CronField, parseCron } from "../cron.js";
import { persistentScheduleCommand } from "../invocation.js";
import { getRunsDir } from "../manifest.js";
import type { ScheduledJobSpec, SchedulerPort } from "../port.js";
import { assertAccountHome } from "./account.js";

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

function getSystemdUserDir(): string {
  return path.join(homedir(), ".config", "systemd", "user");
}

function unitPath(label: string, ext: "service" | "timer"): string {
  return path.join(getSystemdUserDir(), `${label}.${ext}`);
}

/**
 * Sanitize a label for use as a systemd unit name.
 * Replaces characters not allowed in unit filenames with underscores.
 * dev.oma.<id> uses only safe chars; kept stable across calls.
 */
function sanitizeUnitName(label: string): string {
  // Systemd unit names allow [a-zA-Z0-9:@_.-]. Replace anything else.
  return label.replace(/[^a-zA-Z0-9:@_.\\-]/g, "_");
}

/**
 * Build an augmented PATH string for the systemd unit Environment= directive.
 * Covers common install locations that won't be in systemd's default PATH.
 */
function buildJobPath(binDir: string): string {
  const dirs = [
    ...stablePathEntries(binDir),
    "/usr/local/bin",
    path.join(homedir(), ".bun", "bin"),
    path.join(homedir(), ".local", "bin"),
    "/usr/bin",
    "/bin",
    "/usr/sbin",
    "/sbin",
  ];
  return [...new Set(dirs)].join(":");
}

const WEEKDAYS = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];

/**
 * Convert a 5-field cron expression to a systemd OnCalendar value:
 * `[DayOfWeek] Year-Month-Day Hour:Minute:Second`. Every field is written as
 * the list of its values, because OnCalendar has no cron-style step.
 */
export function cronToOnCalendar(cron: string): string {
  const [minute, hour, day, month, weekday] = parseCron(cron);
  const list = (field: CronField) =>
    field?.map((value) => String(value).padStart(2, "0")).join(",") ?? "*";
  const days = weekday
    ? `${weekday.map((value) => WEEKDAYS[value]).join(",")} `
    : "";
  return `${days}*-${list(month)}-${list(day)} ${list(hour)}:${list(minute)}:00`;
}

function buildServiceContent(spec: ScheduledJobSpec, jobPath: string): string {
  // Build ExecStart: resolve "oma" in command[0] to absolute path
  const resolvedCommand = spec.command;
  const execStart = systemdCommand(resolvedCommand);

  return `[Unit]
Description=oma schedule job ${spec.id}
After=network.target

[Service]
Type=oneshot
ExecStart=${execStart}
WorkingDirectory=${spec.workspace.replace(/%/g, "%%")}
Environment=PATH=${jobPath.replace(/%/g, "%%")}
StandardOutput=append:${path.join(getRunsDir(spec.id), "stdout.log").replace(/%/g, "%%")}
StandardError=append:${path.join(getRunsDir(spec.id), "stderr.log").replace(/%/g, "%%")}

[Install]
WantedBy=default.target
`;
}

function buildTimerContent(spec: ScheduledJobSpec, unitName: string): string {
  const onCalendar = cronToOnCalendar(spec.cron);

  return `[Unit]
Description=oma schedule timer for job ${spec.id}

[Timer]
OnCalendar=${onCalendar}
Persistent=true
Unit=${unitName}.service

[Install]
WantedBy=timers.target
`;
}

// ---------------------------------------------------------------------------
// SystemdAdapter
// ---------------------------------------------------------------------------

export class SystemdAdapter implements SchedulerPort {
  readonly name = "systemd";

  async isAvailable(): Promise<boolean> {
    if (process.platform !== "linux") return false;
    // Probe systemctl --user to verify user bus is accessible
    try {
      execFileSync("systemctl", ["--user", "status"], {
        encoding: "utf-8",
        stdio: ["ignore", "ignore", "ignore"],
      });
      return true;
    } catch (err) {
      // systemctl --user exits non-zero when no user session bus exists
      // but still returns usable output. Check if it's a "no D-Bus" failure.
      if (err instanceof Error && err.message.includes("DBUS")) {
        return false;
      }
      // exit code 3 = "no units running" which is fine — bus exists
      return true;
    }
  }

  async upsert(spec: ScheduledJobSpec): Promise<void> {
    assertAccountHome();
    const command = persistentScheduleCommand(spec.command);
    if (!command) return;
    spec = { ...spec, command };
    const unitDir = getSystemdUserDir();
    if (!fs.existsSync(unitDir)) {
      fs.mkdirSync(unitDir, { recursive: true });
    }

    // Ensure run log dir exists
    const runDir = getRunsDir(spec.id);
    if (!fs.existsSync(runDir)) {
      fs.mkdirSync(runDir, { recursive: true });
    }

    const absOma = spec.command[0] as string;
    const jobPath = buildJobPath(path.dirname(absOma));
    const unitName = sanitizeUnitName(spec.label);

    const serviceContent = buildServiceContent(spec, jobPath);
    const timerContent = buildTimerContent(spec, unitName);

    fs.writeFileSync(unitPath(unitName, "service"), serviceContent, {
      mode: 0o644,
    });
    fs.writeFileSync(unitPath(unitName, "timer"), timerContent, {
      mode: 0o644,
    });

    execFileSync("systemctl", ["--user", "daemon-reload"], {
      encoding: "utf-8",
    });
    execFileSync(
      "systemctl",
      ["--user", "enable", "--now", `${unitName}.timer`],
      {
        encoding: "utf-8",
      },
    );
  }

  async remove(label: string): Promise<void> {
    assertAccountHome();
    const unitName = sanitizeUnitName(label);

    try {
      execFileSync(
        "systemctl",
        ["--user", "disable", "--now", `${unitName}.timer`],
        {
          encoding: "utf-8",
          stdio: ["ignore", "ignore", "ignore"],
        },
      );
    } catch {
      // Not loaded or does not exist — no-op
    }

    const svcPath = unitPath(unitName, "service");
    const tmrPath = unitPath(unitName, "timer");

    if (fs.existsSync(svcPath)) fs.unlinkSync(svcPath);
    if (fs.existsSync(tmrPath)) fs.unlinkSync(tmrPath);

    try {
      execFileSync("systemctl", ["--user", "daemon-reload"], {
        encoding: "utf-8",
      });
    } catch {
      // Best-effort
    }
  }

  async readCommand(label: string): Promise<string[] | null> {
    const servicePath = unitPath(label, "service");
    if (!fs.existsSync(servicePath)) return null;
    try {
      const line = fs
        .readFileSync(servicePath, "utf-8")
        .split("\n")
        .find((l) => l.startsWith("ExecStart="));
      if (!line) return null;
      const argv = (
        parseCommand(line.slice("ExecStart=".length).trim()) ?? []
      ).map((arg) => arg.replace(/\$\$/g, "$").replace(/%%/g, "%"));
      return argv.length > 0 && argv[0] ? argv : null;
    } catch {
      return null;
    }
  }

  async listLabels(): Promise<string[]> {
    const unitDir = getSystemdUserDir();
    if (!fs.existsSync(unitDir)) return [];

    const files = fs
      .readdirSync(unitDir)
      .filter((f) => f.startsWith("dev.oma.") && f.endsWith(".timer"));

    return files.map((f) => f.replace(/\.timer$/, ""));
  }
}
