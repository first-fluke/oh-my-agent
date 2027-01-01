import { spawn } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { OPENCODE_FAMILY_HOSTS } from "../../../../packages/vendors/opencode-family.js";
import { claudeMdShadowsAgentsMd } from "../../platform/agents-md-import.js";
import {
  getAllSkills,
  INSTALLED_SKILLS_DIR,
} from "../../platform/skills-installer.js";
import type { CLICheck, SkillCheck } from "../../types/index.js";
import { claudeReadsAgentsMd } from "../../utils/claude-version.js";
import { isDefinition } from "../../utils/definition-link.js";
import { readFolders } from "../../utils/host-folder.js";
import { throughLinkText } from "../../utils/link-text.js";
import { isRecord } from "../../utils/type-guards.js";
import { browserMcpDocument } from "../../vendors/browser-mcp-document.js";
import { browserMcpTargets } from "../../vendors/browser-mcp-targets.js";
import { isClaudeMcpServerRejected } from "../../vendors/claude/mcp-approval.js";
import { isOmaSerenaEntry } from "../../vendors/serena.js";
import type { VendorDocCheck } from "./types.js";

const OMA_DOCTOR_PROBE_TIMEOUT_MS = Number(
  process.env.OMA_DOCTOR_PROBE_TIMEOUT_MS ?? 5000,
);
const OMA_DOCTOR_PROBE_SIGKILL_GRACE_MS = 200;

export const CLI_DEFINITIONS: Array<[string, string, string]> = [
  ["claude", "claude", "bun install --global @anthropic-ai/claude-code"],
  ["codex", "codex", "bun install --global @openai/codex"],
  [
    "qoder",
    "qodercli",
    "Follow instructions at https://docs.qoder.com/cli/settings",
  ],
  ["qwen", "qwen", "bun install --global @qwen-code/qwen-code"],
  [
    "antigravity",
    "agy",
    "curl -fsSL https://antigravity.google/cli/install.sh | bash",
  ],
  ["grok", "grok", "Follow instructions at https://grok.x.ai"],
  ["kiro", "kiro-cli", "Follow instructions at https://kiro.dev"],
  ["kimi", "kimi", "Follow instructions at https://www.kimi.com/code"],
  [
    "minimax",
    "mcode",
    "Follow instructions at https://agent.minimax.io/docs/cli/quick-start",
  ],
  ["pi", "pi", "bun install --global @earendil-works/pi-coding-agent"],
  [
    "kilo",
    OPENCODE_FAMILY_HOSTS.kilo.binary,
    OPENCODE_FAMILY_HOSTS.kilo.installHint,
  ],
];

/**
 * Vendor context files checked when their CLI is installed. AGENTS.md is the
 * only OMA-managed vendor doc; CLAUDE.md is user-owned. claude counts only
 * once it reads AGENTS.md natively (CLAUDE_AGENTS_MD_MIN_VERSION).
 */
const VENDOR_DOC_SPECS: Array<{
  fileName: string;
  cliNames: readonly string[];
}> = [{ fileName: "AGENTS.md", cliNames: ["codex", "qwen", "claude"] }];

const OMA_START_MARKER = "<!-- OMA:START";

export async function checkCLI(
  name: string,
  command: string,
  installCmd: string,
  versionArgs: readonly string[] = ["--version"],
  timeoutMs: number = OMA_DOCTOR_PROBE_TIMEOUT_MS,
): Promise<CLICheck> {
  return new Promise<CLICheck>((resolve) => {
    let stdout = "";
    let killGraceTimer: ReturnType<typeof setTimeout> | undefined;
    let settled = false;

    const proc = spawn(command, [...versionArgs], {
      stdio: ["ignore", "pipe", "ignore"],
    });

    proc.stdout.on("data", (chunk: Buffer) => {
      stdout += chunk.toString("utf-8");
    });

    const settle = (installed: boolean, version?: string) => {
      if (settled) return;
      settled = true;
      clearTimeout(killGraceTimer);
      resolve(
        installed
          ? { name, installed: true, version, installCmd }
          : { name, installed: false, installCmd },
      );
    };

    proc.on("close", (exitCode: number | null) => {
      if (exitCode === 0) {
        settle(true, stdout.trim());
      } else {
        settle(false);
      }
    });

    proc.on("error", () => {
      settle(false);
    });

    const probeTimer = setTimeout(() => {
      try {
        proc.kill("SIGTERM");
      } catch {}
      killGraceTimer = setTimeout(() => {
        try {
          proc.kill("SIGKILL");
        } catch {}
      }, OMA_DOCTOR_PROBE_SIGKILL_GRACE_MS);
      settle(false);
    }, timeoutMs);

    proc.on("close", () => {
      clearTimeout(probeTimer);
    });
  });
}

/** First MCP file this host reads, project before user, with a matching server. */
export function checkMCPConfig(
  root: string,
  vendor: string,
  server?: string,
): { configured: boolean; path?: string } {
  const folders = readFolders();
  for (const global of [false, true]) {
    for (const target of browserMcpTargets(root, [vendor], {
      global,
      folders,
      definitions: "read",
    })) {
      // Every target list starts with OMA's own template, which no host reads.
      if (target.removeOnly || target.path === join(root, ".agents/mcp.json"))
        continue;
      try {
        const servers = browserMcpDocument(target).get(target.keys);
        if (!isRecord(servers)) continue;
        if (server === undefined) {
          if (Object.keys(servers).length)
            return { configured: true, path: target.path };
        } else if (isRecord(servers[server])) {
          const entry = servers[server];
          if (
            entry.enabled === false ||
            entry.disabled === true ||
            (server === "serena" && isOmaSerenaEntry(entry)) ||
            (!global &&
              vendor === "claude" &&
              isClaudeMcpServerRejected(root, server))
          )
            return { configured: false };
          return { configured: true, path: target.path };
        }
      } catch {
        // A file that does not parse configures nothing.
      }
    }
  }
  return { configured: false };
}

/**
 * @param root - Install root to inspect (`~` under `--global`, else the project
 *   dir). Never `process.cwd()` directly: a global install is otherwise reported
 *   as having zero skills whenever doctor runs from a project directory.
 */
export function checkSkills(root: string): SkillCheck[] {
  const skillsDir = join(root, INSTALLED_SKILLS_DIR);
  if (!existsSync(skillsDir)) return [];

  return getAllSkills().map((skill) => {
    const skillPath = join(skillsDir, skill.name);
    return {
      name: skill.name,
      installed: existsSync(skillPath),
      hasSkillMd: existsSync(join(skillPath, "SKILL.md")),
    };
  });
}

function fileHasOmaBlock(cwd: string, fileName: string): boolean {
  try {
    const filePath = throughLinkText(join(cwd, fileName));
    if (!existsSync(filePath)) return false;
    return readFileSync(filePath, "utf-8").includes(OMA_START_MARKER);
  } catch {
    return false;
  }
}

export function collectVendorDocChecks(
  cwd: string,
  clis: CLICheck[],
  sourceDir = cwd,
): VendorDocCheck[] {
  const installed = new Set(
    clis
      .filter(
        (c) =>
          c.installed &&
          (c.name !== "claude" || claudeReadsAgentsMd(c.version)),
      )
      .map((c) => c.name),
  );

  return VENDOR_DOC_SPECS.map(({ fileName, cliNames }) => ({
    fileName,
    required:
      cliNames.some((name) => installed.has(name)) &&
      !isDefinition(sourceDir, throughLinkText(join(cwd, fileName))),
    hasOmaBlock: fileHasOmaBlock(cwd, fileName),
    ...(fileName === "AGENTS.md" && installed.has("claude")
      ? {
          shadowedByClaudeMd:
            claudeMdShadowsAgentsMd(cwd) &&
            !isDefinition(sourceDir, throughLinkText(join(cwd, "CLAUDE.md"))),
        }
      : {}),
  }));
}
