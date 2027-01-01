import type { CliTool, CliVendor } from "../types/index.js";
import { AGENTS_SKILLS_DIR } from "./paths.js";

export const REPO = "first-fluke/oh-my-agent";
export const INSTALLED_SKILLS_DIR = AGENTS_SKILLS_DIR;

/**
 * Canonical vendor set: host LLM CLIs that have both a type identity and a
 * hook-detection identity in this codebase. Single source of truth consumed
 * by validators, registries, doc-merging loops in apps/cli/, and the derived
 * `VendorType` in `apps/cli/types/vendors.ts`. NOTE: cursor is included here
 * because it has hook detection, rules generation, and CLI binary identity,
 * even though it lacks a full runtime adapter under `apps/cli/vendors/cursor/`.
 * Sites that require a fully implemented runtime (doctor probe, agent
 * review, native dispatch) keep their own narrower lists.
 */
export const VENDORS = [
  "antigravity",
  "claude",
  "codex",
  "commandcode",
  "copilot",
  "cursor",
  "grok",
  "kimi",
  "kiro",
  "minimax",
  "qoder",
  "qwen",
] as const;

/**
 * Vendors whose hooks load as in-process extensions rather than settings-file
 * hook registrations. These are deliberately kept OUT of `VENDORS` (and thus
 * out of `VendorType`, `HOOK_VENDORS`, and the `installHooksFromVariant` path):
 * their install is forked to a dedicated composer.
 *
 * `pi` (Earendil pi-coding-agent) auto-discovers `.pi/extensions/*​/index.ts`
 * and dispatches `pi.on(event, handler)`; `installPiExtension` writes that
 * bridge. See `apps/cli/platform/pi-extension-composer.ts`.
 *
 * `opencode` (Sst opencode) is also a pi-class in-process plugin vendor. Its
 * hooks are loaded as extensions rather than settings-file registrations, so it
 * receives its own dedicated install path and is excluded from `VENDORS`,
 * `HOOK_VENDORS`, and `installHooksFromVariant`.
 *
 * `kilo` (Kilo Code CLI) is an opencode fork that keeps opencode's plugin,
 * agent, MCP and `run` contracts under `.kilo/` / `kilo.json`. It shares
 * opencode's composer through the host table in `packages/vendors/opencode-family.ts`.
 */
export const EXTENSION_VENDORS = ["pi", "opencode", "kilo"] as const;
export type ExtensionVendor = (typeof EXTENSION_VENDORS)[number];

/**
 * Vendors that only receive skill installs (no hook detection, no runtime
 * adapter). Source of truth for the `InstallOnlyVendor` type and the
 * install-only tail of `ALL_CLI_VENDORS` / `CliTool`.
 *
 * Copilot moved to `VENDORS`: Copilot CLI reads custom agents from
 * `.github/agents/` and hooks from `.github/hooks/*.json`, so it now receives
 * the same agent/hook projection as the other hook vendors.
 */
export const INSTALL_ONLY_VENDORS = ["hermes"] as const;

/**
 * Vendors that need no files of their own from oma: they find the skills and
 * workflows in the shared folder. Source of truth for the `SharedOnlyVendor`
 * type and the tail of `ALL_CLI_VENDORS` / `CliVendor`.
 *
 * `zcode` (Z.ai ZCode) reads `.agents/skills` and `~/.agents/skills` beside
 * `.zcode/skills` and lists every skill in its `/` menu. It gets MCP servers
 * only (`apps/cli/vendors/host-settings.ts`).
 */
export const SHARED_ONLY_VENDORS = ["zcode"] as const;
export type SharedOnlyVendor = (typeof SHARED_ONLY_VENDORS)[number];

/**
 * Hook vendors that have no skill-symlink target (no `CLI_SKILLS_DIR`
 * entry). Excluded from `CliTool` via type-level `Exclude`.
 */
export const NO_SKILL_VENDORS = ["grok"] as const;

/**
 * Every vendor oma can link — the runtime enumeration of {@link CliVendor}.
 * Sorted alphabetically for deterministic output where consumers iterate.
 *
 * This must cover all four arms of `CliVendor`. `EXTENSION_VENDORS` is kept out
 * of `VENDORS` because its install is forked to a dedicated composer, not
 * because it is optional — omitting it here silently dropped pi and opencode
 * from `readVendorsFromConfig`'s fallback, so a config with no `vendors:` block
 * never linked them and `AGENTS.md` lost pi's subagent and hook instructions.
 */
export const ALL_CLI_VENDORS: CliVendor[] = [
  ...VENDORS,
  ...EXTENSION_VENDORS,
  ...INSTALL_ONLY_VENDORS,
  ...SHARED_ONLY_VENDORS,
].sort() as CliVendor[];

/**
 * The hosts whose hooks and roles a selection needs. Grok Build 2 replaces the
 * terminal program of Cursor: it reads rules, skills and MCP servers from
 * `.cursor/` too, but hooks and roles only from `.grok/`.
 */
export function hookAndRoleHosts<T extends CliVendor>(
  vendors: readonly T[],
): (T | "grok")[] {
  const hosts = new Set<T | "grok">(vendors);
  if (vendors.some((vendor) => vendor === "cursor")) hosts.add("grok");
  return [...hosts];
}

export interface SkillTargetSpec {
  /** Relative path under the install root when mode === "project". */
  projectPath: string;
  /** Relative path under the install root when mode === "global". */
  homePath: string;
  /**
   * When true, this folder lies in HOME even in project mode. Callers must
   * obtain explicit user consent before they write into it.
   */
  requiresHomeConsent?: boolean;
  /**
   * When true, this vendor is shown in the install prompt but NOT selected
   * by default. Users must explicitly opt in.
   */
  optIn?: boolean;
  /**
   * Every program that reads this folder reads `.agents/skills` (project) and
   * `~/.agents/skills` (user) as well, so oma puts nothing here and only takes
   * away what it once wrote.
   */
  native?: boolean;
}

/** A vendor whose skill folder has the same path in the project and in HOME. */
const skillsAt = (
  path: string,
  options: Omit<SkillTargetSpec, "projectPath" | "homePath"> = {},
): SkillTargetSpec => ({ projectPath: path, homePath: path, ...options });

export const CLI_SKILLS_DIR: Record<CliTool, SkillTargetSpec> & {
  opencode: SkillTargetSpec;
} = {
  // Only the CLI reads this folder. The IDE knows `.agents/skills` alone.
  antigravity: skillsAt(".gemini/antigravity-cli/skills", {
    requiresHomeConsent: true,
    native: true,
  }),
  // Claude Code reads its own folders only.
  claude: skillsAt(".claude/skills"),
  codex: skillsAt(".codex/skills", { native: true }),
  commandcode: skillsAt(".commandcode/skills", { optIn: true, native: true }),
  copilot: {
    projectPath: ".github/skills",
    homePath: ".copilot/skills",
    native: true,
  },
  cursor: skillsAt(".cursor/skills", { native: true }),
  // Hermes reads the shared folder only when its own settings name it.
  hermes: skillsAt(".hermes/skills/oma", { requiresHomeConsent: true }),
  // Kimi's hooks are global-only (~/.kimi-code/config.toml), so selecting it
  // always entails a HOME write. (MCP stays project-scoped: platform/host-mcp.ts.)
  kimi: skillsAt(".kimi-code/skills", {
    requiresHomeConsent: true,
    optIn: true,
    native: true,
  }),
  // The CLI reads the shared folder, but the documents of the IDE name only
  // this one.
  kiro: skillsAt(".kiro/skills", { optIn: true }),
  minimax: skillsAt(".minimax/skills", { optIn: true, native: true }),
  opencode: skillsAt(".opencode/skills", { native: true }),
  qoder: skillsAt(".qoder/skills", { optIn: true, native: true }),
  qwen: skillsAt(".qwen/skills", { native: true }),
};
