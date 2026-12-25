import * as p from "@clack/prompts";
import pc from "picocolors";
import { maybeApplyRecommendedGitConfig } from "../../../io/git-recommended.js";
import { checkStarred } from "../../../io/github.js";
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
