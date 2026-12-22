import * as fs from "node:fs";
import { homedir } from "node:os";
import * as path from "node:path";
import * as p from "@clack/prompts";
import pc from "picocolors";
import {
  CLI_SKILLS_DIR,
  INSTALLED_SKILLS_DIR,
  SHIPPED_DEFINITIONS,
} from "../../constants/index.js";
import { agentMemoryServicePath } from "../../platform/agentmemory/service-files.js";
import { uninstallAgentMemoryService } from "../../platform/agentmemory-service.js";
import { findHostWiring } from "../../platform/host-wiring.js";
import {
  getInstallRoot,
  safeGetInstallMode,
} from "../../platform/install-context.js";
import {
  readManagedSkills,
  SKILL_OWNERSHIP_PATH,
} from "../../platform/managed-skill-ownership.js";
import {
  daemonGcServicePath,
  removeSerenaDaemonGcService,
} from "../../platform/serena-daemon-gc-service.js";
import { serenaReaperServicePath } from "../../platform/serena-reaper/service-files.js";
import { uninstallSerenaReaperService } from "../../platform/serena-reaper-service.js";
import { vendorSkillsDir } from "../../platform/skills-installer/vendor-dirs.js";
import type { CliTool } from "../../types/index.js";
import { atomicWriteFileSync } from "../../utils/safe-write.js";
import { removeInstalledCommandCodeStatusline } from "../../vendors/commandcode/statusline.js";
import { minimaxHome } from "../../vendors/minimax/auth.js";
import { removeMiniMaxHooks } from "../../vendors/minimax/hooks.js";
import { removeInstalledMiniMaxStatusline } from "../../vendors/minimax/statusline.js";
import { hasQoderHooks, removeQoderHooks } from "../../vendors/qoder/hooks.js";

export type UninstallOptions = {
  target?: "project" | "grok-bot";
  workflowsDir?: string;
  yes?: boolean;
  dryRun?: boolean;
  global?: boolean;
};

export type RemovalEntry = {
  path: string;
  kind: "dir" | "file" | "symlink";
  reason: string;
  removeIfEmpty?: boolean;
  /** The file belongs to the user: write this instead of deleting it. */
  content?: string;
  /** Stops the running service before its file goes. */
  unload?: () => unknown;
};

/**
 * Files that are user-owned and must never be deleted.
 * Returned in the "preserved" section of the preview.
 */
const OMA_CONFIG_CUE = "oma-config.cue";
const OMA_CONFIG_YAML = "oma-config.yaml";
const MCP_JSON = "mcp.json";
const OMA_GENERATED_MARKER = "<!-- oma:generated -->";

/**
 * Detect the kind of a filesystem entry.
 * Returns null when the path does not exist.
 */
function detectKind(entryPath: string): "dir" | "file" | "symlink" | null {
  try {
    const stat = fs.lstatSync(entryPath);
    if (stat.isSymbolicLink()) return "symlink";
    if (stat.isDirectory()) return "dir";
    return "file";
  } catch {
    return null;
  }
}

/**
 * Returns true when the file at `filePath` contains the oma:generated marker.
 */
function hasOmaMarker(filePath: string): boolean {
  try {
    const content = fs.readFileSync(filePath, "utf-8");
    return content.includes(OMA_GENERATED_MARKER);
  } catch {
    return false;
  }
}

/**
 * Returns true when `entryPath` is a vendor workflow entry: a real directory
 * whose `SKILL.md` is a symlink resolving into `.agents/workflows/` (created by
 * `createVendorWorkflowSymlinks`). Only the link is owned; the directory can
 * contain user-authored files.
 */
function isWorkflowSymlinkDir(entryPath: string, installRoot: string): boolean {
  const skillFile = path.join(entryPath, "SKILL.md");
  try {
    if (!fs.lstatSync(skillFile).isSymbolicLink()) return false;
    const target = fs.realpathSync(skillFile);
    const workflowsDir = fs.realpathSync(
      path.join(installRoot, ".agents", "workflows"),
    );
    return (
      target === workflowsDir || target.startsWith(workflowsDir + path.sep)
    );
  } catch {
    return false;
  }
}

/**
 * Returns true when `entryPath` is itself a symlink resolving directly into
 * `.agents/workflows/` (created by `installZcodeWorkflowCommands`). These are
 * the flat `.zcode/commands/<name>.md` workflow links — oma-owned, not
 * user-authored.
 */
function isWorkflowSymlinkFile(
  entryPath: string,
  installRoot: string,
): boolean {
  try {
    if (!fs.lstatSync(entryPath).isSymbolicLink()) return false;
    const target = fs.realpathSync(entryPath);
    const workflowsDir = fs.realpathSync(
      path.join(installRoot, ".agents", "workflows"),
    );
    return path.dirname(target) === workflowsDir;
  } catch {
    return false;
  }
}

/**
 * Returns true when the symlink at `entryPath` resolves into THIS install's
 * `.agents/` tree. Vendor skill dirs that live under HOME (requiresHomeConsent
 * vendors, or any dir shared between installs) can contain symlinks created by
 * a global install or by another project's install — those must be preserved.
 * Dangling symlinks fall back to lexical resolution of the raw link target so
 * a half-removed install can still be cleaned up.
 */
function symlinkTargetsInstall(
  entryPath: string,
  installRoot: string,
  managedSkills: ReadonlySet<string>,
): boolean {
  try {
    const raw = fs.readlinkSync(entryPath);
    const lexical = path.resolve(path.dirname(entryPath), raw);

    let target = lexical;
    try {
      target = fs.realpathSync(lexical);
    } catch {
      // Dangling link — keep the lexical resolution.
    }

    let agentsDir = path.resolve(installRoot, ".agents");
    try {
      agentsDir = fs.realpathSync(agentsDir);
    } catch {
      // `.agents/` already gone — compare lexically.
    }

    const skillRoot = path.join(agentsDir, "skills");
    if (target.startsWith(skillRoot + path.sep)) {
      return managedSkills.has(
        path.relative(skillRoot, target).split(path.sep)[0] ?? "",
      );
    }
    return target === agentsDir || target.startsWith(agentsDir + path.sep);
  } catch {
    return false;
  }
}

/**
 * Scan a directory for child entries. Returns an empty array when the directory
 * does not exist or cannot be read.
 */
function listDir(dir: string): fs.Dirent[] {
  try {
    return fs.readdirSync(dir, { withFileTypes: true });
  } catch {
    return [];
  }
}

/**
 * Build the full removal plan for an oma installation rooted at `installRoot`.
 *
 * Returns:
 *   omaOwned  — entries that oma created and can safely be removed
 *   userOwned — entries the user may have authored; shown in preview but never deleted
 */
export function buildRemovalPlan(installRoot: string): {
  omaOwned: RemovalEntry[];
  userOwned: RemovalEntry[];
} {
  const omaOwned: RemovalEntry[] = [];
  const userOwned: RemovalEntry[] = [];
  const managedSkills = readManagedSkills(installRoot);
  const nativeRoot =
    safeGetInstallMode() === "global" ? homedir() : installRoot;
  const ownershipPath = path.join(installRoot, SKILL_OWNERSHIP_PATH);
  if (detectKind(ownershipPath) === "file")
    omaOwned.push({
      path: ownershipPath,
      kind: "file",
      reason: "oma skill ownership metadata",
    });

  // ── SSOT directories ──────────────────────────────────────────────────────

  // .agents/skills/*  — individual skill directories created by installSkill
  // plus oma-managed files like _version.json (install metadata, written by
  // saveLocalVersion) and _shared/ (vendor-agnostic shared assets).
  const skillsDir = path.join(installRoot, INSTALLED_SKILLS_DIR);
  for (const entry of listDir(skillsDir)) {
    const entryPath = path.join(skillsDir, entry.name);
    const kind = detectKind(entryPath);
    if (kind === null) continue;
    if (entry.name !== "_version.json" && !managedSkills.has(entry.name)) {
      userOwned.push({
        path: entryPath,
        kind,
        reason: "skill without oma ownership evidence",
      });
      continue;
    }

    let reason: string;
    if (entry.name === "_version.json") {
      reason = "oma install metadata (saveLocalVersion)";
    } else if (entry.name === "_shared") {
      reason = "shared assets (installShared)";
    } else {
      reason = "skill directory (installSkill)";
    }

    omaOwned.push({ path: entryPath, kind, reason });
  }

  // Definitions oma ships. Update replaces these names every time, so they are
  // oma's; any other file in the folder is the user's own.
  for (const [kind, shipped] of Object.entries(SHIPPED_DEFINITIONS)) {
    const dir = path.join(installRoot, ".agents", kind);
    if (detectKind(dir) !== "dir") continue;
    let userEntries = 0;
    for (const { name } of listDir(dir)) {
      const entryPath = path.join(dir, name);
      const entryKind = detectKind(entryPath);
      if (entryKind === null) continue;
      if (shipped.includes(name)) {
        omaOwned.push({ path: entryPath, kind: entryKind, reason: kind });
      } else {
        userEntries++;
        userOwned.push({
          path: entryPath,
          kind: entryKind,
          reason: "not shipped by oma",
        });
      }
    }
    if (userEntries === 0)
      omaOwned.push({ path: dir, kind: "dir", reason: kind });
  }

  // .agents/config/ — full directory
  const configDir = path.join(installRoot, ".agents", "config");
  if (detectKind(configDir) === "dir") {
    omaOwned.push({
      path: configDir,
      kind: "dir",
      reason: "created by installConfigs",
    });
  }

  // Install metadata now lives inside `_version.json` (skills/_version.json),
  // which is removed as part of the `.agents/skills/` directory deletion.
  // No separate archive needed.

  // ── User-owned SSOT files (preserved) ────────────────────────────────────

  const omaConfigCuePath = path.join(installRoot, ".agents", OMA_CONFIG_CUE);
  if (detectKind(omaConfigCuePath) !== null) {
    userOwned.push({
      path: omaConfigCuePath,
      kind: "file",
      reason: "user preferences",
    });
  }

  const omaConfigPath = path.join(installRoot, ".agents", OMA_CONFIG_YAML);
  if (detectKind(omaConfigPath) !== null) {
    userOwned.push({
      path: omaConfigPath,
      kind: "file",
      reason: "user preferences",
    });
  }

  const mcpJsonPath = path.join(installRoot, ".agents", MCP_JSON);
  if (detectKind(mcpJsonPath) !== null) {
    userOwned.push({
      path: mcpJsonPath,
      kind: "file",
      reason: "may contain user MCP servers",
    });
  }

  // ── Vendor skill directories ──────────────────────────────────────────────

  if (safeGetInstallMode() === "global") {
    const discoveryDir = path.join(nativeRoot, ".agents", "skills");
    for (const entry of listDir(discoveryDir)) {
      const entryPath = path.join(discoveryDir, entry.name);
      if (
        detectKind(entryPath) === "symlink" &&
        symlinkTargetsInstall(entryPath, installRoot, managedSkills)
      ) {
        omaOwned.push({
          path: entryPath,
          kind: "symlink",
          reason: "global common skill discovery link",
        });
      }
    }
  }

  for (const vendor of Object.keys(CLI_SKILLS_DIR) as CliTool[]) {
    // Canonical mode-aware resolver: requiresHomeConsent vendors (hermes,
    // antigravity, kimi) always live under HOME, matching where
    // createVendorSymlinks actually wrote them (previously this loop
    // re-derived the path by hand and missed those in project mode).
    const scanDir = vendorSkillsDir(vendor, installRoot);

    for (const entry of listDir(scanDir)) {
      const entryPath = path.join(scanDir, entry.name);
      const kind = detectKind(entryPath);
      if (kind === null) continue;

      if (kind === "symlink") {
        if (symlinkTargetsInstall(entryPath, installRoot, managedSkills)) {
          omaOwned.push({
            path: entryPath,
            kind: "symlink",
            reason: `created by createVendorSymlinks (${vendor})`,
          });
        } else {
          userOwned.push({
            path: entryPath,
            kind: "symlink",
            reason: "symlink to another install",
          });
        }
      } else if (
        kind === "dir" &&
        isWorkflowSymlinkDir(entryPath, installRoot)
      ) {
        omaOwned.push({
          path: path.join(entryPath, "SKILL.md"),
          kind: "symlink",
          reason: `created by createVendorWorkflowSymlinks (${vendor})`,
        });
        const hasUserContent = listDir(entryPath).some(
          (child) => child.name !== "SKILL.md",
        );
        if (hasUserContent) {
          userOwned.push({
            path: entryPath,
            kind: "dir",
            reason: "user-authored workflow content",
          });
        } else {
          omaOwned.push({
            path: entryPath,
            kind: "dir",
            reason: `workflow directory, if empty (${vendor})`,
            removeIfEmpty: true,
          });
        }
      } else {
        // Real directory or file — user authored
        userOwned.push({
          path: entryPath,
          kind,
          reason: "user-authored skill",
        });
      }
    }
  }

  // ── Workflow prompts — only oma-generated ones ───────────────────────────

  for (const dir of [".github/prompts", ".pi/prompts", ".pi/agent/prompts"]) {
    const promptsDir = path.join(nativeRoot, dir);
    for (const entry of listDir(promptsDir)) {
      if (!entry.isFile() || !entry.name.endsWith(".md")) continue;
      const entryPath = path.join(promptsDir, entry.name);
      if (hasOmaMarker(entryPath)) {
        omaOwned.push({
          path: entryPath,
          kind: "file",
          reason: "generated workflow prompt (oma:generated)",
        });
      }
    }
  }

  // ── .zcode/commands/*.md — only oma-owned workflow symlinks ──────────────

  const zcodeCommandsDir = path.join(nativeRoot, ".zcode", "commands");
  for (const entry of listDir(zcodeCommandsDir)) {
    if (!entry.isSymbolicLink() || !entry.name.endsWith(".md")) continue;
    const entryPath = path.join(zcodeCommandsDir, entry.name);
    if (isWorkflowSymlinkFile(entryPath, installRoot)) {
      omaOwned.push({
        path: entryPath,
        kind: "symlink",
        reason: "created by installZcodeWorkflowCommands",
      });
    }
  }

  // ── Hooks, plugins, agents and MCP entries in the hosts ──────────────────

  const global = safeGetInstallMode() === "global";
  const wiring = findHostWiring(installRoot, nativeRoot, global);
  omaOwned.push(...wiring.found);
  for (const kept of wiring.kept) {
    userOwned.push({
      path: kept,
      kind: "dir",
      reason: "holds changed or unrecorded files",
    });
  }
  if (global) omaOwned.push(...sharedServices());

  return { omaOwned, userOwned };
}

/** Installed background services. Every project on the machine uses them. */
function sharedServices(): RemovalEntry[] {
  const home = homedir();
  const services = [
    {
      reason: "AgentMemory service",
      path: agentMemoryServicePath(home, process.platform),
      unload: () => uninstallAgentMemoryService(),
    },
    {
      reason: "Serena cleanup timer",
      path: daemonGcServicePath(home, process.platform),
      unload: () => removeSerenaDaemonGcService(),
    },
    {
      reason: "Serena reaper",
      path: serenaReaperServicePath(home, process.platform),
      unload: () => uninstallSerenaReaperService(),
    },
  ];
  return services.flatMap(({ path: file, ...service }) =>
    file && detectKind(file) === "file"
      ? [{ ...service, path: file, kind: "file" as const }]
      : [],
  );
}

/**
 * Format an absolute path for display, replacing the installRoot prefix with
 * a short alias so the output is readable on any machine.
 */
function displayPath(entryPath: string, installRoot: string): string {
  const rel = path.relative(installRoot, entryPath);
  if (!rel.startsWith("..") && !path.isAbsolute(rel)) {
    return path.join("<root>", rel);
  }

  // Outside the install root (home-consent vendor dirs in project mode).
  const home = homedir();
  if (entryPath === home || entryPath.startsWith(home + path.sep)) {
    return path.join("~", path.relative(home, entryPath));
  }
  return entryPath;
}

/**
 * Render the dry-run preview in a two-section `p.note(...)` block.
 */
function renderPreview(
  omaOwned: RemovalEntry[],
  userOwned: RemovalEntry[],
  installRoot: string,
): void {
  const omaLines =
    omaOwned.length === 0
      ? [pc.dim("  (nothing to remove)")]
      : omaOwned.map(
          (e) =>
            `  ${e.content === undefined ? pc.red("✗") : pc.yellow("~")} ${displayPath(e.path, installRoot).padEnd(55)} ${pc.dim(`(${e.kind}, ${e.reason})`)}`,
        );

  const userLines =
    userOwned.length === 0
      ? [pc.dim("  (none)")]
      : userOwned.map(
          (e) =>
            `  ${pc.green("✓")} ${displayPath(e.path, installRoot).padEnd(55)} ${pc.dim(`(${e.reason})`)}`,
        );

  const content = [
    pc.bold(
      "The following oma-owned entries will be removed (~ keeps the file and removes only oma's part):",
    ),
    ...omaLines,
    "",
    pc.bold("The following user-owned entries will be preserved:"),
    ...userLines,
  ].join("\n");

  p.note(content, "Uninstall preview");
}

/**
 * Perform the actual removal of oma-owned entries.
 *
 * Order: symlinks first (no directory-not-empty issues), then files, then
 * directories bottom-up (deepest path first so parents are removed last).
 */
function applyRemoval(omaOwned: RemovalEntry[]): void {
  // Symlinks first
  for (const entry of omaOwned) {
    if (entry.kind !== "symlink") continue;
    try {
      fs.unlinkSync(entry.path);
    } catch {
      // best-effort
    }
  }

  // Plain files
  for (const entry of omaOwned) {
    if (entry.kind !== "file") continue;
    try {
      entry.unload?.();
      if (entry.content === undefined) fs.unlinkSync(entry.path);
      else atomicWriteFileSync(entry.path, entry.content);
    } catch {
      // best-effort
    }
  }

  // Directories: sort by depth descending so children are removed before parents
  const dirs = omaOwned
    .filter((e) => e.kind === "dir")
    .sort(
      (a, b) => b.path.split(path.sep).length - a.path.split(path.sep).length,
    );

  for (const entry of dirs) {
    try {
      if (entry.removeIfEmpty) {
        fs.rmdirSync(entry.path);
      } else {
        fs.rmSync(entry.path, { recursive: true, force: true });
      }
    } catch {
      // best-effort
    }
  }
}

/**
 * Main entry point for `oma uninstall`.
 */
export async function uninstall(options: UninstallOptions = {}): Promise<void> {
  if (options.target === "grok-bot") {
    const { uninstallGrokBot } = await import("./grok-bot.js");
    await uninstallGrokBot(options);
    return;
  }
  if (options.workflowsDir !== undefined) {
    throw new Error("--workflows-dir requires --target grok-bot");
  }
  const installRoot = getInstallRoot();
  const explicitYes = options.yes === true || process.env.OMA_YES === "1";
  const isCi = process.env.CI === "true" || process.env.CI === "1";

  // Uninstall is destructive: CI is not consent. A dry-run stays allowed, but
  // a real removal requires --yes (or OMA_YES=1) even in CI.
  if (isCi && !explicitYes && !options.dryRun) {
    p.cancel(
      "Refusing to uninstall in CI without --yes. Re-run with `oma uninstall --yes` to confirm.",
    );
    process.exitCode = 1;
    return;
  }

  const isNonInteractive = explicitYes || isCi;

  const { omaOwned, userOwned } = buildRemovalPlan(installRoot);
  const qoderUserScope = safeGetInstallMode() === "global";
  const qoderInstalled = hasQoderHooks(installRoot, qoderUserScope);
  if (qoderInstalled)
    p.log.info(
      "Remove OMA Qoder hooks and HUD in the active scope; custom hooks, settings and global approval/trust choices are preserved.",
    );

  // Always show preview (dry-run exits here; real run shows then confirms)
  renderPreview(omaOwned, userOwned, installRoot);

  if (options.dryRun) {
    p.outro(pc.yellow("Dry-run — no files were changed."));
    return;
  }

  if (omaOwned.length === 0 && !qoderInstalled) {
    p.outro(pc.dim("Nothing to remove."));
    return;
  }

  // Confirm unless --yes / non-interactive
  if (!isNonInteractive) {
    const confirmed = await p.confirm({
      message: `Remove ${omaOwned.length} oma-owned entries from ${installRoot}?`,
      initialValue: false,
    });

    if (p.isCancel(confirmed) || !confirmed) {
      p.cancel("Uninstall cancelled.");
      return;
    }
  }

  // Remove oma-owned entries (install metadata lives inside
  // skills/_version.json which gets removed with the rest of the SSOT)
  applyRemoval(omaOwned);
  try {
    removeQoderHooks(installRoot, qoderUserScope);
  } catch {
    p.log.warn(
      "Could not remove OMA Qoder wiring; its settings and files were preserved where removal was unsafe.",
    );
  }

  // Revert the Command Code status line only when oma seeded it and the user
  // never customized it (the on-disk key is deep-equal to the oma seed). A
  // user-owned or modified statusline is preserved. Best-effort: a parse or IO
  // issue must not fail the uninstall.
  try {
    const ccStatusline = removeInstalledCommandCodeStatusline();
    if (ccStatusline.changed) {
      console.log(
        pc.green("Reverted the oma-seeded Command Code status line."),
      );
    }
  } catch {
    // statusline revert is best-effort; the file/parse guards already no-op.
  }

  // Revert MiniMax Code wiring in both scopes. Only oma-owned hook groups and
  // the generated wrapper are removed from `.minimax/hooks.json` (project) and
  // `<dataDir>/hooks.json` (user); the profile status line is reverted only
  // when it still runs the oma HUD. A custom HUD, user hooks, a wrapper oma did
  // not write and every other key are preserved. Both scopes are attempted
  // because a project install can be followed by a global one. Best-effort: a
  // parse or IO issue must not fail the uninstall.
  try {
    const projectHooks = removeMiniMaxHooks(installRoot);
    if (projectHooks.changed) {
      console.log(
        pc.green("Removed the oma MiniMax Code hooks (project scope)."),
      );
    }
    const userHooks = removeMiniMaxHooks(minimaxHome(), { userScope: true });
    if (userHooks.changed) {
      console.log(pc.green("Removed the oma MiniMax Code hooks (user scope)."));
    }
    const minimaxHud = removeInstalledMiniMaxStatusline(minimaxHome());
    if (minimaxHud.changed) {
      console.log(pc.green("Reverted the oma MiniMax Code status line."));
    }
  } catch {
    // MiniMax revert is best-effort; the file/parse guards already no-op.
  }

  const shared = safeGetInstallMode() === "global" ? [] : sharedServices();
  if (shared.length > 0) {
    p.log.info(
      `Kept for your other projects: ${shared.map((service) => service.reason).join(", ")}. Remove them with \`oma uninstall --global\`.`,
    );
  }

  p.outro(pc.green("Uninstall complete. User-owned files were preserved."));
}
