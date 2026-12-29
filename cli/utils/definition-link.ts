import { existsSync } from "node:fs";
import { dirname, join, sep } from "node:path";
import { realFolder } from "./host-folder.js";

/**
 * Is this host file an original? Resolve both sides: the link can be the file,
 * any parent (including a junction), or the source folder itself. A host may
 * keep other files beside the originals, e.g. Codex .toml and Cursor .mdc.
 */
export function isDefinition(
  root: string,
  path: string,
  original?: string,
): boolean {
  if (!existsSync(path)) return false;
  const file = realFolder(path);
  // A rule can itself be a link to a file outside the definitions folder.
  if (original && file === realFolder(original)) return true;
  const source = (name: string) => realFolder(join(root, ".agents", name));
  if (
    file.endsWith(".md") &&
    (dirname(file) === source("agents") || dirname(file) === source("rules"))
  )
    return true;
  if (
    [
      "skills",
      "workflows",
      "hooks/core",
      "hooks/variants",
      "agents/variants",
    ].some((dir) => {
      const base = source(dir);
      return file === base || file.startsWith(base + sep);
    })
  )
    return true;
  return ["mcp.json", "oma-config.yaml", "oma-config.local.yaml"].some(
    (name) => file === source(name),
  );
}
