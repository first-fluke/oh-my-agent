import * as p from "@clack/prompts";
import type { DevToolsBrowser } from "../vendors/serena.js";

// Aside is only a suggestion for a person at the prompt. Unattended
// (--yes / CI) runs never opt into a browser MCP — or the Aside download it
// triggers — unless a saved selection or a preset already asks for one.
const INTERACTIVE_DEFAULT_BROWSERS: DevToolsBrowser[] = ["aside"];

export async function promptDevToolsBrowsers(
  nonInteractive: boolean,
  cleanup: () => void,
  savedBrowsers?: DevToolsBrowser[],
  presetBrowsers?: DevToolsBrowser[] | "default",
): Promise<DevToolsBrowser[]> {
  const presetDefault =
    presetBrowsers === "default" ? undefined : presetBrowsers;

  if (nonInteractive) {
    return savedBrowsers ?? presetDefault ?? [];
  }

  // A saved (possibly fine-tuned) selection wins over the preset so an
  // override survives re-install; the preset only seeds a fresh install.
  const defaultBrowsers =
    savedBrowsers ?? presetDefault ?? INTERACTIVE_DEFAULT_BROWSERS;

  const selected = await p.multiselect({
    message: "Select browser MCP servers (Space to select, Enter to continue):",
    options: [
      {
        value: "aside",
        label: "Aside",
        hint: "aside mcp (automatically installs Aside if missing)",
      },
      {
        value: "chrome",
        label: "Chrome DevTools MCP",
        hint: "npx -y chrome-devtools-mcp@latest --no-usage-statistics --isolated",
      },
      {
        value: "ego",
        label: "ego lite",
        hint: "ego-browser CLI + skill, no MCP server (install ego lite from https://lite.ego.app/)",
      },
      {
        value: "firefox",
        label: "Firefox DevTools MCP",
        hint: "npx -y @mozilla/firefox-devtools-mcp@latest --autoProfile",
      },
    ],
    initialValues: defaultBrowsers,
    required: false,
  });

  if (p.isCancel(selected)) {
    cleanup();
    p.cancel("Cancelled.");
    process.exit(0);
  }

  return (selected as DevToolsBrowser[]) ?? defaultBrowsers;
}
