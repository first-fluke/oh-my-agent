import type { CliVendor } from "../types/vendors.js";
import { OMA_SERENA_TOOLS } from "./serena.js";

export interface CodeIntelligenceGrant {
  /** Entries appended to the role's tool allowlist. */
  tools: string[];
  /** Frontmatter the host needs to expose the server or deny its tools. */
  frontmatter: Record<string, unknown>;
}

export type CodeIntelligenceGrantFn = (server: string) => CodeIntelligenceGrant;

export interface NativeAgentVariantFallback {
  vendor: CliVendor;
  destDir: string;
  modelDefault: string;
  effortDefault?: string;
  maxTurnsDefault?: number;
  toolsDefault: string[] | string;
  protocolPath: string;
  agents: Record<string, Record<string, unknown>>;
}

export type HookSettingsStyle =
  "standard" | "copilot" | "grok" | "qoder" | "skip-settings-merge";

export interface VendorAdapterDescriptor {
  agent: {
    toolMapping: Record<string, string>;
    allowedFrontmatter: readonly string[] | null;
    supportsSkillsFrontmatter: boolean;
    presetPinnedInherit: boolean;
    nativeVariantFallback: NativeAgentVariantFallback | null;
    codeIntelligenceGrant: CodeIntelligenceGrantFn | null;
  };
  hooks: {
    settingsStyle: HookSettingsStyle;
    flatHookEntries?: boolean;
  };
  docs: {
    targetFile?: "AGENTS.md";
    subagentSpawnInstruction?: string;
  };
}

const OPENCODE_ALLOWED_FRONTMATTER = [
  "name",
  "description",
  "mode",
  "model",
  "variant",
  "temperature",
  "tools",
  "permission",
] as const;

const QWEN_NATIVE_VARIANT: NativeAgentVariantFallback = {
  vendor: "qwen",
  destDir: ".qwen/agents",
  modelDefault: "inherit",
  toolsDefault: [],
  protocolPath: ".agents/skills/_shared/runtime/execution-protocols/qwen.md",
  agents: {},
};

const COPILOT_NATIVE_VARIANT: NativeAgentVariantFallback = {
  vendor: "copilot",
  destDir: ".github/agents",
  modelDefault: "inherit",
  toolsDefault: [],
  protocolPath: ".agents/skills/_shared/runtime/execution-protocols/copilot.md",
  agents: {},
};

/**
 * Unified per-vendor adapter registry consumed by agent-composer,
 * hooks-composer, and rules generation. Every `CliVendor` in
 * `ALL_CLI_VENDORS` must have an entry here.
 *
 * Key order for `AGENTS.md`-sharing vendors (`claude`, `codex`, `cursor`,
 * `qwen`, `pi`, `kilo`, `antigravity`) is preserved as the canonical rendering
 * order in merged documentation blocks.
 */
export const VENDOR_ADAPTER_DESCRIPTORS: Record<
  CliVendor,
  VendorAdapterDescriptor
> = {
  claude: {
    agent: {
      toolMapping: {
        read: "Read",
        write: "Write",
        edit: "Edit",
        bash: "Bash",
        grep: "Grep",
        glob: "Glob",
      },
      allowedFrontmatter: [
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
      supportsSkillsFrontmatter: true,
      presetPinnedInherit: false,
      nativeVariantFallback: null,
      codeIntelligenceGrant: (server) => ({
        tools: [`mcp__${server}__*`],
        frontmatter: {},
      }),
    },
    hooks: {
      settingsStyle: "standard",
    },
    docs: {
      targetFile: "AGENTS.md",
      subagentSpawnInstruction:
        "Same-vendor native dispatch via Claude Code Agent tool with `.claude/agents/{name}.md`; cross-vendor fallback via `oma agent spawn`",
    },
  },
  codex: {
    agent: {
      toolMapping: {},
      allowedFrontmatter: [
        "name",
        "description",
        "model",
        "model_reasoning_effort",
      ],
      supportsSkillsFrontmatter: true,
      presetPinnedInherit: true,
      nativeVariantFallback: null,
      codeIntelligenceGrant: null,
    },
    hooks: {
      settingsStyle: "standard",
    },
    docs: {
      targetFile: "AGENTS.md",
      subagentSpawnInstruction:
        "Same-vendor native dispatch via Codex custom agents in `.codex/agents/{name}.toml`; cross-vendor fallback via `oma agent spawn`. A role file without `model` runs on your model: spawn `docs-curator` and `research-explorer` with the fastest model the spawn tool lists as available, and leave `model` unset otherwise. Never invent a model name. " +
        "When available, call `close_agent` after collecting the completed agent's result and finishing any follow-up with it.",
    },
  },
  cursor: {
    agent: {
      toolMapping: {
        read: "read_file",
        write: "write_file",
        edit: "replace",
        bash: "run_shell_command",
        grep: "grep_search",
        glob: "glob",
      },
      allowedFrontmatter: null,
      supportsSkillsFrontmatter: true,
      presetPinnedInherit: false,
      nativeVariantFallback: null,
      codeIntelligenceGrant: null,
    },
    hooks: {
      settingsStyle: "standard",
      flatHookEntries: true,
    },
    docs: {
      targetFile: "AGENTS.md",
      subagentSpawnInstruction: "`@agent-name` (defined in `.cursor/agents/`)",
    },
  },
  qoder: {
    agent: {
      toolMapping: {
        read: "Read",
        write: "Write",
        edit: "Edit",
        bash: "Bash",
        grep: "Grep",
        glob: "Glob",
      },
      allowedFrontmatter: null,
      supportsSkillsFrontmatter: true,
      presetPinnedInherit: false,
      nativeVariantFallback: null,
      codeIntelligenceGrant: null,
    },
    hooks: { settingsStyle: "qoder" },
    docs: {
      targetFile: "AGENTS.md",
      subagentSpawnInstruction:
        "Use Qoder's native Agent tool for same-vendor subagents; cross-vendor fallback via `oma agent spawn`",
    },
  },
  qwen: {
    agent: {
      toolMapping: {
        read: "read_file",
        write: "write_file",
        edit: "edit",
        bash: "run_shell_command",
        grep: "grep_search",
        glob: "glob",
      },
      allowedFrontmatter: [
        "name",
        "description",
        "model",
        "tools",
        "approvalMode",
        "maxTurns",
      ],
      supportsSkillsFrontmatter: false,
      presetPinnedInherit: true,
      nativeVariantFallback: QWEN_NATIVE_VARIANT,
      codeIntelligenceGrant: null,
    },
    hooks: {
      settingsStyle: "standard",
    },
    docs: {
      targetFile: "AGENTS.md",
      subagentSpawnInstruction:
        "Same-vendor native dispatch via Qwen Code subagents in `.qwen/agents/{name}.md`; cross-vendor fallback via `oma agent spawn`",
    },
  },
  pi: {
    agent: {
      toolMapping: {},
      allowedFrontmatter: null,
      supportsSkillsFrontmatter: true,
      presetPinnedInherit: false,
      nativeVariantFallback: null,
      codeIntelligenceGrant: null,
    },
    hooks: {
      settingsStyle: "standard",
    },
    docs: {
      targetFile: "AGENTS.md",
      subagentSpawnInstruction:
        "pi has no native subagent API; use `oma agent spawn {agent} {prompt} {sessionId} --vendor pi` for CLI subprocess dispatch",
    },
  },
  kilo: {
    agent: {
      toolMapping: {},
      allowedFrontmatter: OPENCODE_ALLOWED_FRONTMATTER,
      supportsSkillsFrontmatter: false,
      presetPinnedInherit: false,
      nativeVariantFallback: null,
      codeIntelligenceGrant: null,
    },
    hooks: {
      settingsStyle: "standard",
    },
    docs: {
      targetFile: "AGENTS.md",
      subagentSpawnInstruction:
        "Same-vendor native dispatch via the Kilo `task` tool with `subagent_type: {agent-id}` (subagents in `.kilo/agents/{name}.md`); cross-vendor fallback via `oma agent spawn`",
    },
  },
  antigravity: {
    agent: {
      toolMapping: {},
      allowedFrontmatter: ["name", "description", "model"],
      supportsSkillsFrontmatter: true,
      presetPinnedInherit: false,
      nativeVariantFallback: null,
      codeIntelligenceGrant: null,
    },
    hooks: {
      settingsStyle: "standard",
    },
    docs: {
      targetFile: "AGENTS.md",
      subagentSpawnInstruction:
        "Same-vendor native dispatch via `invoke_subagent` tool (with `define_subagent` when needed) when using the session's model; `oma agent spawn ... --vendor antigravity --model-id <model>` (over `agy acp`) when pinning a model or dispatching cross-vendor",
    },
  },
  grok: {
    agent: {
      toolMapping: {
        read: "read_file",
        write: "write_file",
        edit: "search_replace",
        bash: "run_terminal_cmd",
        grep: "grep",
        glob: "list_dir",
        ask: "ask_user",
      },
      allowedFrontmatter: null,
      supportsSkillsFrontmatter: true,
      presetPinnedInherit: false,
      nativeVariantFallback: null,
      codeIntelligenceGrant: null,
    },
    hooks: {
      settingsStyle: "grok",
    },
    docs: {},
  },
  kimi: {
    agent: {
      toolMapping: {},
      allowedFrontmatter: null,
      supportsSkillsFrontmatter: true,
      presetPinnedInherit: false,
      nativeVariantFallback: null,
      codeIntelligenceGrant: null,
    },
    hooks: {
      settingsStyle: "standard",
    },
    docs: {},
  },
  kiro: {
    agent: {
      toolMapping: {},
      allowedFrontmatter: null,
      supportsSkillsFrontmatter: true,
      presetPinnedInherit: false,
      nativeVariantFallback: null,
      codeIntelligenceGrant: (server) => ({
        tools: [`@${server}`],
        frontmatter: { includeMcpJson: true },
      }),
    },
    hooks: {
      settingsStyle: "skip-settings-merge",
    },
    docs: {},
  },
  commandcode: {
    agent: {
      toolMapping: {},
      allowedFrontmatter: null,
      supportsSkillsFrontmatter: true,
      presetPinnedInherit: false,
      nativeVariantFallback: null,
      codeIntelligenceGrant: (server) => ({
        tools:
          server === "serena"
            ? OMA_SERENA_TOOLS.map((tool) => `mcp__serena__${tool}`)
            : [],
        frontmatter: {},
      }),
    },
    hooks: {
      settingsStyle: "standard",
    },
    docs: {},
  },
  minimax: {
    agent: {
      // No generated agent files: MiniMax Code has no documented
      // project-level agent directory, so `agents.dir` is null.
      toolMapping: {},
      allowedFrontmatter: null,
      supportsSkillsFrontmatter: true,
      presetPinnedInherit: false,
      nativeVariantFallback: null,
      codeIntelligenceGrant: null,
    },
    hooks: {
      // `.minimax/hooks.json` uses the Claude-style nested group shape; the
      // dedicated installer (vendors/minimax/hooks.ts) owns the write because
      // of MiniMax's 10s handler timeout cap and its scope semantics.
      settingsStyle: "standard",
    },
    docs: {
      targetFile: "AGENTS.md",
      subagentSpawnInstruction:
        "Same-vendor native dispatch via MiniMax Code's `task` tool (native subagents); oma has no `oma agent spawn` runtime for MiniMax yet, so cross-vendor roles run in the main session",
    },
  },
  copilot: {
    agent: {
      toolMapping: {
        read: "read",
        write: "edit",
        edit: "edit",
        bash: "execute",
        grep: "search",
        glob: "search",
      },
      allowedFrontmatter: [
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
      supportsSkillsFrontmatter: false,
      presetPinnedInherit: false,
      nativeVariantFallback: COPILOT_NATIVE_VARIANT,
      codeIntelligenceGrant: null,
    },
    hooks: {
      settingsStyle: "copilot",
    },
    docs: {},
  },
  opencode: {
    agent: {
      toolMapping: {},
      allowedFrontmatter: OPENCODE_ALLOWED_FRONTMATTER,
      supportsSkillsFrontmatter: false,
      presetPinnedInherit: false,
      nativeVariantFallback: null,
      codeIntelligenceGrant: null,
    },
    hooks: {
      settingsStyle: "standard",
    },
    docs: {},
  },
  hermes: {
    agent: {
      toolMapping: {},
      allowedFrontmatter: null,
      supportsSkillsFrontmatter: true,
      presetPinnedInherit: false,
      nativeVariantFallback: null,
      codeIntelligenceGrant: null,
    },
    hooks: {
      settingsStyle: "standard",
    },
    docs: {},
  },
  zcode: {
    agent: {
      toolMapping: {},
      allowedFrontmatter: null,
      supportsSkillsFrontmatter: true,
      presetPinnedInherit: false,
      nativeVariantFallback: null,
      codeIntelligenceGrant: null,
    },
    hooks: {
      settingsStyle: "standard",
    },
    docs: {},
  },
};

export function getVendorDescriptor(
  vendor: string,
): VendorAdapterDescriptor | undefined {
  return Object.hasOwn(VENDOR_ADAPTER_DESCRIPTORS, vendor)
    ? VENDOR_ADAPTER_DESCRIPTORS[vendor as CliVendor]
    : undefined;
}

/** Ordered list of vendors that declare a managed doc target file (e.g. AGENTS.md). */
export const DOC_VENDOR_ORDER: readonly CliVendor[] = (
  Object.keys(VENDOR_ADAPTER_DESCRIPTORS) as CliVendor[]
).filter((vendor) =>
  Boolean(VENDOR_ADAPTER_DESCRIPTORS[vendor].docs.targetFile),
);
