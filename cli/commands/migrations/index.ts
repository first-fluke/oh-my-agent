/**
 * Migration runner — executes all registered migrations in order.
 * Each migration is idempotent: safe to run multiple times.
 * Returns action log strings for UI display.
 *
 * Every migration runs on every install/update — there is deliberately no
 * applied-migration ledger. Vendor-scoped migrations gate their writes on the
 * run's vendor selection (`allowsVendor`), so one that was a no-op for a vendor
 * the user had not selected must run again once that vendor is added; a ledger
 * would skip it forever. Idempotence makes the repeat runs safe.
 *
 * Each migration is isolated: one that throws is reported and the rest still
 * run, so a single bad file cannot abort an install/update half-way.
 */

import pc from "picocolors";
import {
  type MigrationContext,
  UNRESTRICTED_MIGRATION_CONTEXT,
} from "./vendor-scope.js";

export {
  allowsVendor,
  type MigrationContext,
  UNRESTRICTED_MIGRATION_CONTEXT,
} from "./vendor-scope.js";

export interface Migration {
  name: string;
  /**
   * Whether actions from this migration require downloaded project assets to
   * be copied and vendor links to be reconciled. State-only migrations should
   * set this to false.
   */
  requiresReconcile?: boolean;
  /**
   * `ctx` carries the vendor selection in force for this run. Any migration
   * that writes into a vendor-owned path must gate that write on
   * `allowsVendor(ctx, vendor)`. Omitting `ctx` means unrestricted.
   */
  up(cwd: string, ctx?: MigrationContext): string[];
}

export interface MigrationFailure {
  name: string;
  error: string;
}

export interface MigrationRunStatus {
  actions: string[];
  requiresReconcile: boolean;
  /** Migrations that threw. The others still ran. */
  failures: MigrationFailure[];
  /** Migration work explicitly left pending. Other files may have migrated. */
  deferred: MigrationFailure[];
}

import { migrateLegacyEpoch } from "./000-legacy-epoch.js";
// Pre-v22 non-vendor-scoped migrations (`001`–`005`, `008`, `010`, `012`–`014`,
// `016`–`021`) were compressed into `000-legacy-epoch.ts`.
// 006-gemini-cli-compat was removed with the Gemini CLI vendor.
// `007`, `009`, `015`, `024`, `025` and `029` repaired old Serena launchers;
// link replaces every one of them (see refreshSerenaEntry).
// `034`, `036`–`038` and `040`–`042` are rows of `043-remove-retired-files.ts`.
import { migrateUnifyWorkflowSkills } from "./011-unify-workflow-skills.js";
import { migrateUnifySkillConfigs } from "./022-unify-skill-configs.js";
import { migrateCapabilitySkillNames } from "./023-capability-skill-names.js";
import { migrateGlobalCodexSerenaTransport } from "./026-global-codex-serena-transport.js";
import { migrateAntigravityDesktopSerenaBridge } from "./027-antigravity-desktop-serena-bridge.js";
import { migrateProfileSessions } from "./028-profile-sessions.js";
import { migrateLegacyGeminiMcp } from "./030-legacy-gemini-mcp.js";
import { migrateClaudeMdAgents } from "./031-claude-md-agents.js";
import { migrateArtifactLayoutPaths } from "./032-artifact-layout.js";
import { migrateConsolidateConfigKeys } from "./033-consolidate-config-keys.js";
import { migrateRemoveMcpToolGroups } from "./035-remove-mcp-tool-groups.js";
import { migrateRemoveCueConfig } from "./039-remove-cue-config.js";
import { migrateRemoveRetiredFiles } from "./043-remove-retired-files.js";
import { migrateStableNodeInJobs } from "./044-stable-node-in-jobs.js";
import { migrateRemoveSkillLab } from "./045-remove-skill-lab.js";
import { migrateSerenaToOmaCode } from "./046-oma-code-replaces-serena.js";
import { migrateAskBeforeScripts } from "./047-ask-before-scripts.js";
import { migrateJudgeRole } from "./048-judge-role.js";
import { migrateLoginServiceRestart } from "./049-login-service-restart.js";

const migrations: Migration[] = [
  migrateLegacyEpoch,
  migrateUnifyWorkflowSkills,
  migrateUnifySkillConfigs,
  migrateCapabilitySkillNames,
  migrateGlobalCodexSerenaTransport,
  migrateAntigravityDesktopSerenaBridge,
  migrateProfileSessions,
  migrateLegacyGeminiMcp,
  migrateClaudeMdAgents,
  migrateArtifactLayoutPaths,
  migrateConsolidateConfigKeys,
  migrateRemoveMcpToolGroups,
  migrateRemoveCueConfig,
  migrateRemoveRetiredFiles,
  migrateStableNodeInJobs,
  migrateRemoveSkillLab,
  migrateSerenaToOmaCode,
  migrateAskBeforeScripts,
  migrateJudgeRole,
  migrateLoginServiceRestart,
];

export const REGISTERED_MIGRATIONS: readonly Migration[] = migrations;

export function runMigrations(
  cwd: string,
  ctx: MigrationContext = UNRESTRICTED_MIGRATION_CONTEXT,
): string[] {
  return runMigrationsWithStatus(cwd, ctx).actions;
}

export function runMigrationsWithStatus(
  cwd: string,
  ctx: MigrationContext = UNRESTRICTED_MIGRATION_CONTEXT,
  registry: readonly Migration[] = migrations,
): MigrationRunStatus {
  const actions: string[] = [];
  const failures: MigrationFailure[] = [];
  const deferred: MigrationFailure[] = [];
  let requiresReconcile = false;
  for (const migration of registry) {
    let migrationActions: string[];
    try {
      migrationActions = migration.up(cwd, {
        ...ctx,
        reportDeferred(error) {
          deferred.push({ name: migration.name, error });
          ctx.reportDeferred?.(error);
        },
      });
    } catch (error) {
      const message = error instanceof Error ? error.message : String(error);
      failures.push({ name: migration.name, error: message });
      // Printed for every caller (install/update render only `actions`); the
      // failure is not fatal, but it must not pass silently either.
      console.warn(
        `${pc.yellow("⚠")} Migration ${migration.name} failed: ${message}. The remaining migrations still ran; re-run the command after fixing the cause.`,
      );
      // It may have written part of its change before throwing — reconcile so
      // the vendor files it touched are regenerated.
      if (migration.requiresReconcile !== false) requiresReconcile = true;
      continue;
    }
    actions.push(...migrationActions);
    if (migrationActions.length > 0 && migration.requiresReconcile !== false) {
      requiresReconcile = true;
    }
  }
  return { actions, requiresReconcile, failures, deferred };
}
