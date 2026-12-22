import { readFileSync } from "node:fs";
import { basename } from "node:path";
import { parse as parseYaml } from "yaml";
import { loadConfigLayers } from "../../utils/config-layers.js";
import { findConfigProblems } from "./schemas.js";

/**
 * Typos and wrong values in every config file oma reads for `root`. Advisory:
 * the loaders ignore what they do not know, so nothing else reports them.
 */
export function collectConfigProblems(
  root: string,
  env: NodeJS.ProcessEnv = process.env,
): string[] {
  try {
    const { global, globalLocal, shared, local } = loadConfigLayers(
      root,
      env,
    ).sources;
    return [global, globalLocal, shared, local].flatMap((file) =>
      file
        ? findConfigProblems(parseYaml(readFileSync(file, "utf-8"))).map(
            (problem) => `${basename(file)}: ${problem}`,
          )
        : [],
    );
  } catch {
    // An unreadable or invalid file is reported by the loader itself.
    return [];
  }
}
