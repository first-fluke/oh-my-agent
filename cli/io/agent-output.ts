import { mkdirSync } from "node:fs";
import { AGENTS_RESULTS_DIR, AGENTS_STATE_DIR } from "../constants/paths.js";

/** What an agent writes in `.agents`: its report, and its notes and locks. */
export const AGENT_OUTPUT_DIRS = [
  AGENTS_RESULTS_DIR,
  AGENTS_STATE_DIR,
] as const;

/** Makes a folder. One that cannot be made stays missing. */
export function ensureDirectory(path: string, mode?: number): void {
  try {
    mkdirSync(path, { recursive: true, mode });
  } catch {
    // Not writable, or a file or a broken link has the name.
  }
}
