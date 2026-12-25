import * as p from "@clack/prompts";
import pc from "picocolors";
import { maybeApplyRecommendedGitConfig } from "../../../io/git-recommended.js";
import { checkStarred } from "../../../io/github.js";
import { serenaReplUpgradeMessage } from "../../../io/serena/binary.js";
import { formatDaemonFailure } from "../../../io/serena-daemon/failure.js";
import { installCommand } from "../../../utils/install-mode-text.js";
import { isUnattended } from "../../../utils/unattended.js";
import type { DoctorReport } from "../types.js";

export async function renderFooter(report: DoctorReport): Promise<void> {
  await renderGitRecommended(report);

  if (report.hasCoordinationStore) {
    p.note(
      `${pc.green("✅")} Coordination store directory exists\n${pc.dim(`${report.coordinationFileCount} coordination files found`)}`,
      "Coordination Store",
    );
  } else {
    p.note(
      `${pc.yellow("⚠️")} Coordination store directory not found\n${pc.dim("Dashboard will show 'No agents detected'")}`,
      "Coordination Store",
    );
  }

  if (
    report.serenaBinary.installed &&
    report.serenaBinary.replCompatible === false
  ) {
    p.note(
      `${pc.yellow("⚠️")} ${serenaReplUpgradeMessage(report.serenaBinary.version ?? "")}`,
      "Serena Binary",
    );
  } else if (report.serenaBinary.installed) {
    p.note(
      `${pc.green("✅")} serena binary on PATH\n${pc.dim(report.serenaBinary.version || "version not read: `serena --version` failed or did not finish in time")}`,
      "Serena Binary",
    );
  } else {
    p.note(
      `${pc.yellow("⚠️")} serena binary not found on PATH\n${pc.dim("MCP would fail with 'MCP error -32001: Request timed out'")}\n${pc.dim(`Fix: ${report.serenaBinary.installCmd}`)}`,
      "Serena Binary",
    );
  }

  renderSerenaTrust(report);
  renderSerenaDaemons(report);
  renderSerenaDaemonCleanup(report);
  if (report.serenaAdapter?.applicable) {
    const adapter = report.serenaAdapter;
    // A degraded adapter still serves Serena; upstream renamed something it
    // patches. Advisory, so it never turns the note into a failure.
    const advisories = (adapter.advisories ?? []).map(
      (advisory) => `${pc.yellow("⚠️")} ${advisory}`,
    );
    p.note(
      adapter.issues.length
        ? [...adapter.issues, ...advisories].join("\n")
        : [
            `Serena ${adapter.adapter?.version}: ${adapter.adapter?.degraded ? "Dart adapter degraded" : "Dart adapter ready"}`,
            ...advisories,
          ].join("\n"),
      "Serena Dart Adapter",
    );
  }
  renderSerenaReap(report);

  for (const doc of report.vendorDocs) {
    if (!doc.required) continue;
    const label = `./${doc.fileName}`;
    if (doc.hasOmaBlock && doc.shadowedByClaudeMd === true) {
      p.note(
        `${pc.yellow("⚠️")} OMA block found in ${label}, but ./CLAUDE.md has no @AGENTS.md import\n${pc.dim(`Claude Code reads CLAUDE.md alone when both exist. Run '${installCommand("oma link")}' to add the import`)}`,
        doc.fileName,
      );
    } else if (doc.hasOmaBlock) {
      p.note(`${pc.green("✅")} OMA block found in ${label}`, doc.fileName);
    } else {
      p.note(
        `${pc.yellow("⚠️")} OMA block missing in ${label}\n${pc.dim("Run 'oh-my-agent' to install or reinstall")}`,
        doc.fileName,
      );
    }
  }

  if (report.totalIssues === 0) {
    p.outro(pc.green("✅ All checks passed! Ready to use."));
  } else {
    p.outro(
      pc.yellow(`⚠️  Found ${report.totalIssues} issue(s). See details above.`),
    );
  }

  if (checkStarred()) {
    p.note(`${pc.green("⭐")} Thank you for starring oh-my-agent!`, "Support");
  } else {
    p.note(
      `${pc.yellow("❤️")} Enjoying oh-my-agent? Give it a star or sponsor!\n${pc.cyan("https://github.com/first-fluke/oh-my-agent")}\n${pc.dim("gh api --method PUT /user/starred/first-fluke/oh-my-agent")}\n${pc.dim("https://github.com/sponsors/first-fluke")}`,
      "Support",
    );
  }
}

/**
 * Report recommended global git settings, and offer to fix them when somebody
 * can answer. The report itself already holds the fix commands.
 */
async function renderGitRecommended(report: DoctorReport): Promise<void> {
  const git = report.gitRecommended;
  if (!git.available) {
    p.note(
      `${pc.dim("git not available — skipped recommended config check")}`,
      "Git Config",
    );
    return;
  }

  if (git.allOk) {
    const lines = git.items.map(
      (item) => `${pc.green("✅")} ${item.key}=${item.desired}`,
    );
    p.note(lines.join("\n"), "Git Config");
    return;
  }

  const lines = git.items.map((item) => {
    if (item.ok) {
      return `${pc.green("✅")} ${item.key}=${item.desired}`;
    }
    const current =
      item.current === null ? "unset" : JSON.stringify(item.current);
    return `${pc.yellow("⚠️")} ${item.key} ${pc.dim(`(${current}, want ${item.desired})`)}\n${pc.dim(`   ${item.fixHint}`)}`;
  });
  p.note(lines.join("\n"), "Git Config");

  // Offer the same opt-in apply path used by install/update.
  if (!isUnattended())
    await maybeApplyRecommendedGitConfig({ nonInteractive: false });
}

/**
 * Render the Serena reaper diagnostic (T1-3: always surface the per-root signal
 * source; T2-2: surface heavy/unmapped language advisories). Skipped silently
 * only when no Serena roots are running (nothing to report).
 */
/**
 * Render the shared Serena daemons and registry trouble, even with no daemons.
 */
function renderSerenaTrust(report: DoctorReport): void {
  const trust = report.serenaTrust;
  if (!trust) return;
  const line =
    trust.status === "trusted-by-oma"
      ? `${pc.green("✅")} trusted_project_path_patterns includes "**" (OMA default)`
      : trust.status === "user-patterns"
        ? `${pc.green("✅")} trusted_project_path_patterns set by user (${trust.patterns?.length ?? 0} pattern(s))`
        : trust.status === "opted-out"
          ? `${pc.dim("○")} serena.trust_all_projects is false (opt-out)`
          : trust.status === "missing-config"
            ? `${pc.dim("○")} Serena config not found yet`
            : trust.status === "empty"
              ? `${pc.yellow("⚠️")} trusted_project_path_patterns is empty (run oma install/update or oma serena setup)`
              : `${pc.yellow("⚠️")} Could not read trusted_project_path_patterns`;
  p.note(line, "Serena Trust");
}

function renderSerenaDaemons(report: DoctorReport): void {
  const check = report.serenaDaemons;
  if (
    !check ||
    (check.daemons.length === 0 &&
      check.issues.length === 0 &&
      !check.lastFailure)
  )
    return;

  const lines = [];
  for (const registry of check.registries ?? []) {
    const counts =
      registry.registeredDaemons === null
        ? "records unavailable"
        : `${registry.liveDaemons}/${registry.registeredDaemons} registered daemons live`;
    lines.push(
      `${registry.location}: ${registry.path} (${registry.status}, ${counts}${registry.lockHeld ? ", lock held" : ""})`,
    );
  }
  for (const daemon of check.daemons) {
    const idle = check.registries
      ? daemon.idleMinutes === undefined
        ? "no live clients"
        : `idle ${daemon.idleMinutes}m`
      : `idle ${daemon.idleMinutes ?? 0}m (grace)`;
    const clients = daemon.liveClientPids?.length
      ? ` (PIDs ${daemon.liveClientPids.join(", ")})`
      : "";
    const status = daemon.pendingReclaim
      ? pc.yellow(`idle ${daemon.idleMinutes}m — reclaim pending`)
      : daemon.liveClients > 0
        ? pc.green(`${daemon.liveClients} client(s)${clients}`)
        : pc.dim(idle);
    const registry = daemon.registry ? `[${daemon.registry}] ` : "";
    const pidStatus = daemon.pidAlive === false ? " exited" : "";
    lines.push(
      `${registry}${daemon.root} ${pc.dim(`(${daemon.context}, :${daemon.port}, pid ${daemon.pid}${pidStatus})`)} — ${status}`,
    );
  }
  if (check.prunedCount > 0) {
    lines.push(pc.dim(`pruned ${check.prunedCount} dead registration(s)`));
  }
  if (check.registries)
    lines.push(...check.issues.map((issue) => pc.yellow(issue)));
  // The log the tail came from may already be gone: the sweep deletes it ten
  // minutes after the daemon exits, which is why the tail was saved.
  if (check.lastFailure) {
    lines.push(pc.yellow("⚠️ last daemon start failed"));
    for (const line of formatDaemonFailure(check.lastFailure)) {
      lines.push(pc.dim(line));
    }
  }
  p.note(lines.join("\n"), "Serena Daemons");
}

/**
 * Report a missing or inactive idle-cleanup timer, and whether the detached
 * watcher is covering for it. Silent while the timer is active: nothing to
 * report.
 */
function renderSerenaDaemonCleanup(report: DoctorReport): void {
  const check = report.serenaDaemonCleanup;
  if (!check || check.advisories.length === 0) return;

  const lines = [
    `${pc.yellow("⚠️")} ${check.scheduler} cleanup timer ${check.active ? "active" : "not active"} · ${check.watcherRunning ? "watcher running" : "no watcher"}`,
    ...check.advisories.map((advisory) => pc.dim(advisory)),
  ];
  p.note(lines.join("\n"), "Serena Daemon Cleanup");
}

function renderSerenaReap(report: DoctorReport): void {
  const check = report.serenaReap;
  if (!check || check.roots.length === 0) {
    if (check?.languageAdvisories.length) {
      renderLanguageAdvisories(check.languageAdvisories);
    }
    return;
  }

  const lines: string[] = [];
  lines.push(
    `${pc.dim("policy")} ${check.config.policy}  ${pc.dim("keep-warm")} ${check.config.keepWarm}  ${pc.dim("enabled")} ${check.config.enabled ? pc.green("yes") : pc.yellow("no (opt-in)")}`,
  );
  lines.push(
    `${check.roots.length} root(s), LSP RSS ${check.totalLspRssMb.toFixed(1)} MB · reapable ${check.reapableRssMb.toFixed(1)} MB across ${check.reapTargetCount} target(s)`,
  );
  for (const root of check.roots) {
    const tag = root.isReapTarget ? pc.yellow("REAP") : pc.green("KEEP");
    lines.push(
      `${tag} ${root.project} ${pc.dim(`(pid ${root.pid})`)} — signal:${root.signalSource} idle:${root.idleMinutes}m rss:${root.lspRssMb.toFixed(1)}MB`,
    );
  }
  p.note(lines.join("\n"), "Serena Reaper");

  renderLanguageAdvisories(check.languageAdvisories);
}

function renderLanguageAdvisories(
  advisories: DoctorReport["serenaReap"]["languageAdvisories"],
): void {
  if (advisories.length === 0) return;
  const lines = advisories.map(
    (a) =>
      `${pc.yellow("⚠️")} ${a.language}: ${a.reason}\n${pc.dim(`   ${a.suggestion}`)}`,
  );
  p.note(lines.join("\n"), "Serena Languages");
}
