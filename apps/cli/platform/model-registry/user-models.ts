// apps/cli/platform/model-registry/user-models.ts
//
// `.agents/oma-config.yaml`'s `models:` block is the only user-model source.

import { loadOmaConfig } from "../../utils/config.js";

/** Read inline models from the effective shared + local project config. */
export function loadInlineUserModels(
  cwd?: string,
): Record<string, unknown> | undefined {
  const models = loadOmaConfig(cwd)?.models;
  return models && typeof models === "object" && !Array.isArray(models)
    ? models
    : undefined;
}
