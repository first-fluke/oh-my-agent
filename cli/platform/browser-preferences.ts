import { editConfig } from "../utils/config-edit.js";
import type { DevToolsBrowser } from "../vendors/browser-mcp.js";

/** Save the browser choice for DevTools MCP. */
export function saveDevToolsBrowsers(
  root: string,
  browsers: DevToolsBrowser[],
): void {
  editConfig(root, [[["mcp", "devtools_browsers"], [...new Set(browsers)]]]);
}
