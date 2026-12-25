import { homedir } from "node:os";
import { join } from "node:path";
import * as p from "@clack/prompts";
import pc from "picocolors";
import { PRESETS } from "../../constants/index.js";
import { maybeApplyRecommendedGitConfig } from "../../io/git-recommended.js";
import { serenaReplUpgradeMessage } from "../../io/serena/binary.js";
import {
  deriveSerenaLanguages,
  ensureOmaSerenaContexts,
  ensureSerenaBinary,
  ensureSerenaProject,
  inferSerenaLanguages,
  SERENA_INSTALL_HINT,
} from "../../io/serena.js";
import { downloadAndExtract } from "../../io/tarball.js";
import { maybePromptGitHubStar } from "../../platform/github-star.js";
import {
  getInstallMode,
  getInstallRoot,
} from "../../platform/install-context.js";
import {
  lockInstall,
  migrateInstallHome,
  prepareSharedMemory,
  setUpGortex,
  setUpOmaCode,
} from "../../platform/install-lifecycle.js";
import { getExistingInstallPreset } from "../../platform/install-preset-store.js";
import {
  INSTALL_PRESETS,
  type InstallPreset,
  type InstallPresetName,
  resolveInstallPresetName,
} from "../../platform/install-presets.js";
import {
  getLocalVersion,
  hasInstalledProject,
  readVersionInstallMode,
  saveLocalVersion,
} from "../../platform/manifest.js";
import { storeSerenaHandshakeDetached } from "../../platform/serena-handshake.js";
import {
  createGlobalSkillDiscoveryLinks,
  createVendorSymlinks,
  createVendorWorkflowSymlinks,
  getInstalledWorkflowNames,
  INSTALLED_SKILLS_DIR,
  installAgents,
  installConfigs,
  installHooks,
  installRules,
  installShared,
  installSkill,
  installWorkflows,
} from "../../platform/skills-installer.js";
import { promptUninstallCompetitors } from "../../utils/competitors.js";
import {
  isTelemetryEnabled,
  loadDevToolsBrowsers,
  loadSerenaConfig,
} from "../../utils/config.js";
import { tildePath } from "../../utils/display-path.js";
import { type FolderHost, hostFolder } from "../../utils/host-folder.js";
import { lockPath } from "../../utils/install-lock.js";
import { installCommand } from "../../utils/install-mode-text.js";
import { loadProviders } from "../../utils/providers.js";
import { ensureAsideInstalled } from "../../vendors/aside.js";
import { reportEgoStatus } from "../../vendors/ego.js";
import { link } from "../link/run.js";
import { runMigrations, runMigrationsWithStatus } from "../migrations/index.js";
import {
  detectWsl,
  type InstallOptions,
  isExplicitYes,
  isNonInteractive,
} from "./environment.js";
import {
  inspectInstallManifests,
  renderInstallManifestSummary,
} from "./install-summary.js";
import { persistInstallPreferences } from "./persist-preferences.js";
import { resolveInstallLanguage } from "./preferences.js";
import {
  promptBackendVariant,
  promptDevToolsBrowsers,
  promptInstallPreset,
  promptModelPreset,
  promptPresetSkills,
  promptVendors,
  selectClisWithConsent,
} from "./prompts.js";
import {
  promptProviders,
  reportProviderSetup,
} from "./provider-preferences.js";
import { resolvePresetSkills } from "./skill-selection.js";

/** The user folder of a host, as the questions name it. */
const userFolder = (host: FolderHost): string =>
  `${tildePath(hostFolder(host).install)}/`;

export async function install(options: InstallOptions = {}): Promise<void> {
  const presetSkills = resolvePresetSkills(options.preset);
  if (options.target === "grok-bot") {
    const { installGrokBot } = await import("./grok-bot.js");
    await installGrokBot({
      workflowsDir: options.workflowsDir,
      skills: presetSkills,
    });
    return;
  }
  if (options.workflowsDir !== undefined) {
    throw new Error("--workflows-dir requires --target grok-bot");
  }
  const nonInteractive = isNonInteractive(options);
  const explicitYes = isExplicitYes(options);

  // Task 27 — sudo + HOME refusal (EC-5)
  const isLinuxOrMac = process.platform !== "win32";
  if (
    isLinuxOrMac &&
    typeof process.geteuid === "function" &&
    process.geteuid() === 0 &&
    typeof process.env.SUDO_USER === "string" &&
    process.env.SUDO_USER.length > 0
  ) {
    p.cancel(
      "Refusing to install under sudo. Re-run as the target user (without sudo) — oma writes to your HOME and runs as your user.",
    );
    process.exit(1);
  }

  // Task 29 — CI + --global warning (EC-15)
  if (
    getInstallMode() === "global" &&
    (process.env.CI === "true" || process.env.CI === "1")
  ) {
    p.log.warn(
      "Running `oma install --global` in CI. This will modify the CI user's HOME. Proceeding because --yes / non-interactive mode is set.",
    );
    // Continue — no abort.
  }

  // Task 26 — context-bound installRoot (replaces process.cwd())
  const installRoot = getInstallRoot();
  // Asked before anything is written.
  const firstInstall = !hasInstalledProject(installRoot);
  const pendingMigration: string[] = [];

  if (getInstallMode() === "global") {
    pendingMigration.push(...(await migrateInstallHome(installRoot)));
  }

  const releaseLock = lockInstall(installRoot);

  try {
    if (getInstallMode() === "global")
      createGlobalSkillDiscoveryLinks(installRoot);
    console.clear();
    p.intro(pc.bgMagenta(pc.white(" 🛸 oh-my-agent ")));
    for (const entry of pendingMigration)
      p.log.info(`Global home migration deferred: ${entry}`);

    if (nonInteractive) {
      p.log.info(pc.dim("Non-interactive mode — using defaults."));
    }

    // Task 28 — cwd === homedir() warning when NOT --global (EC-12)
    if (getInstallMode() === "project" && process.cwd() === homedir()) {
      if (nonInteractive) {
        p.cancel(
          "Refusing to install in HOME without --global. Re-run with --global, or cd to a project directory first.",
        );
        process.exit(1);
      } else {
        const homeConsent = await p.confirm({
          message:
            "You're running oma in your HOME directory without --global. This will scatter files in ~/. Are you sure?",
          initialValue: false,
        });
        if (p.isCancel(homeConsent) || !homeConsent) {
          p.cancel("Cancelled.");
          process.exit(0);
        }
      }
    }

    // Task 30 — WSL detection + PowerShell HOME guidance (T2.13)
    if (getInstallMode() === "global" && detectWsl()) {
      p.log.info(
        pc.dim(
          "WSL detected: your $HOME (" +
            installRoot +
            ") is the WSL Linux home and is distinct from your Windows %USERPROFILE%. " +
            "oma will install only to the WSL HOME. " +
            "If you want a Windows-side install, re-run this command from PowerShell.",
        ),
      );
    }

    // Task 26 — HOME consent for global mode
    if (getInstallMode() === "global") {
      if (!nonInteractive) {
        const globalConsent = await p.confirm({
          message: `You're about to install oh-my-agent globally to ${installRoot}/.agents/. This will modify ${userFolder("claude")}, ${userFolder("codex")}, etc. Proceed?`,
          initialValue: false,
        });
        if (p.isCancel(globalConsent) || !globalConsent) {
          p.cancel("Cancelled.");
          process.exit(0);
        }
      }

      // Task 31 — First-run --global explanatory prompt (T2.6)
      // "First run" = no global-mode marker in _version.json yet.
      const priorMode = readVersionInstallMode(installRoot);
      if (priorMode !== "global" && !nonInteractive) {
        p.note(
          [
            "This is your first global install of oh-my-agent.",
            "Scope:",
            `  - SSOT: ${join(installRoot, ".agents")}/  (all skills, workflows, rules)`,
            `  - Vendor configs: ${userFolder("claude")}, ${userFolder("codex")}, ~/.gemini/, ${userFolder("qwen")}  (symlinks + settings)`,
            `  - Lock file: ${lockPath(installRoot)}`,
            "Existing per-project installs are not affected.",
          ].join("\n"),
        );
        const firstRunConsent = await p.confirm({
          message: "Proceed with the global install?",
          initialValue: false,
        });
        if (p.isCancel(firstRunConsent) || !firstRunConsent) {
          p.cancel("Cancelled.");
          process.exit(0);
        }
      }
    }

    // Run all migrations (legacy dirs, shared layout, config rename).
    // Vendor selection has not been prompted yet, so no vendor-owned file may
    // be touched here — `vendors: []` blocks those writes. The post-install
    // pass below re-runs every migration with the selection the user made.
    const migrationStatus = runMigrationsWithStatus(installRoot, {
      vendors: [],
    });
    if (migrationStatus.actions.length > 0) {
      p.note(
        migrationStatus.actions.map((m) => `${pc.green("✓")} ${m}`).join("\n"),
        "Migration",
      );
    }
    if (migrationStatus.deferred.length > 0) {
      p.note(
        migrationStatus.deferred.map(({ error }) => error).join("\n"),
        "Migrations deferred",
      );
    }

    // Detect and offer to remove competing tools (skipped in non-interactive
    // mode — destructive HOME-level operation should stay opt-in).
    if (!nonInteractive) {
      await promptUninstallCompetitors(installRoot);
    }

    const spinner = p.spinner();
    spinner.start("Downloading...");

    let repoDir: string;
    let cleanup: () => void;
    let downloadWarnings: string[];
    try {
      // Pinned to the latest published release (checksum-verified asset
      // first); unreleased main-branch content only via OMA_UPDATE_CHANNEL.
      const result = await downloadAndExtract();
      repoDir = result.dir;
      cleanup = result.cleanup;
      downloadWarnings = result.warnings ?? [];
    } catch (error) {
      spinner.stop("Download failed");
      p.log.error(error instanceof Error ? error.message : String(error));
      process.exit(1);
    }

    spinner.stop("Downloaded!");
    for (const warning of downloadWarnings) {
      p.log.warn(warning);
    }

    const language = resolveInstallLanguage(installRoot);

    // Preset first: it seeds the individual axis prompts below, which remain
    // overridable. An explicit legacy skill-only value stays skill-only; an
    // absent flag falls back to the saved bundle (or today's defaults).
    const presetName: InstallPresetName | undefined =
      options.preset !== undefined
        ? resolveInstallPresetName(options.preset, undefined)
        : nonInteractive
          ? resolveInstallPresetName(
              undefined,
              getExistingInstallPreset(installRoot),
            )
          : await promptInstallPreset(installRoot, cleanup);
    const installPreset: InstallPreset | undefined = presetName
      ? INSTALL_PRESETS[presetName]
      : undefined;

    const vendors = await promptVendors(installRoot, nonInteractive);

    const providerSelection = await promptProviders(
      installRoot,
      nonInteractive,
      cleanup,
      options,
    );

    const devToolsBrowsers = await promptDevToolsBrowsers(
      nonInteractive,
      cleanup,
      loadDevToolsBrowsers(installRoot),
      installPreset?.devToolsBrowsers,
    );

    await ensureAsideInstalled(devToolsBrowsers);
    reportEgoStatus(devToolsBrowsers);

    const modelPreset = await promptModelPreset(
      installRoot,
      vendors,
      nonInteractive,
      cleanup,
    );

    // A bundle still offers the skill override in interactive mode; a legacy
    // skill-only `--preset` is an explicit answer and keeps its old behavior.
    const selectedSkills = installPreset
      ? await promptPresetSkills(installPreset, nonInteractive)
      : (presetSkills ?? PRESETS.all ?? []);

    const variantSelections = await promptBackendVariant(
      selectedSkills,
      nonInteractive,
    );

    const selectedClis = await selectClisWithConsent(
      installRoot,
      vendors,
      nonInteractive,
      cleanup,
    );
    // Hermes has no project MCP scope. A declined HOME export must also
    // exclude its config writer and must not become recorded consent.
    const configuredVendors = vendors.filter(
      (vendor) => vendor !== "hermes" || selectedClis.includes("hermes"),
    );

    spinner.start("Installing skills...");

    let linkResult: ReturnType<typeof link> | null = null;

    try {
      try {
        installShared(repoDir, installRoot);
        installHooks(repoDir, installRoot);
        installAgents(repoDir, installRoot);
        installWorkflows(repoDir, installRoot);
        installRules(repoDir, installRoot);
        installConfigs(repoDir, installRoot, false);

        for (const skillName of selectedSkills ?? []) {
          spinner.message(`Installing ${pc.cyan(skillName)}...`);
          installSkill(
            repoDir,
            skillName,
            installRoot,
            variantSelections[skillName],
          );
        }

        spinner.stop("Skills installed!");

        // Persist the install choices before vendor MCP projection.
        persistInstallPreferences(installRoot, {
          language,
          modelPreset,
          vendors: configuredVendors,
          devToolsBrowsers,
          providers: providerSelection,
          installPreset: presetName,
        });

        if (loadProviders(installRoot).semantic_memory === "agentmemory") {
          spinner.start("Preparing shared memory...");
          try {
            spinner.stop(
              await prepareSharedMemory(installRoot, (message) =>
                spinner.message(message),
              ),
            );
          } catch (error) {
            const reason =
              error instanceof Error ? error.message : String(error);
            spinner.stop("Shared memory setup failed");
            p.log.warn(
              `Shared memory setup failed: ${reason}\nOMA continues without it; run \`oma memory status\` and \`oma memory setup --start\` to retry.`,
            );
          }
        }

        // Reconcile all vendor adaptations via the link kernel. agy HUD,
        // Claude .mcp.json seeding, vendor settings (Claude / Gemini / Qwen /
        // Codex telemetry-aware), Codex / Copilot workflow skills, Cursor MCP
        // + rules, and doc merging are all owned by link(). install handles
        // its own CLI skill symlinks below with the explicit consent list
        // (`selectedClis`), so we skip link's auto-detection here.
        spinner.start("Installing vendor adaptations...");
        linkResult = link({
          root: installRoot,
          vendorFilter: configuredVendors,
          qoderGlobalDefaults: configuredVendors.includes("qoder"),
          quiet: true,
          telemetry: isTelemetryEnabled(installRoot),
          refreshSymlinks: false,
          firstInstall,
        });
        spinner.stop("Vendor adaptations installed!");

        const bundledVersion = await getLocalVersion(repoDir);
        if (bundledVersion) {
          // The mode lets `oma doctor` tell project from global installs.
          await saveLocalVersion(installRoot, bundledVersion, getInstallMode());
        }

        const postInstallMigrations = runMigrations(installRoot, { vendors });
        if (postInstallMigrations.length > 0) {
          p.note(
            postInstallMigrations
              .map((m) => `${pc.green("✓")} ${m}`)
              .join("\n"),
            "Migration",
          );
        }
      } finally {
        cleanup();
      }

      const cliSymlinks = createVendorSymlinks(
        installRoot,
        selectedClis,
        selectedSkills,
      );

      // Expose workflows as slash-command skills by symlinking the workflow
      // files directly (no generated wrapper under .agents/skills).
      const installedWorkflows = getInstalledWorkflowNames(installRoot);
      const manifestSummary = inspectInstallManifests(
        installRoot,
        selectedSkills,
        installedWorkflows,
      );
      createVendorWorkflowSymlinks(
        installRoot,
        selectedClis,
        installedWorkflows,
      );

      p.note(
        [
          ...renderInstallManifestSummary(manifestSummary, {
            global: getInstallMode() === "global",
          }),
          "",
          pc.dim(`Location: ${join(installRoot, INSTALLED_SKILLS_DIR)}`),
          ...(cliSymlinks.created.length > 0
            ? [
                "",
                pc.cyan("Symlinks:"),
                ...cliSymlinks.created.map((s) => `${pc.green("→")} ${s}`),
              ]
            : []),
          ...(cliSymlinks.skipped.length > 0
            ? [
                "",
                pc.dim("Skipped:"),
                ...cliSymlinks.skipped.map((s) => pc.dim(`  ${s}`)),
              ]
            : []),
        ].join("\n"),
        "Installed",
      );

      // Surface link kernel's work to the user. Cursor export, doc merging,
      // and agy wiring are all done inside link() above — these messages are
      // for parity with the previous install UX.
      if (vendors.includes("cursor")) {
        p.log.success(pc.green("Cursor rules exported (.cursor/rules/)"));
      }
      for (const target of linkResult?.mergedDocs ?? []) {
        p.log.success(pc.green(`oma guide merged into ${target}`));
      }
      if (linkResult?.agyInstalled) {
        p.log.success(
          pc.green("Antigravity HUD installed (~/.gemini/antigravity-cli/)"),
        );
      } else if (linkResult?.agySkipReason) {
        p.log.warn(`agy: ${linkResult.agySkipReason}`);
      }

      // No vendor selected: the .agents/ SSOT is installed but nothing is wired
      // into a runtime, so oma won't trigger anywhere until the user links one.
      if (vendors.length === 0) {
        p.log.warn(
          `No CLI vendor configured — .agents/ is installed but no runtime is wired. Run \`${installCommand("oma link <vendor>")}\` (e.g. \`${installCommand("oma link claude")}\`) to activate one.`,
        );
      }

      // --- Serena Project Setup ---
      if (providerSelection.providers.code_intelligence === "serena") {
        // A global install has no project: its root is $HOME (or OMA_HOME),
        // which is not a codebase. Running per-project setup against it wrote
        // `~/.serena/project.yml` and appended $HOME to serena's `projects:`
        // list on every (re)install — see isForbiddenSerenaProjectRoot for what
        // that breaks. Serena resolves the real project from the session's
        // working directory at MCP start (`--project-from-cwd`), so there is
        // nothing for install to do here. Gating on the MODE (not just the
        // path) also skips the language scan, which would otherwise walk up to
        // 20k files under $HOME for no result.
        if (getInstallMode() === "global") {
          p.log.info(
            pc.dim(
              "Serena project setup skipped (global install) — serena resolves the project from your working directory.",
            ),
          );
        } else {
          // Detection from the project's own files wins; the skill-derived set
          // is the fallback for an empty scaffold, where there is nothing to
          // detect yet and pruning would be guesswork.
          const { languages: serenaLangs, prunable } = deriveSerenaLanguages(
            installRoot,
            inferSerenaLanguages(installRoot),
          );
          const { configured, maxAnswerChars, trustedProjects } =
            ensureSerenaProject(installRoot, serenaLangs, {
              prunable,
              trustAllProjects: loadSerenaConfig(installRoot).trustAllProjects,
            });
          if (configured === "created") {
            p.log.success(
              pc.green(`Serena project configured (${serenaLangs.join(", ")})`),
            );
          } else if (configured === "reconciled") {
            p.log.success(
              pc.green(`Serena languages updated (${serenaLangs.join(", ")})`),
            );
          }
          if (maxAnswerChars) {
            p.log.success(
              pc.green(
                "Serena default_max_tool_answer_chars set (avoids truncated search hits)",
              ),
            );
          }
          if (trustedProjects.changed) {
            p.log.success(
              pc.green(
                "Serena trusted_project_path_patterns set to ['**'] (opt out: serena.trust_all_projects: false)",
              ),
            );
          }
        }

        // The Serena MCP transport runs `command: "serena"` (migration 009), so
        // the binary must be on PATH. Best-effort self-install when missing —
        // graceful when `uv` is absent (e.g. CI), so install never hard-fails.
        const serenaBinary = ensureSerenaBinary({
          autoUpdate: loadSerenaConfig(installRoot).autoUpdate,
          onInstallStart: () =>
            p.log.info(
              "Installing serena-agent (uv tool install — first run may take a minute)…",
            ),
        });
        if (serenaBinary.status === "installed") {
          p.log.success(pc.green("Installed serena-agent"));
        } else if (serenaBinary.status === "upgraded") {
          p.log.success(pc.green("Upgraded serena-agent"));
        } else if (serenaBinary.status === "unchecked") {
          p.log.warn(serenaBinary.message);
        } else if (serenaBinary.status === "incompatible") {
          p.log.warn(serenaReplUpgradeMessage(serenaBinary.version));
        } else if (serenaBinary.status === "installed-not-on-path") {
          p.log.warn(
            "Installed serena-agent, but `serena` is not on PATH — run `uv tool update-shell`, then restart your terminal or IDE.",
          );
        } else if (serenaBinary.status === "install-failed") {
          p.log.warn(
            `serena-agent install failed — run \`${SERENA_INSTALL_HINT}\` manually.`,
          );
        } else if (serenaBinary.status === "uv-missing") {
          p.log.warn(
            `serena not found and uv is unavailable — install uv, then run \`${SERENA_INSTALL_HINT}\`.`,
          );
        }

        const contexts = ensureOmaSerenaContexts();
        if (contexts.changed.length > 0) {
          p.log.success(
            pc.green("Serena code-intelligence context configured"),
          );
        }
        if (contexts.failed.length > 0) {
          p.log.warn(
            `Could not install Serena's OMA context: ${contexts.failed.join(", ")}`,
          );
        }
        await storeSerenaHandshakeDetached(installRoot, { wait: false });
      } else if (providerSelection.providers.code_intelligence === "gortex") {
        // --- Gortex Project Setup ---
        // Same gating as Serena: a global install's root is $HOME, which is
        // not a codebase — tracking it would crawl the whole home directory.
        if (getInstallMode() === "global") {
          p.log.info(
            pc.dim(
              "Gortex project setup skipped (global install) — run `oma update` inside a project to track it.",
            ),
          );
        } else {
          const gortex = setUpGortex(installRoot);
          for (const note of gortex.notes)
            if (gortex.ready) p.log.info(note);
            else p.log.warn(note);
        }
      } else {
        const { notes } = await setUpOmaCode((message) => p.log.info(message));
        for (const note of notes) p.log.warn(note);
      }

      // Recommended global git settings (opt-in; skipped in CI / --yes).
      reportProviderSetup(providerSelection);
      await maybeApplyRecommendedGitConfig({ nonInteractive });

      // Task 32 — Outro next-steps guidance (T2.7)
      p.note(
        [
          "1. Open your project in your IDE",
          "2. Type /work to spawn a multi-agent workflow",
          "3. Run `oma doctor` if anything looks off",
        ].join("\n"),
        "Next steps",
      );
      p.outro(pc.green("Done!"));

      if (getInstallMode() === "global" && explicitYes)
        p.log.info(pc.dim("Skipped GitHub star prompt (--global + --yes)."));
      else await maybePromptGitHubStar(nonInteractive, explicitYes);
    } catch (error) {
      spinner.stop("Installation failed");
      p.log.error(error instanceof Error ? error.message : String(error));
      process.exit(1);
    }
  } finally {
    releaseLock();
  }
}
