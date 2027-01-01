import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { basename, join, resolve } from "node:path";
import { parseDocument } from "yaml";
import { isWorkflowFolder } from "../../../../.agents/hooks/core/fs-utils.js";
import { INSTALLED_SKILLS_DIR } from "../../constants/vendors.js";
import { parseFrontmatter } from "../../utils/frontmatter.js";

// Skill smell detector (Anatomy-to-Smells — Hong, Imani & Ahmed 2026,
// arXiv:2607.01456). Authoring-practice violations ("skill smells") are
// near-universal in the wild (>99% of SKILL.md files) and persist as skills
// evolve; the paper's remedy is an automated detector. No smell asks for a
// heading or a section: a section that only fills a form costs context.

export const LINT_MIN_DESCRIPTION_CHARS = 40;
// Routing diagnostic, not a format limit or a model context-window guarantee.
export const LINT_DESCRIPTION_WARN_CHARS = 350;

// Anthropic's skill authoring guide caps the SKILL.md body at 500 lines; past
// that, content belongs in `resources/` behind progressive disclosure. The body
// is measured with frontmatter excluded, since only the body is loaded on
// trigger.
export const LINT_MAX_BODY_LINES = 500;

const RESOURCE_REF_PATTERN =
  /(?:^|[\s`("'])((?:resources|config|scripts|assets)\/[\w\-./]+\.\w+)/gm;

export interface SkillLintSmell {
  skill: string;
  smell: string;
  severity: "warn" | "fail";
  detail: string;
}

export interface SkillLintReport {
  skillsDir: string;
  skillCount: number;
  smells: SkillLintSmell[];
  cleanCount: number;
}

/** Drop fenced code blocks so placeholders inside them are ignored. */
function stripFences(body: string): string {
  const out: string[] = [];
  let inFence = false;
  for (const line of body.split("\n")) {
    if (/^\s*(```|~~~)/.test(line)) {
      inFence = !inFence;
      continue;
    }
    if (!inFence) out.push(line);
  }
  return out.join("\n");
}

function stripInlineCode(text: string): string {
  return text.replace(/`[^`\n]*`/g, "");
}

function smellCollector(skill: string, smells: SkillLintSmell[]) {
  return (
    smell: string,
    severity: SkillLintSmell["severity"],
    detail: string,
  ): void => {
    smells.push({ skill, smell, severity, detail });
  };
}

function lintContent(
  skill: string,
  skillDir: string,
  frontmatter: Record<string, unknown>,
  body: string,
): SkillLintSmell[] {
  const smells: SkillLintSmell[] = [];
  const add = smellCollector(skill, smells);
  const name = typeof frontmatter.name === "string" ? frontmatter.name : "";
  const description =
    typeof frontmatter.description === "string" ? frontmatter.description : "";

  if (name.trim().length === 0) {
    add("missing-name", "fail", "frontmatter `name` is missing or empty");
  }
  if (description.trim().length === 0) {
    add(
      "missing-description",
      "fail",
      "frontmatter `description` is missing or empty — routing depends on it",
    );
  } else if (description.trim().length < LINT_MIN_DESCRIPTION_CHARS) {
    add(
      "weak-description",
      "warn",
      `frontmatter \`description\` is ${description.trim().length} chars (< ${LINT_MIN_DESCRIPTION_CHARS}) — too thin to route on`,
    );
  }

  if (description.trim().length > LINT_DESCRIPTION_WARN_CHARS) {
    add(
      "verbose-description",
      "warn",
      `description is ${description.trim().length} chars; keep routing triggers and exclusions here, and move operation details to references`,
    );
  }

  const bodyLines = body.replace(/\n$/, "").split("\n").length;
  if (bodyLines > LINT_MAX_BODY_LINES) {
    add(
      "body-too-long",
      "warn",
      `SKILL.md body is ${bodyLines} lines (> ${LINT_MAX_BODY_LINES}) — move detail into \`resources/\` and keep navigation here`,
    );
  }

  const placeholderSource = stripInlineCode(stripFences(body));
  const placeholders = placeholderSource.match(/\{[A-Z][^{}\n]{2,60}\}/g);
  if (placeholders && placeholders.length > 0) {
    add(
      "template-placeholder",
      "warn",
      `leftover template placeholder(s): ${[...new Set(placeholders)].slice(0, 3).join(", ")}`,
    );
  }

  const seen = new Set<string>();
  for (const match of body.matchAll(RESOURCE_REF_PATTERN)) {
    const ref = match[1];
    if (!ref || seen.has(ref)) continue;
    seen.add(ref);
    if (ref.includes("*") || ref.includes("{")) continue;
    if (!existsSync(join(skillDir, ref))) {
      add(
        "broken-reference",
        "fail",
        `references \`${ref}\` but the file does not exist`,
      );
    }
  }
  return smells;
}

/** Report for a path that holds no skill to lint. */
function reportWithoutSkill(
  skillsDir: string,
  smells: SkillLintSmell[] = [],
): SkillLintReport {
  return { skillsDir, skillCount: 0, smells, cleanCount: 0 };
}

function isKind(path: string, kind: "isFile" | "isDirectory"): boolean {
  try {
    return statSync(path)[kind]();
  } catch {
    return false;
  }
}

function hasMalformedFrontmatter(raw: string): boolean {
  try {
    const trimmed = raw.trimStart();
    if (!trimmed.startsWith("---")) return true;

    const match = /^---[ \t]*\r?\n([\s\S]*?)\r?\n---[ \t]*(?:\r?\n|$)/.exec(
      trimmed,
    );
    if (!match?.[1]) return true;

    const document = parseDocument(match[1], { prettyErrors: false });
    if (document.errors.length > 0) return true;
    const frontmatter = document.toJSON();
    return (
      !frontmatter ||
      typeof frontmatter !== "object" ||
      Array.isArray(frontmatter)
    );
  } catch {
    return true;
  }
}

function sortSmells(smells: SkillLintSmell[]): void {
  smells.sort((a, b) =>
    a.severity === b.severity
      ? a.skill.localeCompare(b.skill)
      : a.severity === "fail"
        ? -1
        : 1,
  );
}

/**
 * A `selected` skill fails when it cannot be read. While all skills are listed,
 * such a folder is no skill, and a generated wrapper is none to repair.
 */
function lintSkillFolder(skillDir: string, selected: boolean): SkillLintReport {
  const unusable = (smell: string, detail: string): SkillLintReport => {
    const smells: SkillLintSmell[] = [];
    if (selected)
      smellCollector(basename(skillDir) || "unknown", smells)(
        smell,
        "fail",
        detail,
      );
    return reportWithoutSkill(skillDir, smells);
  };
  if (!isKind(skillDir, "isDirectory"))
    return unusable(
      "invalid-directory",
      `skill directory does not exist or is not a directory: ${skillDir}`,
    );
  const skillMdPath = join(skillDir, "SKILL.md");
  if (!isKind(skillMdPath, "isFile"))
    return unusable(
      "missing-skill-file",
      `SKILL.md is missing or is not a file in ${skillDir}`,
    );
  let raw: string;
  try {
    raw = readFileSync(skillMdPath, "utf-8");
  } catch {
    return unusable(
      "unreadable-skill-file",
      `unable to read SKILL.md at ${skillMdPath}`,
    );
  }

  const skill = basename(resolve(skillDir)) || "unknown";
  const { frontmatter, body } = parseFrontmatter(raw);
  // OMA's own skills may mention the marker of the wrappers.
  const own = [skill, frontmatter.name].some((name) =>
    String(name).startsWith("oma-"),
  );
  if (!selected && !own && raw.includes("<!-- oma:generated -->"))
    return reportWithoutSkill(skillDir);

  const smells = lintContent(skill, skillDir, frontmatter, body);

  if (hasMalformedFrontmatter(raw)) {
    smellCollector(skill, smells)(
      "malformed-frontmatter",
      "fail",
      "SKILL.md must start with a valid YAML frontmatter mapping",
    );
  }

  sortSmells(smells);
  return {
    skillsDir: skillDir,
    skillCount: 1,
    smells,
    cleanCount: smells.length === 0 ? 1 : 0,
  };
}

/** Lint one explicitly supplied skill directory without installing it. */
export function lintSkillPath(skillDir: string): SkillLintReport {
  return lintSkillFolder(skillDir, true);
}

export function lintSkills(
  workspace: string,
  skillFilter?: string,
): SkillLintReport {
  const skillsDir = join(workspace, INSTALLED_SKILLS_DIR);
  const smells: SkillLintSmell[] = [];
  let skillCount = 0;
  let cleanCount = 0;

  if (skillFilter) return lintSkillPath(join(skillsDir, skillFilter));

  const entries = existsSync(skillsDir)
    ? readdirSync(skillsDir).filter(
        (name) =>
          !name.startsWith("_") &&
          isKind(join(skillsDir, name), "isDirectory") &&
          !isWorkflowFolder(skillsDir, name),
      )
    : [];

  for (const name of entries) {
    const report = lintSkillFolder(join(skillsDir, name), false);
    skillCount += report.skillCount;
    cleanCount += report.cleanCount;
    smells.push(...report.smells);
  }

  sortSmells(smells);
  return { skillsDir, skillCount, smells, cleanCount };
}

export function serializeSkillLintReport(report: SkillLintReport): string {
  return JSON.stringify(
    {
      ok: !report.smells.some((s) => s.severity === "fail"),
      skillsDir: report.skillsDir,
      skillCount: report.skillCount,
      cleanCount: report.cleanCount,
      smells: report.smells,
    },
    null,
    2,
  );
}

export function renderSkillLintReport(report: SkillLintReport): void {
  console.log(`\nSkill smell lint  (skills: ${report.skillCount})`);
  console.log(`  source: ${report.skillsDir}\n`);
  if (report.smells.length === 0) {
    console.log(
      report.skillCount === 0
        ? "  No skills found to lint."
        : "  PASS — no skill smells detected.",
    );
    return;
  }
  for (const smell of report.smells) {
    const tag = smell.severity === "fail" ? "FAIL" : "WARN";
    console.log(`  [${tag}] ${smell.skill}: ${smell.smell} — ${smell.detail}`);
  }
  console.log(
    `\n  ${report.cleanCount}/${report.skillCount} skills clean. Smells are authoring-practice violations (arXiv:2607.01456) — fix FAILs before shipping a skill.`,
  );
}

export function runSkillsLint(
  jsonMode = false,
  options: { skill?: string } = {},
): void {
  const report = lintSkills(process.cwd(), options.skill);
  if (jsonMode) {
    console.log(serializeSkillLintReport(report));
  } else {
    renderSkillLintReport(report);
  }
  const hasFail = report.smells.some((s) => s.severity === "fail");
  if (hasFail) process.exit(1);
}
