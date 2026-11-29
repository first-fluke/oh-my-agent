import type { CliVendor } from "../../types/index.js";
import type { DevToolsBrowser } from "../../vendors/serena.js";
import { saveDevToolsBrowsers } from "./browser-preferences.js";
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
  );
  saveProviders(installRoot, choices.providers);
}
