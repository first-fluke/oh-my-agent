/** Who can answer an agent's questions about code. */
export type CodeIntelligenceProvider = "oma-code" | "gortex" | "serena";

/** Who answers when a project names nobody. */
export const DEFAULT_CODE_PROVIDER: CodeIntelligenceProvider = "oma-code";
