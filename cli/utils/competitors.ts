import { execFileSync } from "node:child_process";
import {
  existsSync,
  lstatSync,
  readFileSync,
  realpathSync,
  unlinkSync,
  writeFileSync,
} from "node:fs";
import { join, sep } from "node:path";
import * as p from "@clack/prompts";
import pc from "picocolors";
import { safeWriteFile } from "./safe-write.js";

interface Competitor {
  displayName: string;
  /**
   * Removes only what is proven to come from the tool: content between its own
   * markers, a link into its clone, or whatever its own uninstaller removes.
   * Returns what was done.
   */
  uninstall?: () => string;
  /** Matched by name only, so possibly the user's own: listed, never deleted. */
  leftovers: string[];
}

const OMC_BLOCK = /<!-- OMC:START[\s\S]*?OMC:END -->\n?/g;

/** Names oh-my-claudecode has used under `~/.claude`; most are generic. */
const OMC_CLAUDE_PATHS = [
  ...[
    "architect",
    "document-specialist",
    "explore",
    "designer",
    "writer",
    "vision",
    "critic",
    "analyst",
    "executor",
    "planner",
  ].map((name) => `agents/${name}.md`),
  ...[
    "coordinator",
    "omc",
    "ultrawork",
    "deepsearch",
    "analyze",
    "plan",
    "review",
    "planner",
    "orchestrator",
    "update",
  ].map((name) => `commands/${name}.md`),
  "skills/git-master",
  "skills/frontend-ui-ux",
  "hooks/keyword-detector.sh",
  "hooks/silent-auto-update.sh",
  "hooks/stop-continuation.sh",
  ".omc-version.json",
  ".omc-silent-update.json",
  ".omc-update.log",
  ".omc-config.json",
];

function readText(path: string): string {
  try {
    return readFileSync(path, "utf-8");
  } catch {
    return "";
  }
}

function isLinkInto(link: string, dir: string): boolean {
  try {
    return (
      lstatSync(link).isSymbolicLink() &&
      realpathSync(link).startsWith(realpathSync(dir) + sep)
    );
  } catch {
    return false;
  }
}

function detectCompetitors(cwd: string): Competitor[] {
  const homeDir = process.env.HOME || process.env.USERPROFILE || "";
  const competitors: Competitor[] = [];

  // --- omc (oh-my-claudecode) ---
  const claudeDir = join(homeDir, ".claude");
  const claudeMdPath = join(claudeDir, "CLAUDE.md");
  const omcDetected = readText(claudeMdPath).search(OMC_BLOCK) !== -1;
  const omcLeftovers = [
    ...(omcDetected
      ? OMC_CLAUDE_PATHS.map((name) => join(claudeDir, name))
      : []),
    join(cwd, ".omc"),
  ].filter((path) => existsSync(path));
  if (omcDetected || omcLeftovers.length > 0) {
    competitors.push({
      displayName: "oh-my-claudecode",
      leftovers: omcLeftovers,
      uninstall: omcDetected
        ? () => {
            safeWriteFile(
              claudeMdPath,
              readFileSync(claudeMdPath, "utf-8").replace(OMC_BLOCK, ""),
            );
            return `oh-my-claudecode block removed from ${claudeMdPath}`;
          }
        : undefined,
    });
  }

  // --- omo (oh-my-opencode) ---
  for (const name of ["opencode.json", "opencode.jsonc"]) {
    const configPath = join(homeDir, ".config", "opencode", name);
    if (!existsSync(configPath)) continue;

    try {
      const raw = readFileSync(configPath, "utf-8");
      const clean = raw
        .replace(/\/\/.*$/gm, "")
        .replace(/\/\*[\s\S]*?\*\//g, "")
        .replace(/,\s*([\]}])/g, "$1");
      const config = JSON.parse(clean);

      if (
        Array.isArray(config.plugin) &&
        config.plugin.includes("oh-my-opencode")
      ) {
        competitors.push({
          displayName: "oh-my-opencode",
          leftovers: [],
          uninstall: () => {
            const freshRaw = readFileSync(configPath, "utf-8");
            const freshClean = freshRaw
              .replace(/\/\/.*$/gm, "")
              .replace(/\/\*[\s\S]*?\*\//g, "")
              .replace(/,\s*([\]}])/g, "$1");
            const freshConfig = JSON.parse(freshClean);
            freshConfig.plugin = (freshConfig.plugin as string[]).filter(
              (pl: string) => pl !== "oh-my-opencode",
            );
            writeFileSync(configPath, JSON.stringify(freshConfig, null, 2));
            return `oh-my-opencode removed from ${configPath}`;
          },
        });
        break;
      }
    } catch {
      // ignore
    }
  }

  // --- superpowers ---
  const spSkillDir = join(homeDir, ".agents", "skills", "superpowers");
  const spCloneDir = join(homeDir, ".codex", "superpowers");
  const spLinked = isLinkInto(spSkillDir, spCloneDir);
  const spLeftovers = [...(spLinked ? [] : [spSkillDir]), spCloneDir].filter(
    (path) => existsSync(path),
  );
  if (spLeftovers.length > 0) {
    competitors.push({
      displayName: "superpowers",
      leftovers: spLeftovers,
      uninstall: spLinked
        ? () => {
            unlinkSync(spSkillDir);
            return `superpowers link removed: ${spSkillDir}`;
          }
        : undefined,
    });
  }

  // --- omx (oh-my-codex) ---
  const omxProjectDir = join(cwd, ".omx");
  let omxGlobalInstalled = false;
  try {
    execFileSync("npm", ["ls", "-g", "oh-my-codex"], {
      stdio: "pipe",
      timeout: 10_000,
    });
    omxGlobalInstalled = true;
  } catch {
    // not installed globally
  }
  if (omxGlobalInstalled || existsSync(omxProjectDir)) {
    competitors.push({
      displayName: "oh-my-codex",
      leftovers: existsSync(omxProjectDir) ? [omxProjectDir] : [],
      uninstall: omxGlobalInstalled
        ? () => {
            execFileSync("npx", ["oh-my-codex@latest", "uninstall", "--yes"], {
              cwd,
              stdio: "pipe",
              timeout: 60_000,
            });
            return "oh-my-codex removed by its own uninstaller";
          }
        : undefined,
    });
  }

  return competitors;
}

/**
 * Detect competing oh-my-* tools and offer to remove what is proven to be
 * theirs. Files matched by name only are listed and left alone.
 * Returns list of actions taken.
 */
export async function promptUninstallCompetitors(
  cwd: string,
): Promise<string[]> {
  const competitors = detectCompetitors(cwd);
  const leftovers = competitors.flatMap((c) =>
    c.leftovers.map((path) => `${c.displayName}: ${path}`),
  );
  if (leftovers.length > 0) {
    p.note(
      [
        "These match other agent tools by name only and may be your own files.",
        "oma leaves them in place; delete the ones you no longer need.",
        ...leftovers,
      ].join("\n"),
      "Other agent tools",
    );
  }

  const removable = competitors.filter((c) => c.uninstall);
  if (removable.length === 0) return [];

  const names = removable.map((c) => c.displayName);
  const shouldRemove = await p.confirm({
    message: `${pc.yellow(names.join(", "))} detected. Uninstall them?`,
    initialValue: false,
  });

  if (p.isCancel(shouldRemove) || shouldRemove !== true) return [];

  const actions: string[] = [];
  const spinner = p.spinner();
  spinner.start("Uninstalling selected tools...");

  for (const { displayName, uninstall } of removable) {
    if (!uninstall) continue;
    try {
      actions.push(uninstall());
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err);
      actions.push(`${displayName} removal failed: ${msg}`);
    }
  }

  spinner.stop(
    actions
      .map((a) =>
        a.includes("failed") ? `${pc.red("✗")} ${a}` : `${pc.green("✓")} ${a}`,
      )
      .join("\n"),
  );

  return actions;
}
