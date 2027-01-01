import { readFileSync } from "node:fs";
import { join } from "node:path";

// The shared oma-config.yaml ships to users. Keep this checkout's site
// location out of that template, even when both directories exist.
export function docsSite(repoRoot: string): string {
  try {
    const manifest = JSON.parse(
      readFileSync(join(repoRoot, "package.json"), "utf8"),
    );
    if (manifest?.name === "oh-my-agent-workspace") return "apps/web";
  } catch {
    // Docs projects need no Node package.
  }
  return "web";
}
