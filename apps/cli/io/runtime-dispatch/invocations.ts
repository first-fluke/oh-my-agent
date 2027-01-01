import { OPENCODE_FAMILY_HOSTS } from "../../../../packages/vendors/opencode-family.js";
import { splitArgs, type VendorConfig } from "../../platform/agent-config.js";
import { cursorCommand } from "../../vendors/cursor/command.js";
import { resolveCodexAutoApproveArgs } from "./codex-flags.js";
import {
  type RestrictionOptions,
  resolveRestrictionArgs,
} from "./restrictions.js";
import type { Invocation } from "./types.js";

export interface InvocationOptions extends RestrictionOptions {
  /** Absolute workspace path the agent must be able to write. Used by vendors
   * whose CLI confines writes to a trusted root unless granted explicitly
   * (antigravity/agy → `--add-dir`; codex derives its extra sandbox roots
   * from it). */
  workspace?: string;
}

/** The argv pieces a launch consists of; each CLI only puts them in order. */
interface Parts {
  config: VendorConfig;
  prompt: string;
  promptFlag: string | null;
  output: string[];
  model: string[];
  agent: string[];
  /** agy confines file writes to its own trusted root (~/.gemini/antigravity-cli)
   * unless the workspace is granted explicitly, so a subagent can exit 0 with
   * its artifacts outside the repo. */
  addDir: string[];
  workspace?: string;
  /** Read-only or edit-only argv; null when the launch is unrestricted. */
  restricted: string[] | null;
  /** The restriction, else the configured auto-approve flag, else `fallback`. */
  permission(fallback?: string): string[];
}
type ArgOrder = (parts: Parts) => string[];

const BINARY: Record<string, string> = {
  antigravity: "agy",
  kiro: "kiro-cli",
  opencode: OPENCODE_FAMILY_HOSTS.opencode.binary,
  kilo: OPENCODE_FAMILY_HOSTS.kilo.binary,
};

const programOf = (vendor: string, config: VendorConfig): string =>
  vendor === "cursor"
    ? cursorCommand(config.command).command
    : config.command || BINARY[vendor] || vendor;

const codexPermission = (p: Parts) => [
  ...(p.restricted ??
    resolveCodexAutoApproveArgs(p.config.auto_approve_flag, {
      workspace: p.workspace,
    })),
  // Codex gates every non-managed command hook behind a per-invocation trust
  // (TOFU) check: oma-installed .codex/hooks.json stays untrusted until the
  // user runs `/hooks`, and re-installs that change the command string silently
  // revert trust. oma-spawned subprocesses vet their own hook source. Verified
  // against codex 0.144.1: the flag runs an enabled hook whose trusted_hash is
  // stale; the BYPASS_HOOK_TRUST env var is NOT honored. Never written to user
  // config; hooks never enabled at all still require one manual review.
  "--dangerously-bypass-hook-trust",
];

const subcommand = (p: Parts) =>
  p.config.subcommand ? [p.config.subcommand] : [];

/** `-p` is boolean; the prompt is positional. https://cursor.com/docs/cli/using */
const cursor: ArgOrder = (p) => [
  ...cursorCommand(p.config.command).args,
  "-p",
  ...p.output,
  ...p.permission("--yolo"),
  "--trust",
  ...p.model,
  p.prompt,
];

/** `--no-interactive` is required for headless use. */
const kiro: ArgOrder = (p) => [
  "chat",
  "--no-interactive",
  ...p.permission("--trust-all-tools"),
  ...p.agent,
  ...p.model,
  p.prompt,
];

/**
 * CRITICAL: `-p` in opencode means `--password`, NOT prompt. The prompt MUST be
 * the trailing positional (`[message..]` in `opencode run --help`).
 */
const opencode =
  (autoApproveFlag: string): ArgOrder =>
  (p) => [
    "run",
    ...p.model,
    ...p.agent,
    "--dir",
    p.workspace ?? process.cwd(),
    ...(p.restricted ?? [autoApproveFlag]),
    p.prompt,
  ];

/** CLIs whose argv differs from the generic shape. */
const EXTERNAL: Record<string, ArgOrder> = {
  cursor,
  kiro,
  opencode: opencode(OPENCODE_FAMILY_HOSTS.opencode.autoApproveFlag),
  kilo: opencode(OPENCODE_FAMILY_HOSTS.kilo.autoApproveFlag),
  grok: (p) => [...p.permission("--yolo"), ...p.model, "-p", p.prompt],
  // `--yolo`/`--auto` are mutually exclusive with `-p`, which already approves
  // tool calls. Read-only needs a wrapper restriction in read_only_flag.
  kimi: (p) => [...p.model, ...(p.restricted ?? []), "-p", p.prompt],
  // pi has no permission sandbox or auto-approve flag: tools run unprompted.
  pi: (p) => ["-p", ...(p.restricted ?? []), ...p.model, p.prompt],
};

const DEFAULT_AUTO_APPROVE: Record<string, string> = {
  qwen: "--yolo",
  antigravity: "--dangerously-skip-permissions",
};

const generic =
  (vendor: string): ArgOrder =>
  (p) => {
    // The ACP driver (agy-acp.ts) reads the prompt from a print-mode prompt
    // flag; a trailing positional would reach `agy acp`.
    const flag = vendor === "antigravity" ? p.promptFlag || "-p" : p.promptFlag;
    return [
      ...subcommand(p),
      ...p.output,
      ...p.model,
      ...(vendor === "antigravity" ? p.addDir : []),
      ...splitArgs(p.config.isolation_flags ?? ""),
      ...(vendor === "codex"
        ? codexPermission(p)
        : p.permission(DEFAULT_AUTO_APPROVE[vendor])),
      ...(flag ? [flag, p.prompt] : [p.prompt]),
    ];
  };

/**
 * Launches from a session of the same vendor. Vendors absent here (pi, qwen, …)
 * always run as an external subprocess. `mention` CLIs select the role through
 * an `@<agent>` line in the prompt.
 */
export const NATIVE_DISPATCH: Record<
  string,
  { reason: string; mention?: boolean; args: ArgOrder }
> = {
  antigravity: {
    reason: "same-vendor Antigravity (agy) runtime detected",
    mention: true,
    args: (p) => [
      ...p.permission(DEFAULT_AUTO_APPROVE.antigravity),
      ...p.model,
      ...p.addDir,
      "-p",
      p.prompt,
    ],
  },
  claude: {
    reason: "same-vendor Claude runtime detected",
    args: (p) => [
      ...p.agent,
      ...p.output,
      ...p.model,
      ...p.permission(),
      "-p",
      p.prompt,
    ],
  },
  codex: {
    reason: "same-vendor Codex runtime detected",
    mention: true,
    args: (p) => [
      ...subcommand(p),
      ...p.output.slice(0, 1),
      ...p.model,
      ...codexPermission(p),
      p.prompt,
    ],
  },
  cursor: {
    reason: "same-vendor Cursor agent CLI (--print)",
    mention: true,
    args: cursor,
  },
  kiro: { reason: "same-vendor Kiro CLI (--no-interactive)", args: kiro },
};

function partsOf(
  vendor: string,
  config: VendorConfig,
  prompt: string,
  promptFlag: string | null,
  agentId: string | undefined,
  options: InvocationOptions,
): Parts {
  const { workspace } = options;
  const restricted = resolveRestrictionArgs(vendor, config, options);
  const pair = (flag?: string, value?: string) =>
    flag && value ? [flag, value] : [];
  const modelFlag =
    config.model_flag ||
    (Object.hasOwn(OPENCODE_FAMILY_HOSTS, vendor) ? "-m" : undefined);
  return {
    config,
    prompt,
    promptFlag,
    workspace,
    restricted,
    output: config.output_format_flag
      ? config.output_format
        ? [config.output_format_flag, config.output_format]
        : [config.output_format_flag]
      : [],
    model: pair(modelFlag, config.default_model),
    agent: pair("--agent", agentId),
    addDir: pair("--add-dir", workspace),
    permission: (fallback) =>
      restricted ??
      [config.auto_approve_flag || fallback].filter(
        (flag) => flag !== undefined,
      ),
  };
}

/** The subprocess launch of a spawned agent on any vendor's CLI. */
export function buildExternalInvocation(
  vendor: string,
  vendorConfig: VendorConfig,
  promptFlag: string | null,
  promptContent: string,
  agentId?: string,
  options: InvocationOptions = {},
): Invocation {
  const parts = partsOf(
    vendor,
    vendorConfig,
    promptContent,
    promptFlag,
    agentId,
    options,
  );
  const dedicated = Object.hasOwn(EXTERNAL, vendor) && EXTERNAL[vendor];
  return {
    command: programOf(vendor, vendorConfig),
    args: (dedicated || generic(vendor))(parts),
    env: {
      ...process.env,
      ...(dedicated ? {} : isolationEnv(vendorConfig.isolation_env)),
    },
  };
}

/** The launch for a vendor in NATIVE_DISPATCH, from that vendor's own session. */
export function buildNativeInvocation(
  vendor: string,
  agentId: string,
  promptContent: string,
  vendorConfig: VendorConfig,
  options: InvocationOptions = {},
): Invocation {
  const native = NATIVE_DISPATCH[vendor];
  if (!native) throw new Error(`No native dispatch for vendor '${vendor}'`);
  const prompt = native.mention
    ? `@${agentId}\n\n${promptContent}`
    : promptContent;
  return {
    command: programOf(vendor, vendorConfig),
    args: native.args(
      partsOf(vendor, vendorConfig, prompt, null, agentId, options),
    ),
    env: { ...process.env },
  };
}

/** `KEY=value` from the vendor config, with `$$` replaced by OMA's PID. */
function isolationEnv(setting = ""): NodeJS.ProcessEnv {
  const [, key, value] = /^([^=]+)=(.+)$/s.exec(setting) ?? [];
  if (!key || !value) return {};
  if (isSafeIsolationEnvKey(key))
    return { [key]: value.replace("$$", String(process.pid)) };
  console.warn(
    `[agent-spawn] isolation_env key '${key}' can hijack process loading; skipped.`,
  );
  return {};
}

// isolation_env comes from user-editable oma-config.yaml. Loader/interpreter
// hijack variables must never be injected into trusted vendor CLI processes.
const DANGEROUS_ENV_KEY_RE =
  /^(PATH|LD_[A-Z_]+|DYLD_[A-Z_]+|PYTHONPATH|PYTHONSTARTUP|NODE_OPTIONS|NODE_PATH|BUN_INSTALL|PERL5LIB|RUBYLIB|IFS|ENV|BASH_ENV|SHELL)$/i;

export function isSafeIsolationEnvKey(key: string): boolean {
  return (
    /^[A-Za-z_][A-Za-z0-9_]*$/.test(key) && !DANGEROUS_ENV_KEY_RE.test(key)
  );
}
