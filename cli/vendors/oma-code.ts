/** The name of OMA's own code server in every host. */
export const OMA_CODE_SERVER = "oma-code";

/** Its tools, for hosts that need each one by name. */
export const OMA_CODE_TOOLS = [
  "code_search",
  "code_files",
  "code_symbols",
  "code_body",
  "code_definition",
  "code_references",
  "code_diagnostics",
  "code_status",
] as const;

/**
 * The entry for a host's MCP file. Several of these files are committed, so it
 * names the bare command and never a path of this machine.
 */
export function omaCodeMcpEntry(): { command: string; args: string[] } {
  return { command: "oma-code", args: ["mcp"] };
}
