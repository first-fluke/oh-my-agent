import {
  ensureSerenaAdapter,
  type SerenaAdapterStatus,
} from "../../io/serena-adapter.js";
import { daemonKey, readRegistry } from "../../io/serena-daemon.js";
import {
  projectUsesDart,
  serenaContextHasRepl,
  serenaRuntimeRevision,
} from "../../io/serena-managed-runtime.js";

export interface SerenaAdapterDoctorCheck {
  applicable: boolean;
  adapter?: SerenaAdapterStatus;
  pendingRestart: boolean;
  issues: string[];
  /**
   * Adapter parts an upstream rename disabled at the last Serena start. Serena
   * itself keeps running, so this is advisory and not counted in
   * `totalIssues` — `oma serena check` reports the same thing.
   */
  advisories: string[];
}

export function collectSerenaAdapterCheck(
  root: string,
  registryBlocked = false,
): SerenaAdapterDoctorCheck {
  const result: SerenaAdapterDoctorCheck = {
    applicable: false,
    pendingRestart: false,
    issues: [],
    advisories: [],
  };
  try {
    if (!projectUsesDart(root)) return result;
    result.applicable = true;
    result.adapter = ensureSerenaAdapter(true);
    if (!serenaContextHasRepl())
      result.issues.push(
        "Serena REPL is missing from the OMA context. Run oma serena setup.",
      );
    if (result.adapter.degraded)
      result.advisories.push(result.adapter.degraded);
    if (result.adapter.status !== "ready") {
      result.issues.push(
        `Dart adapter ${result.adapter.status}: ${result.adapter.error ?? "run oma serena setup"}`,
      );
    }
    const record = registryBlocked
      ? undefined
      : readRegistry()[daemonKey(root, "oma", "repl")];
    if (
      record &&
      record.runtimeRevision !== serenaRuntimeRevision(root, result.adapter)
    ) {
      result.pendingRestart = true;
      result.issues.push(
        "Serena runtime update pending: active sessions keep using the loaded runtime; the next connection after all clients exit applies the update",
      );
    }
  } catch (error) {
    result.applicable = true;
    result.issues.push(error instanceof Error ? error.message : String(error));
  }
  return result;
}
