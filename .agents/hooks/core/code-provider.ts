/** Who can answer an agent's questions about code. */
export type CodeIntelligenceProvider = "serena" | "gortex" | "oma-code";

/**
 * Who answers when a project names nobody. The template wrote `serena` into
 * every project, so a saved `serena` is not a choice and follows this value.
 * Setting it to `oma-code` replaces Serena everywhere
 * (docs/decisions/030-oma-code-replaces-serena.md).
 */
export const DEFAULT_CODE_PROVIDER = "serena" as CodeIntelligenceProvider;
