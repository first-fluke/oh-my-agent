import { existsSync } from "node:fs";
import { join } from "node:path";
import type { VendorType } from "../types/index.js";
import { installVendorAgents } from "./agent-composer.js";
import { HOOK_VARIANTS } from "./hooks-composer/variants.js";
import { installHooksFromVariant } from "./hooks-composer.js";
import { generateClaudeRules } from "./rules.js";

/**
 * Install vendor-specific agent and workflow adaptations.
 * Hooks are installed from the variants embedded in the CLI.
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
  const hasHooks = existsSync(join(sourceDir, ".agents", "hooks"));
  for (const vendor of vendors) {
    // 1. Install agents from variant (composer design)
    installVendorAgents(sourceDir, installRoot, vendor);

    // 2. Install hooks. HOME-scoped vendors (agy, kimi) and vendors with a
    //    dedicated installer (minimax, qoder) are skipped: that installer (link
    //    4g/4h) owns all writes, and a project install would only produce dead
    //    files.
    const variant = HOOK_VARIANTS[vendor];
    if (
      hasHooks &&
      variant &&
      !variant.homeOnly &&
      !variant.dedicatedInstaller
    ) {
      installHooksFromVariant(sourceDir, installRoot, variant);
    }

    // 3. Claude-specific non-hook adaptations (rules)
    if (vendor === "claude") {
      generateClaudeRules(installRoot, sourceDir);
    }
  }
}
