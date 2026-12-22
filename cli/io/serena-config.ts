import { reconcileSerenaProjectFiles } from "./serena.js";

/** Apply the settings a Serena start needs to the project's own config. */
export function validateSerenaConfigs(projectRoot: string): void {
  try {
    if (reconcileSerenaProjectFiles(projectRoot))
      console.error(
        `[Bridge] Updated Serena's runtime settings in ${projectRoot}/.serena`,
      );
  } catch (err) {
    console.error(
      `[Bridge] Warning: Failed to validate Serena configs: ${err instanceof Error ? err.message : err}`,
    );
  }
}
