import { homedir } from "node:os";
import { join } from "node:path";
import { needsBackgroundRefresh } from "../../platform/hooks-composer/background-hooks.js";
import { OMA_HOOK_WRAPPER_FILENAME } from "../../platform/hooks-composer/hook-command.js";
import { HOOK_VARIANTS } from "../../platform/hooks-composer/variants.js";
import { safeGetInstallMode } from "../../platform/install-context.js";
import { isDefinition } from "../../utils/definition-link.js";
import { hostPath } from "../../utils/host-folder.js";
import { linkTextInTheWay } from "../../utils/link-text.js";
import type { Migration } from "./index.js";
import { allowsVendor } from "./vendor-scope.js";

/** Trigger the normal settings merge and trust refresh even on a same-release
 * update after the host itself acquired (or lost) background hook support. */
export const migrateBackgroundHooks: Migration = {
  name: "050-background-hooks",
  up(cwd, ctx) {
    const global = safeGetInstallMode() === "global";
    const at = (path: string) =>
      hostPath(global ? homedir() : cwd, path, global);
    const actions: string[] = [];
    for (const vendor of ["claude", "codex"] as const) {
      if (!allowsVendor(ctx, vendor)) continue;
      const { hookDir, settingsFile } = HOOK_VARIANTS[vendor];
      const wrapper = join(at(hookDir), OMA_HOOK_WRAPPER_FILENAME);
      // The merge leaves the hooks alone there, so it would be asked for ever.
      if (!global && (linkTextInTheWay(wrapper) || isDefinition(cwd, wrapper)))
        continue;
      const file = at(settingsFile);
      if (needsBackgroundRefresh(vendor, file))
        actions.push(
          `${file} (refresh shell hooks for the installed ${vendor} version)`,
        );
    }
    return actions;
  },
};
