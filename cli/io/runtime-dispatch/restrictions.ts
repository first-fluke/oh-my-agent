import { splitArgs, type VendorConfig } from "../../platform/agent-config.js";
import { ConfigError } from "./config-error.js";

/** The permission a spawned agent runs with; the two restrictions exclude each other. */
export interface RestrictionOptions {
  /** Requires a built-in restriction or an explicit read_only_flag. */
  readOnly?: boolean;
  /** Approves file edits and nothing else. Requires a built-in edit-only mode
   * or an explicit edit_only_flag. */
  editOnly?: boolean;
  /** A reviewer's own options (see reviewer-launch.ts); they stand for
   * `readOnly` and are taken as they are. */
  restricted?: string[];
}

/** Flags that approve every tool call; no restricted launch carries one. */
const BLANKET_APPROVAL_FLAGS = new Set([
  "--yolo",
  "--trust-all-tools",
  "--force",
  "--dangerously-skip-permissions",
  "--dangerously-bypass-approvals-and-sandbox",
  "--full-auto",
  "--no-sandbox",
  "--auto",
  "--",
]);

/** Label of a Codex `sandbox_mode` override; no argument can spell it. */
const SANDBOX_MODE = "config:sandbox_mode";
const SANDBOX_FLAGS = ["--sandbox", "-s"];
const MODE_FLAGS = ["--permission-mode", "--approval-mode"];
const PI_MUTATING_TOOLS = ["edit", "write", "bash", "powershell"];

interface Restriction {
  name: string;
  option: "read_only_flag" | "edit_only_flag";
  /** The vendor's own restriction, used when `option` is not configured. */
  builtIn: Record<string, string[]>;
  /** Why a flag value undoes the restriction. */
  conflict(flag: string, value: string | undefined): string | false;
}

const READ_ONLY: Restriction = {
  name: "read-only",
  option: "read_only_flag",
  // For codex and claude only `oma skill eval` gets these: `oma agent spawn`
  // takes the tighter options of reviewer-launch.ts.
  builtIn: {
    codex: ["--sandbox", "read-only"],
    claude: ["--permission-mode", "plan"],
    pi: ["--exclude-tools", PI_MUTATING_TOOLS.join(",")],
  },
  conflict: (flag, value) =>
    ([...SANDBOX_FLAGS, SANDBOX_MODE].includes(flag) &&
      value !== "read-only" &&
      "configured sandbox is not read-only") ||
    (MODE_FLAGS.includes(flag) &&
      value !== "plan" &&
      "configured permission mode permits mutations"),
};

/**
 * The narrowest write-capable mode each CLI offers: file edits apply without a
 * prompt and no other tool is approved. Each entry was run against the
 * installed CLI with a prompt that writes one file with the edit tool and one
 * through a shell command (2026-11-16):
 *
 * - claude 2.1.325: the edit applied and the shell step was refused. The deny
 *   rule is required; `acceptEdits` alone ran the shell command. It is
 *   variadic: keep a flag after it so it cannot swallow a positional prompt.
 * - grok 1.0.77, agy 1.5.9, kiro-cli 3.2.1: the edit applied, shell refused.
 *   The agy driver applies the mode to the ACP session (session/set_mode) and
 *   denies the shell permission requests that still arrive.
 * - qwen 0.27.1: the edit applied, shell refused. Qwen resets the approval mode
 *   to `default` in a folder it does not trust, which removes the edit tools.
 * - codex 0.167.1: Codex has no tool-level rule. Shell commands run inside the
 *   workspace-write sandbox, so writes stay in the workspace and the network is
 *   off; the sandbox is the restriction.
 * - pi has no approval layer. Excluding its shell tools is the same mechanism
 *   as its read-only mode; it was not run here.
 *
 * cursor-agent 2026.11.13 is absent on purpose: with and without
 * `--sandbox enabled` the shell command ran when `--force` was omitted.
 * opencode, kilo, and kimi expose no per-invocation edit-only flag either.
 * Those vendors need an explicit `edit_only_flag`.
 */
const EDIT_ONLY: Restriction = {
  name: "edit-only",
  option: "edit_only_flag",
  builtIn: {
    claude: ["--disallowedTools", "Bash", "--permission-mode", "acceptEdits"],
    codex: ["--sandbox", "workspace-write"],
    grok: [
      "--permission-mode",
      "acceptEdits",
      "--allow",
      "Edit",
      "--allow",
      "Write",
    ],
    antigravity: ["--mode", "accept-edits"],
    qwen: ["--approval-mode", "auto-edit"],
    kiro: ["--trust-tools=fs_read,fs_write"],
    pi: ["--exclude-tools", "bash,powershell"],
  },
  conflict: (flag, value = "") =>
    [...SANDBOX_FLAGS, ...MODE_FLAGS, "--mode", SANDBOX_MODE].includes(flag) &&
    [
      "auto",
      "yolo",
      "dontAsk",
      "bypassPermissions",
      "danger-full-access",
    ].includes(value) &&
    `configured mode '${value}' approves more than edits`,
};

/** `--flag value` and `--flag=value` pairs, plus Codex `sandbox_mode` overrides. */
function flagValues(args: string[]): Array<[string, string | undefined]> {
  // splitArgs separates adjacent quoted segments (sandbox_mode="...").
  // Normalize quotes for validation without changing the emitted argv.
  const config = args.join(" ").replace(/["']/g, "");
  return [
    ...args.map((arg, index): [string, string | undefined] => {
      const equals = arg.indexOf("=");
      return equals === -1
        ? [arg, args[index + 1]]
        : [arg.slice(0, equals), arg.slice(equals + 1)];
    }),
    ...[...config.matchAll(/(?:^|[\s=]|-c)sandbox_mode\s*=\s*([^\s]+)/g)].map(
      (match): [string, string | undefined] => [SANDBOX_MODE, match[1]],
    ),
  ];
}

/**
 * The restriction argv for a read-only or edit-only launch, or null when the
 * launch keeps the vendor's auto-approve flag. Throws before any side effect
 * when the requested restriction cannot be enforced.
 *
 * A configured `read_only_flag` or `edit_only_flag` declares support in the
 * user's CLI or wrapper. OMA rejects missing, empty and known conflicting
 * flags, but does not probe the executable, and a vendor's own user-level
 * allow rules still apply on top.
 */
export function resolveRestrictionArgs(
  vendor: string,
  vendorConfig: VendorConfig,
  { readOnly, editOnly, restricted }: RestrictionOptions,
): string[] | null {
  if (readOnly && editOnly) {
    throw new ConfigError(
      "read-only and edit-only are mutually exclusive; choose one restriction.",
    );
  }
  if (!readOnly && !editOnly && !restricted) return null;
  const { name, option, builtIn, conflict } = editOnly ? EDIT_ONLY : READ_ONLY;
  const refuse = (reason: string): never => {
    throw new ConfigError(
      `${name} mode for vendor '${vendor}': ${reason}; refusing to launch.`,
    );
  };

  const configured = vendorConfig[option];
  const args =
    restricted ??
    (configured === undefined
      ? Object.hasOwn(builtIn, vendor) && builtIn[vendor]
      : splitArgs(configured));
  if (!args) {
    return refuse(`no built-in ${name} mode or ${option} is available`);
  }
  if (args.length === 0 || args.some((arg) => !arg.trim())) {
    refuse(`${option} must contain a non-empty restriction`);
  }
  const isolation = splitArgs(vendorConfig.isolation_flags ?? "");
  for (const source of restricted ? [isolation] : [args, isolation]) {
    for (const [flag, value] of flagValues(source)) {
      if (BLANKET_APPROVAL_FLAGS.has(flag)) {
        refuse("configured flags approve every tool call");
      }
      const reason = conflict(flag, value);
      if (reason) refuse(reason);
    }
  }
  if (readOnly && vendor === "pi") {
    // Pi's shells can mutate files even when edit/write are unavailable.
    // Check every exclusion, so a later occurrence cannot undo an earlier one.
    for (const [flag, value] of flagValues(args)) {
      if (flag !== "--exclude-tools" && flag !== "-xt") continue;
      const excluded = value?.split(",") ?? [];
      if (
        !excluded.includes("*") &&
        !PI_MUTATING_TOOLS.every((tool) => excluded.includes(tool))
      ) {
        refuse(`Pi must exclude ${PI_MUTATING_TOOLS.join(", ")}`);
      }
    }
  }
  return args;
}
