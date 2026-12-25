/**
 * schedule/adapters/launchd.ts
 *
 * LaunchdAdapter — macOS launchd backend for oma schedule.
 *
 * upsert : write ~/Library/LaunchAgents/dev.oma.<id>.plist + launchctl bootstrap
 * remove : launchctl bootout + delete plist
 * listLabels : glob ~/Library/LaunchAgents/dev.oma.*.plist
 * isAvailable : process.platform === "darwin"
 *
 * plist ProgramArguments is always ["oma","schedule","run","<id>"]
 * cron → StartCalendarInterval conversion included.
 *
 * Per docs/plans/contracts/schedule-scheduler-port.md §2
 */

import { execFileSync } from "node:child_process";
import * as fs from "node:fs";
import { homedir } from "node:os";
import * as path from "node:path";
import { stablePathEntries } from "../../../utils/stable-node.js";
import { parseCron } from "../cron.js";
import { persistentScheduleCommand } from "../invocation.js";
import { getRunsDir } from "../manifest.js";
import type { ScheduledJobSpec, SchedulerPort } from "../port.js";
import { assertAccountHome } from "./account.js";

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

function getLaunchAgentsDir(): string {
  return path.join(homedir(), "Library", "LaunchAgents");
}

function plistPath(label: string): string {
  return path.join(getLaunchAgentsDir(), `${label}.plist`);
}

const INTERVAL_KEYS = ["Minute", "Hour", "Day", "Month", "Weekday"] as const;
const INTERVAL_CAP = 1000;

/**
 * Convert a 5-field cron expression to StartCalendarInterval dicts: one per
 * combination of values. A field that matches every value omits its key.
 */
function cronToStartCalendarInterval(
  cron: string,
): Array<Record<string, number>> {
  let combos: Array<Record<string, number>> = [{}];
  for (const [i, values] of parseCron(cron).entries()) {
    if (!values) continue;
    const key = INTERVAL_KEYS[i] as string;
    if (combos.length * values.length > INTERVAL_CAP)
      throw new Error(
        `LaunchdAdapter: cron expression "${cron}" expands to more than ` +
          `${INTERVAL_CAP} StartCalendarInterval dicts. Simplify the expression.`,
      );
    combos = combos.flatMap((combo) =>
      values.map((value) => ({ ...combo, [key]: value })),
    );
  }
  return combos;
}

/**
 * PATH injected into the launchd job's EnvironmentVariables so the oma process
 * AND every vendor CLI it spawns (claude/codex/antigravity/...) are discoverable under
 * launchd's otherwise-minimal environment.
 */
function buildJobPath(binDir: string): string {
  const dirs = [
    ...stablePathEntries(binDir),
    "/usr/local/bin",
    "/opt/homebrew/bin",
    path.join(homedir(), ".bun", "bin"),
    path.join(homedir(), ".local", "bin"),
    "/usr/bin",
    "/bin",
    "/usr/sbin",
    "/sbin",
  ];
  // De-dup while preserving order.
  return [...new Set(dirs)].join(":");
}

function buildPlistXml(spec: ScheduledJobSpec): string {
  const intervals = cronToStartCalendarInterval(spec.cron);

  const firstInterval = intervals[0];
  const intervalXml =
    intervals.length === 1 && firstInterval
      ? dictXml(firstInterval)
      : `<array>\n${intervals.map((d) => `      ${dictXml(d)}`).join("\n")}\n    </array>`;

  const resolvedCommand = spec.command;

  const programArguments = resolvedCommand
    .map((arg) => `      <string>${escapeXml(arg)}</string>`)
    .join("\n");

  const jobPath = buildJobPath(path.dirname(resolvedCommand[0] ?? ""));

  return `<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN"
  "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key>
  <string>${escapeXml(spec.label)}</string>
  <key>ProgramArguments</key>
  <array>
${programArguments}
  </array>
  <key>EnvironmentVariables</key>
  <dict>
    <key>PATH</key>
    <string>${escapeXml(jobPath)}</string>
  </dict>
  <key>StartCalendarInterval</key>
    ${intervalXml}
  <key>WorkingDirectory</key>
  <string>${escapeXml(spec.workspace)}</string>
  <key>StandardOutPath</key>
  <string>${escapeXml(path.join(getRunsDir(spec.id), "stdout.log"))}</string>
  <key>StandardErrorPath</key>
  <string>${escapeXml(path.join(getRunsDir(spec.id), "stderr.log"))}</string>
  <key>RunAtLoad</key>
  <false/>
</dict>
</plist>
`;
}

function dictXml(obj: Record<string, number>): string {
  const entries = Object.entries(obj)
    .map(([k, v]) => `<key>${k}</key><integer>${v}</integer>`)
    .join("");
  return `<dict>${entries}</dict>`;
}

function unescapeXml(value: string): string {
  return value
    .replace(/&lt;/g, "<")
    .replace(/&gt;/g, ">")
    .replace(/&quot;/g, '"')
    .replace(/&apos;/g, "'")
    .replace(/&amp;/g, "&");
}

function escapeXml(s: string): string {
  return s
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;")
    .replace(/'/g, "&apos;");
}

function getCurrentUid(): string {
  try {
    return execFileSync("id", ["-u"], { encoding: "utf-8" }).trim();
  } catch {
    return String(process.getuid?.() ?? 501);
  }
}

// ---------------------------------------------------------------------------
// LaunchdAdapter
// ---------------------------------------------------------------------------

export class LaunchdAdapter implements SchedulerPort {
  readonly name = "launchd";

  async isAvailable(): Promise<boolean> {
    return process.platform === "darwin";
  }

  async upsert(spec: ScheduledJobSpec): Promise<void> {
    assertAccountHome();
    const command = persistentScheduleCommand(spec.command);
    if (!command) return;
    spec = { ...spec, command };
    const laDir = getLaunchAgentsDir();
    if (!fs.existsSync(laDir)) {
      fs.mkdirSync(laDir, { recursive: true });
    }

    // Ensure run log dir exists
    const runDir = getRunsDir(spec.id);
    if (!fs.existsSync(runDir)) {
      fs.mkdirSync(runDir, { recursive: true });
    }

    const plistXml = buildPlistXml(spec);
    const pPath = plistPath(spec.label);
    fs.writeFileSync(pPath, plistXml, { mode: 0o644 });

    const uid = getCurrentUid();
    const target = `gui/${uid}`;

    // If already loaded, bootout first (idempotent upsert)
    try {
      execFileSync("launchctl", ["bootout", target, pPath], {
        encoding: "utf-8",
        stdio: ["ignore", "pipe", "ignore"],
      });
    } catch {
      // Not currently loaded — this is fine
    }

    execFileSync("launchctl", ["bootstrap", target, pPath], {
      encoding: "utf-8",
    });
  }

  async remove(label: string): Promise<void> {
    assertAccountHome();
    const pPath = plistPath(label);
    const uid = getCurrentUid();
    const target = `gui/${uid}`;

    try {
      execFileSync("launchctl", ["bootout", `${target}/${label}`], {
        encoding: "utf-8",
        stdio: ["ignore", "pipe", "ignore"],
      });
    } catch {
      // Not loaded — no-op
    }

    if (fs.existsSync(pPath)) {
      fs.unlinkSync(pPath);
    }
  }

  async readCommand(label: string): Promise<string[] | null> {
    const pPath = plistPath(label);
    if (!fs.existsSync(pPath)) return null;
    try {
      const xml = fs.readFileSync(pPath, "utf-8");
      const block =
        /<key>ProgramArguments<\/key>\s*<array>([\s\S]*?)<\/array>/.exec(
          xml,
        )?.[1];
      if (!block) return null;
      const args = [...block.matchAll(/<string>([\s\S]*?)<\/string>/g)].map(
        (m) => unescapeXml(m[1] ?? ""),
      );
      return args.length > 0 ? args : null;
    } catch {
      return null;
    }
  }

  async listLabels(): Promise<string[]> {
    const laDir = getLaunchAgentsDir();
    if (!fs.existsSync(laDir)) return [];

    const files = fs
      .readdirSync(laDir)
      .filter((f) => f.startsWith("dev.oma.") && f.endsWith(".plist"));

    return files.map((f) => f.replace(/\.plist$/, ""));
  }
}
