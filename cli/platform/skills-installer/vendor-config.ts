import * as fs from "node:fs";
import { join } from "node:path";
import * as p from "@clack/prompts";
import { parse } from "yaml";
import { ALL_CLI_VENDORS } from "../../constants/index.js";
import type { CliVendor } from "../../types/index.js";
import { loadOmaConfig } from "../../utils/config.js";
import { isRecord } from "../../utils/type-guards.js";

/** Read selected vendors from oma-config.yaml. Falls back to all vendors. */
export function readVendorsFromConfig(installRoot: string): CliVendor[] {
  const raw: unknown = loadOmaConfig(installRoot)?.vendors;
  if (!Array.isArray(raw)) return [...ALL_CLI_VENDORS];
  // A name no host has (a typo, or a host oma dropped) has nothing to link.
  return raw.filter((vendor): vendor is CliVendor =>
    ALL_CLI_VENDORS.includes(vendor),
  );
}

/** Write selected vendors to oma-config.yaml. */
export function writeVendorsToConfig(
  installRoot: string,
  vendors: CliVendor[],
): void {
  const configPath = join(installRoot, ".agents", "oma-config.yaml");
  if (!fs.existsSync(configPath)) return;

  let content = fs.readFileSync(configPath, "utf-8");
  // The line-based rewrite below knows only the list form; a `vendors:` map
  // (the documented `vendors.pi` block) would be left half-replaced as YAML
  // that no longer parses.
  let existing: unknown;
  try {
    const parsed: unknown = parse(content);
    existing = isRecord(parsed) ? parsed.vendors : undefined;
  } catch {
    // Unparseable YAML: keep the historical line rewrite.
  }
  if (isRecord(existing)) {
    warnVendorsMap(existing, vendors);
    return;
  }
  const vendorsBlock = vendors.length
    ? `vendors:\n${vendors.map((v) => `  - ${v}`).join("\n")}`
    : "vendors: []";

  if (/^vendors:/m.test(content)) {
    content = content.replace(
      /^vendors:[^\n]*(?:\n[\t ]+-\s+\S+[^\n]*)*/m,
      `${vendorsBlock}\n`,
    );
  } else {
    content = `${content.trimEnd()}\n${vendorsBlock}\n`;
  }

  fs.writeFileSync(configPath, content);
}

function warnVendorsMap(
  map: Record<string, unknown>,
  vendors: readonly string[],
): void {
  p.log.warn(
    `The config sets \`vendors\` as a map (${Object.keys(map).join(", ") || "empty"}), so the vendor selection (${vendors.join(", ") || "none"}) was not saved over it. oma does not read that map (pi's command and flags live in the managed oma-orchestration cli-config.yaml): replace it with a vendor list (\`vendors: [${vendors.join(", ")}]\`) to keep a selection. Until then vendor detection keeps its fallback; pass vendors explicitly (\`oma update --vendor\`).`,
  );
}
