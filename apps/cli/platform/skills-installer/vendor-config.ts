import * as fs from "node:fs";
import * as p from "@clack/prompts";
import { ALL_CLI_VENDORS } from "../../constants/index.js";
import type { CliVendor } from "../../types/index.js";
import { loadOmaConfig } from "../../utils/config.js";
import { editConfig, openConfig } from "../../utils/config-edit.js";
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
  const { path, doc } = openConfig(installRoot);
  if (!fs.existsSync(path)) return;
  const existing: unknown = doc.toJS()?.vendors;
  if (isRecord(existing)) warnVendorsMap(existing, vendors);
  else editConfig(installRoot, [[["vendors"], vendors]]);
}

function warnVendorsMap(
  map: Record<string, unknown>,
  vendors: readonly string[],
): void {
  p.log.warn(
    `The config sets \`vendors\` as a map (${Object.keys(map).join(", ") || "empty"}), so the vendor selection (${vendors.join(", ") || "none"}) was not saved over it. oma does not read that map (pi's command and flags live in the managed oma-orchestration cli-config.yaml): replace it with a vendor list (\`vendors: [${vendors.join(", ")}]\`) to keep a selection. Until then vendor detection keeps its fallback; pass vendors explicitly (\`oma update --vendor\`).`,
  );
}
