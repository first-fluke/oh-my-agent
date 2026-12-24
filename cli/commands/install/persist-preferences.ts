import { saveDevToolsBrowsers } from "../../platform/browser-preferences.js";
import type { InstallPresetName } from "../../platform/install-presets.js";
import type { CliVendor } from "../../types/index.js";
import type { DevToolsBrowser } from "../../vendors/browser-mcp.js";
import { patchUserConfig } from "./preferences.js";
import {
  type ProviderSelection,
  saveProviders,
} from "./provider-preferences.js";

export interface InstallPreferenceChoices {
  language: string;
  modelPreset: string;
  vendors: CliVendor[];
  devToolsBrowsers: DevToolsBrowser[];
  providers: ProviderSelection;
  /** Absent for a legacy skill-only `--preset` or an explicit no-preset run. */
  installPreset?: InstallPresetName | null;
}

/**
 * Persist the install choices before link() projects them.
 */
export function persistInstallPreferences(
  installRoot: string,
  choices: InstallPreferenceChoices,
): void {
  // Persist the selection before linking vendor MCP configurations.
  saveDevToolsBrowsers(installRoot, choices.devToolsBrowsers);
  patchUserConfig(
    installRoot,
    choices.language,
    choices.modelPreset,
    choices.vendors,
    choices.installPreset,
  );
  saveProviders(installRoot, choices.providers);
}
