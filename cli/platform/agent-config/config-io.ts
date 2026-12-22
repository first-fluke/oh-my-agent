import fs from "node:fs";
import path from "node:path";
import { parse as parseYaml, YAMLParseError } from "yaml";
import { findFileUpwards } from "../../utils/fs-utils.js";
import { CliConfigSchema } from "./schemas.js";
import type { CliConfig, VendorConfig } from "./types.js";

function parseYamlValue(content: string, filePath: string): unknown {
  try {
    return parseYaml(content);
  } catch (err) {
    const pos = err instanceof YAMLParseError ? err.linePos?.[0] : undefined;
    console.warn(
      `[agent-config] YAML parse error at ${filePath}${pos ? `:${pos.line}:${pos.col}` : ""}: ${err instanceof Error ? err.message : String(err)}`,
    );
    return null;
  }
}

function parseCliConfig(content: string, filePath: string): CliConfig {
  const parsed = parseYamlValue(content, filePath);
  const result = CliConfigSchema.safeParse(parsed);
  if (!result.success) return { vendors: {} };

  return { vendors: result.data.vendors as Record<string, VendorConfig> };
}

export const findConfigFileUp = findFileUpwards;

/**
 * Read the `vendors:` capability registry from
 * `.agents/skills/oma-orchestration/config/cli-config.yaml` — command names, flag
 * spellings, `response_jq`. That half is shipped data and stays here
 * permanently. The file's `active_vendor:` key is no longer read at all: design
 * 024 §4.6 replaced it with oma-config's `default_cli`.
 */
export function readCliConfig(cwd: string): CliConfig | null {
  const configPath = findConfigFileUp(
    cwd,
    path.join(
      ".agents",
      "skills",
      "oma-orchestration",
      "config",
      "cli-config.yaml",
    ),
  );
  if (!configPath) return null;
  try {
    const content = fs.readFileSync(configPath, "utf-8");
    return parseCliConfig(content, configPath);
  } catch {
    return null;
  }
}
