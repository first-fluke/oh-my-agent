import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { basename, join, resolve } from "node:path";
import { parseDocument } from "yaml";
import { INSTALLED_SKILLS_DIR } from "../../constants/vendors.js";
import { parseFrontmatter } from "../../utils/frontmatter.js";

// Skill smell detector (Anatomy-to-Smells — Hong, Imani & Ahmed 2026,
// arXiv:2607.01456). Authoring-practice violations ("skill smells") are
// near-universal in the wild (>99% of SKILL.md files) and persist as skills
// evolve; the paper's remedy is an automated detector. Generic smells apply
// to every skill; SSL-lite structure smells apply only when the body opts
// into the format (has a `## Scheduling` heading), so third-party skills
// are not held to a format they never adopted.

export const LINT_MIN_DESCRIPTION_CHARS = 40;
// Routing diagnostic, not a format limit or a model context-window guarantee.
export const LINT_DESCRIPTION_WARN_CHARS = 350;

// Anthropic's skill authoring guide caps the SKILL.md body at 500 lines; past
// that, content belongs in `resources/` behind progressive disclosure. The body
// is measured with frontmatter excluded, since only the body is loaded on
// trigger.
export const LINT_MAX_BODY_LINES = 500;

const SSL_LITE_SECTIONS = [
  "Scheduling",
  "Structural Flow",
  "Logical Operations",
  "References",
];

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
  sslLiteCount: number;
  smells: SkillLintSmell[];
  cleanCount: number;
}

export interface LintSkillPathOptions {
  requireSslLite?: boolean;
  exposedNames?: readonly string[];
}

interface InternalLintSkillPathOptions extends LintSkillPathOptions {
  failClosed: boolean;
  skipGeneratedWrapper: boolean;
}

export function requiresSslLite({
  declaredName,
  exposedNames,
}: {
  declaredName: string;
  exposedNames: readonly string[];
}): boolean {
  return [declaredName, ...exposedNames].some((name) =>
    name.startsWith("oma-"),
  );
}

/** Drop fenced code blocks so headings/placeholders inside them are ignored. */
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

function topLevelHeadings(strippedBody: string): string[] {
  const headings: string[] = [];
  for (const line of strippedBody.split("\n")) {
    const match = /^## (.+?)\s*$/.exec(line);
    if (match?.[1]) headings.push(match[1]);
  }
  return headings;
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

function lintGeneric(
  skill: string,
  skillDir: string,
  frontmatter: Record<string, unknown>,
  body: string,
  stripped: string,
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

  const placeholderSource = stripInlineCode(stripped);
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

function lintSslLite(skill: string, stripped: string): SkillLintSmell[] {
  const smells: SkillLintSmell[] = [];
  const add = smellCollector(skill, smells);
  const headings = topLevelHeadings(stripped);
  const expected = SSL_LITE_SECTIONS.join(" → ");
  if (headings.join(" → ") !== expected) {
    add(
      "ssl-structure",
      "fail",
      `top-level sections are [${headings.join(", ")}]; SSL-lite requires exactly [${SSL_LITE_SECTIONS.join(", ")}]`,
    );
  }

  const canonicalCount = (
    stripped.match(/^### Canonical (command|workflow) path$/gm) ?? []
  ).length;
  if (canonicalCount !== 1) {
    add(
      "canonical-path",
      "fail",
      `found ${canonicalCount} canonical path sections; exactly one \`### Canonical command path\` or \`### Canonical workflow path\` is required`,
    );
  }

  if (!/^### When NOT to use$/m.test(stripped)) {
    add(
      "missing-boundaries",
      "warn",
      "no `### When NOT to use` section — boundary-less skills hijack routing",
    );
  }

  // SkillLens failure-mechanism encoding: the section must exist and carry
  // content in either convention — bullet items, or table rows beyond header.
  const failureSection =
    /### Failure and recovery\n([\s\S]*?)(?=\n### |\n## |$)/.exec(stripped);
  const lines = (failureSection?.[1] ?? "").split("\n");
  const bulletRows = lines.filter((line) => /^\s*[-*] /.test(line));
  const tableRows = lines.filter(
    (line) => /^\|/.test(line) && !/^\|[\s\-|]+\|$/.test(line),
  );
  if (!failureSection || (bulletRows.length < 1 && tableRows.length < 2)) {
    add(
      "empty-failure-recovery",
      "warn",
      "`### Failure and recovery` is missing or has no failure rows — encode why the agent fails here, with an executable remedy",
    );
  }
  return smells;
}

/** Report for a path that holds no skill to lint. */
function reportWithoutSkill(
  skillsDir: string,
  smells: SkillLintSmell[] = [],
): SkillLintReport {
  return { skillsDir, skillCount: 0, sslLiteCount: 0, smells, cleanCount: 0 };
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

function lintSkillPathInternal(
  skillDir: string,
  options: InternalLintSkillPathOptions,
): SkillLintReport {
  // A selected path must fail closed; workspace enumeration skips bad entries.
  const unusable = (smell: string, detail: string): SkillLintReport => {
    const smells: SkillLintSmell[] = [];
    if (options.failClosed)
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

  const pathName = basename(resolve(skillDir)) || "unknown";
  const exposedNames = [pathName, ...(options.exposedNames ?? [])];
  const { frontmatter, body } = parseFrontmatter(raw);
  const declaredName =
    typeof frontmatter.name === "string" ? frontmatter.name : "";
  if (
    options.skipGeneratedWrapper &&
    raw.includes("<!-- oma:generated -->") &&
    !requiresSslLite({ declaredName, exposedNames })
  ) {
    return reportWithoutSkill(skillDir);
  }

  const skill = options.exposedNames?.[0] ?? pathName;
  const stripped = stripFences(body);
  const requiresStructure =
    options.requireSslLite === true ||
    requiresSslLite({ declaredName, exposedNames }) ||
    /^## Scheduling$/m.test(stripped);
  const smells = lintGeneric(skill, skillDir, frontmatter, body, stripped);

  if (hasMalformedFrontmatter(raw)) {
    smellCollector(skill, smells)(
      "malformed-frontmatter",
      "fail",
      "SKILL.md must start with a valid YAML frontmatter mapping",
    );
  }
  if (requiresStructure) smells.push(...lintSslLite(skill, stripped));

  sortSmells(smells);
  return {
    skillsDir: skillDir,
    skillCount: 1,
    sslLiteCount: requiresStructure ? 1 : 0,
    smells,
    cleanCount: smells.length === 0 ? 1 : 0,
  };
}

/** Lint one explicitly supplied skill directory without installing it. */
export function lintSkillPath(
  skillDir: string,
  options: LintSkillPathOptions = {},
): SkillLintReport {
  return lintSkillPathInternal(skillDir, {
    ...options,
    failClosed: true,
    skipGeneratedWrapper: false,
  });
}

export function lintSkills(
  workspace: string,
  skillFilter?: string,
): SkillLintReport {
  const skillsDir = join(workspace, INSTALLED_SKILLS_DIR);
  const smells: SkillLintSmell[] = [];
  let skillCount = 0;
  let sslLiteCount = 0;
  let cleanCount = 0;

  if (skillFilter) {
    return lintSkillPath(join(skillsDir, skillFilter), {
      exposedNames: [skillFilter],
    });
  }

  const entries = existsSync(skillsDir)
    ? readdirSync(skillsDir).filter(
        (name) =>
          !name.startsWith("_") && isKind(join(skillsDir, name), "isDirectory"),
      )
    : [];

  for (const name of entries) {
    const skillDir = join(skillsDir, name);
    const report = lintSkillPathInternal(skillDir, {
      exposedNames: [name],
      failClosed: false,
      skipGeneratedWrapper: true,
    });
    skillCount += report.skillCount;
    sslLiteCount += report.sslLiteCount;
    cleanCount += report.cleanCount;
    smells.push(...report.smells);
  }

  sortSmells(smells);
  return { skillsDir, skillCount, sslLiteCount, smells, cleanCount };
}

export function serializeSkillLintReport(report: SkillLintReport): string {
  return JSON.stringify(
    {
      ok: !report.smells.some((s) => s.severity === "fail"),
      skillsDir: report.skillsDir,
      skillCount: report.skillCount,
      sslLiteCount: report.sslLiteCount,
      cleanCount: report.cleanCount,
      smells: report.smells,
    },
    null,
    2,
  );
}

export function renderSkillLintReport(report: SkillLintReport): void {
  console.log(
    `\nSkill smell lint  (skills: ${report.skillCount}, ssl-lite: ${report.sslLiteCount})`,
  );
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
