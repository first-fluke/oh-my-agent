/**
 * oh-my-agent — Skill Injector Hook (UserPromptSubmit)
 *
 * Works with: Claude Code, Codex CLI, Cursor, Qwen Code.
 *
 * Discovers `.agents/skills/<name>/` directories (requires `SKILL.md` to exist),
 * looks up multilingual triggers from `triggers.json` (`skills` section),
 * matches the user prompt, and injects top-N skill references.
 *
 * Runs after keyword-detector on UserPromptSubmit. Skips injection when a
 * persistent workflow is active (those modes own the session context).
 */

import { type Dirent, existsSync, readdirSync } from "node:fs";
import { join, resolve } from "node:path";
import { isWorkflowFolder } from "./fs-utils.ts";
import {
  collectLangEntries,
  escapeRegex,
  startsWithSlashCommand,
  stripCodeBlocks,
} from "./keyword-detector.ts";
import { omaHome } from "./oma-home.ts";
import { isRelayedAgentMessage } from "./prompt-input.ts";
import { claimForSession } from "./session-once.ts";
import {
  explicitSkillMentions,
  knownSkillNames,
  recordSkillRoutes,
} from "./skill-route.ts";
import embeddedTriggers from "./triggers.json" with { type: "json" };
import type { HandlerCtx, HandlerResult, HookInput } from "./types.ts";

const MAX_SKILLS = 3;

// ── Config Loading ────────────────────────────────────────────

interface SkillsTriggerConfig {
  skills?: Record<
    string,
    {
      keywords: Record<string, string[]>;
      /** Phrases in which a trigger of the skill means something else. */
      exceptIn?: string[];
    }
  >;
}

/**
 * The embedded (bundler-inlined / sibling-resolved) triggers.json. Read only,
 * so it is shared instead of deep-cloned on every prompt.
 */
const TRIGGERS = embeddedTriggers as unknown as SkillsTriggerConfig;

// ── Pattern Building ──────────────────────────────────────────

/**
 * Boundaries depend only on the trigger itself (same rule as
 * keyword-detector): ASCII triggers need word boundaries, triggers containing
 * non-ASCII text match as substrings, but not in the middle of an ASCII word
 * ("api 만들어줘"). The configured response language must not strip
 * boundaries — `language: ko` used to make "work" match "network".
 */
export function buildTriggerPatterns(triggers: string[]): RegExp[] {
  return triggers.map((kw) => {
    const escaped = escapeRegex(kw).replace(/\s+/g, "\\s+");
    // No word boundary stands before or after a sign: ".deepsec" follows a
    // space, and "TypeError:" ends in one.
    const left = /^\w/.test(kw) ? "\\b" : "";
    const ascii = !/[^\p{ASCII}]/u.test(kw);
    const right = ascii && /\w$/.test(kw) ? "\\b" : "";
    return new RegExp(`${left}${escaped}${right}`, "i");
  });
}

// ── Skill Discovery ───────────────────────────────────────────

export interface SkillEntry {
  name: string;
  absolutePath: string;
  relPath: string;
}

function defaultGlobalRoot(): string | null {
  try {
    return omaHome();
  } catch {
    return null;
  }
}

function skillsUnder(root: string, project: boolean): SkillEntry[] {
  const skillsDir = join(root, ".agents", "skills");
  if (!existsSync(skillsDir)) return [];

  const out: SkillEntry[] = [];
  let entries: Dirent<string>[];
  try {
    entries = readdirSync(skillsDir, {
      withFileTypes: true,
      encoding: "utf8",
    });
  } catch {
    return out;
  }

  for (const entry of entries) {
    if (!entry.isDirectory() && !entry.isSymbolicLink?.()) continue;
    if (entry.name.startsWith("_")) continue;

    const skillPath = join(skillsDir, entry.name, "SKILL.md");
    if (!existsSync(skillPath) || isWorkflowFolder(skillsDir, entry.name))
      continue;

    out.push({
      name: entry.name,
      absolutePath: skillPath,
      // A global install's skills live outside the project, so the model is
      // pointed at the absolute path instead of a project-relative one.
      relPath: project
        ? join(".agents", "skills", entry.name, "SKILL.md")
        : skillPath,
    });
  }
  return out;
}

/**
 * Skills under the project's `.agents/skills/`, plus — for a global install
 * (`oma install --global`) — `<OMA_HOME>/.agents/skills/`. A project skill
 * shadows a global one of the same name.
 */
export function discoverSkills(
  projectDir: string,
  globalRoot: string | null = defaultGlobalRoot(),
): SkillEntry[] {
  const out = skillsUnder(projectDir, true);
  if (!globalRoot || resolve(globalRoot) === resolve(projectDir)) return out;
  const seen = new Set(out.map((skill) => skill.name));
  for (const skill of skillsUnder(globalRoot, false)) {
    if (!seen.has(skill.name)) {
      seen.add(skill.name);
      out.push(skill);
    }
  }
  return out;
}

// ── Matching ──────────────────────────────────────────────────

export interface SkillMatch {
  name: string;
  relPath: string;
  score: number;
  matchedTriggers: string[];
}

interface CompiledSkillTriggers {
  triggers: string[];
  patterns: RegExp[];
  exceptIn: RegExp[];
}

// Compiled per config object and skill name. The embedded config is a single
// shared object, so every prompt after the first reuses the compiled regexes
// (matchAll works on a copy, so the `g` flag keeps no state in them).
const compiledSkillCache = new WeakMap<
  SkillsTriggerConfig,
  Map<string, CompiledSkillTriggers | null>
>();

function compiledTriggersFor(
  config: SkillsTriggerConfig,
  skillName: string,
): CompiledSkillTriggers | null {
  let perConfig = compiledSkillCache.get(config);
  if (!perConfig) {
    perConfig = new Map();
    compiledSkillCache.set(config, perConfig);
  }
  if (perConfig.has(skillName)) return perConfig.get(skillName) ?? null;

  const jsonEntry = config.skills?.[skillName];
  let compiled: CompiledSkillTriggers | null = null;
  if (jsonEntry) {
    const triggers = collectLangEntries(jsonEntry.keywords);
    if (triggers.length > 0) {
      const everywhere = (phrases: string[]) =>
        buildTriggerPatterns(phrases).map(
          (pattern) => new RegExp(pattern, "gi"),
        );
      compiled = {
        triggers,
        patterns: everywhere(triggers),
        exceptIn: everywhere(jsonEntry.exceptIn ?? []),
      };
    }
  }
  perConfig.set(skillName, compiled);
  return compiled;
}

interface TriggerPlace {
  skill: SkillEntry;
  trigger: string;
  start: number;
  end: number;
}

/**
 * The places of all triggers in the prompt, without those inside a longer one:
 * "커밋 전에 린트" asks oma-dev-workflow, not the "커밋" of oma-scm. A trigger
 * that overlaps a phrase with another meaning does not count: "도커 이미지
 * 만들어" asks for no picture.
 */
function triggerPlaces(
  prompt: string,
  skills: SkillEntry[],
  config: SkillsTriggerConfig,
): TriggerPlace[] {
  const places: TriggerPlace[] = [];
  for (const skill of skills) {
    const compiled = compiledTriggersFor(config, skill.name);
    if (!compiled) continue;
    const excepted = compiled.exceptIn.flatMap((pattern) =>
      [...prompt.matchAll(pattern)].map((match) => ({
        start: match.index,
        end: match.index + match[0].length,
      })),
    );
    compiled.patterns.forEach((pattern, i) => {
      const trigger = compiled.triggers[i] ?? "";
      for (const match of prompt.matchAll(pattern)) {
        const start = match.index;
        const end = start + match[0].length;
        if (excepted.some((other) => start < other.end && end > other.start))
          continue;
        places.push({ skill, trigger, start, end });
      }
    });
  }

  places.sort((a, b) => a.start - b.start || b.end - a.end);
  let outer = { start: -1, end: -1 };
  return places.filter((place) => {
    const inside =
      place.end <= outer.end &&
      (place.start > outer.start || place.end < outer.end);
    if (!inside) outer = place;
    return !inside;
  });
}

export function matchSkills(
  prompt: string,
  skills: SkillEntry[],
  config: SkillsTriggerConfig,
): SkillMatch[] {
  const matches = new Map<string, SkillMatch>();
  for (const { skill, trigger } of triggerPlaces(prompt, skills, config)) {
    const { name, relPath } = skill;
    const match = matches.get(name) ?? {
      name,
      relPath,
      score: 0,
      matchedTriggers: [],
    };
    matches.set(name, match);
    if (match.matchedTriggers.includes(trigger)) continue;
    match.score += 10;
    match.matchedTriggers.push(trigger);
  }

  const longest = (match: SkillMatch) =>
    Math.max(...match.matchedTriggers.map((trigger) => trigger.length));
  return [...matches.values()]
    .sort(
      (a, b) =>
        b.score - a.score ||
        longest(b) - longest(a) ||
        a.name.localeCompare(b.name),
    )
    .slice(0, MAX_SKILLS);
}

// ── Workflow Guard ────────────────────────────────────────────

export function isPersistentWorkflowActive(
  projectDir: string,
  sessionId: string,
): boolean {
  const stateDir = join(projectDir, ".agents", "state");
  if (!existsSync(stateDir)) return false;
  try {
    const files = readdirSync(stateDir);
    return files.some((f) => f.endsWith(`-state-${sessionId}.json`));
  } catch {
    return false;
  }
}

// ── Context Formatting ────────────────────────────────────────

export function formatContext(matches: SkillMatch[]): string {
  const lines = [
    `[OMA SKILLS DETECTED: ${matches.map((m) => m.name).join(", ")}]`,
    "User intent matches the following skills:",
    "",
  ];
  for (const m of matches) {
    lines.push(`- **${m.name}** — \`${m.relPath}\``);
  }
  lines.push("");
  lines.push(
    "Read the relevant SKILL.md before invoking. These suggestions are advisory — apply judgement.",
  );
  return lines.join("\n");
}

// ── Pure handler (canonical ABI) ─────────────────────────────

/**
 * Pure decision function — the single logic source for skill injection.
 *
 * Returns a `context` HandlerResult when skills match, or `null` otherwise.
 * `ctx.cwd` must be the resolved git-root project directory.
 */
export async function run(
  input: HookInput,
  ctx: HandlerCtx,
): Promise<HandlerResult | null> {
  if (input.kind !== "prompt") return null;

  const { prompt } = input;
  const { vendor, cwd: projectDir, sid: sessionId = "unknown" } = ctx;

  if (!prompt.trim()) return null;

  // Relayed inter-agent messages (teammate reports, idle notifications) are
  // not user intent — their content routinely contains skill trigger words
  // and produced false skill suggestions. Same guard as keyword-detector.
  if (isRelayedAgentMessage(prompt)) return null;

  // Routing telemetry: a skill the user named (`/name`, `$name`) is routed by
  // explicit request. Recorded before every early exit below; never blocks.
  if (/[/$]/.test(prompt)) {
    const explicit = explicitSkillMentions(
      stripCodeBlocks(prompt),
      knownSkillNames(projectDir),
    );
    await recordSkillRoutes(
      { projectDir, vendor: ctx.host ?? vendor, vendorSid: sessionId },
      explicit.map((skill) => ({
        skill,
        source: "user-explicit" as const,
        stage: "loaded" as const,
      })),
    );
  }

  if (startsWithSlashCommand(prompt)) return null;
  if (isPersistentWorkflowActive(projectDir, sessionId)) return null;

  const cleaned = stripCodeBlocks(prompt);
  const skills = discoverSkills(projectDir);

  const matches = matchSkills(cleaned, skills, TRIGGERS);
  if (matches.length === 0) return null;

  const claimed = claimForSession(
    projectDir,
    sessionId,
    matches.map((match) => match.relPath),
  );
  const fresh = matches.filter((match) => claimed.includes(match.relPath));
  if (fresh.length === 0) return null;

  // Routing telemetry: why each skill was suggested (matched trigger
  // keywords only — never the prompt text).
  await recordSkillRoutes(
    { projectDir, vendor: ctx.host ?? vendor, vendorSid: sessionId },
    fresh.map((match) => ({
      skill: match.name,
      source: "hook-trigger" as const,
      stage: "suggested" as const,
      matchedTriggers: match.matchedTriggers,
      score: match.score,
    })),
  );
  return { type: "context", additionalContext: formatContext(fresh) };
}
