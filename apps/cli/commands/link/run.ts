import { existsSync, readFileSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import pc from "picocolors";
import {
  OPENCODE_FAMILY_HOSTS,
  OPENCODE_FAMILY_VENDORS,
} from "../../../../packages/vendors/opencode-family.js";
import { CLI_SKILLS_DIR, hookAndRoleHosts } from "../../constants/vendors.js";
import { AGENT_OUTPUT_DIRS, ensureDirectory } from "../../io/agent-output.js";
import { ensureCoAuthorGuardHook, OMA_HOOKS_DIR } from "../../io/git-hooks.js";
import { ensureOmaProjectGitignore } from "../../io/gitignore.js";
import { installVendorAgents } from "../../platform/agent-composer.js";
import {
  claudeMdShadowsAgentsMd,
  ensureAgentsMdImport,
} from "../../platform/agents-md-import.js";
import { definitionLinkNotes } from "../../platform/definition-links.js";
import {
  isProjectModeInHome,
  safeGetInstallMode,
  safeGetInstallRoot,
} from "../../platform/install-context.js";
import {
  findLinkTexts,
  linkTextsMessage,
  neededLinkProblem,
} from "../../platform/link-texts.js";
import {
  changedCommandNotes,
  findOldEntries,
  moveToSharedFolder,
  oldEntryNotes,
} from "../../platform/old-host-entries.js";
import {
  installOpencodePlugin,
  opencodeFamilyConfigDir,
  opencodeFamilyConfigPath,
  registerOpencodePlugin,
} from "../../platform/opencode-plugin-composer.js";
import {
  otherInstallations,
  recordHostFolders,
} from "../../platform/other-host-folders.js";
import { installPiExtension } from "../../platform/pi-extension-composer.js";
import { syncProviderMcp } from "../../platform/provider-mcp.js";
import {
  mergeRulesIndexForVendor,
  vendorDocFile,
} from "../../platform/rules.js";
import { sharedSkillsDir } from "../../platform/skills-installer/vendor-dirs.js";
import { LINK_IS_TEXT } from "../../platform/skills-installer/vendor-links.js";
import {
  createVendorSymlinks,
  createVendorWorkflowSymlinks,
  detectExistingCliSymlinkDirs,
  getInstalledSkillNames,
  getInstalledWorkflowNames,
  isExtensionVendor,
  isHookVendor,
  readVendorsFromConfig,
  vendorRequiresHomeConsent,
  vendorSkillsDir,
} from "../../platform/skills-installer.js";
import { installVendorAdaptations } from "../../platform/vendor-adapter.js";
import type { CliTool, CliVendor } from "../../types/index.js";
import {
  isTelemetryEnabled,
  loadDevToolsBrowsers,
  loadOmaConfig,
} from "../../utils/config.js";
import { tildePath } from "../../utils/display-path.js";
import { hostFolder, hostPath, isFolderHost } from "../../utils/host-folder.js";
import { joinNames } from "../../utils/join-names.js";
import { linkTextInTheWay, throughLinkText } from "../../utils/link-text.js";
import { syncBrowserMcp } from "../../vendors/browser-mcp.js";
import { syncRemoteMcp } from "../../vendors/remote-mcp.js";
import { syncVendorSettings } from "./internal/vendor-settings.js";
import type { LinkPlanEntry } from "./plan.js";
import { renderLinkPlan } from "./plan.js";
import { refuseUnknownHosts } from "./unknown-hosts.js";

export interface LinkOptions {
  /**
   * Reconcile only these vendors. Defaults to the `vendors:` list in
   * `.agents/oma-config.yaml`, then to `ALL_CLI_VENDORS`.
   */
  vendorFilter?: string[];
  /**
   * Stop on a name in `vendorFilter` that is no host. `oma link` sets it for
   * the names the user typed; `install` and `update` pass a project's settings,
   * where an old name must not stop the run.
   */
  rejectUnknownHosts?: boolean;
  qoderGlobalDefaults?: boolean;
  /** Print only errors and warnings; the caller renders the result. */
  quiet?: boolean;
  /** Telemetry opt-in. Read from `oma-config.yaml` when omitted. */
  telemetry?: boolean;
  /**
   * Link skills and workflows into the folders of this run's vendors that do
   * not read the shared one (default). `install` and `update` do it with their
   * own vendor list.
   */
  refreshSymlinks?: boolean;
  /**
   * The first install of this project, the only run that may point git's
   * `core.hooksPath` at oma's hooks.
   */
  firstInstall?: boolean;
  /**
   * Definition root to reconcile. Project mode writes vendor projections here;
   * global mode reads definitions here and writes native vendor paths under
   * HOME. Defaults to the install context resolved by the CLI bootstrap.
   */
  root?: string;
  /**
   * Preview: walk the same steps and record every target into
   * {@link LinkResult.plan}, but write nothing. What only a writer can tell
   * (`mergedDocs`, `agyInstalled`) stays empty.
   */
  dryRun?: boolean;
}

export interface LinkResult {
  /** Hook vendors processed via {@link installVendorAdaptations}. */
  vendors: CliVendor[];
  /** True when the Antigravity HUD was successfully wired into HOME. */
  agyInstalled: boolean;
  /** Human reason returned by the agy installer when it skipped. */
  agySkipReason?: string;
  /** Vendor doc files that were merged (only ever `["AGENTS.md"]`). */
  mergedDocs: string[];
  /** Every target this pass wrote, or would write in a preview. */
  plan: LinkPlanEntry[];
  /** Notes for the caller to show when it runs link quietly. */
  definitionLinks: string[];
}

/** Why `root` cannot be linked, or undefined when it can. */
function refusal(root: string, explicitRoot: boolean): string | undefined {
  const mode = safeGetInstallMode();
  // #788 — standalone `oma link` from $HOME without --global: `<root>/.claude/
  // settings.json` is then the user's GLOBAL Claude settings, and project-mode
  // rendering would replace its `$HOME/.claude/hooks/...` commands with
  // `$CLAUDE_PROJECT_DIR/...`, breaking every hook and the statusline in every
  // project. install/update pass `root` and have their own consent for it.
  // `homedir()` is passed from here (not defaulted inside install-context) so
  // the test setup's early import of install-context cannot pin the real HOME.
  if (!explicitRoot && isProjectModeInHome(root, mode, homedir()))
    return (
      `Refusing to link in HOME without --global: ${join(root, ".claude", "settings.json")} is your global Claude Code settings, and a project-mode link would rewrite its hook paths to $CLAUDE_PROJECT_DIR. ` +
      `Run ${pc.cyan("oma link --global")} to reconcile the HOME install, or cd to a project directory first.`
    );
  // Name the root that was searched: the message is otherwise the same for
  // "not installed" and "installed globally, linked without --global".
  if (!existsSync(join(root, ".agents")))
    return `No .agents/ directory found in ${root}. Run ${pc.cyan("oma install")} first${
      mode === "project"
        ? `, or pass ${pc.cyan("--global")} to link the HOME install`
        : ""
    }.`;
  return neededLinkProblem(root);
}

/** One line for each reason that `<where> (<reason>)` entries give. */
function skipLines(skipped: readonly string[]): string[] {
  const byReason = new Map<string, string[]>();
  for (const entry of skipped) {
    const [, where = "", reason = ""] = /^(.+?) \((.*)\)$/.exec(entry) ?? [];
    // `linkTextsMessage` names a link that Git holds as text.
    if (!where || reason === "already linked" || reason === LINK_IS_TEXT)
      continue;
    byReason.set(reason, [...(byReason.get(reason) ?? []), where]);
  }
  return [...byReason].map(
    ([reason, where]) => `Skipped (${reason}): ${where.join(", ")}`,
  );
}

/**
 * Regenerate all vendor-specific files (.claude/, .cursor/, .codex/, etc.)
 * from the SSOT in .agents/ without a full install or update.
 *
 * The single vendor-reconciliation kernel: `oma link` is a thin wrapper, and
 * `oma install` / `oma update` call it with `quiet: true` after their own
 * setup, so a new vendor only needs a change here.
 */
export function link(opts: LinkOptions = {}): LinkResult {
  // Never process.cwd(): `oma link --global` must reconcile OMA_HOME from any
  // directory.
  const root = opts.root ?? safeGetInstallRoot();
  const global = safeGetInstallMode() === "global";
  const nativeRoot = global ? homedir() : root;
  const { quiet = false, dryRun = false, firstInstall } = opts;
  const plan: LinkPlanEntry[] = [];
  const result: LinkResult = {
    vendors: [],
    agyInstalled: false,
    mergedDocs: [],
    plan,
    definitionLinks: [],
  };

  const refused = refusal(root, opts.root !== undefined);
  if (refused) {
    console.error(`${pc.red("✗")} ${refused}`);
    process.exitCode = 1;
    return result;
  }

  // Before the first write, also in a preview: a name that is no host stops
  // the run here.
  if (opts.rejectUnknownHosts && refuseUnknownHosts(opts.vendorFilter))
    return result;

  const record = (
    path: string,
    kind: LinkPlanEntry["kind"],
    reason: string,
  ): void => {
    if (!linkTextInTheWay(path)) plan.push({ path, kind, reason });
  };
  /** Record a target and write it, or only record it in a preview. */
  const step = <T>(
    path: string,
    kind: LinkPlanEntry["kind"],
    reason: string,
    write: () => T,
  ): T | undefined => {
    record(path, kind, reason);
    return dryRun ? undefined : write();
  };
  const done = (line: string): void => {
    if (!quiet && !dryRun) console.log(`${pc.green("✓")} ${line}`);
  };
  // Printed even in quiet mode.
  const warn = (line: string): void => console.log(`${pc.yellow("⚠")} ${line}`);
  /** A host's folder for a message: `local` in a project, else the real one. */
  const shown = (path: string, local: string): string =>
    global ? tildePath(path) : local;

  // 0. The shared folder, which most hosts read, and then oma's old entries in
  //    the folders of every host, selected or not.
  record(sharedSkillsDir(root), "link", "skills and workflows for every host");
  const { removed, skipped } = dryRun
    ? { removed: findOldEntries(root), skipped: [] }
    : moveToSharedFolder(root);
  for (const { path, label, reason } of oldEntryNotes(root, removed)) {
    record(path, "remove", reason);
    done(`removed ${label} (${reason})`);
  }
  if (!quiet) skipLines(skipped).forEach(warn);

  // 1. Resolve the vendor list.
  const vendors = (opts.vendorFilter ??
    readVendorsFromConfig(root)) as CliVendor[];
  const hookVendors = vendors.filter(isHookVendor);
  const definitionLinks = definitionLinkNotes(root, vendors);
  result.definitionLinks = [
    ...definitionLinks.values(),
    ...changedCommandNotes(root),
  ];
  const scope = { global, dryRun };

  /** Settings shared by all vendors; each projector honors `dryRun`. */
  const syncShared = (): void => {
    const browsers = loadDevToolsBrowsers(root);
    const written: [paths: string[], reason: string][] = [
      [
        browsers ? syncBrowserMcp(root, browsers, vendors, scope) : [],
        "browser MCP selection",
      ],
      [
        syncProviderMcp(root, vendors, scope),
        "code intelligence provider selection",
      ],
    ];
    // After the others: what ZCode gets depends on what they wrote.
    const remote = syncRemoteMcp(root, vendors, scope);
    written.push([remote.written, "MCP servers with an address"]);
    for (const [paths, reason] of written)
      for (const path of paths) record(path, "write", reason);
    if (!quiet && !dryRun)
      for (const note of remote.notes) console.log(`${pc.blue("●")} ${note}`);
  };

  // Return only for an empty selection, which means "write nothing for a host".
  // A selection without a hook vendor still needs AGENTS.md, `.gitignore` and
  // the commit hook below.
  if (vendors.length === 0) {
    if (!quiet) warn("No vendors to link.");
    syncShared();
    return result;
  }

  // 2. Hosts without a settings-file hook bridge.
  if (vendors.includes("pi")) {
    const piDir = hostPath(nativeRoot, global ? ".pi/agent" : ".pi", global);
    step(join(piDir, "extensions", "oma"), "write", "installPiExtension", () =>
      installPiExtension(root, nativeRoot),
    );
    done(`pi (${shown(piDir, ".pi")}/extensions/oma/)`);
  }
  // The opencode family loads in-process plugins from `<host dir>/plugins/`.
  // The bridge sits in a nested `oma/` folder that their flat auto-discovery
  // skips, so it is registered in `<host>.jsonc`.
  for (const host of OPENCODE_FAMILY_VENDORS) {
    if (!vendors.includes(host)) continue;
    const { projectDir } = OPENCODE_FAMILY_HOSTS[host];
    const suffix = host === "opencode" ? "" : ` (${host})`;
    const hostDir = opencodeFamilyConfigDir(nativeRoot, host);
    const dir = shown(hostDir, projectDir);
    step(
      join(hostDir, "plugins", "oma"),
      "write",
      `installOpencodePlugin${suffix}`,
      () => installOpencodePlugin(root, nativeRoot, host),
    );
    const agents = step(
      join(hostDir, "agents"),
      "write",
      `installVendorAgents (${host})`,
      () => installVendorAgents(root, nativeRoot, host),
    );
    // Rewrites an existing <host>.json in place, else creates <host>.jsonc.
    step(
      opencodeFamilyConfigPath(hostDir, host),
      "write",
      `registerOpencodePlugin${suffix}`,
      () => registerOpencodePlugin(nativeRoot, host),
    );
    // A zero-agent link is silent data loss: per-agent model pins in
    // oma-config.yaml never reach <host dir>/agents/.
    if (agents === 0 && !definitionLinks.has(join(hostDir, "agents")))
      warn(
        `${host}: no agents generated from ${join(root, ".agents", "agents")} — ${dir}/agents/ left untouched.`,
      );
    else if (agents)
      done(`${host} (${dir}/plugins/oma/, ${dir}/agents/ — ${agents} agents)`);
  }

  // 3. Agents, hooks and rules of the hook vendors. Each vendor's output dirs
  //    are declared in its variant JSON, so the plan names the scope.
  const hosts = hookAndRoleHosts(hookVendors);
  const codexHooksPath = hostPath(nativeRoot, ".codex/hooks.json", global);
  const codexHooks = (): string | undefined =>
    vendors.includes("codex") && existsSync(codexHooksPath)
      ? readFileSync(codexHooksPath, "utf-8")
      : undefined;
  const codexHooksBefore = codexHooks();
  if (hookVendors.length > 0) {
    if (!quiet && !dryRun)
      console.log(
        `${pc.blue("●")} Linking vendors: ${hookVendors.map((v) => pc.cyan(v)).join(", ")}`,
      );
    if (global)
      for (const host of hosts) {
        if (!isFolderHost(host)) continue;
        const { install, standard } = hostFolder(host);
        if (install !== standard)
          record(install, "write", `installVendorAdaptations (${host})`);
      }
    step(nativeRoot, "write", `installVendorAdaptations ×${hosts.length}`, () =>
      installVendorAdaptations(root, nativeRoot, hosts),
    );
    if (hosts.length > hookVendors.length) {
      const dir = shown(hostPath(nativeRoot, ".grok", global), ".grok");
      done(`cursor (${dir}/hooks/, ${dir}/agents/ for Grok Build 2)`);
    }
  }
  const codexHooksChanged = codexHooks() !== codexHooksBefore;

  // 4. Vendor settings files and host trust.
  const { agyInstalled, agySkipReason, hostTrust } = syncVendorSettings({
    qoderGlobalDefaults: opts.qoderGlobalDefaults === true,
    root,
    nativeRoot,
    configuredVendors: vendors,
    telemetryOptions: { telemetry: opts.telemetry ?? isTelemetryEnabled(root) },
    dryRun,
    quiet,
    record,
  });
  Object.assign(result, { vendors: hookVendors, agyInstalled, agySkipReason });
  // Codex runs a hook only once its declaration hash is trusted. Changed hooks
  // whose trust could not be recorded would silently not run.
  const codexTrust = hostTrust.codex;
  if (codexHooksChanged && (!codexTrust || codexTrust.reason))
    warn(
      `Codex hooks installed/updated but not trusted${codexTrust?.reason ? ` (${codexTrust.reason})` : ""} — run ${pc.cyan("codex")} and use ${pc.cyan("/hooks")} to trust them (untrusted hooks do not run).`,
    );
  syncShared();

  // 5. AGENTS.md, the only managed doc. Its OMA block describes every vendor
  //    recorded in oma-config, also in a filtered run (`oma link cursor`), or
  //    that run would drop the other vendors' instructions.
  const docVendors = [...new Set([...readVendorsFromConfig(root), ...vendors])];
  const docVendor = docVendors.find((v) => vendorDocFile(v) === "AGENTS.md");
  if (docVendor) {
    const extension = isExtensionVendor(docVendor) ? ` (${docVendor})` : "";
    const merged = step(
      throughLinkText(join(nativeRoot, "AGENTS.md")),
      "write",
      `mergeRulesIndexForVendor${extension}`,
      () => mergeRulesIndexForVendor(nativeRoot, docVendor, docVendors, root),
    );
    if (merged) result.mergedDocs.push("AGENTS.md");
  }
  // Claude Code reads CLAUDE.md alone when both files exist, unless CLAUDE.md
  // imports AGENTS.md. Never create CLAUDE.md; only append the import line to
  // a user-owned file that would otherwise shadow the block just written.
  if (docVendors.includes("claude") && claudeMdShadowsAgentsMd(nativeRoot)) {
    const added = step(
      throughLinkText(join(nativeRoot, "CLAUDE.md")),
      "write",
      "ensureAgentsMdImport",
      () => ensureAgentsMdImport(nativeRoot, root),
    );
    if (added) done("CLAUDE.md: added @AGENTS.md import");
  }

  // 6. Skills and workflows for the hosts that read only their own folder.
  if (opts.refreshSymlinks !== false) {
    const existing = detectExistingCliSymlinkDirs(root);
    // An unfiltered run also refreshes folders of unselected vendors, except
    // without a hook vendor: a `.claude/skills` in an OpenCode-only project is
    // the user's, not a folder an earlier link filled.
    const discover = opts.vendorFilter === undefined && hookVendors.length > 0;
    // HOME folders need the consent `oma install` recorded in oma-config. A
    // config without a vendor list records none, so link refreshes only the
    // ones that are there.
    const consented = Array.isArray(loadOmaConfig(root)?.vendors)
      ? readVendorsFromConfig(root)
      : existing;
    const clis = (Object.keys(CLI_SKILLS_DIR) as CliTool[]).filter(
      (cli) =>
        !CLI_SKILLS_DIR[cli].native &&
        (vendors.includes(cli) || (discover && existing.includes(cli))) &&
        (!vendorRequiresHomeConsent(cli) || consented.includes(cli)),
    );
    const skills = getInstalledSkillNames(root);
    const workflows = getInstalledWorkflowNames(root);
    for (const cli of clis)
      record(
        vendorSkillsDir(cli, root),
        "link",
        `${skills.length} skills, ${workflows.length} workflows`,
      );
    if (!dryRun && clis.length > 0) {
      const skipped = [
        ...(createVendorSymlinks(root, clis, skills)?.skipped ?? []),
        ...(workflows.length > 0
          ? (createVendorWorkflowSymlinks(root, clis, workflows)?.skipped ?? [])
          : []),
      ];
      if (!quiet) skipLines(skipped).forEach(warn);
    }
  }

  // 7. Folders that a variable gave the hosts, or gave them last time. What an
  //    earlier run wrote into another folder stays: the user may use both.
  if (global) {
    if (!dryRun) recordHostFolders(root);
    const others = otherInstallations(root).map(tildePath);
    if (others.length > 0)
      warn(
        `oh-my-agent is also installed in ${joinNames(others)}, and stays there. ${pc.cyan("oma uninstall --global")} removes it from every folder.`,
      );
  }

  // 8. Project hygiene. A global install has no repository of its own.
  if (!global) {
    step(join(root, ".gitignore"), "write", "ensureOmaProjectGitignore", () =>
      ensureOmaProjectGitignore(root),
    );
    // On Linux, Codex opens a folder only when it is there before a command
    // starts, so an agent there could not make these two itself.
    for (const path of AGENT_OUTPUT_DIRS.map((dir) => join(root, dir)))
      if (!existsSync(path))
        step(path, "write", "ensureDirectory", () => ensureDirectory(path));
    // Agents type the `Co-authored-by:` trailer as literal text, and GitHub
    // credits whoever owns a mistyped address for good. Only a hook below the
    // agent can stop that, and it covers every vendor at once.
    const guard = step(
      join(root, OMA_HOOKS_DIR, "commit-msg"),
      "write",
      "ensureCoAuthorGuardHook",
      () => ensureCoAuthorGuardHook(root, { firstInstall }),
    );
    if (guard?.status === "written")
      done(`git: co-author guard (${OMA_HOOKS_DIR}/commit-msg)`);
    // An installed-but-inert hook reads as protection the user does not have.
    if (guard?.warning) warn(`co-author guard: ${guard.warning}`);
  }

  // 9. Summary.
  if (quiet) return result;
  if (dryRun) renderLinkPlan(plan, root);
  for (const vendor of hookVendors) done(vendor);
  if (agyInstalled) done("antigravity (~/.gemini/antigravity-cli/)");
  if (result.mergedDocs.length > 0) done("docs: AGENTS.md");
  if (!dryRun)
    console.log(`\n${pc.green("✓")} Linked ${vendors.length} vendor(s).`);
  const linkTexts = linkTextsMessage(findLinkTexts(root, vendors));
  if (linkTexts) warn(linkTexts);
  result.definitionLinks.forEach(warn);
  return result;
}
