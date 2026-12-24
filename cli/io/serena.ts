import {
  existsSync,
  mkdirSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { homedir } from "node:os";
import { dirname, join, resolve, win32 } from "node:path";
import { type Document, isMap, parseDocument } from "yaml";
import {
  OMA_SERENA_BASE_CONTEXTS,
  OMA_SERENA_CONTEXT,
  OMA_SERENA_TOOLS,
} from "../vendors/serena.js";
import {
  alignLanguages,
  editYaml,
  excludeStateTools,
  mergeLanguages,
  preferTy,
  type ReconcileLanguagesOptions,
  SERENA_STATE_TOOLS,
  useRepl,
  type YamlEdit,
} from "./serena/project-yml.js";
import { ensureSerenaAdapter } from "./serena-adapter.js";
import { dartDefaults } from "./serena-runtime-settings.js";

export {
  ensureSerenaBinary,
  isUvAvailable,
  SERENA_INSTALL_HINT,
  type SerenaBinaryOutcome,
} from "./serena/binary.js";
export {
  advisoryHeavyLanguages,
  deriveSerenaLanguages,
  inferSerenaLanguages,
  parseProjectYmlLanguages,
  type SerenaLanguageAdvisory,
} from "./serena/languages.js";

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

/** Edit a YAML file in place; false when it is missing or needs no change. */
function editYamlFile(path: string, ...edits: YamlEdit[]): boolean {
  if (!existsSync(path)) return false;
  const updated = editYaml(readFileSync(path, "utf-8"), ...edits);
  if (updated === null) return false;
  writeFileSync(path, updated);
  return true;
}

/**
 * Bring `.serena/project.yml` and its local override up to date: always the
 * settings a server start needs, with `setup` also languages and exclusions.
 */
export function reconcileSerenaProjectFiles(
  cwd: string,
  setup?: ReconcileLanguagesOptions & { languages: string[] },
): boolean {
  const projectYml = join(cwd, ".serena", "project.yml");
  const existing = existsSync(projectYml)
    ? readFileSync(projectYml, "utf-8")
    : "";
  // Up to 27.10.0 Windows projects got their whole path as the name, which is
  // not valid YAML.
  const repaired = existing.replace(
    /^(project_name: )"[A-Za-z]:\\(?:.*\\)?([^\\"]+)"$/m,
    '$1"$2"',
  );
  const setupEdits = setup
    ? [
        mergeLanguages(setup.languages, setup),
        preferTy,
        alignLanguages,
        excludeStateTools,
      ]
    : [];
  const updated = existing
    ? (editYaml(repaired, ...setupEdits, dartDefaults(cwd), useRepl) ??
      repaired)
    : existing;
  if (updated !== existing) writeFileSync(projectYml, updated);
  const local = editYamlFile(
    join(cwd, ".serena", "project.local.yml"),
    useRepl,
  );
  return local || updated !== existing;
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
  const home = process.env.SERENA_HOME?.trim() || join(homedir(), ".serena");
  return join(home, "serena_config.yml");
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

type TrustState = { status: SerenaTrustedProjectsState; patterns?: string[] };

function trustState(doc: Document): TrustState {
  const value = isMap(doc.contents)
    ? doc.toJS()[SERENA_TRUSTED_PROJECTS_KEY]
    : undefined;
  if (value && !Array.isArray(value)) return { status: "invalid-config" };
  const patterns = ((value || []) as unknown[]).filter(
    (item): item is string => typeof item === "string",
  );
  if (patterns.length === 0) return { status: "empty", patterns };
  return patterns.length === 1 &&
    patterns[0] === SERENA_TRUST_ALL_PROJECTS_PATTERN
    ? { status: "trusted-by-oma", patterns }
    : { status: "user-patterns", patterns };
}

/** Read the current trusted_project_path_patterns state without mutating it. */
export function readSerenaTrustedProjectPatterns(): TrustState {
  let state: TrustState = { status: "invalid-config" };
  try {
    const path = serenaConfigPath();
    if (!existsSync(path)) return { status: "missing-config" };
    editYaml(readFileSync(path, "utf-8"), (doc) => {
      state = trustState(doc);
      return false;
    });
  } catch {
    // reported as invalid
  }
  return state;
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

  let status: SerenaTrustedProjectsState = "invalid-config";
  try {
    const changed = editYamlFile(path, (doc) => {
      status = trustState(doc).status;
      if (status !== "empty") return false;
      doc.set(SERENA_TRUSTED_PROJECTS_KEY, [SERENA_TRUST_ALL_PROJECTS_PATTERN]);
      return true;
    });
    return { changed, status: changed ? "trusted-by-oma" : status };
  } catch {
    return { changed: false, status: "invalid-config" };
  }
}

/** Take the trust in every project back, where it is exactly what OMA wrote. */
export function removeSerenaTrustedProjectPatterns(): boolean {
  try {
    return editYamlFile(serenaConfigPath(), (doc) => {
      if (trustState(doc).status !== "trusted-by-oma") return false;
      doc.set(SERENA_TRUSTED_PROJECTS_KEY, []);
      return true;
    });
  } catch {
    return false;
  }
}

/** Replace the legacy default or a value below the existing floor. */
export function ensureSerenaDefaultMaxAnswerChars(): boolean {
  try {
    return editYamlFile(serenaConfigPath(), (doc) => {
      const limit = doc.get(SERENA_MAX_ANSWER_KEY);
      if (
        limit !== undefined &&
        (typeof limit !== "number" ||
          (limit !== SERENA_LEGACY_DEFAULT_MAX_ANSWER_CHARS &&
            limit >= SERENA_MAX_TOOL_ANSWER_CHARS_FLOOR))
      )
        return false;
      doc.set(SERENA_MAX_ANSWER_KEY, SERENA_DEFAULT_MAX_TOOL_ANSWER_CHARS);
      return true;
    });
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
    const changed = reconcileSerenaProjectFiles(cwd, { ...opts, languages });
    return changed ? "reconciled" : "unchanged";
  }

  // win32.basename splits on both kinds of slash.
  const projectName = win32.basename(cwd) || "project";

  mkdirSync(serenaDir, { recursive: true });
  const content = DEFAULT_PROJECT_YML(languages, projectName);
  writeFileSync(
    projectYml,
    editYaml(content, preferTy, dartDefaults(cwd)) ?? content,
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

  editYamlFile(join(serenaDir, "project.local.yml"), useRepl);
  return "created";
}

/**
 * Ensure the project is set up for Serena:
 * 1. Create .serena/project.yml if missing (or reconcile languages if it exists)
 * 2. Ensure global `default_max_tool_answer_chars` is not missing/too low
 * 3. Trust all projects by default when trust patterns are missing/empty
 *
 * Serena registers a folder with a project.yml by itself.
 *
 * Returns:
 *   configured  — "created" | "reconciled" | "unchanged" | "skipped" (project.yml outcome)
 *   maxAnswerChars  — true when global default_max_tool_answer_chars was written
 *   trustedProjects — trust-pattern reconciliation result
 *
 * Step 1 declines for a forbidden root (see
 * {@link isForbiddenSerenaProjectRoot}), yielding `configured: "skipped"`.
 * Steps 2–3 still run (global config is independent of cwd).
 */
export function ensureSerenaProject(
  cwd: string,
  languages: string[],
  opts: ReconcileLanguagesOptions & { trustAllProjects?: boolean } = {},
): {
  configured: "created" | "reconciled" | "unchanged" | "skipped";
  maxAnswerChars: boolean;
  trustedProjects: {
    changed: boolean;
    status: SerenaTrustedProjectsState | "opted-out";
  };
} {
  const configured = ensureSerenaProjectConfig(cwd, languages, opts);
  const maxAnswerChars = ensureSerenaDefaultMaxAnswerChars();
  const trustedProjects =
    opts.trustAllProjects === false
      ? { changed: false as const, status: "opted-out" as const }
      : ensureSerenaTrustedProjectPatterns();
  return { configured, maxAnswerChars, trustedProjects };
}
