import type {
  MemoryServiceOptions,
  MemoryServicePresence,
  MemoryServiceResult,
  MemoryServiceUninstallOptions,
} from "../types/memory.js";
import {
  installOsService,
  osServicePresence,
  uninstallOsService,
} from "./os-service.js";
import {
  renderSerenaReaperLaunchdPlist,
  renderSerenaReaperSystemdService,
  renderSerenaReaperSystemdTimer,
  renderSerenaReaperWindowsTaskXml,
  SERENA_REAPER_SERVICE,
} from "./serena-reaper/service-files.js";

/** The reaper is a task the OS runs every five minutes, not a daemon. */

export function getSerenaReaperServicePresence(
  args: { homeDir?: string; platform?: NodeJS.Platform } = {},
): MemoryServicePresence {
  return osServicePresence(SERENA_REAPER_SERVICE, args);
}

export function installSerenaReaperService(
  args: MemoryServiceOptions = {},
): MemoryServiceResult {
  return installOsService(
    SERENA_REAPER_SERVICE,
    (homeDir, platform) => {
      if (platform === "darwin")
        return [renderSerenaReaperLaunchdPlist({ homeDir })];
      if (platform === "linux")
        return [
          renderSerenaReaperSystemdTimer(),
          renderSerenaReaperSystemdService({ homeDir }),
        ];
      return [renderSerenaReaperWindowsTaskXml()];
    },
    args,
  );
}

export function uninstallSerenaReaperService(
  args: MemoryServiceUninstallOptions = {},
): MemoryServiceResult {
  return uninstallOsService(SERENA_REAPER_SERVICE, args);
}
