import {
  existsSync,
  mkdirSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { isDeepStrictEqual } from "node:util";
import { isMap, parseDocument } from "yaml";
import {
  barePresetStubLanguage,
  type SeededStackSource,
  seededStackManifest,
} from "../../platform/skills-installer/stack-manifest.js";

const LEGACY_PYTHON_FILES = ["snippets.md", "tech-stack.md", "api-template.py"];

/**
 * True for an install from before `stack/`, which kept its Python files in
 * resources/. Ask before the copy, which replaces them. `stack/` itself needs
 * no care: no release ships one, and the copy never prunes.
 */
export function hasLegacyPythonStack(cwd: string): boolean {
  const skill = join(cwd, ".agents", "skills", "oma-backend");
  return (
    !existsSync(join(skill, "stack")) &&
    LEGACY_PYTHON_FILES.some((file) =>
      existsSync(join(skill, "resources", file)),
    )
  );
}

/** Bring stack/ to the current layout after the bulk `.agents` copy. */
export function migrateBackendStack(
  cwd: string,
  repoDir: string,
  legacyPython: boolean,
): void {
  const skill = join(cwd, ".agents", "skills", "oma-backend");
  const stackDir = join(skill, "stack");

  // The legacy resources described a FastAPI project and are gone by now. The
  // shipped Python variant describes another framework, so its reference files
  // are not copied: only the manifest is written, naming the framework the
  // project was built on and keeping the variant's verify contract. Read it
  // from the release: the project's variants/ goes below.
  const python = join(
    repoDir,
    ".agents",
    "skills",
    "oma-backend",
    "variants",
    "python",
  );
  if (legacyPython && existsSync(python)) {
    mkdirSync(stackDir, { recursive: true });
    writeFileSync(
      join(stackDir, "stack.yaml"),
      manifestForEarlierInstall(python, "python", "migrated"),
    );
  }

  // An older installer replaced the preset's manifest with a two-line stub,
  // which leaves `oma verify agent backend` with no checks to run. Restore the
  // variant's manifest for a stub that was never edited; a customized or
  // generated manifest is the user's and stays as it is.
  repairBarePresetStub(stackDir, repoDir);
  refreshReplacedChecks(stackDir, repoDir);

  // Not needed at runtime.
  rmSync(join(skill, "variants"), { recursive: true, force: true });
}

function repairBarePresetStub(backendStackDir: string, repoDir: string): void {
  const manifestPath = join(backendStackDir, "stack.yaml");
  if (!existsSync(manifestPath)) return;
  let language: string | null;
  try {
    language = barePresetStubLanguage(readFileSync(manifestPath, "utf-8"));
  } catch {
    return;
  }
  if (!language) return;
  const variantDir = join(
    repoDir,
    ".agents",
    "skills",
    "oma-backend",
    "variants",
    language,
  );
  if (!existsSync(join(variantDir, "stack.yaml"))) return;
  writeFileSync(
    manifestPath,
    manifestForEarlierInstall(variantDir, language, "preset"),
  );
}

/**
 * Checks of earlier releases, by language, that the current variants replaced:
 * they passed code with raw SQL in it, or failed code without a fault.
 */
const REPLACED_CHECKS: ReadonlyMap<
  unknown,
  { syntax?: object; raw_sql?: object }
> = new Map([
  [
    "node",
    {
      raw_sql: {
        patterns: [
          "\\$queryRawUnsafe\\(",
          "\\$executeRawUnsafe\\(",
          "sql\\.raw\\(",
        ],
        include_glob: "*.ts",
        exclude_dirs: ["node_modules", "dist", "build", "coverage"],
      },
    },
  ],
  [
    "python",
    {
      syntax: { cmd: "python -m compileall -q ." },
      raw_sql: {
        patterns: ["f[\"'].*(SELECT|INSERT|UPDATE|DELETE)"],
        include_glob: "*.py",
        exclude_dirs: ["test", "tests", "node_modules", ".venv"],
      },
    },
  ],
  [
    "rust",
    {
      raw_sql: {
        patterns: [
          'sqlx::query(_as|_scalar)?\\("[^"]*\\{',
          'format!\\("[^"]*(SELECT|INSERT|UPDATE|DELETE)',
        ],
        include_glob: "*.rs",
        exclude_dirs: ["target", "node_modules"],
      },
    },
  ],
]);

/**
 * Give an installed manifest the current form of each check that it still
 * holds exactly as an earlier release shipped it. An edited check is the
 * user's and stays, like the rest of the file with its comments.
 */
function refreshReplacedChecks(backendStackDir: string, repoDir: string): void {
  const manifestPath = join(backendStackDir, "stack.yaml");
  if (!existsSync(manifestPath)) return;
  const installed = parseDocument(readFileSync(manifestPath, "utf-8"));
  if (installed.errors.length > 0 || !isMap(installed.contents)) return;
  const language = installed.get("language");
  const replaced = REPLACED_CHECKS.get(language);
  const variantPath = join(
    repoDir,
    ".agents",
    "skills",
    "oma-backend",
    "variants",
    String(language),
    "stack.yaml",
  );
  if (!replaced || !existsSync(variantPath)) return;
  const current = parseDocument(readFileSync(variantPath, "utf-8"));

  let changed = false;
  for (const [check, shipped] of Object.entries(replaced)) {
    // The syntax check runs in the preset's own toolchain, which a stack
    // detected from another project need not have. The search needs none.
    if (check === "syntax" && !isSeeded(installed.get("source"))) continue;
    const path = ["verify", check];
    const node = installed.getIn(path, true);
    if (!isMap(node) || !isDeepStrictEqual(node.toJS(installed), shipped)) {
      continue;
    }
    installed.setIn(path, current.getIn(path, true));
    changed = true;
  }
  if (!changed) return;
  writeFileSync(
    manifestPath,
    installed.toString({ lineWidth: 0, flowCollectionPadding: false }),
  );
}

function isSeeded(source: unknown): boolean {
  return source === "preset" || source === "migrated";
}

/**
 * The framework a variant shipped with before its preset changed. A project
 * installed in that era was built on it and still holds that era's reference
 * files in stack/, so a manifest rebuilt for it must not adopt the new one.
 */
const FRAMEWORK_OF_EARLIER_PRESET: Record<string, string> = {
  python: "fastapi",
};

/**
 * The variant manifest for a project installed before this version: the
 * current verify contract, with the framework that install was seeded from.
 */
function manifestForEarlierInstall(
  variantDir: string,
  language: string,
  source: SeededStackSource,
): string {
  const manifest = seededStackManifest(variantDir, language, source);
  const framework = FRAMEWORK_OF_EARLIER_PRESET[language];
  return framework
    ? manifest.replace(/^framework:.*$/m, `framework: ${framework}`)
    : manifest;
}
