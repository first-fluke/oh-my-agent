import { isDeepStrictEqual } from "node:util";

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

/** True when `entry` starts oma-code the way oma writes it. */
export function isOmaCodeEntry(entry: Record<string, unknown>): boolean {
  const { command, args } = omaCodeMcpEntry();
  // The opencode family keeps the whole argv in `command`.
  return isDeepStrictEqual([entry.command, entry.args ?? []].flat(), [
    command,
    ...args,
  ]);
}
