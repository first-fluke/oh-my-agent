import pc from "picocolors";
import {
  DANGLING_WRAPPER_FIX_COMMAND,
  type DanglingWrapper,
} from "../../platform/skills-installer/dangling-wrappers.js";
import { installCommand } from "../../utils/install-mode-text.js";

/** Wrappers listed before the rest are summarized; `--json` carries them all. */
const PREVIEW_LIMIT = 10;

/**
 * The doctor note for oma wrappers whose workflow or skill no longer exists:
 * vendor commands that read a missing file, and the command that removes
 * them. `undefined` when there are none.
 */
export function formatDanglingWrappers(
  wrappers: readonly DanglingWrapper[],
): string | undefined {
  if (wrappers.length === 0) return undefined;
  const shown = wrappers.slice(0, PREVIEW_LIMIT);
  const hidden = wrappers.length - shown.length;
  return [
    `${pc.yellow("⚠️")}  ${wrappers.length} oma wrapper(s) point at a workflow or skill that no longer exists:`,
    ...shown.map(
      ({ display, target }) => `  ${display} ${pc.dim(`→ ${target}`)}`,
    ),
    ...(hidden > 0 ? [pc.dim(`  … and ${hidden} more`)] : []),
    `Run ${pc.cyan(installCommand(DANGLING_WRAPPER_FIX_COMMAND))} to remove them.`,
  ].join("\n");
}
