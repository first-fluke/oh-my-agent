import * as fs from "node:fs";
import * as path from "node:path";
import { clearNonDirectory } from "../utils/fs-utils.js";
import { safeGetInstallMode } from "./install-context.js";
import { canProjectSource } from "./skills-installer/persistent-source.js";
import { inspectWorkflowAvailability } from "./skills-installer/workflow-dependencies.js";

import {
  generatedWrapperWorkflow,
  stampWorkflowWrapper,
} from "./skills-installer/wrapper-ownership.js";

const PI_PROMPT_MARKER = "<!-- oma:generated -->";

function extractWorkflowDescription(filePath: string): string | null {
  let content: string;
  try {
    content = fs.readFileSync(filePath, "utf-8");
  } catch {
    return null;
  }
  const match = content.match(/^---\s*\n([\s\S]*?)\n---/);
  if (!match?.[1]) return null;
  const descMatch = match[1].match(/^description:\s*(.+?)\s*$/m);
  return descMatch?.[1]?.trim() ?? null;
}

function listWorkflowNames(workflowsDir: string): string[] {
  if (!fs.existsSync(workflowsDir)) return [];
  return fs
    .readdirSync(workflowsDir, { withFileTypes: true })
    .filter((entry) => entry.isFile() && entry.name.endsWith(".md"))
    .map((entry) => entry.name.slice(0, -".md".length))
    .sort();
}

/**
 * Generate pi prompt-template wrappers for OMA workflows.
 *
 * pi discovers project-local prompt templates from `.pi/prompts/*.md` and
 * exposes them as slash commands (`/work`, `/plan`, `/review`, ...). The
 * wrapper stays tiny and delegates to `.agents/workflows/<name>.md`, keeping
 * `.agents/` as the source of truth.
 */
export function installPiPromptTemplates(
  sourceDir: string,
  targetDir: string,
): string[] {
  const workflowsDir = path.join(sourceDir, ".agents", "workflows");
  const global = safeGetInstallMode() === "global";
  const promptsRoot = global
    ? path.join(targetDir, ".pi", "agent", "prompts")
    : path.join(targetDir, ".pi", "prompts");
  if (global && !canProjectSource(sourceDir, promptsRoot, workflowsDir, true))
    return [];
  const names = listWorkflowNames(workflowsDir).filter(
    (name) => inspectWorkflowAvailability(sourceDir, name).available,
  );

  const ownsPrompt = (body: string, name: string): boolean => {
    const source = path.join(workflowsDir, `${name}.md`);
    const target = generatedWrapperWorkflow(
      body,
      extractWorkflowDescription(source),
    );
    return target === (global ? source : `.agents/workflows/${name}.md`);
  };

  if (fs.existsSync(promptsRoot)) {
    for (const entry of fs.readdirSync(promptsRoot, { withFileTypes: true })) {
      if (!entry.isFile() || !entry.name.endsWith(".md")) continue;
      const promptFile = path.join(promptsRoot, entry.name);
      let existing: string;
      try {
        existing = fs.readFileSync(promptFile, "utf-8");
      } catch {
        continue;
      }
      const name = entry.name.slice(0, -".md".length);
      if (!ownsPrompt(existing, name)) continue;
      if (!names.includes(name)) {
        fs.rmSync(promptFile, { force: true });
      }
    }
  }

  if (names.length === 0) return [];

  clearNonDirectory(promptsRoot);
  fs.mkdirSync(promptsRoot, { recursive: true });

  const written: string[] = [];
  for (const name of names) {
    const description =
      extractWorkflowDescription(path.join(workflowsDir, `${name}.md`)) ??
      `Workflow: ${name}`;
    const promptFile = path.join(promptsRoot, `${name}.md`);
    if (fs.existsSync(promptFile)) {
      if (!fs.statSync(promptFile).isFile()) continue;
      const existing = fs.readFileSync(promptFile, "utf-8");
      if (!ownsPrompt(existing, name)) continue;
    }
    const workflow = global
      ? path.join(workflowsDir, `${name}.md`)
      : `.agents/workflows/${name}.md`;
    const body = `---\ndescription: ${description}\n---\n${PI_PROMPT_MARKER}\n\nRead and follow \`${workflow}\` step by step.\n\nUser request:\n$ARGUMENTS\n`;
    fs.writeFileSync(promptFile, stampWorkflowWrapper(body));
    written.push(path.relative(targetDir, promptFile));
  }

  return written;
}
