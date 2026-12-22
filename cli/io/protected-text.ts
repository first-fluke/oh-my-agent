import type { Invocation } from "./runtime-dispatch.js";

export interface ProtectedTextCapability {
  supported: boolean;
  profile?: "claude-text-v1";
  reason?: string;
}

/** Capability describes an implemented profile; runtime/protocol failure is fatal. */
export function getProtectedTextCapability(
  vendor: string,
): ProtectedTextCapability {
  if (vendor === "claude")
    return { supported: true, profile: "claude-text-v1" };
  return {
    supported: false,
    reason: `Protected text dispatch is unavailable for ${vendor}: no verified tool-free transport is implemented.`,
  };
}

export interface ProtectedTextInvocation extends Invocation {
  input: string;
  outputKind: "vendor-envelope";
  protectedProfile: NonNullable<ProtectedTextCapability["profile"]>;
}

/** Keep only the listed `<flag> <value>` pairs of a planned invocation. */
export function selectedArgs(args: string[], flags: string[]): string[] {
  const selected: string[] = [];
  for (let index = 0; index < args.length; index++) {
    if (flags.includes(args[index] as string) && args[index + 1]) {
      selected.push(args[index] as string, args[++index] as string);
    }
  }
  return selected;
}

/** Rebuild from permitted model settings; never forward personas, hooks, or tool flags. */
export function protectTextInvocation(
  invocation: Invocation,
  vendor: string,
  prompt: string,
): ProtectedTextInvocation {
  const capability = getProtectedTextCapability(vendor);
  if (!capability.supported || !capability.profile)
    throw new Error(capability.reason);
  return {
    command: invocation.command,
    args: [
      "--print",
      ...selectedArgs(invocation.args, [
        "--model",
        "--effort",
        "--fallback-model",
      ]),
      "--safe-mode",
      "--restricted",
      "--strict-mcp-config",
      "--mcp-config",
      '{"mcpServers":{}}',
      "--disable-slash-commands",
      "--tools",
      "",
      "--no-session-persistence",
      "--output-format",
      "json",
    ],
    env: {
      ...invocation.env,
      OMA_NO_AGENTMEMORY: "1",
      CLAUDE_CODE_SAFE_MODE: "1",
    },
    input: prompt,
    outputKind: "vendor-envelope",
    protectedProfile: capability.profile,
  };
}
