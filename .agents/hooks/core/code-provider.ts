/** Who can answer an agent's questions about code. */
export type CodeIntelligenceProvider = "oma-code" | "gortex";

/**
 * Who answers when a project names nobody. Also where one has saved `serena`:
 * the template wrote that into every project, so it was no choice
 * (docs/decisions/030-oma-code-replaces-serena.md).
 */
export const DEFAULT_CODE_PROVIDER: CodeIntelligenceProvider = "oma-code";
