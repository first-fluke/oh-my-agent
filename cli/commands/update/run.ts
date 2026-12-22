import {
  cpSync,
  existsSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import * as p from "@clack/prompts";
import pc from "picocolors";
import { ensureAgentMemory } from "../../io/agentmemory/ensure.js";
import { pruneBackupRoot } from "../../io/backup.js";
import { maybeApplyRecommendedGitConfig } from "../../io/git-recommended.js";
import {
  hasBlockingGlobalHomeMigration,
  migrateGlobalHome,
} from "../../io/global-home-migration.js";
import { ensureGortexProject } from "../../io/gortex.js";
import {
  getInstallationInfo,
  isOutdated,
  maybeSelfUpdate,
  PACKAGE_NAME,
} from "../../io/self-update.js";
import {
  readSerenaBinaryVersion,
  SERENA_INSTALL_HINT,
  serenaReplUpgradeMessage,
  supportsSerenaRepl,
  upgradeSerenaBinary,
} from "../../io/serena/binary.js";
import {
  deriveSerenaLanguages,
  ensureOmaSerenaContexts,
  ensureSerenaProject,
  inferSerenaLanguages,
} from "../../io/serena.js";
import { downloadAndExtract, resolveReleaseVersion } from "../../io/tarball.js";
import pkg from "../../package.json";
import { appendMissingConfigKeys } from "../../platform/agent-config/config-merge.js";
import {
  getInstallMode,
  getInstallRoot,
  isProjectModeInHome,
} from "../../platform/install-context.js";
import {
  getExistingInstallPreset,
  saveInstallPreset,
} from "../../platform/install-preset-store.js";
import {
  INSTALL_PRESETS,
  isInstallPresetName,
} from "../../platform/install-presets.js";
import { recordUpdatedSkills } from "../../platform/managed-skill-ownership.js";
import {
  getLocalVersion,
  getNeedsReconcile,
  hasInstalledProject,
  readSkillDescription,
  readVersionSchemaVersion,
  saveLocalVersion,
  setNeedsReconcile,
  snapshotArtifacts,
  VERSION_FILE_SCHEMA_VERSION,
} from "../../platform/manifest.js";
import { syncProviderMcp } from "../../platform/provider-mcp.js";
import { removeDanglingVendorWrappers } from "../../platform/skills-installer/dangling-wrappers.js";
import {
  createGlobalSkillDiscoveryLinks,
  createVendorSymlinks,
  createVendorWorkflowSymlinks,
  getInstalledSkillNames,
  getInstalledWorkflowNames,
} from "../../platform/skills-installer.js";
import {
  DEFAULT_KEEP_SESSIONS,
  gcOrphanSessions,
  gcProjectSessions,
  loadMemoryGcConfig,
} from "../../state/session-gc.js";
import {
  isTelemetryEnabled,
  loadDevToolsBrowsers,
  loadOmaConfig,
  loadSerenaConfig,
} from "../../utils/config.js";
import { LOCAL_CONFIG_NAME } from "../../utils/config-layers.js";
import {
  formatGeminiDeprecationWarning,
  usesGeminiCli,
} from "../../utils/gemini-deprecation.js";
import {
  acquireLock,
  bindInstallLockRelease,
  DEAD_PID_GRACE_MS,
  lockPath,
} from "../../utils/install-lock.js";
import { loadProviders } from "../../utils/providers.js";
import { syncBrowserMcp } from "../../vendors/browser-mcp.js";
import { isClaudeMcpServerRejected } from "../../vendors/claude/mcp-approval.js";
import { link } from "../link/run.js";
import { runMigrations, runMigrationsWithStatus } from "../migrations/index.js";
import { resolveAutoUpdateCli } from "./auto-update-config.js";
import {
  captureBackendStackBeforeCopy,
  restoreBackendStackAfterCopy,
} from "./backend-stack.js";
import { maybePromptGitHubStar } from "./github-star.js";
import {
  classifyUpdateTarget,
  collectAgentRequiredSkills,
  selectSkillsToPrune,
} from "./install-state.js";
import {
  noteArtifactDiff,
  noteNewSkills,
  noteRemovedWrappers,
} from "./notes.js";
import type { UpdateOptions } from "./types.js";
import { createUI, type UpdateUI } from "./ui.js";
import { resolveUpdateVendors, toCliTools } from "./vendors.js";

export { resolveAutoUpdateCli } from "./auto-update-config.js";
export {
  classifyUpdateTarget,
  collectAgentRequiredSkills,
  selectSkillsToPrune,
} from "./install-state.js";
export type { UpdateOptions } from "./types.js";
export { resolveUpdateVendors } from "./vendors.js";

const UPDATE_COPY_EXCLUSIONS = [
  "/.agents/skills/_version.json",
  "/.agents/skills/oma-video/config/video-config.yaml",
  "/.agents/skills/oma-image/config/image-config.yaml",
] as const;

/**
 * Shared config source. The release ships it as a template; see
 * {@link syncSharedConfig}.
 */
const SHARED_CONFIG_NAME = "oma-config.yaml";

async function finishUpdate(cwd: string, ui: UpdateUI, assetStatus: string) {
  // Reconcile the assets before replacing the executable for the next run.
  const cli = await maybeSelfUpdate({
    currentVersion: pkg.version,
    enabled: resolveAutoUpdateCli(cwd),
    onSpawnStart: (msg) => ui.note(msg, "CLI update"),
    onNotice: (msg) => ui.note(msg, "CLI update"),
  });
  const needsAttention =
    cli.reason !== undefined &&
    !["disabled", "skipped-env", "up-to-date"].includes(cli.reason);
  // Assets follow the CLI that installs them, so a CLI upgraded just now has
  // newer assets that this run did not install.
  if (cli.triggered && cli.reason === undefined && cli.latest) {
    ui.note(
      `Run \`oma update\` again to install the ${cli.latest} assets.`,
      "CLI update",
    );
  }
  ui.outro(
    needsAttention
      ? `${assetStatus}. CLI update needs attention.`
      : assetStatus,
  );
}

function refreshSerenaBinary(
  cwd: string,
  ui: UpdateUI,
  checkForUpdates: boolean,
): boolean {
  let version = readSerenaBinaryVersion();
  if (
    loadSerenaConfig(cwd).autoUpdate &&
    (checkForUpdates || (version !== undefined && !supportsSerenaRepl(version)))
  ) {
    try {
      upgradeSerenaBinary();
      version = readSerenaBinaryVersion();
      if (supportsSerenaRepl(version)) {
        ui.note("Serena upgrade check completed.", "Serena");
      }
    } catch {
      if (supportsSerenaRepl(version)) {
        ui.note("Could not check for Serena upgrades.", "Serena");
      }
    }
  }
  if (supportsSerenaRepl(version)) return true;
  ui.note(
    version === undefined
      ? `Serena is missing. Run \`${SERENA_INSTALL_HINT}\`.`
      : serenaReplUpgradeMessage(version),
    "Serena",
  );
  return false;
}

function refreshGortexProject(cwd: string, ui: UpdateUI) {
  const gortex = ensureGortexProject(cwd);
  const lines: string[] = [];
  if (gortex.excludes.added.length > 0) {
    lines.push(
      `Excludes configured for this project: ${gortex.excludes.added.join(", ")}`,
    );
  }
  if (!gortex.binaryAvailable) {
    lines.push(
      "gortex not found on PATH — install Gortex, then rerun `oma update` to track this project.",
    );
  } else if (gortex.tracked === "tracked") {
    lines.push(
      "Project registered in Gortex (initial indexing continues in the background).",
    );
  } else if (gortex.tracked === "started") {
    lines.push(
      "Gortex tracking requested; confirm with `gortex repos` once the daemon settles.",
    );
  } else if (gortex.tracked === "failed") {
    lines.push(
      `Could not register the project in Gortex — run \`gortex track ${cwd}\` manually.`,
    );
  } else if (gortex.tracked === "unknown") {
    lines.push(
      "Could not read Gortex's tracked repositories (daemon unresponsive?); rerun `oma update` later.",
    );
  }
  if (lines.length > 0) ui.note(lines.join("\n"), "Gortex");
  return (
    gortex.binaryAvailable && !["failed", "unknown"].includes(gortex.tracked)
  );
}

export function shouldCopyProjectAsset(src: string): boolean {
  const normalized = src.replace(/\\/g, "/");
  return (
    // User-owned evaluation tasks, procedure overrides and constitution; never
    // shipped, reset or removed.
    !normalized.includes(".agents/eval") &&
    !normalized.includes(".agents/evolution") &&
    ![
      LOCAL_CONFIG_NAME,
      SHARED_CONFIG_NAME,
      "oma-config.cue",
      "oma-config.local.cue",
    ].some((name) => normalized.endsWith(`/.agents/${name}`)) &&
    !UPDATE_COPY_EXCLUSIONS.some((suffix) => normalized.endsWith(suffix))
  );
}

/**
 * Place the shared config without overwriting the user's own. Same rule as a
 * fresh install (`installConfigs`): when the user has no file, copy the
 * shipped template. Otherwise keep the user's own file — `force` resets only
 * the file the user already has to the template.
 */
export function syncSharedConfig(
  repoDir: string,
  cwd: string,
  force: boolean,
): void {
  const src = join(repoDir, ".agents", SHARED_CONFIG_NAME);
  const target = join(cwd, ".agents", SHARED_CONFIG_NAME);
  if (existsSync(src) && (force || !existsSync(target))) cpSync(src, target);
}

async function prepareSharedMemory(root: string, ui: UpdateUI): Promise<void> {
  if (loadProviders(root).semantic_memory !== "agentmemory") return;
  const memory = await ensureAgentMemory({
    onProgress: (message) => ui.note(message, "Memory"),
  });
  ui.note(
    memory.state === "disabled"
      ? "Shared memory disabled by OMA_NO_AGENTMEMORY."
      : "Shared memory ready.",
    "Memory",
  );
}

type OlderCliOutcome = "proceed" | "stop";

/**
 * The running CLI is older than the assets recorded in `_version.json` (or the
 * record uses a newer schema than this CLI writes). Decided before any asset,
 * migration or state is written, because assets follow the CLI: continuing
 * would replace newer assets with this release.
 *
 * 1. `auto_update_cli` allows it: upgrade the CLI and stop; the next run, with
 *    the new CLI, updates the assets.
 * 2. Otherwise stop with the command for this install method. An interactive
 *    run may confirm the downgrade instead; a non-interactive one never does
 *    without `--allow-downgrade`.
 */
async function resolveOlderCli(
  installRoot: string,
  installed: string | null,
  ui: UpdateUI,
  nonInteractive: boolean,
  ci: boolean,
): Promise<OlderCliOutcome> {
  if (!installed) return "proceed";
  const cliVersion = resolveReleaseVersion();
  const schemaVersion = readVersionSchemaVersion(installRoot);
  const olderVersion = isOutdated(cliVersion, installed);
  const olderSchema = schemaVersion > VERSION_FILE_SCHEMA_VERSION;
  if (!olderVersion && !olderSchema) return "proceed";

  const found = olderVersion
    ? `Installed assets are ${installed}, newer than this CLI (${cliVersion}).`
    : `The install record at ${installRoot} uses schemaVersion ${schemaVersion}, newer than this CLI (${cliVersion}) supports (${VERSION_FILE_SCHEMA_VERSION}).`;

  const cli = await maybeSelfUpdate({
    currentVersion: pkg.version,
    enabled: resolveAutoUpdateCli(installRoot),
    onSpawnStart: (msg) => ui.note(msg, "CLI update"),
    onNotice: (msg) => ui.note(msg, "CLI update"),
  });
  const upgraded =
    cli.triggered &&
    cli.reason === undefined &&
    // A registry release older than the assets cannot fix a newer record.
    !(cli.latest && olderVersion && isOutdated(cli.latest, installed));
  if (upgraded) {
    ui.note(
      `${found} The CLI was updated${cli.latest ? ` to ${cli.latest}` : ""}. No assets were changed. Run \`oma update\` again with the new CLI.`,
      "Older CLI",
    );
    ui.outro("CLI updated; run `oma update` again to update the assets.");
    return "stop";
  }

  const info = getInstallationInfo();
  const newerCli = info.updateCommand ?? `npx ${PACKAGE_NAME}@latest update`;
  const why =
    cli.reason === "disabled"
      ? "Automatic CLI update is off (auto_update_cli: false)."
      : cli.reason === "skipped-env"
        ? "Automatic CLI update is skipped (OMA_SKIP_VERSION_CHECK or development mode)."
        : cli.reason === "up-to-date"
          ? `The newest published CLI${cli.latest ? ` (${cli.latest})` : ""} is not newer than the installed assets.`
          : cli.reason === "non-upgradable"
            ? "This installation cannot be updated automatically."
            : cli.reason
              ? `The CLI could not be updated (${cli.reason}).`
              : "The CLI could not be updated.";
  const hint = info.updateCommand
    ? `Update it with: ${info.updateCommand}`
    : `${info.updateMessage ?? "Update the CLI with the command you used to install it."} Or run: ${newerCli}`;
  const message = `${found} Updating would replace them with ${cliVersion}, so nothing was changed. ${why} ${hint}. To downgrade on purpose, run \`oma update --allow-downgrade\`.`;

  if (!nonInteractive) {
    const confirmed = await p.confirm({
      message: `${found} ${why} Replace them with ${cliVersion}?`,
      initialValue: false,
    });
    if (!p.isCancel(confirmed) && confirmed) return "proceed";
    ui.logError(message);
    process.exitCode = 1;
    return "stop";
  }
  ui.logError(message);
  if (ci) throw new Error(message);
  process.exitCode = 1;
  return "stop";
}

export async function update(options: UpdateOptions = {}): Promise<void> {
  const { force = false, ci = false, yes = false } = options;
  const nonInteractive =
    ci ||
    yes ||
    process.env.OMA_YES === "1" ||
    process.env.OMA_YES === "true" ||
    process.env.CI === "true" ||
    process.env.CI === "1";

  if (!ci && process.stdout.isTTY) console.clear();

  const ui = createUI(ci);
  ui.intro(pc.bgMagenta(pc.white(" 🛸 oh-my-agent update ")));

  const installRoot = getInstallRoot();
  const mode = getInstallMode();

  // An explicit bundle overrides and is persisted so the next update keeps
  // re-applying it; an absent flag re-reads the saved bundle.
  const requestedPreset = options.preset;
  if (requestedPreset !== undefined && !isInstallPresetName(requestedPreset)) {
    throw new Error(
      `Unknown install preset ${JSON.stringify(requestedPreset)}. Choose one of: all, engineer, researcher, marketing`,
    );
  }

  // Before the first write (global home migration, lock, migrations, copy).
  // The record is read once here and reused below; only a global-home
  // migration can change it in between, so that mode reads it again.
  const installedVersion = await getLocalVersion(installRoot);
  if (
    !options.allowDowngrade &&
    (await resolveOlderCli(
      installRoot,
      installedVersion,
      ui,
      nonInteractive,
      ci,
    )) === "stop"
  ) {
    return;
  }

  if (mode === "global") {
    const migration = await migrateGlobalHome({
      env: { ...process.env, OMA_HOME: installRoot },
    });
    if (hasBlockingGlobalHomeMigration(migration)) {
      throw new Error(
        `Global home migration needs attention before update: ${[
          ...migration.conflicts,
          ...migration.deferred,
        ].join("; ")}`,
      );
    }
    if (migration.deferred.length)
      ui.note(migration.deferred.join("\n"), "Global home migration deferred");
  }

  // Acquire install lock — prevents concurrent install/update runs
  const lock = acquireLock(installRoot);
  if (!lock.ok) {
    const msg =
      `Another oma install/update is running (pid=${lock.held.pid}). ` +
      `If none is running it crashed — remove ${lockPath(installRoot)}, ` +
      `or wait ~${DEAD_PID_GRACE_MS / 1000}s for it to auto-clear.`;
    if (ci) {
      throw new Error(msg);
    }
    p.cancel(msg);
    process.exit(1);
  }
  const releaseLock = bindInstallLockRelease(lock.release);

  // In global mode, target the global SSOT and show a banner.
  if (mode === "global") {
    ui.note(
      `Updating global install at ${pc.cyan(installRoot)}`,
      "Global mode",
    );
  }

  const cwd = installRoot;

  // #788 — a project-mode update from $HOME would reconcile the user's GLOBAL
  // vendor files (~/.claude/settings.json, …) with project-relative hook paths
  // and break hooks everywhere. `link` refuses the same way; `install` asks.
  if (isProjectModeInHome(cwd, mode, homedir())) {
    const msg =
      "Refusing to update in HOME without --global: ~/.claude/settings.json and the other HOME vendor files would be rewritten with project-relative hook paths. " +
      "Run `oma update --global` for the HOME install, or cd to a project directory first.";
    releaseLock();
    if (ci) {
      throw new Error(msg);
    }
    p.cancel(msg);
    process.exit(1);
  }

  try {
    if (mode === "global") createGlobalSkillDiscoveryLinks(installRoot);
    const localVersion =
      mode === "global" ? await getLocalVersion(cwd) : installedVersion;
    const hasExistingInstall = hasInstalledProject(cwd);
    const targetState = classifyUpdateTarget(localVersion, hasExistingInstall);

    if (targetState === "missing") {
      const message =
        "oh-my-agent is not installed in this project. Run `oma install` first.";
      ui.logError(message);
      if (ci) {
        throw new Error(message);
      }
      process.exit(1);
    }

    // Persist an explicit bundle now that the project is known to be installed.
    // A saved bundle decides whether newly shipped skills belong to this
    // install. `all` grows with the release; the role bundles stay curated until
    // their membership is updated. An explicit --with-new-skills always wins.
    if (requestedPreset) saveInstallPreset(cwd, requestedPreset);
    const installPresetName = requestedPreset ?? getExistingInstallPreset(cwd);
    const withNewSkills =
      options.withNewSkills ??
      (installPresetName
        ? INSTALL_PRESETS[installPresetName].withNewSkills
        : false);
    // A saved bundle never needs the current release again: its skills arrived
    // with it. Only a request made on this run re-applies the same version.
    const reapply =
      force ||
      options.withNewSkills === true ||
      (requestedPreset !== undefined && withNewSkills);

    // Vendors this update is allowed to touch. Migrations share the set the
    // reconcile step below uses (`link` at the end of this function), so a
    // vendor excluded from the update never has its config rewritten.
    const migrationVendors = resolveUpdateVendors(cwd, options);

    if (mode === "project") {
      const { migrateRuntimeState } = await import(
        "../../state/runtime-migration.js"
      );
      const runtime = await migrateRuntimeState({ projectDir: cwd });
      const changed = runtime.entries.filter(
        (entry) => entry.status !== "unchanged",
      );
      if (changed.length) {
        const counts = new Map<string, number>();
        for (const entry of changed)
          counts.set(entry.status, (counts.get(entry.status) ?? 0) + 1);
        ui.note(
          `${[...counts].map(([status, count]) => `${status}: ${count}`).join(", ")}\nOriginals preserved.${runtime.ok ? "" : "\nReview remaining records with oma state migrate --runtime --dry-run."}`,
          "Runtime migration",
        );
      }
    }

    // Run all migrations (after confirming project is installed)
    const migrationStatus = runMigrationsWithStatus(cwd, {
      vendors: migrationVendors,
    });
    const migrationActions = migrationStatus.actions;
    if (migrationActions.length > 0) {
      ui.note(
        migrationActions.map((m) => `${pc.green("✓")} ${m}`).join("\n"),
        "Migration",
      );
    }
    // Wrappers whose workflow or skill left `.agents/`, in every vendor
    // folder, selected or not. Runs before the version check so an install
    // that is already current is cleaned too; repeated after the copy below.
    noteRemovedWrappers(ui, removeDanglingVendorWrappers(cwd));

    const migrationsDeferred = migrationStatus.deferred.length > 0;
    if (migrationsDeferred) {
      ui.note(
        migrationStatus.deferred.map(({ error }) => error).join("\n"),
        "Migrations deferred",
      );
    }

    // Reconcile for projected-file migrations, interrupted runs, or provider
    // selection drift that left vendor-native MCP configuration out of date.
    const providerMcpNeedsReconcile =
      syncProviderMcp(cwd, migrationVendors, {
        global: mode === "global",
        dryRun: true,
      }).length > 0;
    const browsers = loadDevToolsBrowsers(cwd);
    const browserMcpNeedsReconcile =
      browsers !== undefined &&
      syncBrowserMcp(cwd, browsers, migrationVendors, {
        global: mode === "global",
        dryRun: true,
      }).length > 0;
    // Claude records an Esc on its "new MCP servers" dialog as a rejection of
    // the code-intelligence server; link restores it (vendor-settings 4f').
    let claudeMcpApprovalNeedsReconcile = false;
    if (mode !== "global" && migrationVendors.includes("claude")) {
      try {
        claudeMcpApprovalNeedsReconcile = isClaudeMcpServerRejected(
          cwd,
          loadProviders(cwd).code_intelligence,
        );
      } catch {
        // An invalid provider choice surfaces through the provider sync.
      }
    }
    const needsReconcile =
      migrationStatus.requiresReconcile ||
      getNeedsReconcile(cwd) ||
      providerMcpNeedsReconcile ||
      browserMcpNeedsReconcile ||
      claudeMcpApprovalNeedsReconcile;

    // Persist reconcile flag so a failed download doesn't lose the intent
    if (migrationStatus.requiresReconcile && !getNeedsReconcile(cwd)) {
      setNeedsReconcile(cwd, true);
    }

    if (targetState === "legacy") {
      ui.note(
        "Existing .agents installation detected without _version.json. Updating in place and restoring version metadata.",
        "Legacy install",
      );
    }

    let spinner: ReturnType<typeof ui.spinnerStart> | undefined;

    try {
      spinner = ui.spinnerStart("Checking for updates...");

      // The release this CLI was published with; see resolveReleaseVersion.
      const targetVersion = resolveReleaseVersion();

      if (localVersion === targetVersion && !needsReconcile && !reapply) {
        const provider = loadProviders(cwd).code_intelligence;
        const gortexReady =
          mode === "global" ||
          provider !== "gortex" ||
          refreshGortexProject(cwd, ui);
        const serenaReady =
          provider !== "serena" || refreshSerenaBinary(cwd, ui, false);
        await prepareSharedMemory(cwd, ui);
        if (mode === "global") link({ root: cwd, quiet: true });
        spinner.stop(
          migrationsDeferred || !serenaReady || !gortexReady
            ? pc.yellow(
                "OMA assets are current. See the remaining setup above.",
              )
            : pc.green("OMA assets are already up to date!"),
        );
        await finishUpdate(
          cwd,
          ui,
          `OMA assets at version ${pc.cyan(localVersion)}`,
        );
        return;
      }

      const isReconcileOnly = localVersion === targetVersion;

      // Assets follow the CLI, so an older CLI replaces newer assets. Say so.
      if (localVersion && isOutdated(targetVersion, localVersion)) {
        const newerCli =
          getInstallationInfo().updateCommand ??
          `npx ${PACKAGE_NAME}@latest update`;
        ui.note(
          `Installed assets are ${localVersion}, newer than this CLI (${targetVersion}). This run replaces them with ${targetVersion}. To keep the newer assets, stop and use a newer CLI: \`${newerCli}\``,
          "Older CLI",
        );
      }

      spinner.message(`Downloading ${pc.cyan(targetVersion)}...`);

      // Checksum-verified release asset only; main-branch content only via
      // OMA_UPDATE_CHANNEL.
      const download = await downloadAndExtract({ version: targetVersion });
      const { dir: repoDir, cleanup } = download;
      const downloadWarnings = download.warnings ?? [];
      if (downloadWarnings.length > 0) {
        ui.note(downloadWarnings.join("\n"), "Download source");
      }

      try {
        spinner.message("Copying files...");

        // Run migrations (e.g. legacy config path rename)
        runMigrations(cwd, { vendors: migrationVendors });

        // Preserve user-customized config files before bulk copy. The shared
        // oma-config sources are excluded from the copy and placed by
        // syncSharedConfig below.
        const userPrefsPath = join(cwd, ".agents", "oma-config.yaml");
        const mcpPath = join(cwd, ".agents", "mcp.json");
        const hadUserPrefs = !force && existsSync(userPrefsPath);
        const backendStackState = captureBackendStackBeforeCopy(cwd, force);

        const beforeArtifacts = snapshotArtifacts(cwd);

        // Never put user-owned config or unselected skills in the write set:
        // a crash at any point during cpSync must leave the selection intact.
        const prunedSkills = selectSkillsToPrune(
          beforeArtifacts.skills,
          getInstalledSkillNames(repoDir),
          withNewSkills,
          collectAgentRequiredSkills(cwd, repoDir),
        );
        const skipped = new Set(
          prunedSkills.map((name) => join(repoDir, ".agents", "skills", name)),
        );
        if (!force && existsSync(mcpPath))
          skipped.add(join(repoDir, ".agents", "mcp.json"));
        setNeedsReconcile(cwd, true);
        cpSync(join(repoDir, ".agents"), join(cwd, ".agents"), {
          recursive: true,
          force: true,
          filter: (src) => !skipped.has(src) && shouldCopyProjectAsset(src),
        });

        syncSharedConfig(repoDir, cwd, force);

        restoreBackendStackAfterCopy(cwd, repoDir, backendStackState);

        // Post-copy migrations
        const postCopyMigrations = runMigrations(cwd, {
          vendors: migrationVendors,
        });
        if (postCopyMigrations.length > 0) {
          ui.note(
            postCopyMigrations.map((m) => `${pc.green("✓")} ${m}`).join("\n"),
            "Migration",
          );
        }

        // Append template config keys the user's file is missing. User-set
        // keys are preserved verbatim; only new keys from the shipped
        // template are added (with template defaults).
        if (hadUserPrefs) {
          const templateConfigPath = join(
            repoDir,
            ".agents",
            "oma-config.yaml",
          );
          if (existsSync(templateConfigPath)) {
            const merged = appendMissingConfigKeys(
              readFileSync(userPrefsPath, "utf-8"),
              readFileSync(templateConfigPath, "utf-8"),
            );
            if (merged.addedKeys.length > 0) {
              writeFileSync(userPrefsPath, merged.content);
              ui.note(
                merged.addedKeys.map((k) => `${pc.green("+")} ${k}`).join("\n"),
                "oma-config.yaml — new keys added",
              );
            }
          }
        }

        const newSkillNotes = prunedSkills.map((name) => ({
          name,
          desc: readSkillDescription(repoDir, name),
        }));
        const installedSkillNames = getInstalledSkillNames(cwd);
        recordUpdatedSkills(repoDir, cwd);

        // Use the final configuration, including force resets and local overrides.
        await prepareSharedMemory(cwd, ui);

        // Reconcile all vendor adaptations via the link kernel. agy HUD,
        // Claude .mcp.json seeding, vendor settings (Claude / Gemini / Qwen /
        // Codex telemetry-aware), Cursor MCP + rules, doc merging, and CLI
        // skill symlinks are all owned by link() — adding a new vendor only
        // requires changes in cli/commands/link/link.ts.
        const updateVendors = migrationVendors;
        // The copy and post-copy migrations may have retired more workflows.
        noteRemovedWrappers(ui, removeDanglingVendorWrappers(cwd));
        link({
          root: cwd,
          vendorFilter: updateVendors,
          quiet: true,
          telemetry: isTelemetryEnabled(cwd),
          refreshSymlinks: false,
        });
        const cliSymlinks =
          updateVendors.length > 0
            ? createVendorSymlinks(
                cwd,
                toCliTools(updateVendors),
                installedSkillNames,
              )
            : { created: [], skipped: [], removed: [] };

        // Workflows are surfaced via direct symlinks at .agents/workflows/*.md.
        if (updateVendors.length > 0) {
          createVendorWorkflowSymlinks(
            cwd,
            toCliTools(updateVendors),
            getInstalledWorkflowNames(cwd),
          );
        }

        // Vendor adaptations complete — clear reconcile flag
        setNeedsReconcile(cwd, false);

        // Backups: the canonical root is NOT cleared on success. Its
        // safe-write copies (bounded per target by safe-write) are the only
        // way back from a merge that dropped a user setting, and a successful
        // update says nothing about that. Other snapshots age out; the legacy
        // scatter from pre-consolidation versions is still removed.
        pruneBackupRoot(cwd);
        const legacyBackupDirs = [
          join(cwd, ".migration-backup"), // legacy (migrations 011/013)
          join(cwd, ".agents", ".migration-backup"), // legacy (migration 002)
        ];
        for (const dir of legacyBackupDirs) {
          if (existsSync(dir)) rmSync(dir, { recursive: true, force: true });
        }

        // Session GC: every workflow match opens an L1 session and nothing
        // else prunes them. Same policy as `oma memory gc --scope sessions`
        // (keep window from memory.gc.keep_sessions, live sessions kept),
        // plus profile sessions of projects that no longer exist. Warn-only.
        if (mode !== "global") {
          try {
            const keep = loadMemoryGcConfig(cwd).keep ?? DEFAULT_KEEP_SESSIONS;
            const pruned =
              gcProjectSessions(cwd, keep, false).pruned.length +
              gcOrphanSessions().pruned.length;
            if (pruned > 0) {
              ui.note(
                `Pruned ${pruned} old session(s) (keep ${keep}; see \`oma memory gc\`).`,
                "Memory GC",
              );
            }
          } catch (err) {
            ui.note(
              `Skipped session GC (${err instanceof Error ? err.message : String(err)}).`,
              "Memory GC",
            );
          }
        }

        if (loadProviders(cwd).code_intelligence === "serena") {
          refreshSerenaBinary(cwd, ui, true);
          // --- Serena Project Setup ---
          // Language servers follow the project's own files; the skill-derived
          // set only fills in when detection comes up empty. Each open agent
          // session spawns its own serena + LSP tree, so an unused language
          // server costs its memory once per concurrent session.
          //
          // Skipped in global mode: `cwd` is then $HOME (or OMA_HOME), which is
          // not a project — see isForbiddenSerenaProjectRoot. Gating on the mode
          // also avoids scanning $HOME for languages.
          if (mode !== "global") {
            const { languages, prunable } = deriveSerenaLanguages(
              cwd,
              inferSerenaLanguages(cwd),
            );
            ensureSerenaProject(cwd, languages, {
              prunable,
              trustAllProjects: loadSerenaConfig(cwd).trustAllProjects,
            });
          }

          const serenaContexts = ensureOmaSerenaContexts();
          if (serenaContexts.failed.length > 0) {
            ui.note(
              `Could not install Serena's OMA context: ${serenaContexts.failed.join(", ")}`,
              "Serena",
            );
          }
        } else if (
          loadProviders(cwd).code_intelligence === "gortex" &&
          mode !== "global"
        ) {
          // --- Gortex Project Setup ---
          // Reconciled on every update like Serena's project.yml: re-adds the
          // OMA exclude patterns and re-registers the root if it was
          // untracked. Global mode is skipped for the same reason as Serena
          // (cwd is $HOME there). Warn-only.
          refreshGortexProject(cwd, ui);
        }

        // --- Always-latest Hyperframes toolchain + heygen-com/hyperframes skills (oma-video) ---
        // Only refreshes what already exists: a cached toolchain (a first
        // `oma video compose` fetches it on demand) and skills already installed
        // through the skills CLI (never installs). Warn-only.
        try {
          const [
            { describeToolchain, ensureLatestToolchain, syncHyperframesSkills },
            { loadVideoConfig },
          ] = await Promise.all([
            import("../../io/video/internal/hyperframes-workspace.js"),
            import("../../io/video/config.js"),
          ]);
          if (
            installedSkillNames.includes("oma-video") &&
            describeToolchain().version
          ) {
            const policy = (await loadVideoConfig(cwd)).hyperframes;
            const tc = await ensureLatestToolchain({
              checkIntervalMin: policy.checkIntervalMin,
              force: false,
            });
            const skills = syncHyperframesSkills({
              install: false,
              update: true,
              cwd,
            });
            const parts: string[] = [];
            if (!tc) parts.push("hyperframes: check failed");
            else if (tc.status === "fresh")
              parts.push(`hyperframes updated to ${tc.version}`);
            else if (tc.status !== "current")
              parts.push(
                `hyperframes: ${tc.note ?? `update check failed; using cached ${tc.version}`}`,
              );
            if (!skills.ok) parts.push(`skills: ${skills.detail}`);
            if (parts.length > 0) {
              ui.note(parts.join("\n"), "Hyperframes");
            }
          }
        } catch (err) {
          ui.note(
            `Skipped hyperframes refresh (${err instanceof Error ? err.message : String(err)}).`,
            "Hyperframes",
          );
        }

        // Stamp the new version AND the install mode into _version.json
        // (schemaVersion=2). This both records the new version and ensures
        // legacy installs that lack `mode` get backfilled on next update.
        await saveLocalVersion(cwd, targetVersion, mode);

        spinner.stop();

        noteArtifactDiff(ui, cwd, beforeArtifacts);

        noteNewSkills(ui, newSkillNotes);

        if (cliSymlinks.created.length > 0 || cliSymlinks.removed.length > 0) {
          ui.note(
            [
              ...cliSymlinks.removed
                .filter((s) => !cliSymlinks.created.includes(s))
                .map((s) => `${pc.red("×")} ${s}`),
              ...cliSymlinks.created.map((s) => `${pc.green("→")} ${s}`),
            ].join("\n"),
            "Symlinks updated",
          );
        }

        // Scheduled jobs are registered in the OS with an `oma …` argv. A CLI
        // upgrade that renames a command path would otherwise leave every
        // existing registration invoking a spelling the new binary rejects
        // (this is how the weekly `schedule:run` jobs silently died after
        // the command-path standardization). Re-sync is warn-only.
        try {
          const { syncSchedules } = await import("../../io/schedule/sync.js");
          const sched = await syncSchedules(
            mode === "global" ? {} : { workspace: cwd, repairLaunchers: true },
          );
          if (sched.synced > 0 || sched.resynced > 0) {
            ui.note(
              `${sched.resynced} stale registration(s) rewritten, ${sched.synced} missing job(s) re-registered.`,
              "Schedules re-synced",
            );
          }
          if (sched.malformed > 0) {
            ui.note(
              `${sched.malformed} malformed manifest entr${sched.malformed === 1 ? "y" : "ies"} dropped (no cron or OS label to register).`,
              "Schedules",
            );
          }
        } catch (err) {
          ui.note(
            `Could not re-sync scheduled jobs: ${err instanceof Error ? err.message : String(err)}. Run \`oma schedule sync\` manually.`,
            "Schedules",
          );
        }

        const postUpdateOmaConfig = loadOmaConfig(cwd);
        if (usesGeminiCli(postUpdateOmaConfig)) {
          ui.note(formatGeminiDeprecationWarning(), "Gemini CLI deprecation");
        }

        await maybeApplyRecommendedGitConfig({ nonInteractive });
        await maybePromptGitHubStar(nonInteractive);
        await finishUpdate(
          cwd,
          ui,
          isReconcileOnly
            ? `Reconciled OMA assets at version ${pc.cyan(targetVersion)}`
            : `Updated OMA assets to version ${pc.cyan(targetVersion)}`,
        );
      } finally {
        cleanup();
      }
    } catch (error) {
      spinner?.stop("Update failed");
      ui.logError(
        error instanceof Error ? (error.stack ?? error.message) : String(error),
      );
      if (ci) {
        throw error;
      }
      process.exit(1);
    }
  } finally {
    releaseLock();
  }
}
