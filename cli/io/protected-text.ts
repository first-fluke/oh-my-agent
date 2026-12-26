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

/** Change files and run commands in `dir`. */
export interface WorkAccess {
  dir: string;
  /** Folders that the commands must not read; `dir` may lie in one of them. */
  closed: string[];
  /** The agents that the process may start, as the JSON of `--agents`. */
  agents?: string;
}

/**
 * What a protected process may do besides answering: nothing, open the files of
 * its working directory, or work there. Its file tools reach nothing outside.
 */
export type ProtectedAccess = "none" | "read" | WorkAccess;

function claudeToolArgs(access: ProtectedAccess): string[] {
  if (access === "none") return ["--tools", ""];
  if (access === "read") return ["--tools", "Read,Grep,Glob"];
  const settings = {
    // Nobody can answer a prompt, and the sandbox holds every command.
    permissions: { allow: ["Bash"] },
    sandbox: {
      enabled: true,
      failIfUnavailable: true,
      allowUnsandboxedCommands: false,
      filesystem: { denyRead: access.closed, allowRead: [access.dir] },
      network: { allowLocalBinding: true },
    },
  };
  return [
    "--tools",
    `Read,Grep,Glob,Edit,Write,Bash${access.agents ? ",Agent" : ""}`,
    ...(access.agents ? ["--agents", access.agents] : []),
    "--permission-mode",
    "acceptEdits",
    "--permission-prompts",
    "none",
    "--settings",
    JSON.stringify(settings),
  ];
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
  access: ProtectedAccess = "none",
): ProtectedTextInvocation {
  const capability = getProtectedTextCapability(vendor);
  if (!capability.supported || !capability.profile)
    throw new Error(capability.reason);
  // Safe mode would hide the agents that are handed over, too. Without it, no
  // settings source keeps the instruction files and other agents out.
  const startsAgents = typeof access === "object" && access.agents;
  return {
    command: invocation.command,
    args: [
      "--print",
      ...selectedArgs(invocation.args, [
        "--model",
        "--effort",
        "--fallback-model",
      ]),
      ...(startsAgents ? ["--setting-sources", ""] : ["--safe-mode"]),
      "--restricted",
      "--strict-mcp-config",
      "--mcp-config",
      '{"mcpServers":{}}',
      "--disable-slash-commands",
      ...claudeToolArgs(access),
      "--no-session-persistence",
      "--output-format",
      "json",
    ],
    env: {
      ...invocation.env,
      OMA_NO_AGENTMEMORY: "1",
      ...(startsAgents ? {} : { CLAUDE_CODE_SAFE_MODE: "1" }),
    },
    input: prompt,
    outputKind: "vendor-envelope",
    protectedProfile: capability.profile,
  };
}
