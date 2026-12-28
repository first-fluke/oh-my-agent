import { existsSync } from "node:fs";
import { homedir, userInfo } from "node:os";
import { join } from "node:path";
import type { OmaEvent } from "../../.agents/hooks/core/state-core.ts";
import type { HandoffScope } from "./handoff-scope.js";

// Keep the default prompt path free of schema, queue and provider imports.
// No credential access or network I/O in the host process.
export async function openHub(projectDir: string, scope: HandoffScope) {
  try {
    if (
      !existsSync(join(homedir(), ".oma-hub", "client.json")) ||
      homedir() !== userInfo().homedir
    )
      return;
    const { hubTarget, scheduleHubSync } = await import("./hub-target.js");
    const target = hubTarget(projectDir, scope);
    const { journalHubEvent } = await import("./hub-outbox.js");
    const { readHubState, sharedEvidence } = await import("./hub-cache.js");
    const state = readHubState(target);
    const schedule = () => {
      if (
        !state.quarantined &&
        !state.view?.closed &&
        state.retryAt <= Date.now()
      )
        scheduleHubSync(target);
    };
    return {
      prepare(event: OmaEvent) {
        try {
          return !state.view?.closed && journalHubEvent(target, event, state);
        } catch {
          return false;
        }
      },
      schedule,
      read() {
        try {
          return sharedEvidence(target, state);
        } catch {
          return [];
        }
      },
    };
  } catch {
    // A missing, ambiguous or invalid binding disables only this projection.
    return;
  }
}
