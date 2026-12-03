/**
 * Migration 000: Compressed legacy epoch (pre-v22 project migrations).
 *
 * Replaces 16 retired pre-v22 migrations (`001`–`005`, `008`, `010`, `012`–`014`,
 * `016`–`021`) with a single fast, idempotent pass guarded by O(1) `existsSync`
 * checks so modern projects do almost zero work:
 *
 * 1. `.agent/` → `.agents/` directory rename when `.agents/` is absent.
 * 2. Legacy flat `.agents/skills/_shared/context-loading.md` → `core/` cleanup
 *    (backs up into `.agents/backup/002-shared-layout/` if content differs).
 * 3. `.agents/config/user-preferences.yaml` → `.agents/oma-config.yaml` move
 *    (user's legacy config takes precedence; ensures a `model_preset` line).
 * 4. Global `~/.claude/CLAUDE.md` legacy OMA block strip (Claude-gated).
 * 5. Legacy `model_preset` key normalization (`*-only` → canonical preset).
 * 6. `.agents/memories/` → `.agents/state/memories/` move.
 * 7. Unintended `.agents/eval/` removal in user projects (never inside the
 *    `oh-my-agent` source repository itself).
 */
import {
  cpSync,
  existsSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  renameSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";
import { backupPathFromRoot } from "../../io/backup.js";
import type { Migration } from "./index.js";
import { allowsVendor, type MigrationContext } from "./vendor-scope.js";

const OMA_START_PREFIX = "<!-- OMA:START";
const OMA_END = "<!-- OMA:END -->";

const LEGACY_PRESET_KEYS: Record<string, string> = {
  "claude-only": "claude",
  "codex-only": "codex",
  "gemini-only": "antigravity",
  "qwen-only": "qwen",
  "cursor-only": "cursor",
};

const MODEL_PRESET_RE =
  /^(model_preset:\s*)([A-Za-z0-9_-]+)([ \t]*(?:#[^\n]*)?)$/m;

/** True when `cwd` is the oh-my-agent source repo, whose `.agents/eval/` is SSOT. */
function isOhMyAgentSourceRepo(cwd: string): boolean {
  for (const rel of ["package.json", join("cli", "package.json")]) {
    const pkgPath = join(cwd, rel);
    if (!existsSync(pkgPath)) continue;
    try {
      const parsed = JSON.parse(readFileSync(pkgPath, "utf-8")) as {
        name?: unknown;
      };
      if (
        parsed?.name === "oh-my-agent-workspace" ||
        parsed?.name === "oh-my-agent"
      ) {
        return true;
      }
    } catch {
      // Ignore unreadable package.json
    }
  }
  return false;
}

function migrateLegacySharedLayout(cwd: string, actions: string[]): void {
  const relFrom = ".agents/skills/_shared/context-loading.md";
  const relTo = ".agents/skills/_shared/core/context-loading.md";
  const oldPath = join(cwd, relFrom);
  if (!existsSync(oldPath)) return;

  const newPath = join(cwd, relTo);
  if (!existsSync(newPath)) {
    mkdirSync(dirname(newPath), { recursive: true });
    renameSync(oldPath, newPath);
    actions.push(`${relFrom} → ${relTo}`);
    return;
  }

  const oldContent = readFileSync(oldPath, "utf-8");
  const newContent = readFileSync(newPath, "utf-8");
  if (oldContent !== newContent) {
    const tail = relFrom.replace(/^\.agents\//, "");
    const backupPath = backupPathFromRoot(cwd, "002-shared-layout", tail);
    mkdirSync(dirname(backupPath), { recursive: true });
    writeFileSync(backupPath, oldContent, "utf-8");
    actions.push(
      `${relFrom} → .agents/backup/002-shared-layout/${tail} (backup)`,
    );
  }
  rmSync(oldPath, { force: true });
  actions.push(`${relFrom} (removed legacy path)`);
}

function migrateGlobalClaudeMd(
  ctx: MigrationContext | undefined,
  actions: string[],
): void {
  if (!allowsVendor(ctx, "claude")) return;
  const homeDir = process.env.HOME || process.env.USERPROFILE || "";
  if (!homeDir) return;

  const globalClaudeMd = join(homeDir, ".claude", "CLAUDE.md");
  if (!existsSync(globalClaudeMd)) return;

  const content = readFileSync(globalClaudeMd, "utf-8");
  const startIdx = content.indexOf(OMA_START_PREFIX);
  const endIdx = content.indexOf(OMA_END);
  if (startIdx === -1 || endIdx === -1 || endIdx < startIdx) return;

  const cleaned =
    `${content.slice(0, startIdx)}${content.slice(endIdx + OMA_END.length)}`.trim();
  if (cleaned.length === 0) {
    rmSync(globalClaudeMd);
    actions.push("~/.claude/CLAUDE.md removed (OMA block was only content)");
  } else {
    writeFileSync(globalClaudeMd, `${cleaned}\n`);
    actions.push(
      "~/.claude/CLAUDE.md: OMA block removed (migrated to local ./CLAUDE.md)",
    );
  }
}

export const migrateLegacyEpoch: Migration = {
  name: "000-legacy-epoch",
  up(cwd: string, ctx?: MigrationContext): string[] {
    const actions: string[] = [];

    // 1. .agent/ → .agents/
    const legacyAgentsDir = join(cwd, ".agent");
    const agentsDir = join(cwd, ".agents");
    if (existsSync(legacyAgentsDir) && !existsSync(agentsDir)) {
      renameSync(legacyAgentsDir, agentsDir);
      actions.push(".agent/ → .agents/ (renamed)");
    }

    // 2. Legacy flat _shared/context-loading.md → _shared/core/
    migrateLegacySharedLayout(cwd, actions);

    // 3. .agents/config/user-preferences.yaml → .agents/oma-config.yaml
    const legacyPrefs = join(cwd, ".agents", "config", "user-preferences.yaml");
    const omaConfigPath = join(cwd, ".agents", "oma-config.yaml");
    if (existsSync(legacyPrefs)) {
      cpSync(legacyPrefs, omaConfigPath, { force: true });
      rmSync(legacyPrefs);
      actions.push(
        ".agents/config/user-preferences.yaml → .agents/oma-config.yaml",
      );

      const legacyConfigDir = join(cwd, ".agents", "config");
      if (
        existsSync(legacyConfigDir) &&
        readdirSync(legacyConfigDir).length === 0
      ) {
        rmSync(legacyConfigDir, { recursive: true });
        actions.push(".agents/config/ (removed empty dir)");
      }

      // Ensure migrated legacy preferences carry a canonical model_preset.
      try {
        const migrated = readFileSync(omaConfigPath, "utf-8");
        if (!/^model_preset:/m.test(migrated)) {
          const sep =
            migrated.endsWith("\n") || migrated.length === 0 ? "" : "\n";
          writeFileSync(
            omaConfigPath,
            `${migrated}${sep}model_preset: auto\n`,
            "utf-8",
          );
        }
      } catch {
        // Best-effort
      }
    }

    // 4. Global ~/.claude/CLAUDE.md legacy OMA block cleanup
    migrateGlobalClaudeMd(ctx, actions);

    // 5. Legacy *-only model_preset normalization in oma-config.yaml
    if (existsSync(omaConfigPath)) {
      try {
        const content = readFileSync(omaConfigPath, "utf-8");
        const match = content.match(MODEL_PRESET_RE);
        const current = match?.[2];
        const canonical = current ? LEGACY_PRESET_KEYS[current] : undefined;
        if (current && canonical) {
          const updated = content.replace(
            MODEL_PRESET_RE,
            (_full, prefix, _old, suffix) => `${prefix}${canonical}${suffix}`,
          );
          writeFileSync(omaConfigPath, updated, "utf-8");
          actions.push(
            `.agents/oma-config.yaml: model_preset "${current}" → "${canonical}"`,
          );
        }
      } catch {
        // Best-effort
      }
    }

    // 6. .agents/memories/ → .agents/state/memories/
    const legacyMemories = join(cwd, ".agents", "memories");
    if (existsSync(legacyMemories)) {
      const targetMemories = join(cwd, ".agents", "state", "memories");
      try {
        if (!existsSync(targetMemories)) {
          mkdirSync(dirname(targetMemories), { recursive: true });
          renameSync(legacyMemories, targetMemories);
          actions.push(".agents/memories → .agents/state/memories");
        } else {
          let movedAny = false;
          for (const entry of readdirSync(legacyMemories)) {
            const dest = join(targetMemories, entry);
            if (!existsSync(dest)) {
              renameSync(join(legacyMemories, entry), dest);
              movedAny = true;
            }
          }
          if (readdirSync(legacyMemories).length === 0) {
            rmSync(legacyMemories, { recursive: true, force: true });
          }
          if (movedAny) {
            actions.push(".agents/memories → .agents/state/memories");
          }
        }
      } catch {
        // Best-effort
      }
    }

    // 7. Unintended .agents/eval/ artifacts in user projects (never self-repo)
    const evalDir = join(cwd, ".agents", "eval");
    if (existsSync(evalDir) && !isOhMyAgentSourceRepo(cwd)) {
      try {
        rmSync(evalDir, { recursive: true, force: true });
        actions.push("removed unintended .agents/eval artifacts");
      } catch {
        // Best-effort
      }
    }

    return actions;
  },
};
