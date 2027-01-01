import { homedir } from "node:os";
import { join } from "node:path";
import { OMA_HOOK_WRAPPER_FILENAME } from "../../platform/hooks-composer/hook-command.js";
import {
  customHookWrapper,
  globalHookWrapperPath,
} from "../../platform/hooks-composer/oma-hook-wrapper.js";
import { isOmaManagedHookGroup } from "../../platform/hooks-composer/settings-merge.js";
import { HOOK_VARIANTS } from "../../platform/hooks-composer/variants.js";
import { safeGetInstallMode } from "../../platform/install-context.js";
import { isDefinition } from "../../utils/definition-link.js";
import { supportsHookFront } from "../../utils/hook-protocol.js";
import { hostPath } from "../../utils/host-folder.js";
import { linkTextInTheWay } from "../../utils/link-text.js";
import { mergeBase, readJsonForMerge } from "../../utils/merge-read.js";
import { isRecord } from "../../utils/type-guards.js";
import type { Migration } from "./index.js";
import { allowsVendor } from "./vendor-scope.js";

// Ask the ordinary settings merge to refresh the wrapper and Codex trust
// together. A project may have been linked by a newer CLI on another machine.
export const migrateForegroundHooks: Migration = {
  name: "051-foreground-hooks",
  up(cwd, ctx) {
    const global = safeGetInstallMode() === "global";
    const actions: string[] = [];
    for (const vendor of ["claude", "codex"] as const) {
      if (!allowsVendor(ctx, vendor)) continue;
      const { hookDir, settingsFile } = HOOK_VARIANTS[vendor];
      const file = hostPath(global ? homedir() : cwd, settingsFile, global);
      const hooks = mergeBase(readJsonForMerge(file))?.hooks;
      if (!isRecord(hooks) || !Array.isArray(hooks.PreToolUse)) continue;
      const ours = hooks.PreToolUse.filter(isOmaManagedHookGroup);
      if (!ours.length) continue;
      const split = ours.some(
        (group) =>
          Array.isArray(group.hooks) &&
          group.hooks.some(
            (hook: unknown) =>
              isRecord(hook) && hook.name === "oma-hook-PreToolUse-node",
          ),
      );
      if (split === supportsHookFront()) continue;
      const wrapper = global
        ? globalHookWrapperPath(cwd)
        : join(cwd, hookDir, OMA_HOOK_WRAPPER_FILENAME);
      if (
        [file, wrapper].some(
          (path) => linkTextInTheWay(path) || isDefinition(cwd, path),
        ) ||
        customHookWrapper(wrapper)
      )
        continue;
      actions.push(`${file} (refresh foreground ${vendor} hooks)`);
    }
    return actions;
  },
};
