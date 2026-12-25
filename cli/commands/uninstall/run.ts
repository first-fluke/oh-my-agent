import * as fs from "node:fs";
import { homedir } from "node:os";
import * as path from "node:path";
import * as p from "@clack/prompts";
import pc from "picocolors";
import {
  CLI_SKILLS_DIR,
  INSTALLED_SKILLS_DIR,
  SHIPPED_DEFINITIONS,
  SHIPPED_WORKFLOWS,
} from "../../constants/index.js";
import { AGENT_OUTPUT_DIRS } from "../../io/agent-output.js";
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
  HOST_FOLDERS_PATH,
  hostLayouts,
  otherHostFolders,
} from "../../platform/other-host-folders.js";
import { serenaTimers } from "../../platform/serena-retirement.js";
import { findHostEntries } from "../../platform/skills-installer/host-entries.js";
import { vendorSkillsDir } from "../../platform/skills-installer/vendor-dirs.js";
import { VendorLinks } from "../../platform/skills-installer/vendor-links.js";
import type { CliTool } from "../../types/index.js";
import { displayPath } from "../../utils/display-path.js";
import {
  type FolderHost,
  hostFolder,
  hostPath,
} from "../../utils/host-folder.js";
import { installCommand } from "../../utils/install-mode-text.js";
import { omaHome } from "../../utils/oma-home.js";
import { atomicWriteFileSync } from "../../utils/safe-write.js";
import { removeInstalledCommandCodeStatusline } from "../../vendors/commandcode/statusline.js";
import { removeMiniMaxHooks } from "../../vendors/minimax/hooks.js";
import { removeInstalledMiniMaxStatusline } from "../../vendors/minimax/statusline.js";
import { hasQoderHooks, removeQoderHooks } from "../../vendors/qoder/hooks.js";

export type UninstallOptions = {
  target?: "project" | "grok-bot";
  workflowsDir?: string;
  yes?: boolean;
  dryRun?: boolean;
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

/** The kind of a filesystem entry, or null when nothing is there. */
function detectKind(entryPath: string): RemovalEntry["kind"] | null {
  try {
    const stat = fs.lstatSync(entryPath);
    if (stat.isSymbolicLink()) return "symlink";
    return stat.isDirectory() ? "dir" : "file";
  } catch {
    return null;
  }
}

/** Written by a release that did not add a checksum yet. */
function isOldPrompt(file: string): boolean {
  try {
    const text = fs.readFileSync(file, "utf-8");
    return (
      text.includes("<!-- oma:generated -->") &&
      !text.includes("<!-- oma:wrapper-sha256=")
    );
  } catch {
    return false;
  }
}

function listDir(dir: string): string[] {
  try {
    return fs.readdirSync(dir);
  } catch {
    return [];
  }
}

/**
 * What `oma uninstall` removes from an installation at `installRoot`, and what
 * it shows but never deletes because the user may have written it. A global one
 * goes from every folder of a host that it can have filled: the shared files
 * that open there go away with it.
 */
export function buildRemovalPlan(installRoot: string): {
  omaOwned: RemovalEntry[];
  userOwned: RemovalEntry[];
} {
  const omaOwned: RemovalEntry[] = [];
  const userOwned: RemovalEntry[] = [];
  const global = safeGetInstallMode() === "global";
  const nativeRoot = global ? homedir() : installRoot;
  const layouts = hostLayouts(installRoot);
  const agents = (...parts: string[]) =>
    path.join(installRoot, ".agents", ...parts);
  // Two layouts share the folders of the hosts that have only one.
  const listed = new Set<string>();
  const push = (list: RemovalEntry[], entry: RemovalEntry): void => {
    if (listed.has(entry.path)) return;
    listed.add(entry.path);
    list.push(entry);
  };
  const add = (list: RemovalEntry[], file: string, reason: string): void => {
    const kind = detectKind(file);
    if (kind) push(list, { path: file, kind, reason });
  };

  // ── .agents/ ─────────────────────────────────────────────────────────────
  // Skills carry an ownership record. For the other definitions, update
  // replaces the shipped names every time, so those are oma's; any other file
  // in the folder is the user's own.
  const managedSkills = readManagedSkills(installRoot);
  add(omaOwned, path.join(installRoot, SKILL_OWNERSHIP_PATH), "skill record");
  add(omaOwned, path.join(installRoot, HOST_FOLDERS_PATH), "folder record");
  const skillsDir = path.join(installRoot, INSTALLED_SKILLS_DIR);
  const links = new VendorLinks(installRoot);
  const isWorkflowLink = (name: string) =>
    links.isWorkflowLink(skillsDir, name);
  const isWorkflow = (name: string) => links.isWorkflow(skillsDir, name);
  const shippedWorkflowSet = new Set(SHIPPED_WORKFLOWS);
  for (const name of listDir(skillsDir)) {
    if (isWorkflowLink(name)) continue;
    if (isWorkflow(name)) {
      const owned = shippedWorkflowSet.has(name);
      add(owned ? omaOwned : userOwned, path.join(skillsDir, name), "workflow");
      continue;
    }
    const owned = name === "_version.json" || managedSkills.has(name);
    add(owned ? omaOwned : userOwned, path.join(skillsDir, name), "skill");
  }
  const definitions: Record<string, readonly string[]> = {
    ...SHIPPED_DEFINITIONS,
    // Legacy `.agents/workflows/` from pre-Stage-2A installs.
    workflows: SHIPPED_WORKFLOWS.flatMap((name) => [`${name}.md`, name]),
  };
  for (const [kind, shipped] of Object.entries(definitions)) {
    if (detectKind(agents(kind)) !== "dir") continue;
    const names = listDir(agents(kind));
    for (const name of names)
      add(
        shipped.includes(name) ? omaOwned : userOwned,
        agents(kind, name),
        kind,
      );
    if (names.every((name) => shipped.includes(name)))
      add(omaOwned, agents(kind), kind);
  }
  add(omaOwned, agents("config"), "retired config folder");
  // Link makes these two. What an agent wrote in them stays.
  for (const dir of AGENT_OUTPUT_DIRS) {
    const folder = path.join(installRoot, dir);
    if (
      detectKind(folder) === "dir" &&
      listDir(folder).every((name) => `${dir}/${name}` === SKILL_OWNERSHIP_PATH)
    )
      omaOwned.push({
        path: folder,
        kind: "dir",
        reason: "folder, if empty",
        removeIfEmpty: true,
      });
  }
  for (const name of ["oma-config.cue", "oma-config.yaml", "mcp.json"])
    add(userOwned, agents(name), "your settings");

  // ── Skills and workflows in the shared folder and in those of the hosts ──
  const entries = layouts
    .flatMap((folders) => findHostEntries(installRoot, folders))
    .filter(({ target }) => {
      const skill = /^\.agents\/skills\/([^/]+)/.exec(target)?.[1];
      return (
        !skill ||
        managedSkills.has(skill) ||
        isWorkflowLink(skill) ||
        (isWorkflow(skill) && shippedWorkflowSet.has(skill))
      );
    });
  for (const { path: file, target } of entries)
    add(omaOwned, file, `opens ${target}`);
  // A prompt with a checksum that is not among them was changed by the user.
  const promptDirs = layouts.flatMap((folders) =>
    [".github/prompts", ".pi/prompts", ".pi/agent/prompts"].map((dir) =>
      hostPath(nativeRoot, dir, global, folders),
    ),
  );
  for (const dir of promptDirs)
    for (const name of listDir(dir)) {
      const file = path.join(dir, name);
      if (name.endsWith(".md") && isOldPrompt(file))
        add(omaOwned, file, "generated prompt");
    }
  // A folder goes with them when nothing else is in it.
  const removed = new Set(omaOwned.map((entry) => entry.path));
  for (const folder of new Set([
    ...entries.flatMap(({ container }) => container ?? []),
    ...entries.map((entry) => entry.folder.dir),
    ...promptDirs,
  ])) {
    const files = listDir(folder).map((name) => path.join(folder, name));
    if (files.length === 0 || !files.every((file) => removed.has(file)))
      continue;
    removed.add(folder);
    push(omaOwned, {
      path: folder,
      kind: "dir",
      reason: "folder, if empty",
      removeIfEmpty: true,
    });
  }
  for (const folders of layouts)
    for (const vendor of Object.keys(CLI_SKILLS_DIR) as CliTool[]) {
      const dir = vendorSkillsDir(vendor, installRoot, folders);
      for (const name of listDir(dir))
        add(userOwned, path.join(dir, name), "not created by this install");
    }

  // ── Hooks, plugins, agents and MCP entries in the hosts ──────────────────
  for (const folders of layouts) {
    const wiring = findHostWiring(installRoot, nativeRoot, global, folders);
    for (const entry of wiring.found) push(omaOwned, entry);
    for (const kept of wiring.kept)
      add(userOwned, kept, "holds changed or unrecorded files");
  }
  if (global) omaOwned.push(...sharedByProjects());

  return { omaOwned, userOwned };
}

/** Background services and programs that every project on the machine uses. */
function sharedByProjects(): RemovalEntry[] {
  const memory = agentMemoryServicePath(homedir(), process.platform);
  const tools = path.join(omaHome(), "tools");
  return [
    ...(memory && detectKind(memory) === "file"
      ? [
          {
            path: memory,
            kind: "file" as const,
            reason: "AgentMemory service",
            unload: () => uninstallAgentMemoryService(),
          },
        ]
      : []),
    ...serenaTimers().map((timer) => ({
      path: timer.path,
      kind: "file" as const,
      reason: "timer for Serena",
      unload: timer.remove,
    })),
    ...(detectKind(tools) === "dir"
      ? [{ path: tools, kind: "dir" as const, reason: "oma-code" }]
      : []),
  ];
}

function renderPreview(
  omaOwned: RemovalEntry[],
  userOwned: RemovalEntry[],
  installRoot: string,
): void {
  const list = (entries: RemovalEntry[], mark: string, empty: string) =>
    entries.length === 0
      ? [pc.dim(`  (${empty})`)]
      : entries.map(
          (entry) =>
            `  ${entry.content === undefined ? mark : pc.yellow("~")} ${displayPath(entry.path, installRoot).padEnd(55)} ${pc.dim(`(${entry.reason})`)}`,
        );
  p.note(
    [
      pc.bold(
        "The following oma-owned entries will be removed (~ keeps the file and removes only oma's part):",
      ),
      ...list(omaOwned, pc.red("✗"), "nothing to remove"),
      "",
      pc.bold("The following user-owned entries will be preserved:"),
      ...list(userOwned, pc.green("✓"), "none"),
    ].join("\n"),
    "Uninstall preview",
  );
}

/** Links and files go first, then folders from the deepest up. Best-effort. */
function applyRemoval(entries: RemovalEntry[]): void {
  const depth = (entry: RemovalEntry) => entry.path.split(path.sep).length;
  const folders = entries
    .filter((entry) => entry.kind === "dir")
    .sort((a, b) => depth(b) - depth(a));
  for (const entry of [
    ...entries.filter((entry) => entry.kind !== "dir"),
    ...folders,
  ]) {
    try {
      entry.unload?.();
      if (entry.content !== undefined)
        atomicWriteFileSync(entry.path, entry.content);
      else if (entry.removeIfEmpty) fs.rmdirSync(entry.path);
      else if (entry.kind === "dir")
        fs.rmSync(entry.path, { recursive: true, force: true });
      else fs.unlinkSync(entry.path);
    } catch {
      // Another process, or a folder that is not empty: leave it.
    }
  }
}

/**
 * Host settings with their own ownership check: each keeps a value the user
 * changed. A file that does not parse must not fail the uninstall.
 */
function revertHostSettings(installRoot: string, minimaxDirs: string[]): void {
  const reverts: [string, () => { changed: boolean }][] = [
    ["Command Code status line", () => removeInstalledCommandCodeStatusline()],
    ["MiniMax Code project hooks", () => removeMiniMaxHooks(installRoot)],
    // A project install can be followed by a global one, so both scopes.
    ...minimaxDirs.flatMap((dir): [string, () => { changed: boolean }][] => [
      [
        "MiniMax Code user hooks",
        () => removeMiniMaxHooks(dir, { userScope: true }),
      ],
      ["MiniMax Code status line", () => removeInstalledMiniMaxStatusline(dir)],
    ]),
  ];
  for (const [label, revert] of reverts) {
    try {
      if (revert().changed) console.log(pc.green(`Removed the oma ${label}.`));
    } catch {
      // Left as it is.
    }
  }
}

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
  const global = safeGetInstallMode() === "global";
  const explicitYes = options.yes === true || process.env.OMA_YES === "1";
  const isCi = process.env.CI === "true" || process.env.CI === "1";

  // Uninstall is destructive: CI is not consent. A dry-run stays allowed, but
  // a real removal requires --yes (or OMA_YES=1) even in CI.
  if (isCi && !explicitYes && !options.dryRun) {
    p.cancel(
      `Refusing to uninstall in CI without --yes. Re-run with \`${installCommand("oma uninstall --yes")}\` to confirm.`,
    );
    process.exitCode = 1;
    return;
  }

  const { omaOwned, userOwned } = buildRemovalPlan(installRoot);
  // Read before the record of the folders goes.
  const others = global ? otherHostFolders(installRoot) : [];
  const userDirs = (host: FolderHost): string[] => [
    hostFolder(host).install,
    ...others.filter((it) => it.host === host).map((it) => it.folder),
  ];
  const qoderDirs = userDirs("qoder");
  const minimaxDirs = userDirs("minimax");
  const qoderInstalled = qoderDirs.some((dir) =>
    hasQoderHooks(installRoot, global, dir),
  );
  if (qoderInstalled)
    p.log.info(
      "Remove OMA Qoder hooks and HUD in the active scope; custom hooks, settings and global approval/trust choices are preserved.",
    );
  renderPreview(omaOwned, userOwned, installRoot);

  if (options.dryRun) {
    p.outro(pc.yellow("Dry-run — no files were changed."));
    return;
  }
  if (omaOwned.length === 0 && !qoderInstalled) {
    p.outro(pc.dim("Nothing to remove."));
    return;
  }
  if (!explicitYes) {
    const confirmed = await p.confirm({
      message: `Remove ${omaOwned.length} oma-owned entries from ${installRoot}?`,
      initialValue: false,
    });
    if (p.isCancel(confirmed) || !confirmed) {
      p.cancel("Uninstall cancelled.");
      return;
    }
  }

  applyRemoval(omaOwned);
  try {
    for (const dir of qoderDirs) removeQoderHooks(installRoot, global, dir);
  } catch {
    p.log.warn(
      "Could not remove OMA Qoder wiring; its settings and files were preserved where removal was unsafe.",
    );
  }
  revertHostSettings(installRoot, minimaxDirs);

  const shared = global ? [] : sharedByProjects();
  if (shared.length > 0) {
    p.log.info(
      `Kept for your other projects: ${shared.map((entry) => entry.reason).join(", ")}. Remove them with \`oma uninstall --global\`.`,
    );
  }
  p.outro(pc.green("Uninstall complete. User-owned files were preserved."));
}
