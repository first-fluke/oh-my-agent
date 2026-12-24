import { existsSync, rmSync } from "node:fs";
import { homedir } from "node:os";
import { removeSerenaTrustedProjectPatterns } from "../io/serena.js";
import { removeSerenaAdapter } from "../io/serena-adapter.js";
import { serenaRegistryDirectories } from "../io/serena-daemon/registry.js";
import {
  hasLiveRegisteredDaemons,
  reclaimIdleDaemons,
} from "../io/serena-daemon.js";
import {
  daemonGcServicePath,
  removeSerenaDaemonGcService,
} from "./serena-daemon-gc-service.js";
import {
  getSerenaReaperServicePresence,
  uninstallSerenaReaperService,
} from "./serena-reaper-service.js";

/**
 * Take away what OMA set up on this computer for Serena, and say what that was.
 *
 * A session from before the switch can still use one of OMA's servers. Then
 * nothing happens yet: the timer that ends unused servers calls this again, and
 * goes with the last one. Serena itself, its contexts and all `.serena/`
 * folders stay.
 */
export function retireSerena(): string[] {
  const state = serenaRegistryDirectories().canonical;
  const timer = daemonGcServicePath(homedir(), process.platform);
  if ([state, timer].some((path) => path && existsSync(path))) {
    reclaimIdleDaemons();
    if (hasLiveRegisteredDaemons()) return [];
  }
  const done: string[] = [];
  // Without the adapter it is a Serena that OMA no longer looks after.
  if (removeSerenaAdapter()) {
    done.push("serena-agent (removed OMA's changes to the package)");
    if (removeSerenaTrustedProjectPatterns())
      done.push("serena_config.yml (Serena no longer trusts every project)");
  }
  if (getSerenaReaperServicePresence().installed) {
    uninstallSerenaReaperService();
    done.push("removed the timer of `oma serena reaper`");
  }
  rmSync(state, { recursive: true, force: true });
  // Last, because the timer's own job can be the caller, and ends with it.
  if (removeSerenaDaemonGcService())
    done.push("removed the timer that ended unused Serena servers");
  return done;
}
