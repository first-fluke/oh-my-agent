/**
 * Doctor view of the idle-daemon cleanup schedule.
 *
 * Idle shared daemons are reclaimed by an OS timer (launchd / systemd /
 * schtasks), with a detached watcher as the fallback where the scheduler is
 * unavailable. When neither is in place, daemons past the idle grace stay
 * resident until the next session that uses Serena — invisible without this check.
 *
 * Read-only: it probes the scheduler's status and the watcher PID file, and
 * installs nothing. Advisory only, so it is not counted in `totalIssues`.
 */

import { existsSync } from "node:fs";
import { homedir } from "node:os";
import { isDaemonGcWatcherRunning } from "../../io/serena-daemon.js";
import {
  daemonGcServicePath,
  isSerenaDaemonGcServiceActive,
} from "../../platform/serena-daemon-gc-service.js";

export type SerenaDaemonCleanupScheduler =
  "launchd" | "systemd" | "schtasks" | "unsupported";

export interface SerenaDaemonCleanupCheck {
  /** Scheduler that would run the sweep. */
  scheduler: SerenaDaemonCleanupScheduler;
  /** Where the timer definition lives, when this platform has one. */
  servicePath?: string;
  /** The timer definition file exists. */
  installed: boolean;
  /** The scheduler reports the timer as active. */
  active: boolean;
  /** The detached fallback watcher is running. */
  watcherRunning: boolean;
  /** Advisory only: never counted in `totalIssues`. */
  advisories: string[];
}

export interface SerenaDaemonCleanupOptions {
  homeDir?: string;
  platform?: NodeJS.Platform;
  serviceActive?: (platform: NodeJS.Platform) => boolean;
  watcherRunning?: () => boolean;
}

function schedulerFor(platform: NodeJS.Platform): SerenaDaemonCleanupScheduler {
  if (platform === "darwin") return "launchd";
  if (platform === "linux") return "systemd";
  if (platform === "win32") return "schtasks";
  return "unsupported";
}

/** Why the timer is not doing the work, or null when it is. */
function timerState(check: {
  scheduler: SerenaDaemonCleanupScheduler;
  servicePath?: string;
  installed: boolean;
  active: boolean;
}): string | null {
  if (check.active) return null;
  if (check.scheduler === "unsupported")
    return "This platform has no supported scheduler for the cleanup timer.";
  const target = check.servicePath ?? "the scheduler's task";
  return check.installed
    ? `The ${check.scheduler} timer definition at ${target} exists but the scheduler does not report it active.`
    : `No ${check.scheduler} timer definition at ${target}.`;
}

export function collectSerenaDaemonCleanupCheck(
  options: SerenaDaemonCleanupOptions = {},
): SerenaDaemonCleanupCheck {
  const platform = options.platform ?? process.platform;
  const homeDir = options.homeDir ?? homedir();
  const scheduler = schedulerFor(platform);
  const servicePath = daemonGcServicePath(homeDir, platform);

  let installed = false;
  let active = false;
  let watcherRunning = false;
  try {
    installed = servicePath !== undefined && existsSync(servicePath);
    active = (options.serviceActive ?? isSerenaDaemonGcServiceActive)(platform);
    watcherRunning = (options.watcherRunning ?? isDaemonGcWatcherRunning)();
  } catch {
    // A scheduler probe that cannot run is reported as inactive below.
  }

  const advisories: string[] = [];
  const timer = timerState({ scheduler, servicePath, installed, active });
  if (timer !== null) {
    advisories.push(
      watcherRunning
        ? `${timer} The detached cleanup watcher is covering for it.`
        : `${timer} No cleanup watcher is running either, so idle Serena daemons stay resident past the grace period until the next session that uses Serena. Call a Serena tool once to install the timer, or run 'oma serena daemon gc'.`,
    );
  }

  return {
    scheduler,
    ...(servicePath === undefined ? {} : { servicePath }),
    installed,
    active,
    watcherRunning,
    advisories,
  };
}
