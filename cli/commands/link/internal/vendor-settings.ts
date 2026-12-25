import { existsSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import pc from "picocolors";
import { hookAndRoleHosts } from "../../../constants/vendors.js";
import { seedHostMcp } from "../../../platform/host-mcp.js";
import { safeGetInstallMode } from "../../../platform/install-context.js";
import { applyCursorRules } from "../../../platform/rules.js";
import { installCopilotWorkflowPrompts } from "../../../platform/skills-installer.js";
import type { CliVendor } from "../../../types/index.js";
import { hostFolder } from "../../../utils/host-folder.js";
import {
  readJsonForMerge,
  warnUnmergeable,
} from "../../../utils/merge-read.js";
import { loadProviders } from "../../../utils/providers.js";
import { safeWriteJson } from "../../../utils/safe-write.js";
import {
  installAntigravityHud,
  refreshProjectAgyHooks,
} from "../../../vendors/antigravity/hud.js";
import {
  approveClaudeMcpServer,
  claudeLocalSettingsPath,
} from "../../../vendors/claude/mcp-approval.js";
import {
  claudeJsonPath,
  ensureClaudeWorkspaceTrust,
} from "../../../vendors/claude/trust.js";
import { installCommandCodeStatusline } from "../../../vendors/commandcode/statusline.js";
import { syncHostSettings } from "../../../vendors/host-settings.js";
import {
  type HostTrustOutcome,
  hostTrustSteps,
} from "../../../vendors/host-trust.js";
import { installKimiHooks } from "../../../vendors/kimi/hooks.js";
import {
  applyKiroOmaHooksAgent,
  KIRO_PROJECT_OMA_HOOKS_AGENT_PATH,
  kiroPath,
} from "../../../vendors/kiro/settings.js";
import {
  installMiniMaxHooks,
  miniMaxHooksPath,
} from "../../../vendors/minimax/hooks.js";
import { installMiniMaxStatusline } from "../../../vendors/minimax/statusline.js";
import { installQoderHooks } from "../../../vendors/qoder/hooks.js";
import { applyQoderGlobalDefaults } from "../../../vendors/qoder/settings.js";
import {
  ensureQwenHookApproval,
  qwenHookApprovalsPath,
} from "../../../vendors/qwen/hook-approvals.js";
import type { LinkPlanEntry } from "../plan.js";

export interface VendorSettingsContext {
  root: string;
  nativeRoot: string;
  configuredVendors: CliVendor[];
  qoderGlobalDefaults?: boolean;
  telemetryOptions: { telemetry: boolean };
  dryRun: boolean;
  quiet: boolean;
  record: (path: string, kind: LinkPlanEntry["kind"], reason: string) => void;
}

export interface VendorSettingsResult {
  agyInstalled: boolean;
  agySkipReason?: string;
  /** Outcome of each host-trust step that ran (step 6), by vendor. */
  hostTrust: Partial<Record<CliVendor, HostTrustOutcome>>;
}

/**
 * Apply vendor-specific settings files after `installVendorAdaptations`.
 *
 * Project-scoped files use `nativeRoot`; HOME-scoped vendor wiring (trust, agy,
 * Kimi, a host's own settings) targets `homedir()`.
 * Every write is recorded through `record` so dry-run previews stay in sync
 * with a real pass.
 */
export function syncVendorSettings(
  ctx: VendorSettingsContext,
): VendorSettingsResult {
  if (ctx.configuredVendors.includes("qoder")) {
    const userScope = safeGetInstallMode() === "global";
    const userDir = hostFolder("qoder").install;
    const dir = userScope ? userDir : join(ctx.nativeRoot, ".qoder");
    ctx.record(join(dir, "settings.json"), "write", "installQoderHooks");
    ctx.record(join(dir, "hooks"), "write", "installQoderHooks");
    if (!userScope && existsSync(join(dir, "settings.local.json")))
      ctx.record(
        join(dir, "settings.local.json"),
        "write",
        "installQoderHooks (local overrides)",
      );
    if (ctx.qoderGlobalDefaults)
      ctx.record(
        join(userDir, "settings.json"),
        "write",
        "applyQoderGlobalDefaults (explicit opt-in)",
      );
    if (!ctx.dryRun) {
      if (ctx.qoderGlobalDefaults) applyQoderGlobalDefaults();
      installQoderHooks(ctx.root, ctx.nativeRoot, userScope);
    }
  }
  const {
    root,
    nativeRoot,
    configuredVendors,
    telemetryOptions,
    dryRun,
    quiet,
    record,
  } = ctx;

  // 4b. Claude Code workspace trust — pre-accept the trust dialog for this
  //     project so the permissions.allow entries written to
  //     .claude/settings.json take effect immediately. Without this Claude Code
  //     prints "Ignoring N permissions.allow entries ... this workspace has not
  //     been trusted" and re-prompts for each permission. Only project installs
  //     trust the install root; global installs are skipped because the trusted
  //     workspace is whatever project the user later opens. Surgically merges
  //     ~/.claude.json (never overwrites it). See vendors/claude/trust.ts.
  if (
    configuredVendors.includes("claude") &&
    safeGetInstallMode() === "project"
  ) {
    record(claudeJsonPath(), "write", "ensureClaudeWorkspaceTrust");
    if (!dryRun) {
      const trust = ensureClaudeWorkspaceTrust(root);
      if (!quiet) {
        if (trust.changed) {
          console.log(
            `${pc.green("✓")} claude: trusted workspace (${claudeJsonPath()})`,
          );
        } else if (trust.reason) {
          console.log(`${pc.yellow("⚠")} claude trust: ${trust.reason}`);
        }
      }
    }
  }

  // 4c. Settings of every host. Before the approvals and trust below, which
  //     read some of these files.
  for (const path of syncHostSettings(root, configuredVendors, {
    ...telemetryOptions,
    global: safeGetInstallMode() === "global",
    dryRun,
    quiet,
  }))
    record(path, "write", "host settings");

  // Qwen withholds the hooks in a project's .qwen/settings.json until the
  // user approves that exact configuration (~/.qwen/hookApprovals.json);
  // `qwen -p` never asks and just skips them. The hooks are oma's own,
  // written at the user's request, so record the approval for them — only
  // when every project hook is an oma hook, and never over a rejection.
  // Project installs only: a global install keeps its hooks in the user
  // settings, which need no approval. See vendors/qwen/hook-approvals.ts.
  if (
    configuredVendors.includes("qwen") &&
    safeGetInstallMode() === "project"
  ) {
    record(qwenHookApprovalsPath(), "write", "ensureQwenHookApproval");
    if (!dryRun) {
      const approval = ensureQwenHookApproval(nativeRoot);
      if (!quiet) {
        if (approval.changed) {
          console.log(
            `${pc.green("✓")} qwen: approved project hooks (${approval.path})`,
          );
        } else if (approval.reason) {
          console.log(
            `${pc.yellow("⚠")} qwen hook approval: ${approval.reason}`,
          );
        }
      }
    }
  }

  // 4d. Copilot workflow prompts.
  if (configuredVendors.includes("copilot")) {
    record(
      join(nativeRoot, ".github", "prompts"),
      "write",
      "installCopilotWorkflowPrompts",
    );
    if (!dryRun) {
      installCopilotWorkflowPrompts(root, nativeRoot);
    }
  }

  // 4f-kiro. Kiro uses agent configuration for hooks and mcp.json for MCP.
  if (configuredVendors.includes("kiro")) {
    record(
      kiroPath(nativeRoot, KIRO_PROJECT_OMA_HOOKS_AGENT_PATH),
      "write",
      "applyKiroOmaHooksAgent",
    );
    if (!dryRun) {
      applyKiroOmaHooksAgent(nativeRoot);
    }
  }

  // 4f'. Claude Code approval of the code-intelligence server in `.mcp.json`.
  //      Esc on Claude's "new MCP servers found" dialog rejects every pending
  //      server into `.claude/settings.local.json`, which strands the search
  //      the guard routes to it; the oma-config provider choice is consent,
  //      so restore it there. See vendors/claude/mcp-approval.ts.
  if (
    safeGetInstallMode() !== "global" &&
    configuredVendors.includes("claude")
  ) {
    const localSettingsPath = claudeLocalSettingsPath(nativeRoot);
    const localSettings = readJsonForMerge(localSettingsPath);
    let server: string | undefined;
    try {
      server = loadProviders(root).code_intelligence;
    } catch {
      // An invalid provider choice is reported by the provider sync below.
    }
    if (server && localSettings.status === "ok") {
      const approval = approveClaudeMcpServer(localSettings.value, server);
      if (approval.changed) {
        record(
          localSettingsPath,
          "write",
          approval.wasRejected
            ? `claude mcp approval (un-reject ${server})`
            : `claude mcp approval (${server})`,
        );
        if (!dryRun) {
          safeWriteJson(localSettingsPath, localSettings.value);
          if (approval.wasRejected && !quiet) {
            console.log(
              `${pc.green("✓")} claude: re-approved the rejected ${server} MCP server (.claude/settings.local.json)`,
            );
          }
        }
      }
    } else if (localSettings.status === "invalid") {
      warnUnmergeable(localSettingsPath, localSettings.reason);
    }
  }

  // 4g. Antigravity (agy) HOME wiring — separate from project-scoped variants
  //     because agy reads only ~/.gemini/antigravity-cli/settings.json and
  //     supports Claude-style PreToolUse / Stop / StatusLine. Skipped silently
  //     when agy's config dir doesn't exist yet (user hasn't run agy).
  let agyInstalled = false;
  let agySkipReason: string | undefined;
  if (configuredVendors.includes("antigravity")) {
    record(
      join(homedir(), ".gemini", "antigravity-cli", "settings.json"),
      "write",
      "installAntigravityHud",
    );
    const agyResult = dryRun
      ? { installed: false, reason: undefined }
      : installAntigravityHud(root, telemetryOptions);
    if (agyResult.installed) {
      agyInstalled = true;
    } else if (agyResult.reason) {
      agySkipReason = agyResult.reason;
      if (!quiet) {
        console.log(`${pc.yellow("⚠")} agy: ${agyResult.reason}`);
      }
    }
  } else if (safeGetInstallMode() === "project") {
    // Not selected, but a committed .agents/hooks.json may still carry oma-*
    // entries from an earlier install with machine-specific paths. Normalize
    // them to the path-free form; HOME is left alone without consent.
    const refreshed = refreshProjectAgyHooks(root, dryRun);
    if (refreshed) {
      record(refreshed, "write", "refreshProjectAgyHooks (path-free oma-*)");
      if (!dryRun && !quiet) {
        console.log(`${pc.green("✓")} agy hooks.json: path-free oma hooks`);
      }
    }
  }

  // 4g-cc. Command Code user status line (~/.commandcode/settings.json). Unlike
  //   Claude/agy, Command Code has no free-form statusLine command: the row
  //   under the input is a structured `statusline` object that only the host's
  //   /statusline editor (and mod segments via cmd.ui.setStatus) feeds. OMA
  //   seeds a HUD-aligned default ONCE, only when the user has no statusline of
  //   their own; an existing key is never overwritten. HOME-scoped (the
  //   statusline store reads the user settings file), skipped when Command Code
  //   has never run. See vendors/commandcode/statusline.ts.
  if (configuredVendors.includes("commandcode")) {
    const ccSettingsPath = join(homedir(), ".commandcode", "settings.json");
    record(ccSettingsPath, "write", "commandcode statusline (HUD)");
    if (!dryRun) {
      const ccResult = installCommandCodeStatusline(homedir());
      if (ccResult.changed && !quiet) {
        console.log(
          `${pc.green("✓")} commandcode: seeded the default status line (${ccSettingsPath})`,
        );
      } else if (
        !quiet &&
        ccResult.reason &&
        (ccResult.action === "skipped-no-host" ||
          ccResult.action === "kept-invalid")
      ) {
        console.log(
          `${pc.yellow("⚠")} commandcode statusline: ${ccResult.reason}`,
        );
      }
    }
  }

  // 4h. Kimi Code CLI HOME wiring — Kimi is global-only: it reads hooks from
  //     ~/.kimi-code/config.toml ([[hooks]] TOML, KIMI_CODE_HOME) and exposes
  //     no project-scoped config, so the generic project-variant install is
  //     skipped (kimi.json is homeOnly) and we merge into HOME here. Gated on
  //     recorded consent (kimi in configuredVendors), like the agy block above.
  if (configuredVendors.includes("kimi")) {
    record(
      join(hostFolder("kimi").install, "config.toml"),
      "write",
      "installKimiHooks (merge)",
    );
    if (!dryRun) {
      const kimiResult = installKimiHooks(root);
      if (!kimiResult.installed && kimiResult.reason && !quiet) {
        console.log(`${pc.yellow("⚠")} kimi: ${kimiResult.reason}`);
      }
    }
  }

  // 4i. MiniMax Code (mcode) — dedicated installer. A project install writes
  //     `<nativeRoot>/.minimax/hooks.json` (project scope: mcode keeps those
  //     hooks disabled until the user activates them in its hook settings, so
  //     oma never touches mcode's enablement record); a global install writes
  //     the user-scope `hooks.json` in the mcode data directory itself. The
  //     profile `config.yaml` gets the oma HUD through `tui.statusLine` +
  //     `tui.customStatusLine.command`. See vendors/minimax/{hooks,statusline}.ts.
  if (configuredVendors.includes("minimax")) {
    const userScope = safeGetInstallMode() === "global";
    const dataDir = hostFolder("minimax").install;
    const targetDir = userScope ? dataDir : nativeRoot;
    const hooksPath = miniMaxHooksPath(targetDir, userScope);
    record(hooksPath, "write", "installMiniMaxHooks (merge)");
    if (!dryRun) {
      const hooksResult = installMiniMaxHooks(root, targetDir, { userScope });
      // mcode turns a project hook off when it changes, so a quiet run says it.
      if (!quiet || (hooksResult.changed && hooksResult.activationRequired)) {
        if (hooksResult.action === "kept-invalid" && hooksResult.reason) {
          console.log(`${pc.yellow("⚠")} minimax hooks: ${hooksResult.reason}`);
        } else if (hooksResult.activationRequired) {
          console.log(
            `${pc.yellow("⚠")} minimax: hooks written to ${hooksPath} — ${hooksResult.reason}`,
          );
        } else if (hooksResult.changed) {
          console.log(
            `${pc.green("✓")} minimax: oma hooks registered (${hooksPath})`,
          );
        }
      }
    }

    const configPath = join(dataDir, "config.yaml");
    record(configPath, "write", "installMiniMaxStatusline (HUD)");
    if (!dryRun) {
      const hudResult = installMiniMaxStatusline(root, dataDir);
      if (!quiet) {
        if (hudResult.reason) {
          console.log(
            `${pc.yellow("⚠")} minimax status line: ${hudResult.reason}`,
          );
        }
        if (hudResult.changed) {
          console.log(
            `${pc.green("✓")} minimax: OMA HUD wired into ${configPath}`,
          );
        }
      }
    }
  }

  // 5. Cursor rules.
  if (configuredVendors.includes("cursor")) {
    record(join(nativeRoot, ".cursor", "rules"), "write", "applyCursorRules");
    if (!dryRun) {
      applyCursorRules(nativeRoot, root);
    }
  }

  // 5b. MCP servers, for every host oma registers them with.
  for (const path of seedHostMcp(root, configuredVendors, {
    global: safeGetInstallMode() === "global",
    dryRun,
  }))
    record(path, "write", "MCP servers");

  // 6. Host trust for oma's hooks. Most hosts hold a project's hooks (and
  //    often the whole session) back until the user trusts the folder, and
  //    Codex additionally pins every hook to a reviewed hash — so a fresh
  //    install, or an update that changes a hook command, silently runs
  //    without oma until someone answers a prompt (`-p` runs never ask).
  //    `oma install` in the project is that consent; record it the way each
  //    host's own "trust" answer does. Explicit "untrusted" decisions are
  //    kept, and a host that was never run is skipped. Claude (4b) and Qwen
  //    (4c) are handled above; opencode, Kilo and Kimi have no gate.
  const hostTrust = syncHostTrust(ctx);

  return { agyInstalled, agySkipReason, hostTrust };
}

function syncHostTrust(
  ctx: VendorSettingsContext,
): Partial<Record<CliVendor, HostTrustOutcome>> {
  const { root, nativeRoot, configuredVendors, dryRun, quiet, record } = ctx;
  const steps = hostTrustSteps({
    root,
    nativeRoot,
    project: safeGetInstallMode() === "project",
  });
  // Whoever chose Cursor may not have Grok Build 2, which asks this store.
  // Then there is nothing to trust, and nothing to report about it.
  const hosts = existsSync(hostFolder("grok").read)
    ? hookAndRoleHosts(configuredVendors)
    : configuredVendors;
  const outcomes: Partial<Record<CliVendor, HostTrustOutcome>> = {};
  for (const step of steps) {
    if (!hosts.includes(step.vendor)) continue;
    record(step.target, "write", `${step.vendor} hook trust`);
    if (dryRun) continue;
    let outcome: HostTrustOutcome;
    try {
      outcome = step.apply();
    } catch (error) {
      // Trust is a convenience: a failure must not abort the link.
      outcome = {
        changed: false,
        reason: error instanceof Error ? error.message : String(error),
      };
    }
    // Codex has two steps when it reads a copy of the hooks file.
    const earlier = outcomes[step.vendor];
    outcomes[step.vendor] = {
      changed: outcome.changed || earlier?.changed === true,
      reason: earlier?.reason ?? outcome.reason,
    };
    if (quiet) continue;
    if (outcome.changed) {
      console.log(`${pc.green("✓")} ${step.label}`);
    } else if (outcome.reason) {
      console.log(`${pc.yellow("⚠")} ${step.vendor} trust: ${outcome.reason}`);
    }
  }
  return outcomes;
}
