// ---------------------------------------------------------------------------
// Profile Health rendering (--profile flag)
// ---------------------------------------------------------------------------

import * as p from "@clack/prompts";
import pc from "picocolors";
import {
  installCommand,
  settingsFile,
} from "../../../utils/install-mode-text.js";
import type { ProfileReport } from "../profile.js";
import { renderTable } from "./visual-width.js";

/**
 * Renders the auth-status matrix for every role-model pairing in the
 * active profile, and the Antigravity fallback warning.
 */
export async function renderProfileReport(
  report: ProfileReport,
): Promise<void> {
  console.clear();
  p.intro(pc.bgMagenta(pc.white(` Profile Health (${report.profileName}) `)));

  if (report.configSources) {
    p.note(
      Object.entries(report.configSources)
        .map(([layer, file]) => `${layer}: ${file}`)
        .join("\n") || "No project config found",
      "Configuration sources",
    );
  }
  if (report.configError) p.log.error(report.configError);
  if (report.freeProvider) {
    const free = report.freeProvider;
    p.note(
      [
        `Base URL: ${free.baseUrl ?? "invalid"}`,
        `Model: ${free.model ?? "invalid"}`,
        `API key: ${free.apiKeyEnv ?? "FREELLM_API_KEY"} (${free.keyPresent ? "set" : "missing"})`,
        `Server: ${free.reachable ? "reachable" : "unavailable"}`,
        `Environment overrides: ${free.environmentOverrides.join(", ") || "none"}`,
      ].join("\n"),
      free.name && free.name !== "free"
        ? `Provider: ${free.name}`
        : "FreeLLMAPI",
    );
    if (free.error) p.log.error(free.error);
  }

  if (report.missingPreset) {
    p.log.error(
      [
        pc.red(`model_preset not found or unknown in ${settingsFile()}`),
        pc.dim(
          `Run \`${installCommand("oma install")}\` to set a model preset.`,
        ),
        pc.dim("Example: model_preset: auto"),
      ].join("\n"),
    );
    // NOTE: Do not exit — matrix still renders with ❌ NO PRESET rows for guidance.
  }

  // ── Summary line when all rows from preset (no overrides) ───────────────
  if (report.allFromPreset && !report.missingPreset) {
    p.note(
      pc.dim(
        report.profileName === "auto"
          ? "Agents follow the current vendor's configuration"
          : `All agents configured from preset (${report.profileName})`,
      ),
      "Preset",
    );
  }

  // ── Auth-status matrix ──────────────────────────────────────────────────
  const table = renderTable(
    ["Role", "Model", "CLI", "Auth Status"],
    report.rows.map((row) => {
      const hint = row.authHint ? ` (${row.authHint})` : "";
      const auth =
        row.authStatus === "logged_in"
          ? pc.green("✓ logged in")
          : row.authStatus === "not_logged_in"
            ? pc.red(`✗ not logged in${hint}`)
            : pc.yellow("? unknown");
      const source =
        row.source === "override"
          ? pc.cyan("(override)")
          : pc.dim(`(${row.source})`);
      return [`${row.role} ${source}`, row.model, row.cli, auth];
    }),
  );
  p.note(table, "Auth Status Matrix");

  // ── Antigravity runtime fallback warning ────────────────────────────────
  if (report.isAntigravity && report.antigravityFallbackRoles.length > 0) {
    const fallbackList = report.antigravityFallbackRoles.join(", ");
    p.log.warn(
      [
        pc.yellow(
          `${report.profileName} impl agents (${fallbackList}) will fall back to external subprocess.`,
        ),
        pc.dim(
          "These roles resolve to a non-agy CLI; switch to the `antigravity` preset for native dispatch.",
        ),
      ].join("\n"),
    );
  }

  p.outro(pc.green(`Profile health check complete (${report.profileName})`));
}
