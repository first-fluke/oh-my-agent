import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { renderCliVendorDoc } from "../rules.js";
import { writePackageFile } from "./files.js";

/**
 * Emit `apps/cli/AGENTS.md` under `outDir`, splicing the fresh vendor block into
 * the COMMITTED file's OMA markers (read from `repoRoot`) so content outside
 * the block survives and scratch-base drift runs compare apples to apples.
 */
export function emitCliDocs(repoRoot: string, outDir: string) {
  const rel = join("apps/cli", "AGENTS.md");
  const committed = join(repoRoot, rel);
  const existing = existsSync(committed)
    ? readFileSync(committed, "utf-8")
    : null;
  const content = renderCliVendorDoc("codex", existing);
  const outPath = writePackageFile(join(outDir, rel), content);
  return {
    outDir,
    files: [{ vendor: "codex", outPath, changed: existing !== content }],
  };
}
