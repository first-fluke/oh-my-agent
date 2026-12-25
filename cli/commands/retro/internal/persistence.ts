import {
  existsSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  writeFileSync,
} from "node:fs";
import { join } from "node:path";
import {
  AGENTS_STATE_DIR,
  agentsPathFromRoot,
} from "../../../constants/paths.js";
import type { RetroSnapshot } from "./analysis.js";

/** New snapshots go where OMA keeps its other records. */
function getRetroDir(cwd: string): string {
  return agentsPathFromRoot(cwd, `${AGENTS_STATE_DIR}/retrospectives`);
}

/** The folder of older versions. OMA only reads it. */
function getLegacyRetroDir(cwd: string): string {
  return join(cwd, ".serena", "retrospectives");
}

export function saveSnapshot(cwd: string, snapshot: RetroSnapshot): string {
  const dir = getRetroDir(cwd);
  if (!existsSync(dir)) mkdirSync(dir, { recursive: true });

  const dateStr = snapshot.date.split("T")[0] || snapshot.date;
  const existing = readdirSync(dir).filter((file) =>
    file.startsWith(dateStr),
  ).length;
  const filename = `${dateStr}-${existing + 1}.json`;
  const filepath = join(dir, filename);

  writeFileSync(filepath, JSON.stringify(snapshot, null, 2), "utf-8");
  return filepath;
}

/** The newest snapshot in `dir`, or null when there is none. */
function newestSnapshot(dir: string): RetroSnapshot | null {
  if (!existsSync(dir)) return null;

  try {
    const files = readdirSync(dir)
      .filter((file) => file.endsWith(".json"))
      // Numeric, so that the tenth snapshot of a day follows the ninth.
      .sort((a, b) => b.localeCompare(a, undefined, { numeric: true }));

    if (files.length === 0) return null;

    const content = readFileSync(join(dir, files[0] || ""), "utf-8");
    const parsed = JSON.parse(content);
    if (parsed.metrics) return parsed as RetroSnapshot;
    return null;
  } catch {
    return null;
  }
}

export function loadPreviousSnapshot(cwd: string): RetroSnapshot | null {
  return (
    newestSnapshot(getRetroDir(cwd)) ?? newestSnapshot(getLegacyRetroDir(cwd))
  );
}
