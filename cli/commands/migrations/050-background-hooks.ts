import { homedir } from "node:os";
import { needsBackgroundRefresh } from "../../platform/hooks-composer/background-hooks.js";
import { HOOK_VARIANTS } from "../../platform/hooks-composer/variants.js";
import { safeGetInstallMode } from "../../platform/install-context.js";
import { hostPath } from "../../utils/host-folder.js";
import type { Migration } from "./index.js";
import { allowsVendor } from "./vendor-scope.js";

/** Trigger the normal settings merge and trust refresh even on a same-release
 * update after the host itself acquired (or lost) background hook support. */
export const migrateBackgroundHooks: Migration = {
  name: "050-background-hooks",
  up(cwd, ctx) {
    const global = safeGetInstallMode() === "global";
    const actions: string[] = [];
    for (const vendor of ["claude", "codex"] as const) {
      if (!allowsVendor(ctx, vendor)) continue;
      const file = hostPath(
        global ? homedir() : cwd,
        HOOK_VARIANTS[vendor].settingsFile,
        global,
      );
      if (needsBackgroundRefresh(vendor, file))
        actions.push(
          `${file} (refresh shell hooks for the installed ${vendor} version)`,
        );
    }
    return actions;
  },
};
