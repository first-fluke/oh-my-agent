export interface SkillValidationIssue {
  field: string;
  message: string;
}

export interface SkillValidationResult {
  /** Skill directory name under `.agents/skills/`. */
  skill: string;
  valid: boolean;
  errors: SkillValidationIssue[];
  warnings: SkillValidationIssue[];
}

export interface SkillEmitResult {
  skill: string;
  outDir: string;
  validation: SkillValidationResult;
  /** true when the body exceeded the 500-line recommendation and was split. */
  overflowed: boolean;
}

/** SSOT MCP servers in a host's `mcpServers` shape. */
export interface McpConversion {
  mcpServers: Record<string, Record<string, unknown>>;
  servers: string[];
  skipped: Array<{ server: string; reason: string }>;
}
