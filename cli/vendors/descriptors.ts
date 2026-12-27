import type { AgentVariant } from "../platform/agent-composer.js";
import type { CliVendor } from "../types/vendors.js";
import { OMA_CODE_SERVER, OMA_CODE_TOOLS } from "./oma-code.js";
import { SERENA_SEARCH_TOOLS } from "./serena.js";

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
  /**
   * What a role on this host needs to know beyond the shared execution policy
   * and result contract. It ends the spawn prompt and the role's agent file.
   */
  protocolNote?: string;
  /** What the agent file of a role says that the host lets write nothing. */
  readonlyNote?: string;
}

const DESKTOP_MCP_NOTE = `## Desktop MCP timeout recovery

When a long-lived Desktop MCP client is stuck, use the configured code-intelligence fallback in \`.agents/skills/_shared/core/code-intelligence.md\`; file-based state remains available. Repeated calls to the stuck client do not repair it. Report whether a full Desktop relaunch is needed; do not relaunch the app automatically.

\`oma doctor\` says what is wrong with the configured provider. Do not switch providers or initialize/index a repository as an implicit recovery step.`;

/**
 * The tools of each code-intelligence server: `all` for a host that knows no
 * wildcard for them, and `reading` for a reviewer, who gets no other MCP tool.
 */
const SERVER_TOOLS: Record<
  string,
  Record<"all" | "reading", readonly string[]>
> = {
  // crates/oma-code/src/offers.rs marks every tool `readOnlyHint`.
  [OMA_CODE_SERVER]: { all: OMA_CODE_TOOLS, reading: OMA_CODE_TOOLS },
  // Isolated reviewers only launch entirely read-only servers. Serena can edit.
  serena: { all: SERENA_SEARCH_TOOLS, reading: [] },
};

/** The tools of a code-intelligence server that change nothing, if any. */
export function readingTools(server: string): readonly string[] {
  return SERVER_TOOLS[server]?.reading ?? [];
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
      presetPinnedInherit: true,
      codeIntelligenceGrant: (server) => ({ tools: [`mcp__${server}__*`] }),
      subagents:
        "Same-vendor native dispatch via Claude Code Agent tool with `.claude/agents/{name}.md`; cross-vendor fallback via `oma agent spawn`",
    },
    codex: {
      presetPinnedInherit: true,
      subagents:
        "Same-vendor native dispatch via Codex custom agents in `.codex/agents/{name}.toml`; cross-vendor fallback via `oma agent spawn`. A native agent has your permissions: start a reviewer, who must not edit, with `oma agent spawn {agent} {prompt} {sessionId} --vendor codex --read-only`. A role file without `model` runs on your model: spawn `docs-curator` and `research-explorer` with the fastest model the spawn tool lists as available, and leave `model` unset otherwise. Never invent a model name. " +
        "When available, call `close_agent` after collecting the completed agent's result and finishing any follow-up with it.",
      protocolNote: `## User questions

Follow \`.agents/skills/_shared/core/clarification-protocol.md\`. Use an available asynchronous question tool when permitted; do not call Plan-only tools in other modes. A subagent reports missing information to its coordinator, who asks the user if needed.`,
    },
    cursor: {
      subagents:
        "Same-vendor native dispatch via the `Task` tool with `subagent_type: {name}` (roles in `.cursor/agents/`, for Grok Build 2 in `.grok/agents/`); cross-vendor fallback via `oma agent spawn`. " +
        "`qa-reviewer` and `research-explorer` in `.cursor/agents/` can write nothing: run `oma agent begin` for them before they start. When the answer comes, save its report in `.agents/results/`, write the JSON after `OMA_RESULT_JSON:` to the claim path, and run `oma agent finish`.",
      readonlyNote: `## Read-only result

You can write no file and change no state here. Write no report file and no claim, and do not run \`oma agent begin\` or \`oma agent finish\`. Answer with the report, and end with one line:

OMA_RESULT_JSON: {"status":"completed|partial|blocked|failed","changedFiles":[],"unresolved":[],"notes":[],"artifacts":[],"verificationSkipped":"specific explanation of the read-only inspection performed"}

\`unresolved\` lists what your work still lacks, and one entry there blocks the result. \`notes\` lists what else a person should know. The session that started you saves both and finishes the run.`,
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
      presetPinnedInherit: true,
      builtInVariant: {
        vendor: "qwen",
        destDir: ".qwen/agents",
        modelDefault: "inherit",
        toolsDefault: [],
        agents: {},
      },
      subagents:
        "Same-vendor native dispatch via Qwen Code subagents in `.qwen/agents/{name}.md`; cross-vendor fallback via `oma agent spawn`. A native agent has your permissions: start a reviewer, who must not edit, with `oma agent spawn {agent} {prompt} {sessionId} --vendor qwen --read-only`",
    },
    pi: {
      subagents:
        "pi has no native subagent API; use `oma agent spawn {agent} {prompt} {sessionId} --vendor pi` for CLI subprocess dispatch",
      protocolNote: `## Native tools

Use pi’s \`read\`, \`write\`, and \`edit\` tools for file operations in headless print mode (\`pi -p\`).`,
    },
    kilo: {
      frontmatter: OPENCODE_FRONTMATTER,
      subagents:
        "Same-vendor native dispatch via the Kilo `task` tool with `subagent_type: {agent-id}` (subagents in `.kilo/agents/{name}.md`); cross-vendor fallback via `oma agent spawn`",
      protocolNote: DESKTOP_MCP_NOTE,
    },
    antigravity: {
      subagents:
        "Same-vendor native dispatch via `invoke_subagent` tool (with `define_subagent` when needed) when using the session's model; `oma agent spawn ... --vendor antigravity --model-id <model>` (over `agy acp`) when pinning a model or dispatching cross-vendor",
      protocolNote: `## Headless dispatch

For agy subagents (\`oma agent spawn\` runs them over \`agy acp\`), ordinary stdout is not a durable completion record. Writable runs must produce the injected structured claim; read-only runs return the exact stdout JSON contract. Missing claims or failed checks cannot be reported as completed.`,
    },
    minimax: {
      subagents:
        "Same-vendor native dispatch via MiniMax Code's `task` tool (native subagents); oma has no `oma agent spawn` runtime for MiniMax yet, so cross-vendor roles run in the main session",
    },
    opencode: {
      frontmatter: OPENCODE_FRONTMATTER,
      protocolNote: DESKTOP_MCP_NOTE,
    },
    grok: {
      protocolNote: `## Native tools

Use the available file tools, and the shell tool for commands. Start subagents only when the active task authorizes delegation. Follow the project instructions loaded in the agent definition.`,
    },
    kimi: {
      protocolNote: `## Headless dispatch

Use the injected claim for writable \`kimi\` runs and the exact stdout JSON contract for read-only runs. A conversational stdout summary is not a completion record.`,
    },
    kiro: {
      protocolNote: `## Headless dispatch

For \`kiro-cli chat --no-interactive\`, use the injected claim for writable runs and the exact stdout JSON contract for read-only runs. Do not rely on a conversational stdout summary as completion evidence.`,
      codeIntelligenceGrant: (server) => ({
        tools: [`@${server}`],
        frontmatter: { includeMcpJson: true },
      }),
    },
    commandcode: {
      codeIntelligenceGrant: (server) => ({
        tools: (SERVER_TOOLS[server]?.all ?? []).map(
          (tool) => `mcp__${server}__${tool}`,
        ),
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
      builtInVariant: {
        vendor: "copilot",
        destDir: ".github/agents",
        modelDefault: "inherit",
        toolsDefault: [],
        agents: {},
      },
      protocolNote:
        "Custom agents live in `.github/agents/<name>.md` and skills in `.agents/skills/`. Repository instructions come from `AGENTS.md`; oma hooks are registered in `.github/hooks/oma.json`.",
    },
  };

export function vendorDescriptor(vendor: string): VendorDescriptor {
  return Object.hasOwn(VENDOR_DESCRIPTORS, vendor)
    ? (VENDOR_DESCRIPTORS[vendor as CliVendor] ?? {})
    : {};
}
