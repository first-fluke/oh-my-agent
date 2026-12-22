import { unlinkSync } from "node:fs";
import { join } from "node:path";
import { isOmaWrapperScript } from "@cli/platform/hooks-composer/oma-hook-wrapper.js";
import { removeHookCopies } from "@cli/platform/hooks-composer/script-copy.js";
import { installHooksFromVariant } from "@cli/platform/hooks-composer.js";
import variant from "../../../.agents/hooks/variants/qoder.json" with {
  type: "json",
};
import {
  hasQoderSettings,
  qoderHome,
  removeQoderSettings,
} from "./settings.js";

export function installQoderHooks(
  sourceDir: string,
  nativeRoot: string,
  userScope: boolean,
): void {
  if (userScope) {
    installHooksFromVariant(sourceDir, qoderHome(), {
      ...variant,
      hookDir: "hooks",
      settingsFile: "settings.json",
      projectDirEnv: null,
    });
  } else {
    installHooksFromVariant(sourceDir, nativeRoot, variant);
  }
}

export function hasQoderHooks(nativeRoot: string, userScope: boolean): boolean {
  const dir = userScope ? qoderHome() : join(nativeRoot, ".qoder");
  if (
    hasQoderSettings(join(dir, "settings.json")) ||
    (!userScope && hasQoderSettings(join(dir, "settings.local.json")))
  )
    return true;
  return isOmaWrapperScript(join(dir, "hooks/oma-hook.sh"));
}

export function removeQoderHooks(nativeRoot: string, userScope: boolean): void {
  const dir = userScope ? qoderHome() : join(nativeRoot, ".qoder");
  removeQoderSettings(join(dir, "settings.json"));
  if (!userScope) removeQoderSettings(join(dir, "settings.local.json"));
  const hooksDir = join(dir, "hooks");
  const wrapper = join(hooksDir, "oma-hook.sh");
  if (isOmaWrapperScript(wrapper)) unlinkSync(wrapper);
  removeHookCopies(join(hooksDir, "oma"));
}
