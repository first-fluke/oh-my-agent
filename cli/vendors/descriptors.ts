import type { AgentVariant } from "../platform/agent-composer.js";
import type { CliVendor } from "../types/vendors.js";
import { OMA_SERENA_TOOLS } from "./serena.js";

/** Tools and frontmatter that give a role the code-intelligence server. */
export interface CodeIntelligenceGrant {
  /** Entries appended to the role's tool allowlist. */
  tools: string[];
  /** Frontmatter the host needs to expose the server or deny its tools. */
  frontmatter?: Record<string, unknown>;
}

/** What oma has to know about a host beyond its variant files. */
export interface VendorDescriptor {
  /** Frontmatter the host accepts in an agent file. Absent: anything. */
  frontmatter?: readonly string[];
  /** Host names of the abstract tools in a hand-written agent file. */
  toolMapping?: Readonly<Record<string, string>>;
  /**
   * The host's variant inherits the session model, but a pinned preset still
   * routes each role to its own model.
   */
  presetPinnedInherit?: boolean;
  /** Used when the project has no variant file for the host. */
  builtInVariant?: AgentVariant;
  codeIntelligenceGrant?: (server: string) => CodeIntelligenceGrant;
  /**
   * How the host starts subagents, for the OMA block in AGENTS.md. Set for
   * every host that reads that file.
   */
  subagents?: string;
}

const OPENCODE_FRONTMATTER = [
  "name",
  "description",
  "mode",
  "model",
  "variant",
  "temperature",
  "tools",
  "permission",
];

/**
 * Hosts that differ from the defaults. The key order of the hosts with
 * `subagents` is the order in which AGENTS.md lists them.
 */
export const VENDOR_DESCRIPTORS: Partial<Record<CliVendor, VendorDescriptor>> =
  {
    claude: {
      frontmatter: [
        "name",
        "description",
        "tools",
        "disallowedTools",
        "model",
        "maxTurns",
        "skills",
        "memory",
        "permissionMode",
      ],
      toolMapping: {
        read: "Read",
        write: "Write",
        edit: "Edit",
        bash: "Bash",
        grep: "Grep",
        glob: "Glob",
      },
      codeIntelligenceGrant: (server) => ({ tools: [`mcp__${server}__*`] }),
      subagents:
        "Same-vendor native dispatch via Claude Code Agent tool with `.claude/agents/{name}.md`; cross-vendor fallback via `oma agent spawn`",
    },
    codex: {
      presetPinnedInherit: true,
      subagents:
        "Same-vendor native dispatch via Codex custom agents in `.codex/agents/{name}.toml`; cross-vendor fallback via `oma agent spawn`. A role file without `model` runs on your model: spawn `docs-curator` and `research-explorer` with the fastest model the spawn tool lists as available, and leave `model` unset otherwise. Never invent a model name. " +
        "When available, call `close_agent` after collecting the completed agent's result and finishing any follow-up with it.",
    },
    cursor: {
      toolMapping: {
        read: "read_file",
        write: "write_file",
        edit: "replace",
        bash: "run_shell_command",
        grep: "grep_search",
        glob: "glob",
      },
      subagents: "`@agent-name` (defined in `.cursor/agents/`)",
    },
    qoder: {
      subagents:
        "Use Qoder's native Agent tool for same-vendor subagents; cross-vendor fallback via `oma agent spawn`",
    },
    qwen: {
      frontmatter: [
        "name",
        "description",
        "model",
        "tools",
        "approvalMode",
        "maxTurns",
      ],
      toolMapping: {
        read: "read_file",
        write: "write_file",
        edit: "edit",
        bash: "run_shell_command",
        grep: "grep_search",
        glob: "glob",
      },
      presetPinnedInherit: true,
      builtInVariant: {
        vendor: "qwen",
        destDir: ".qwen/agents",
        modelDefault: "inherit",
        toolsDefault: [],
        protocolPath:
          ".agents/skills/_shared/runtime/execution-protocols/qwen.md",
        agents: {},
      },
      subagents:
        "Same-vendor native dispatch via Qwen Code subagents in `.qwen/agents/{name}.md`; cross-vendor fallback via `oma agent spawn`",
    },
    pi: {
      subagents:
        "pi has no native subagent API; use `oma agent spawn {agent} {prompt} {sessionId} --vendor pi` for CLI subprocess dispatch",
    },
    kilo: {
      frontmatter: OPENCODE_FRONTMATTER,
      subagents:
        "Same-vendor native dispatch via the Kilo `task` tool with `subagent_type: {agent-id}` (subagents in `.kilo/agents/{name}.md`); cross-vendor fallback via `oma agent spawn`",
    },
    antigravity: {
      subagents:
        "Same-vendor native dispatch via `invoke_subagent` tool (with `define_subagent` when needed) when using the session's model; `oma agent spawn ... --vendor antigravity --model-id <model>` (over `agy acp`) when pinning a model or dispatching cross-vendor",
    },
    minimax: {
      subagents:
        "Same-vendor native dispatch via MiniMax Code's `task` tool (native subagents); oma has no `oma agent spawn` runtime for MiniMax yet, so cross-vendor roles run in the main session",
    },
    opencode: {
      frontmatter: OPENCODE_FRONTMATTER,
    },
    grok: {
      toolMapping: {
        read: "read_file",
        write: "write_file",
        edit: "search_replace",
        bash: "run_terminal_cmd",
        grep: "grep",
        glob: "list_dir",
        ask: "ask_user",
      },
    },
    kiro: {
      codeIntelligenceGrant: (server) => ({
        tools: [`@${server}`],
        frontmatter: { includeMcpJson: true },
      }),
    },
    commandcode: {
      codeIntelligenceGrant: (server) => ({
        tools:
          server === "serena"
            ? OMA_SERENA_TOOLS.map((tool) => `mcp__serena__${tool}`)
            : [],
      }),
    },
    copilot: {
      frontmatter: [
        "name",
        "description",
        "tools",
        "model",
        "user-invocable",
        "include-custom-instructions",
        "disable-model-invocation",
        "mcp-servers",
        "metadata",
        "target",
      ],
      toolMapping: {
        read: "read",
        write: "edit",
        edit: "edit",
        bash: "execute",
        grep: "search",
        glob: "search",
      },
      builtInVariant: {
        vendor: "copilot",
        destDir: ".github/agents",
        modelDefault: "inherit",
        toolsDefault: [],
        protocolPath:
          ".agents/skills/_shared/runtime/execution-protocols/copilot.md",
        agents: {},
      },
    },
  };

export function vendorDescriptor(vendor: string): VendorDescriptor {
  return Object.hasOwn(VENDOR_DESCRIPTORS, vendor)
    ? (VENDOR_DESCRIPTORS[vendor as CliVendor] ?? {})
    : {};
}
