import { existsSync } from "node:fs";
import { join } from "node:path";
import { getVendorCapabilities } from "../constants/vendor-capabilities.js";
import type { VendorType } from "../types/index.js";
import { installVendorAgents } from "./agent-composer.js";
import { type HookVariant, installHooksFromVariant } from "./hooks-composer.js";
import { assertContainedRelPath } from "./path-containment.js";
import { generateClaudeRules } from "./rules.js";
import { safeLoadVariant } from "./variant-loader.js";

/** Load a hook variant, rejecting path-bearing fields that escape `installRoot`. */
function safeLoadHookVariant(
  variantPath: string,
  installRoot: string,
): HookVariant | null {
  return safeLoadVariant<HookVariant>({
    variantPath,
    kind: "hook",
    validate: (variant) => {
      assertContainedRelPath(installRoot, variant.hookDir, "hook dir");
      assertContainedRelPath(
        installRoot,
        variant.settingsFile,
        "settings file",
      );
      if (variant.featureFlags?.file) {
        assertContainedRelPath(
          installRoot,
          variant.featureFlags.file,
          "feature-flags file",
        );
      }
    },
  });
}

/**
 * Install vendor-specific agent and workflow adaptations.
 * Hooks are installed from variant configs in .agents/hooks/variants/.
 *
 * Workflow exposure is NOT handled here: workflows are symlinked directly at
 * `.agents/workflows/<name>.md` by `createVendorWorkflowSymlinks` during symlink
 * reconciliation, so no per-vendor wrapper is generated.
 */
export function installVendorAdaptations(
  sourceDir: string,
  installRoot: string,
  vendors: VendorType[],
): void {
  for (const vendor of vendors) {
    // 1. Install agents from variant (composer design)
    installVendorAgents(sourceDir, installRoot, vendor);

    // 2. Install hooks from variant config (parsed + path-validated; a bad
    //    variant is skipped with a warning rather than aborting the install).
    const variantRelativePath = getVendorCapabilities(vendor)?.hooks.variant;
    const variantPath = join(
      sourceDir,
      variantRelativePath ?? `.agents/hooks/variants/${vendor}.json`,
    );
    if (existsSync(variantPath)) {
      const variant = safeLoadHookVariant(variantPath, installRoot);
      // HOME-scoped vendors (agy, kimi) and vendors with a dedicated installer
      // (minimax): that installer (link 4g/4h → installAntigravityHud /
      // installKimiHooks / installMiniMaxHooks) owns all writes; a
      // project-variant install would only produce dead files.
      if (variant && !variant.homeOnly && !variant.dedicatedInstaller) {
        installHooksFromVariant(sourceDir, installRoot, variant);
      }
    }

    // 3. Claude-specific non-hook adaptations (rules)
    if (vendor === "claude") {
      generateClaudeRules(installRoot, sourceDir);
    }
  }
}
