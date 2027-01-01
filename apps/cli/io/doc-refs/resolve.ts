/**
 * Resolves the references of a DocRefsIndex and returns a DriftReport.
 * No side effects, no file writes.
 *
 * Design: docs/plans/designs/008-oma-docs.md § Resolver
 */

import type { DocRefsIndex } from "../../types/docs.js";
import { _clearDirListingCache, resolveFile } from "./resolve/file-resolver.js";
import { resolveScript } from "./resolve/script-resolver.js";
import type { BrokenRef, DriftReport, SkippedRef } from "./resolve/types.js";

export { _clearDirListingCache } from "./resolve/file-resolver.js";
export type { BrokenRef, DriftReport, SkippedRef } from "./resolve/types.js";

/** Check the file and script refs. URL refs are left to lychee. */
export async function resolveRefs(
  index: DocRefsIndex,
  repoRoot: string,
): Promise<DriftReport> {
  // Reset per-process caches so callers see fresh filesystem state on each run.
  _clearDirListingCache();

  const broken: BrokenRef[] = [];
  const skipped: SkippedRef[] = [];
  let totalRefs = 0;

  for (const doc of index.docs) {
    for (const { kind, line, target } of doc.refs) {
      if (kind === "url") continue;
      totalRefs++;
      const result =
        kind === "file"
          ? await resolveFile(target, doc.path, repoRoot)
          : { skipped: false, ...resolveScript(target, doc.path, repoRoot) };
      if (result.ok) continue;
      const reason = result.reason ?? "unknown";
      (result.skipped ? skipped : broken).push({
        doc: doc.path,
        line,
        kind,
        target,
        reason,
      });
    }
  }

  return { scannedDocs: index.docs.length, totalRefs, broken, skipped };
}
