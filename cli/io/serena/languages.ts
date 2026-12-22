import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { isMap, isScalar, isSeq, parseDocument } from "yaml";
import {
  detectableLanguages,
  detectProjectLanguages,
} from "../project-languages.js";
import { languageKey } from "./project-yml.js";

// Maps oma skill names to the Serena language server keys they require.
// DELIBERATE EXCLUSION: "bash" (bash-language-server ~40 MB) is never auto-added
// here. It is low-value for the projects oma manages and adds ~40 MB of LSP memory
// per open project. Users may add it manually to project.yml; reconcile (additive)
// will preserve it if already present. See design 021, Track A.
const SKILL_LANGUAGE_MAP: Record<string, string[]> = {
  "oma-frontend": ["typescript"],
  "oma-mobile": ["dart"],
  "oma-tf-infra": ["terraform"],
  // oma-db manages SQL migrations and schema via Python tooling (e.g. Alembic, pgmypy).
  // SQL LSP is intentionally excluded — it is heavy/low-value for the typical oma-db workflow.
  "oma-db": ["python"],
};

const BACKEND_VARIANT_MAP: Record<string, string> = {
  python: "python",
  node: "typescript",
  rust: "rust",
};

// oma-mobile stack.yaml `language` → Serena language server. `flutter` and
// `react-native` are already covered by SKILL_LANGUAGE_MAP / oma-frontend;
// the native variants need their own LSP (kotlin ~ Android, swift ~ iOS).
const MOBILE_VARIANT_MAP: Record<string, string> = {
  kotlin: "kotlin",
  swift: "swift",
};

function readStackLanguage(stackYaml: string): string | undefined {
  try {
    const content = readFileSync(stackYaml, "utf-8");
    return content.match(/^language:\s*(.+)$/m)?.[1]?.trim();
  } catch {
    return undefined; // best-effort
  }
}

/**
 * Serena languages the installed skills call for.
 */
export function inferSerenaLanguages(cwd: string): string[] {
  const languages = new Set<string>();
  const skillsDir = join(cwd, ".agents", "skills");

  for (const [skill, langs] of Object.entries(SKILL_LANGUAGE_MAP)) {
    if (existsSync(join(skillsDir, skill))) {
      for (const lang of langs) languages.add(lang);
    }
  }

  // Check backend stack.yaml for language
  const stackYaml = join(skillsDir, "oma-backend", "stack", "stack.yaml");
  if (existsSync(stackYaml)) {
    const variant = readStackLanguage(stackYaml);
    const mapped = variant ? BACKEND_VARIANT_MAP[variant] : undefined;
    if (mapped) languages.add(mapped);
  } else if (existsSync(join(skillsDir, "oma-backend"))) {
    // backend exists but no stack — default to typescript
    languages.add("typescript");
  }

  // Check mobile stack.yaml for a native variant (kotlin-android / swift-ios).
  // Flutter's `dart` is already added via SKILL_LANGUAGE_MAP; the project-file
  // intersection in deriveSerenaLanguages prunes it from a Kotlin-only repo.
  const mobileStackYaml = join(skillsDir, "oma-mobile", "stack", "stack.yaml");
  if (existsSync(mobileStackYaml)) {
    const variant = readStackLanguage(mobileStackYaml);
    const mapped = variant ? MOBILE_VARIANT_MAP[variant] : undefined;
    if (mapped) languages.add(mapped);
  }

  if (languages.size === 0) {
    languages.add("typescript");
  }

  return [...languages];
}

/**
 * Resolve the language servers this project should actually run.
 *
 * Skill-derived languages (`skillLanguages`) describe what the user might work
 * on; the project's files describe what they DO work on. A repo with the
 * `oma-mobile` skill installed but no `.dart` file has no use for a Dart LSP —
 * yet it paid ~15 MB plus startup latency for one in every concurrent agent
 * session, since every session spawns its own serena process tree.
 *
 * The two signals are NOT symmetric, and treating them as such backfires:
 * detection alone would hand a Flutter repo kotlin, swift, and ruby servers off
 * the back of its `android/`, `ios/`, and `Podfile` scaffolding — three LSPs
 * nobody asked for, making memory worse. So:
 *
 *   - ADDING a language stays skill-driven, intersected with what is present.
 *   - REMOVING is detection-driven, and only for languages oma can positively
 *     detect. `prunable` therefore holds detectable-but-absent languages, which
 *     leaves alone both hand-added entries oma has no detector for (bash) and
 *     languages the project genuinely contains.
 *
 * When detection finds nothing (empty scaffold, unreadable tree) the
 * skill-derived set passes through unfiltered and nothing is pruned — there is
 * no evidence to act on.
 */
export function deriveSerenaLanguages(
  cwd: string,
  skillLanguages: string[],
): { languages: string[]; prunable?: Set<string> } {
  const detected = new Set(detectProjectLanguages(cwd));
  if (detected.size === 0) return { languages: skillLanguages };

  const present = skillLanguages.filter((lang) =>
    detected.has(lang.toLowerCase()),
  );
  // No overlap at all means the skill set and the codebase disagree completely
  // (e.g. skills not installed yet). Trust neither enough to prune.
  if (present.length === 0) return { languages: skillLanguages };

  const prunable = new Set(
    [...detectableLanguages()].filter((lang) => !detected.has(lang)),
  );

  return { languages: present, prunable };
}

/**
 * Advisory item returned by advisoryHeavyLanguages.
 * Consumed by the doctor command (cli/commands/doctor/serena-reap.ts — BE-3).
 */
export interface SerenaLanguageAdvisory {
  language: string;
  reason: string;
  suggestion: string;
}

/**
 * Languages that are considered heavy or low-value when not skill-derived.
 * Used to surface advisory findings in `oma doctor` (see T2-2 in design 021).
 * Key = language name as it appears in project.yml; value = approximate RSS.
 */
const HEAVY_UNMAPPED_LANGUAGES: Record<string, string> = {
  // bash-language-server is ~40 MB. Serena may add it via autogenerate (file scan)
  // if the project.yml ever lacks an explicit languages list. oma never adds it
  // (see SKILL_LANGUAGE_MAP deliberate exclusion above), but leftover entries from
  // serena autogenerate or manual edits are surfaced here.
  bash: "~40 MB",
};

/**
 * Pure function — given the languages currently in project.yml and the
 * skill-derived set, returns advisory findings for languages that are:
 *   (a) not skill-derived, AND
 *   (b) heavy or low-value (e.g. bash-language-server ~40 MB).
 *
 * Does NOT remove any language — removal is a manual user action.
 * BE-3 is responsible for surfacing these findings in `oma doctor` output via
 * `cli/commands/doctor/serena-reap.ts`.
 *
 * @param projectYmlLanguages - languages list as found in .serena/project.yml
 * @param derivedLanguages    - languages oma would derive from installed skills
 * @returns advisory findings, empty array when nothing to report
 */
export function advisoryHeavyLanguages(
  projectYmlLanguages: string[],
  derivedLanguages: string[],
): SerenaLanguageAdvisory[] {
  const derivedLower = new Set(derivedLanguages.map((l) => l.toLowerCase()));
  const advisories: SerenaLanguageAdvisory[] = [];

  for (const lang of projectYmlLanguages) {
    const key = lang.toLowerCase();
    if (derivedLower.has(key)) continue; // skill-derived — expected
    const rss = HEAVY_UNMAPPED_LANGUAGES[key];
    if (!rss) continue; // not a known heavy language — no advisory

    advisories.push({
      language: lang,
      reason: `"${lang}" (${rss} LSP memory) is present in project.yml but not derived from any installed oma skill.`,
      suggestion: `Remove "- ${lang}" from .serena/project.yml to reclaim ~${rss} of memory per open project, or install the skill that requires it.`,
    });
  }

  return advisories;
}

/** The languages listed in a project.yml, under whichever key it uses. */
export function parseProjectYmlLanguages(ymlContent: string): string[] {
  const doc = parseDocument(ymlContent);
  const list =
    doc.errors.length === 0 && isMap(doc.contents)
      ? doc.get(languageKey(doc))
      : undefined;
  if (!isSeq(list)) return [];
  return list.items
    .map((item) => (isScalar(item) ? String(item.value ?? "").trim() : ""))
    .filter(Boolean);
}
