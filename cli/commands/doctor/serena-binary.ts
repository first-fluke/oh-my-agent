import {
  SERENA_INSTALL_HINT,
  SERENA_UPGRADE_HINT,
  serenaReplCompatibility,
} from "../../io/serena/binary.js";
import type { CLICheck } from "../../types/index.js";
import { findExecutable } from "../../utils/find-executable.js";
import { checkCLI } from "./environment-checks.js";

/**
 * `serena --version` starts a Python interpreter and imports the package. A
 * cold start (first run after a reboot or an upgrade) took 8.8 s on a machine
 * where a warm one takes 1.4 s, so the 5 s vendor-CLI probe budget reported
 * an installed serena as missing.
 */
export const SERENA_PROBE_TIMEOUT_MS = 20_000;

export type SerenaBinaryCheck = CLICheck & { replCompatible: boolean | null };

export interface SerenaBinaryDeps {
  probe?: () => Promise<CLICheck>;
  /** Absolute path of `serena` on PATH, if any. */
  find?: () => string | undefined;
}

/**
 * Presence comes from PATH, not from the version probe finishing: a probe
 * that fails or times out says nothing about whether the MCP transport can
 * start `serena`. When the binary is on PATH but its version is unknown, the
 * REPL requirement cannot be judged, so it is not reported as incompatible.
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
  const find = deps.find ?? (() => findExecutable("serena"));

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
