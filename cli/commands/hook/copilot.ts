import type { Vendor as CoreVendor } from "../../../.agents/hooks/core/types.js";
import type { HandlerResult, HookInput, Vendor } from "./types.js";

/** Keep protected standalone core definitions behind the CLI runtime adapter. */
export function coreHookVendor(vendor: Vendor): CoreVendor {
  return vendor === "copilot" ? "claude" : vendor;
}

const TOOL_NAMES: Readonly<Record<string, string>> = {
  bash: "Bash",
  powershell: "Bash",
  view: "Read",
  create: "Write",
  edit: "Edit",
  str_replace_editor: "Edit",
  apply_patch: "Edit",
  grep: "Grep",
  rg: "Grep",
  glob: "Glob",
};

export function copilotToolName(name: string): string {
  return TOOL_NAMES[name] ?? name;
}

/** Config-file prompt-submission hooks have no consumed output channel. */
export function renderCopilotHookResult(
  result: HandlerResult,
  kind: HookInput["kind"],
  nativeEvent: string,
): string {
  if (result.type === "context") {
    return kind === "post_tool" ||
      nativeEvent === "SessionStart" ||
      nativeEvent === "sessionStart"
      ? JSON.stringify({ additionalContext: result.additionalContext })
      : "";
  }
  if (result.type === "mutate") {
    return kind === "pre_tool"
      ? JSON.stringify({ modifiedArgs: result.updatedInput })
      : "";
  }
  if (kind === "pre_tool") {
    return JSON.stringify({
      permissionDecision: "deny",
      permissionDecisionReason: result.reason,
    });
  }
  if (kind === "post_tool") {
    return JSON.stringify({ additionalContext: result.reason });
  }
  return JSON.stringify({ decision: "block", reason: result.reason });
}
