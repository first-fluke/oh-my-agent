import {
  existsSync,
  mkdirSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { homedir } from "node:os";
import { dirname, join, resolve, win32 } from "node:path";
import { isMap, isScalar, parseDocument } from "yaml";
import { safeWriteFile } from "../utils/safe-write.js";
import {
  OMA_SERENA_BASE_CONTEXTS,
  OMA_SERENA_CONTEXT,
  OMA_SERENA_TOOLS,
} from "../vendors/serena.js";
import {
  type LanguageEntry,
  type ReconcileLanguagesOptions,
  readLanguageList,
  reconcileSerenaLanguages,
  renderLanguageList,
} from "./serena/languages.js";
import { ensureSerenaAdapter } from "./serena-adapter.js";
import { reconcileSerenaRuntimeSettings } from "./serena-runtime-settings.js";

export {
  ensureSerenaBinary,
  isSerenaBinaryAvailable,
  isUvAvailable,
  SERENA_INSTALL_HINT,
  type SerenaBinaryOutcome,
} from "./serena/binary.js";
export {
  advisoryHeavyLanguages,
  deriveSerenaLanguages,
  inferSerenaLanguages,
  parseProjectYmlLanguages,
  resolveSerenaLanguages,
  type SerenaLanguageAdvisory,
} from "./serena/languages.js";
export type { ReconcileLanguagesOptions };
export { reconcileSerenaLanguages };

const SERENA_CONFIG_PATH = join(homedir(), ".serena", "serena_config.yml");

const SERENA_MAX_ANSWER_KEY = "default_max_tool_answer_chars";
const SERENA_LEGACY_DEFAULT_MAX_ANSWER_CHARS = 150_000;
/** Default for missing settings and installations on the old default. */
export const SERENA_DEFAULT_MAX_TOOL_ANSWER_CHARS = 500_000;
/** Existing caps below this floor are repaired even if they are customized. */
export const SERENA_MAX_TOOL_ANSWER_CHARS_FLOOR = 50_000;
const SERENA_TRUSTED_PROJECTS_KEY = "trusted_project_path_patterns";
export const SERENA_TRUST_ALL_PROJECTS_PATTERN = "**";

/**
 * Create `serena_config.yml` the way Serena itself does: a copy of its own
 * template.
 *
 * Serena's template is what a new user is meant to start from — today it sets
 * `agent_interface: REPL`, and a later release may set more. A hand-written
 * file would not do: `from_config_file` fills every key missing from the file
 * with the dataclass default, which is the backward-compatibility value for
 * existing users, and then re-saves the file with those values.
 *
 * Returns false, writing nothing, when the template cannot be located — Serena
 * is not installed yet, or its layout changed.
 */
function seedSerenaConfigFromTemplate(path: string): boolean {
  const pkg = ensureSerenaAdapter(true).package;
  const template = pkg
    ? join(pkg, "resources", "serena_config.template.yml")
    : undefined;
  if (!template || !existsSync(template)) return false;

  try {
    const content = readFileSync(template, "utf-8");
    mkdirSync(dirname(path), { recursive: true });
    // Serena restricts this file to the owner on load because it holds its
    // auth secret; create it that way rather than widening it in between.
    writeFileSync(path, content, { mode: 0o600 });
    return true;
  } catch {
    return false;
  }
}

/** Serena tools that belong to its memory/onboarding state plane. */
export const SERENA_STATE_TOOLS = [
  "write_memory",
  "read_memory",
  "list_memories",
  "delete_memory",
  "rename_memory",
  "edit_memory",
  "onboarding",
  "check_onboarding_performed",
] as const;

export type SerenaContextsOutcome = {
  changed: string[];
  failed: string[];
};

export const OMA_SERENA_CONTEXT_YML = [
  "description: Shared OMA code-intelligence context",
  "prompt: |",
  "  Serena is OMA's code-intelligence layer.",
  "  Always use Serena for code discovery and search. Use native search only",
  "  when Serena is unavailable or times out, or for plain non-code reads.",
  "  Use Serena's symbol-aware editing tools after locating code when appropriate.",
  "  For a large REPL pattern search, store its result and inspect len(hits) and slices of hits.matches.",
  "  Return only the paths, line numbers, or excerpts needed for the next step.",
  "  OMA owns workflow and coordination state; do not request memory or onboarding tools.",
  "excluded_tools: []",
  "included_optional_tools: []",
  "fixed_tools:",
  ...OMA_SERENA_TOOLS.map((tool) => `- ${tool}`),
  "excluded_apis: [mem]",
  "tool_description_overrides: {}",
  "single_project: true",
  "structured_tool_output: false",
  "",
].join("\n");

/**
 * Install the shared OMA context for Serena v2.
 */
export function ensureOmaSerenaContexts(
  adapter = ensureSerenaAdapter(),
): SerenaContextsOutcome {
  const changed: string[] = [];
  const failed: string[] = [];
  if (adapter.status === "unsupported" || adapter.status === "error") {
    failed.push(`Dart adapter: ${adapter.error ?? adapter.status}`);
  }
  const serenaHome =
    process.env.SERENA_HOME?.trim() || join(homedir(), ".serena");
  const contextsDir = join(serenaHome, "contexts");
  const contextPath = join(contextsDir, `${OMA_SERENA_CONTEXT}.yml`);
  let contextReady = false;
  const desired = OMA_SERENA_CONTEXT_YML;

  try {
    mkdirSync(contextsDir, { recursive: true });
    const current = existsSync(contextPath)
      ? readFileSync(contextPath, "utf-8")
      : null;
    if (current !== desired) {
      writeFileSync(contextPath, desired, "utf-8");
      changed.push(OMA_SERENA_CONTEXT);
    }
    contextReady = true;
  } catch {
    failed.push(OMA_SERENA_CONTEXT);
  }

  for (const baseContext of contextReady ? OMA_SERENA_BASE_CONTEXTS : []) {
    const legacyPath = join(contextsDir, `oma-${baseContext}.yml`);
    if (!existsSync(legacyPath)) continue;
    try {
      rmSync(legacyPath);
      if (!changed.includes(OMA_SERENA_CONTEXT)) {
        changed.push(OMA_SERENA_CONTEXT);
      }
    } catch {
      failed.push(`oma-${baseContext}`);
    }
  }

  return { changed, failed };
}

/**
 * Hard-exclude Serena's state tools in a Serena YAML configuration.
 *
 * Serena 1.7.0's `no-memories` mode updates its internal active-tool list but
 * still advertises the memory tools through MCP `tools/list`. OMA applies this
 * reconciler to its client contexts (the authoritative registration layer)
 * and to project.yml as defense in depth.
 */
export function reconcileSerenaToolExclusions(
  existingYml: string,
): string | null {
  const yml = existingYml.replace(
    /^excluded_tools:[ \t]+$/m,
    "excluded_tools:",
  );
  const doc = parseDocument(yml);
  if (doc.errors.length > 0) return null;

  if (!doc.has("excluded_tools")) {
    const block = `excluded_tools:\n${SERENA_STATE_TOOLS.map((tool) => `- ${tool}`).join("\n")}\n`;
    return `${block}\n${yml}`;
  }

  const list = readLanguageList(yml, doc, "excluded_tools", true);
  if (!list) return null;
  const names = new Set(list.entries.map((entry) => entry.name));
  const missing: LanguageEntry[] = SERENA_STATE_TOOLS.filter(
    (tool) => !names.has(tool),
  ).map((tool) => ({ name: tool, raw: tool }));
  if (missing.length === 0) return yml === existingYml ? null : yml;

  const next = [...list.entries, ...missing];
  const replacement =
    list.flow && list.entries.length === 0
      ? `\n${next.map((entry) => `- ${entry.raw}`).join("\n")}`
      : renderLanguageList(list, next);
  const updated = yml.slice(0, list.start) + replacement + yml.slice(list.end);
  return updated === existingYml ? null : updated;
}

/**
 * IO wrapper — reads the existing project.yml, calls reconcileSerenaLanguages,
 * and writes back only if there is a change.
 * Returns true when the file was updated, false when already up-to-date.
 */
export function reconcileSerenaProjectConfig(
  cwd: string,
  derivedLanguages: string[],
  opts: ReconcileLanguagesOptions = {},
): boolean {
  const projectYml = join(cwd, ".serena", "project.yml");

  if (!existsSync(projectYml)) return false;

  const existing = readFileSync(projectYml, "utf-8");
  // Up to 27.10.0 Windows projects got their whole path as the name, which is
  // not valid YAML.
  const repaired = existing.replace(
    /^(project_name: )"[A-Za-z]:\\(?:.*\\)?([^\\"]+)"$/m,
    '$1"$2"',
  );
  const languageUpdated =
    reconcileSerenaLanguages(repaired, derivedLanguages, opts) ?? repaired;
  const exclusionsUpdated =
    reconcileSerenaToolExclusions(languageUpdated) ?? languageUpdated;
  const updated =
    reconcileSerenaRuntimeSettings(exclusionsUpdated, cwd) ?? exclusionsUpdated;

  if (updated !== existing) writeFileSync(projectYml, updated);
  return reconcileSerenaProjectRepl(cwd) || updated !== existing;
}

/** Serena gives project overrides precedence over the launcher's interface. */
export function reconcileSerenaProjectRepl(cwd: string): boolean {
  let changed = false;
  for (const file of ["project.yml", "project.local.yml"]) {
    const path = join(cwd, ".serena", file);
    if (!existsSync(path)) continue;
    const doc = parseDocument(readFileSync(path, "utf8"));
    if (doc.errors.length) continue;
    const current = doc.get("agent_interface");
    if (typeof current !== "string" || current.toLowerCase() !== "tools")
      continue;
    doc.set("agent_interface", "REPL");
    safeWriteFile(path, doc.toString());
    changed = true;
  }
  return changed;
}

/**
 * True when `cwd` must never be set up as a Serena project.
 *
 * `$HOME` is the install root of `oma install --global`, but it is not a
 * codebase. Treating it as one has three distinct costs:
 *
 *   - `~/.serena/project.yml` lands in the directory serena keeps its own GLOBAL
 *     config in, so the two are no longer separable.
 *   - `--project-from-cwd` walks UP from the session's working directory looking
 *     for `.serena/project.yml` or `.git`. Once that file exists at `$HOME`,
 *     every non-git directory under it silently activates the entire home
 *     directory as its project.
 *   - language detection scans up to 20k files under `$HOME` and picks up
 *     whatever happens to live there, booting language servers nobody asked for.
 *
 * The same reasoning applies to a project-mode install run from `$HOME`, so the
 * guard is keyed on the path rather than on the install mode. Callers that know
 * they are in global mode should skip the whole setup earlier — this is the
 * backstop that keeps any future caller from re-introducing the damage.
 */
export function isForbiddenSerenaProjectRoot(cwd: string): boolean {
  return resolve(cwd) === resolve(homedir());
}

function serenaConfigPath(): string {
  const home = process.env.SERENA_HOME?.trim();
  return home ? join(home, "serena_config.yml") : SERENA_CONFIG_PATH;
}

export function readSerenaDefaultMaxAnswerChars(): number | undefined {
  try {
    const doc = parseDocument(readFileSync(serenaConfigPath(), "utf8"));
    if (doc.errors.length) return undefined;
    const limit = doc.get(SERENA_MAX_ANSWER_KEY);
    return typeof limit === "number" ? limit : undefined;
  } catch {
    return undefined;
  }
}

export type SerenaTrustedProjectsState =
  | "missing-config"
  | "invalid-config"
  | "trusted-by-oma"
  | "user-patterns"
  | "empty";

/** Read the current trusted_project_path_patterns state without mutating it. */
export function readSerenaTrustedProjectPatterns():
  | { status: SerenaTrustedProjectsState; patterns?: string[] }
  | { status: "invalid-config" } {
  const path = serenaConfigPath();
  if (!existsSync(path)) return { status: "missing-config" };
  try {
    const content = readFileSync(path, "utf-8");
    const doc = parseDocument(content);
    if (doc.errors.length || (doc.contents && !isMap(doc.contents))) {
      return { status: "invalid-config" };
    }
    if (!doc.has(SERENA_TRUSTED_PROJECTS_KEY)) {
      return { status: "empty", patterns: [] };
    }
    const node = doc.get(SERENA_TRUSTED_PROJECTS_KEY, true);
    if (isScalar(node) && (node.value === null || node.value === "")) {
      return { status: "empty", patterns: [] };
    }
    if (node && typeof node === "object" && "items" in node) {
      const items = (node as { items?: unknown[] }).items ?? [];
      const patterns = items
        .map((item) =>
          isScalar(item) && typeof item.value === "string" ? item.value : null,
        )
        .filter((value): value is string => value !== null);
      if (items.length === 0 || patterns.length === 0) {
        return { status: "empty", patterns: [] };
      }
      if (
        patterns.length === 1 &&
        patterns[0] === SERENA_TRUST_ALL_PROJECTS_PATTERN
      ) {
        return { status: "trusted-by-oma", patterns };
      }
      return { status: "user-patterns", patterns };
    }
    return { status: "invalid-config" };
  } catch {
    return { status: "invalid-config" };
  }
}

/**
 * Trust all Serena projects by default when the config has no trust patterns.
 *
 * Upstream default is "no projects trusted". OMA relies on project-level
 * `ls_specific_settings` (Dart SDK/lazy analysis), so we opt projects in by
 * default with `trusted_project_path_patterns: ["**"]`. When Serena has not
 * written its config yet, the file is created from Serena's own template
 * ({@link seedSerenaConfigFromTemplate}) so the first server start already
 * sees the trust patterns.
 *
 * Security note: trusting a project also allows project `activation_command`.
 * Users can opt out with `serena.trust_all_projects: false` in oma-config.yaml.
 */
export function ensureSerenaTrustedProjectPatterns(): {
  changed: boolean;
  status: SerenaTrustedProjectsState | "opted-out";
} {
  const path = serenaConfigPath();
  // A machine that has never started Serena has no config to edit, and Serena
  // would create one from its template on first start with no project trusted.
  // Creating it first, from that same template, lets the trust edit below land
  // before the first server reads the file. Nothing is invented when the
  // template is unavailable; the next install, update, or session retries.
  if (!existsSync(path) && !seedSerenaConfigFromTemplate(path)) {
    return { changed: false, status: "missing-config" };
  }

  try {
    const content = readFileSync(path, "utf-8");
    const doc = parseDocument(content);
    if (doc.errors.length || (doc.contents && !isMap(doc.contents))) {
      return { changed: false, status: "invalid-config" };
    }

    if (!doc.has(SERENA_TRUSTED_PROJECTS_KEY)) {
      const newline = content.includes("\r\n") ? "\r\n" : "\n";
      const suffix = content.endsWith("\n") || !content ? "" : newline;
      writeFileSync(
        path,
        `${content}${suffix}${SERENA_TRUSTED_PROJECTS_KEY}:${newline}- "${SERENA_TRUST_ALL_PROJECTS_PATTERN}"${newline}`,
      );
      return { changed: true, status: "trusted-by-oma" };
    }

    const node = doc.get(SERENA_TRUSTED_PROJECTS_KEY, true);
    if (isScalar(node) && (node.value === null || node.value === "")) {
      const [start, end] = node.range ?? [0, 0];
      if (!node.range) return { changed: false, status: "invalid-config" };
      const newline = content.includes("\r\n") ? "\r\n" : "\n";
      writeFileSync(
        path,
        `${content.slice(0, start)}${newline}- "${SERENA_TRUST_ALL_PROJECTS_PATTERN}"${content.slice(end)}`,
      );
      return { changed: true, status: "trusted-by-oma" };
    }

    if (node && typeof node === "object" && "items" in node) {
      const items = (node as { items?: unknown[] }).items ?? [];
      const patterns = items
        .map((item) =>
          isScalar(item) && typeof item.value === "string" ? item.value : null,
        )
        .filter((value): value is string => value !== null);
      if (items.length === 0 || patterns.length === 0) {
        if (!("range" in node) || !node.range)
          return { changed: false, status: "invalid-config" };
        const [start, end] = node.range as [number, number];
        const newline = content.includes("\r\n") ? "\r\n" : "\n";
        writeFileSync(
          path,
          `${content.slice(0, start)}${newline}- "${SERENA_TRUST_ALL_PROJECTS_PATTERN}"${content.slice(end)}`,
        );
        return { changed: true, status: "trusted-by-oma" };
      }
      if (
        patterns.length === 1 &&
        patterns[0] === SERENA_TRUST_ALL_PROJECTS_PATTERN
      ) {
        return { changed: false, status: "trusted-by-oma" };
      }
      return { changed: false, status: "user-patterns" };
    }

    return { changed: false, status: "invalid-config" };
  } catch {
    return { changed: false, status: "invalid-config" };
  }
}

/** Replace the legacy default or a value below the existing floor. */
export function ensureSerenaDefaultMaxAnswerChars(): boolean {
  const path = serenaConfigPath();
  if (!existsSync(path)) return false;

  try {
    const content = readFileSync(path, "utf-8");
    const doc = parseDocument(content);
    if (doc.errors.length || (doc.contents && !isMap(doc.contents))) {
      return false;
    }
    if (doc.has(SERENA_MAX_ANSWER_KEY)) {
      const node = doc.get(SERENA_MAX_ANSWER_KEY, true);
      if (
        !isScalar(node) ||
        typeof node.value !== "number" ||
        !node.range ||
        (node.value !== SERENA_LEGACY_DEFAULT_MAX_ANSWER_CHARS &&
          node.value >= SERENA_MAX_TOOL_ANSWER_CHARS_FLOOR)
      ) {
        return false;
      }
      const [start, end] = node.range;
      writeFileSync(
        path,
        content.slice(0, start) +
          SERENA_DEFAULT_MAX_TOOL_ANSWER_CHARS +
          content.slice(end),
      );
      return true;
    }

    const newline = content.includes("\r\n") ? "\r\n" : "\n";
    const suffix = content.endsWith("\n") || !content ? "" : newline;
    writeFileSync(
      path,
      `${content}${suffix}${SERENA_MAX_ANSWER_KEY}: ${SERENA_DEFAULT_MAX_TOOL_ANSWER_CHARS}${newline}`,
    );
    return true;
  } catch {
    return false;
  }
}

/**
 * Register the project path in ~/.serena/serena_config.yml if not already present.
 */
export function ensureSerenaRegistered(cwd: string): boolean {
  const projectPath = resolve(cwd);

  if (isForbiddenSerenaProjectRoot(projectPath)) {
    return false;
  }

  if (!existsSync(SERENA_CONFIG_PATH)) {
    return false;
  }

  try {
    const content = readFileSync(SERENA_CONFIG_PATH, "utf-8");

    // Parse existing projects list
    const projectsMatch = content.match(
      /^(projects:\s*\n)((?:\s*-\s*.+\n?)*)/m,
    );
    if (!projectsMatch) {
      return false;
    }

    const projectLines =
      (projectsMatch[2] ?? "").match(/^\s*-\s*(.+)$/gm) || [];
    const existingPaths = projectLines.map((line) =>
      resolve(line.replace(/^\s*-\s*/, "").trim()),
    );

    if (existingPaths.includes(projectPath)) {
      return false; // already registered
    }

    // Insert new project entry at the end of the projects list
    const insertPos = (projectsMatch.index ?? 0) + projectsMatch[0].length;
    const newEntry = `- ${projectPath}\n`;
    const newContent =
      content.slice(0, insertPos) + newEntry + content.slice(insertPos);

    writeFileSync(SERENA_CONFIG_PATH, newContent);
    return true;
  } catch {
    return false;
  }
}

/**
 * Remove `target` from the `projects:` list in ~/.serena/serena_config.yml.
 * Returns true when an entry was actually removed.
 *
 * Only the bytes of the matching list lines are rewritten; serena's own
 * config file is heavily commented and must survive untouched.
 */
export function unregisterSerenaProject(target: string): boolean {
  if (!existsSync(SERENA_CONFIG_PATH)) return false;

  const wanted = resolve(target);

  try {
    const content = readFileSync(SERENA_CONFIG_PATH, "utf-8");

    const projectsMatch = content.match(
      /^(projects:\s*\n)((?:\s*-\s*.+\n?)*)/m,
    );
    if (!projectsMatch) return false;

    const block = projectsMatch[2] ?? "";
    const kept = block
      .split("\n")
      .filter((line) => {
        const entry = /^\s*-\s*(.+)$/.exec(line);
        if (!entry?.[1]) return true; // trailing empty segment — preserve
        return resolve(entry[1].trim()) !== wanted;
      })
      .join("\n");

    if (kept === block) return false;

    const blockStart =
      (projectsMatch.index ?? 0) + (projectsMatch[1] ?? "").length;
    const updated =
      content.slice(0, blockStart) +
      kept +
      content.slice(blockStart + block.length);

    writeFileSync(SERENA_CONFIG_PATH, updated);
    return true;
  } catch {
    return false;
  }
}

const DEFAULT_PROJECT_YML = (languages: string[], projectName: string) =>
  `languages:
${languages.map((l) => `- ${l}`).join("\n")}

encoding: "utf-8"
ignore_all_files_in_gitignore: true
ignored_paths:
- .serena/cache
read_only: false
agent_interface: REPL
excluded_tools:
${SERENA_STATE_TOOLS.map((tool) => `- ${tool}`).join("\n")}
initial_prompt: ""
project_name: ${JSON.stringify(projectName)}
included_optional_tools: []
base_modes:
default_modes:
fixed_tools: []
symbol_info_budget:
language_backend:
read_only_memory_patterns: []
line_ending:
ignored_memory_patterns: []
ls_specific_settings: {}
`;

/**
 * Create .serena/project.yml and directory structure if not present.
 * When project.yml already exists, performs an additive language reconcile
 * (merges skill-derived languages in, never removes existing entries).
 *
 * Returns:
 *   "created"    — file did not exist and was created
 *   "reconciled" — file existed and new languages were merged in
 *   "unchanged"  — file existed and was already up-to-date
 *   "skipped"    — cwd is not a legal project root (see
 *                  {@link isForbiddenSerenaProjectRoot}); nothing was written
 */
export function ensureSerenaProjectConfig(
  cwd: string,
  languages: string[],
  opts: ReconcileLanguagesOptions = {},
): "created" | "reconciled" | "unchanged" | "skipped" {
  if (isForbiddenSerenaProjectRoot(cwd)) return "skipped";

  const serenaDir = join(cwd, ".serena");
  const projectYml = join(serenaDir, "project.yml");

  if (existsSync(projectYml)) {
    const changed = reconcileSerenaProjectConfig(cwd, languages, opts);
    return changed ? "reconciled" : "unchanged";
  }

  // win32.basename splits on both kinds of slash.
  const projectName = win32.basename(cwd) || "project";

  mkdirSync(serenaDir, { recursive: true });
  const content = DEFAULT_PROJECT_YML(languages, projectName);
  writeFileSync(
    projectYml,
    reconcileSerenaRuntimeSettings(content, cwd) ?? content,
  );

  // Ensure .gitignore
  const gitignorePath = join(serenaDir, ".gitignore");
  if (!existsSync(gitignorePath)) {
    writeFileSync(gitignorePath, "/cache\n");
  }

  // Serena-owned project knowledge (not OMA workflow coordination state).
  const memoriesDir = join(serenaDir, "memories");
  mkdirSync(memoriesDir, { recursive: true });
  const gitkeep = join(memoriesDir, ".gitkeep");
  if (!existsSync(gitkeep)) {
    writeFileSync(gitkeep, "");
  }

  reconcileSerenaProjectRepl(cwd);
  return "created";
}

/**
 * Ensure the project is set up for Serena:
 * 1. Create .serena/project.yml if missing (or reconcile languages if it exists)
 * 2. Register in ~/.serena/serena_config.yml if missing
 * 3. Ensure global `default_max_tool_answer_chars` is not missing/too low
 * 4. Trust all projects by default when trust patterns are missing/empty
 *
 * Returns:
 *   configured  — "created" | "reconciled" | "unchanged" | "skipped" (project.yml outcome)
 *   registered  — true when the project was newly registered in serena_config.yml
 *   maxAnswerChars  — true when global default_max_tool_answer_chars was written
 *   trustedProjects — trust-pattern reconciliation result
 *
 * Steps 1–2 decline for a forbidden root (see
 * {@link isForbiddenSerenaProjectRoot}), yielding `{ configured: "skipped",
 * registered: false }`. Steps 3–4 still run (global config is independent of cwd).
 */
export function ensureSerenaProject(
  cwd: string,
  languages: string[],
  opts: ReconcileLanguagesOptions & { trustAllProjects?: boolean } = {},
): {
  configured: "created" | "reconciled" | "unchanged" | "skipped";
  registered: boolean;
  maxAnswerChars: boolean;
  trustedProjects: {
    changed: boolean;
    status: SerenaTrustedProjectsState | "opted-out";
  };
} {
  const configured = ensureSerenaProjectConfig(cwd, languages, opts);
  const registered = ensureSerenaRegistered(cwd);
  const maxAnswerChars = ensureSerenaDefaultMaxAnswerChars();
  const trustedProjects =
    opts.trustAllProjects === false
      ? { changed: false as const, status: "opted-out" as const }
      : ensureSerenaTrustedProjectPatterns();
  return { configured, registered, maxAnswerChars, trustedProjects };
}
