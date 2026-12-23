import {
  findSerenaBinary,
  SERENA_INSTALL_HINT,
  SERENA_PROBE_TIMEOUT_MS,
  SERENA_UPGRADE_HINT,
  serenaReplCompatibility,
} from "../../io/serena/binary.js";
import type { CLICheck } from "../../types/index.js";
import { checkCLI } from "./environment-checks.js";

export type SerenaBinaryCheck = CLICheck & { replCompatible: boolean | null };

export interface SerenaBinaryDeps {
  probe?: () => Promise<CLICheck>;
  /** Absolute path of `serena` on PATH, if any. */
  find?: () => string | undefined;
}

/**
 * Same rule as `probeSerenaBinary`, which `oma install` and `oma update` use,
 * but asynchronous so that it runs beside the other probes: presence comes
 * from PATH, not from the version probe finishing. When the binary is on PATH
 * but its version is unknown, the REPL requirement cannot be judged, so it is
 * not reported as incompatible.
 */
export async function checkSerenaBinary(
  deps: SerenaBinaryDeps = {},
): Promise<SerenaBinaryCheck> {
  const probe =
    deps.probe ??
    (() =>
      checkCLI(
        "serena",
        "serena",
        SERENA_INSTALL_HINT,
        ["--version"],
        SERENA_PROBE_TIMEOUT_MS,
      ));
  const find = deps.find ?? findSerenaBinary;

  const probed = await probe();
  if (probed.installed) {
    const replCompatible = serenaReplCompatibility(probed.version);
    return {
      ...probed,
      replCompatible,
      installCmd:
        replCompatible === false ? SERENA_UPGRADE_HINT : probed.installCmd,
    };
  }
  if (find() !== undefined) {
    return { ...probed, installed: true, replCompatible: null };
  }
  return { ...probed, replCompatible: false };
}
