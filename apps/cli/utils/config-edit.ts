import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { type Document, isMap, parseDocument } from "yaml";

/** The project's oma-config.yaml as an editable document (empty when absent). */
export function openConfig(root: string): { path: string; doc: Document } {
  const path = join(root, ".agents", "oma-config.yaml");
  const doc = parseDocument(
    existsSync(path) ? readFileSync(path, "utf-8") : "",
  );
  if (doc.errors.length || (doc.contents != null && !isMap(doc.contents)))
    throw new Error(`Invalid configuration in ${path}`);
  return { path, doc };
}

/**
 * Set keys of oma-config.yaml (`undefined` removes one); comments and every
 * other key stay. Returns the path of the file.
 */
export function editConfig(
  root: string,
  entries: readonly (readonly [key: string[], value: unknown])[],
): string {
  const { path, doc } = openConfig(root);
  for (const [key, value] of entries) {
    const parent = key.slice(0, 1);
    // `mcp:` with nothing under it cannot take a child.
    if (key.length > 1 && doc.hasIn(parent) && doc.getIn(parent) == null)
      doc.deleteIn(parent);
    if (value !== undefined) doc.setIn(key, value);
    else if (doc.hasIn(key)) doc.deleteIn(key);
  }
  writeFileSync(path, doc.toString());
  return path;
}
