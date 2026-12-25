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
import { AGENT_OUTPUT_DIRS, ensureDirectory } from "../../io/agent-output.js";
import { pruneBackupRoot } from "../../io/backup.js";
import { maybeApplyRecommendedGitConfig } from "../../io/git-recommended.js";
import {
  getInstallationInfo,
  isOutdated,
  maybeSelfUpdate,
  PACKAGE_NAME,
} from "../../io/self-update.js";
import {
  probeSerenaBinary,
  SERENA_INSTALL_HINT,
  type SerenaBinaryProbe,
  serenaReplCompatibility,
  serenaReplUpgradeMessage,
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
import { collectConfigProblems } from "../../platform/agent-config/config-problems.js";
import { maybePromptGitHubStar } from "../../platform/github-star.js";
import {
  getInstallMode,
  getInstallRoot,
  isProjectModeInHome,
} from "../../platform/install-context.js";
import {
  installOmaCodeDetached,
  lockInstall,
  migrateInstallHome,
  prepareSharedMemory,
  setUpGortex,
  setUpOmaCode,
} from "../../platform/install-lifecycle.js";
import {
  getExistingInstallPreset,
  saveInstallPreset,
} from "../../platform/install-preset-store.js";
import { isInstallPresetName } from "../../platform/install-presets.js";
import { recordUpdatedSkills } from "../../platform/managed-skill-ownership.js";
import {
  getLocalVersion,
  getNeedsReconcile,
  hasInstalledProject,
  readVersionSchemaVersion,
  saveLocalVersion,
  setNeedsReconcile,
  VERSION_FILE_SCHEMA_VERSION,
} from "../../platform/manifest.js";
import { syncProviderMcp } from "../../platform/provider-mcp.js";
import { storeSerenaHandshakeDetached } from "../../platform/serena-handshake.js";
import { removeDanglingVendorWrappers } from "../../platform/skills-installer/dangling-wrappers.js";
import { installConfigs } from "../../platform/skills-installer/ssot-install.js";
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
  loadSerenaConfig,
} from "../../utils/config.js";
import { LOCAL_CONFIG_NAME } from "../../utils/config-layers.js";
import { installCommand } from "../../utils/install-mode-text.js";
import { loadProviders } from "../../utils/providers.js";
import { isUnattended } from "../../utils/unattended.js";
import { syncBrowserMcp } from "../../vendors/browser-mcp.js";
import { isClaudeMcpServerRejected } from "../../vendors/claude/mcp-approval.js";
import { link } from "../link/run.js";
import { runMigrations, runMigrationsWithStatus } from "../migrations/index.js";
import { resolveAutoUpdateCli } from "./auto-update-config.js";
import { refreshBackendPreset } from "./backend-preset.js";
import { hasLegacyPythonStack, migrateBackendStack } from "./backend-stack.js";
import {
  classifyUpdateTarget,
  collectAgentRequiredSkills,
  selectSkillsToPrune,
} from "./install-state.js";
import {
  describeArtifact,
  noteArtifactDiff,
  noteNewSkills,
  noteRemovedWrappers,
  noteUnlistedRoleFiles,
  readArtifacts,
} from "./notes.js";
import type { UpdateOptions } from "./types.js";
import { createUI, type UpdateUI } from "./ui.js";
import { resolveUpdateVendors, toCliTools } from "./vendors.js";

const UPDATE_COPY_EXCLUSIONS = [
  "/.agents/skills/_version.json",
  "/.agents/skills/oma-video/config/video-config.yaml",
  "/.agents/skills/oma-image/config/image-config.yaml",
] as const;

async function finishUpdate(
  cwd: string,
  ui: UpdateUI,
  assetStatus: string,
  updatedHosts: readonly string[] = [],
) {
  const configProblems = collectConfigProblems(cwd);
  if (configProblems.length > 0) ui.note(configProblems.join("\n"), "Config");
  // Once, at the end: what this run left as it was.
  noteUnlistedRoleFiles(
    ui,
    cwd,
    getInstallMode() === "global" ? homedir() : cwd,
    updatedHosts,
  );
  // Reconcile the assets before replacing the executable for the next run.
  const cli = await maybeSelfUpdate({
    currentVersion: pkg.version,
    enabled: resolveAutoUpdateCli(cwd),
    onSpawnStart: (msg) => ui.note(msg, "CLI update"),
    onNotice: (msg) => ui.note(msg, "CLI update"),
  });
  const isNewCli = cli.triggered && cli.reason === undefined;
  // A new CLI or Serena needs new answers, and a new CLI can need another
  // oma-code. Get them now, not in a session.
  const provider = loadProviders(cwd).code_intelligence;
  if (provider === "serena")
    await storeSerenaHandshakeDetached(cwd, { wait: false });
  else if (provider === "oma-code" && isNewCli) installOmaCodeDetached(cwd);
  const needsAttention =
    cli.reason !== undefined &&
    !["disabled", "skipped-env", "up-to-date"].includes(cli.reason);
  // Assets follow the CLI that installs them, so a CLI upgraded just now has
  // newer assets that this run did not install.
  if (isNewCli && cli.latest) {
    ui.note(
      `Run \`${installCommand("oma update")}\` again to install the ${cli.latest} assets.`,
      "CLI update",
    );
  }
  ui.outro(
    needsAttention
      ? `${assetStatus}. CLI update needs attention.`
      : assetStatus,
  );
}

/**
 * What the user must repair, if anything. `oma doctor` counts the same two
 * states as problems, and no others.
 */
function serenaProblem(serena: SerenaBinaryProbe): string | undefined {
  if (serena.status === "missing")
    return `Serena is missing. Run \`${SERENA_INSTALL_HINT}\`.`;
  if (
    serena.status === "read" &&
    serenaReplCompatibility(serena.version) === false
  )
    return serenaReplUpgradeMessage(serena.version);
  return undefined;
}

/** Returns false when the user must repair Serena. */
function refreshSerenaBinary(
  cwd: string,
  ui: UpdateUI,
  checkForUpdates: boolean,
): boolean {
  let serena = probeSerenaBinary();
  const outdated = serena.status === "read" && serenaProblem(serena);
  if (loadSerenaConfig(cwd).autoUpdate && (checkForUpdates || outdated)) {
    let outcome = "Serena upgrade check completed.";
    try {
      upgradeSerenaBinary();
      serena = probeSerenaBinary();
    } catch {
      outcome = "Could not check for Serena upgrades.";
    }
    if (!serenaProblem(serena)) ui.note(outcome, "Serena");
  }
  const problem = serenaProblem(serena);
  if (problem) ui.note(problem, "Serena");
  else if (serena.status === "unchecked") ui.note(serena.message, "Serena");
  return problem === undefined;
}

function refreshGortexProject(cwd: string, ui: UpdateUI): boolean {
  const { ready, notes } = setUpGortex(cwd);
  if (notes.length > 0) ui.note(notes.join("\n"), "Gortex");
  return ready;
}

async function refreshOmaCode(ui: UpdateUI): Promise<boolean> {
  const { ready, notes } = await setUpOmaCode((message) =>
    ui.note(message, "oma-code"),
  );
  if (notes.length > 0) ui.note(notes.join("\n"), "oma-code");
  return ready;
}

export function shouldCopyProjectAsset(src: string): boolean {
  const normalized = src.replace(/\\/g, "/");
  return (
    // User-owned evaluation tasks, procedure overrides and constitution; never
    // shipped, reset or removed.
    !normalized.includes(".agents/eval") &&
    !normalized.includes(".agents/evolution") &&
    // Placed by installConfigs, or never shipped.
    ![
      LOCAL_CONFIG_NAME,
      "oma-config.yaml",
      "mcp.json",
      "oma-config.cue",
      "oma-config.local.cue",
    ].some((name) => normalized.endsWith(`/.agents/${name}`)) &&
    !UPDATE_COPY_EXCLUSIONS.some((suffix) => normalized.endsWith(suffix))
  );
}

async function refreshSharedMemory(root: string, ui: UpdateUI): Promise<void> {
  try {
    const outcome = await prepareSharedMemory(root, (message) =>
      ui.note(message, "Memory"),
    );
    if (outcome) ui.note(outcome, "Memory");
  } catch (error) {
    const reason = error instanceof Error ? error.message : String(error);
    ui.note(
      `Shared memory setup failed: ${reason}\nOMA continues without it; run \`oma memory status\` and \`oma memory setup --start\` to retry.`,
      "Memory",
    );
  }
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
      `${found} The CLI was updated${cli.latest ? ` to ${cli.latest}` : ""}. No assets were changed. Run \`${installCommand("oma update")}\` again with the new CLI.`,
      "Older CLI",
    );
    ui.outro(
      `CLI updated; run \`${installCommand("oma update")}\` again to update the assets.`,
    );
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
  const message = `${found} Updating would replace them with ${cliVersion}, so nothing was changed. ${why} ${hint}. To downgrade on purpose, run \`${installCommand("oma update --allow-downgrade")}\`.`;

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
  const nonInteractive = ci || yes || isUnattended();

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
    const deferred = await migrateInstallHome(installRoot);
    if (deferred.length > 0)
      ui.note(deferred.join("\n"), "Global home migration deferred");
  }

  const releaseLock = lockInstall(installRoot);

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
    const withNewSkills = options.withNewSkills ?? installPresetName === "all";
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
        const omaCodeReady =
          provider !== "oma-code" || (await refreshOmaCode(ui));
        await refreshSharedMemory(cwd, ui);
        if (mode === "global") link({ root: cwd, quiet: true });
        else
          for (const dir of AGENT_OUTPUT_DIRS) ensureDirectory(join(cwd, dir));
        spinner.stop(
          migrationsDeferred || !serenaReady || !gortexReady || !omaCodeReady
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

        // The bulk copy leaves the user's settings files out; installConfigs
        // below places them.
        const userPrefsPath = join(cwd, ".agents", "oma-config.yaml");
        const hadUserPrefs = !force && existsSync(userPrefsPath);
        const legacyPythonStack = !force && hasLegacyPythonStack(cwd);

        const beforeArtifacts = readArtifacts(cwd);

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
        setNeedsReconcile(cwd, true);
        cpSync(join(repoDir, ".agents"), join(cwd, ".agents"), {
          recursive: true,
          force: true,
          filter: (src) => !skipped.has(src) && shouldCopyProjectAsset(src),
        });

        installConfigs(repoDir, cwd, force);

        migrateBackendStack(cwd, repoDir, legacyPythonStack);
        refreshBackendPreset(cwd, repoDir);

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

        // Described now: the download is gone when the notes are shown.
        const newSkills = prunedSkills.map((name) =>
          describeArtifact(repoDir, "skills", name),
        );
        const installedSkillNames = getInstalledSkillNames(cwd);
        recordUpdatedSkills(repoDir, cwd);

        // Use the final configuration, including force resets and local overrides.
        await refreshSharedMemory(cwd, ui);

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

        const provider = loadProviders(cwd).code_intelligence;
        if (provider === "serena") {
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
        } else if (provider === "oma-code") {
          await refreshOmaCode(ui);
        } else if (mode !== "global") {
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

        noteNewSkills(ui, newSkills);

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
        } catch (err) {
          ui.note(
            `Could not re-sync scheduled jobs: ${err instanceof Error ? err.message : String(err)}. Run \`oma schedule sync\` manually.`,
            "Schedules",
          );
        }

        await maybeApplyRecommendedGitConfig({ nonInteractive });
        await maybePromptGitHubStar(nonInteractive);
        await finishUpdate(
          cwd,
          ui,
          isReconcileOnly
            ? `Reconciled OMA assets at version ${pc.cyan(targetVersion)}`
            : `Updated OMA assets to version ${pc.cyan(targetVersion)}`,
          updateVendors,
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
