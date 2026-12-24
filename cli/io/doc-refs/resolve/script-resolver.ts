/**
 * package.json script resolution for the docs resolver.
 *
 * Design: docs/plans/designs/008-oma-docs.md § Resolver
 */

import fs from "node:fs";
import path from "node:path";
import { toPosixPath } from "../../../utils/fs-utils.js";

export function resolveScript(
  scriptName: string,
  docPath: string,
  repoRoot: string,
): { ok: boolean; reason?: string } {
  // Walk up from the doc's directory and check every ancestor package.json
  // up to (and including) the repo root. Workspace-aware: a doc in
  // `web/docs/` may legitimately reference root scripts even though
  // `web/package.json` doesn't declare them. Resolution succeeds when
  // ANY ancestor package.json declares the script.
  let current = path.dirname(path.join(repoRoot, docPath));
  const fsRoot = path.parse(current).root;
  const checked: string[] = [];
  let parseError: string | null = null;

  while (current.startsWith(repoRoot)) {
    const pkgPath = path.join(current, "package.json");
    if (fs.existsSync(pkgPath)) {
      try {
        const pkg = JSON.parse(fs.readFileSync(pkgPath, "utf-8")) as {
          scripts?: Record<string, string>;
        };
        if (pkg.scripts && Object.hasOwn(pkg.scripts, scriptName)) {
          return { ok: true };
        }
        checked.push(
          toPosixPath(path.relative(repoRoot, pkgPath)) || "package.json",
        );
      } catch {
        parseError =
          toPosixPath(path.relative(repoRoot, pkgPath)) || "package.json";
      }
    }

    if (current === repoRoot || current === fsRoot) break;
    const parent = path.dirname(current);
    if (parent === current) break;
    current = parent;
  }

  if (checked.length > 0) {
    return {
      ok: false,
      reason: `script_not_in_package_json (${checked.join(", ")})`,
    };
  }
  if (parseError) {
    return { ok: false, reason: `package_json_parse_error (${parseError})` };
  }
  return { ok: false, reason: "package_json_not_found" };
}
