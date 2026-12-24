import { existsSync, readdirSync, readFileSync } from "node:fs";
import { basename, dirname, join, relative, resolve } from "node:path";
import { extractDocRefs } from "../../io/doc-refs/extract.js";
import { resolveRefs } from "../../io/doc-refs/resolve.js";
import { projectFiles } from "../../io/project-files.js";
import type { VerifyCheck } from "../../types/index.js";
import { loadOmaConfig } from "../../utils/config.js";
import { toPosixPath } from "../../utils/fs-utils.js";
import { createCheck, runCheckCommand } from "./check-utils.js";
import type { TaskChanges } from "./plan-checks.js";
import { latestReport, type VerifySelection } from "./run-selection.js";
import { testFileLanguage } from "./test-smells.js";

const QA_VERDICT = /\b(?:PASS|WARNING|FAIL|NOT_ASSESSED)\b/;

/** A QA task ends in a report with a verdict; without one it did not happen. */
export function checkQaReport(
  workspace: string,
  selection: VerifySelection = {},
): VerifyCheck {
  const report = latestReport(workspace, "qa", selection);
  if (!report)
    return createCheck("QA Report", "fail", "No QA report in .agents/results/");
  return QA_VERDICT.test(readFileSync(report, "utf-8"))
    ? createCheck("QA Report", "pass", `${basename(report)} names a verdict`)
    : createCheck(
        "QA Report",
        "fail",
        `${basename(report)} names no verdict (PASS, WARNING, FAIL or NOT_ASSESSED)`,
      );
}

/** Test files of languages the smell rules do not read. */
const OTHER_TEST_FILE =
  /(?:_test\.(?:go|dart|rs)|_spec\.rb|(?:Test|Tests|Spec)\.(?:kt|java|swift|cs))$|(?:^|\/)tests\/.+\.rs$/;

/**
 * A refactoring keeps behavior, so the tests that were there stay as they were.
 * A warning only: a test that moved along with its code reads differently too.
 */
export function checkExistingTests(changes: TaskChanges | null): VerifyCheck {
  const name = "Existing Tests";
  if (!changes) return createCheck(name, "skip", "Not a git repository");
  const touched = changes.files.filter(
    ({ path, status }) =>
      status !== "added" &&
      (testFileLanguage(path) !== null || OTHER_TEST_FILE.test(path)),
  );
  if (touched.length === 0) return createCheck(name, "pass", "Unchanged");
  return {
    ...createCheck(name, "warn", `${touched.length} changed or removed`),
    details: touched.map(
      ({ path, status }) =>
        `${path} (${status === "deleted" ? "removed" : "changed"})`,
    ),
  };
}

/** What `oma docs verify` finds in the documents this task wrote. */
export async function checkDocReferences(
  changes: TaskChanges | null,
): Promise<VerifyCheck> {
  const name = "Doc References";
  if (!changes) return createCheck(name, "skip", "Not a git repository");
  const written = new Set(
    changes.files
      .filter(
        ({ path, status }) => status !== "deleted" && path.endsWith(".md"),
      )
      .map(({ path }) => path),
  );
  if (written.size === 0)
    return createCheck(name, "skip", "No documents changed");

  const index = await extractDocRefs(
    changes.root,
    "**/*.md",
    loadOmaConfig(changes.root)?.docs?.exclude ?? [],
    written,
  );
  if (index.docs.length === 0)
    return createCheck(
      name,
      "skip",
      "`oma docs verify` reads none of the changed documents",
    );
  const { broken } = await resolveRefs(index, changes.root);
  if (broken.length === 0)
    return createCheck(
      name,
      "pass",
      `None broken in ${index.docs.length} changed document(s)`,
    );
  return {
    ...createCheck(
      name,
      "fail",
      `${broken.length} broken in the changed files`,
    ),
    details: broken.map((ref) => `${ref.doc}:${ref.line}   ${ref.target}`),
  };
}

const TERRAFORM_SOURCE = /\.(?:tf|tfvars|tf\.json)$/;
const TERRAFORM_CONFIG = /\.tf(?:\.json)?$/;
const TERRAFORM_SKIPPED = new Set([".terraform", ".git", "node_modules"]);

interface TerraformDiagnostic {
  severity?: string;
  summary?: string;
  detail?: string;
  range?: { filename?: string; start?: { line?: number } };
}

function configFiles(directory: string): string[] {
  if (!existsSync(directory)) return [];
  return readdirSync(directory).filter((file) => TERRAFORM_CONFIG.test(file));
}

/** The folders of the modules an initialized folder calls, itself included. */
function calledModules(directory: string): string[] {
  try {
    const installed = JSON.parse(
      readFileSync(
        join(directory, ".terraform", "modules", "modules.json"),
        "utf-8",
      ),
    ) as { Modules?: { Dir?: string }[] };
    return (installed.Modules ?? []).map((module) =>
      resolve(directory, module.Dir ?? "."),
    );
  } catch {
    return [];
  }
}

/** Such a module takes its provider from its caller and fails on its own. */
function needsCaller(directory: string): boolean {
  return configFiles(directory).some((file) =>
    /\bconfiguration_aliases\b/.test(
      readFileSync(join(directory, file), "utf-8"),
    ),
  );
}

function firstLine(text: string): string {
  return (
    text
      .split("\n")
      .map((line) => line.replace(/^[\s│╷╵]+/, "").trim())
      .find(Boolean) ?? ""
  );
}

function checkTerraformFormat(root: string, sources: string[]): VerifyCheck {
  const name = "Terraform Format";
  const written = sources.filter(
    (path) => !path.endsWith(".json") && existsSync(join(root, path)),
  );
  if (written.length === 0)
    return createCheck(name, "skip", "No file to format");
  const result = runCheckCommand(
    "terraform",
    ["fmt", "-check", "-no-color", ...written],
    root,
  );
  if (result.exitCode === 0) return createCheck(name, "pass", "Formatted");
  const unformatted = result.stdout.split(/\r?\n/).filter(Boolean);
  return createCheck(
    name,
    "fail",
    result.exitCode === 3 && unformatted.length > 0
      ? unformatted.join(", ")
      : firstLine(result.stderr) || "terraform fmt did not finish",
  );
}

/**
 * `terraform validate` in the folders that changed and in the initialized ones
 * that call them. A folder without `terraform init` is skipped, not failed.
 */
function checkTerraformValidate(root: string, sources: string[]): VerifyCheck {
  const name = "Terraform Validate";
  const changed = new Set(
    sources
      .filter((path) => TERRAFORM_CONFIG.test(path))
      .map((path) => dirname(join(root, path)))
      .filter((directory) => configFiles(directory).length > 0),
  );
  const callers = projectFiles(root, TERRAFORM_SKIPPED)
    .filter((path) => TERRAFORM_CONFIG.test(path))
    .map((path) => dirname(join(root, path)))
    .filter((directory) =>
      calledModules(directory).some((module) => changed.has(module)),
    );
  const targets = new Set([...changed, ...callers]);
  if (targets.size === 0)
    return createCheck(name, "skip", "No configuration to validate");

  const errors: string[] = [];
  const skipped: string[] = [];
  const covered = new Set<string>();
  const alone: string[] = [];
  for (const directory of targets) {
    const label = toPosixPath(relative(root, directory)) || ".";
    if (needsCaller(directory)) {
      alone.push(directory);
      continue;
    }
    const result = runCheckCommand(
      "terraform",
      ["validate", "-json", "-no-color"],
      directory,
    );
    let report: { valid?: boolean; diagnostics?: TerraformDiagnostic[] };
    try {
      report = JSON.parse(result.stdout);
    } catch {
      errors.push(
        `${label}: ${firstLine(result.stderr) || "terraform validate gave no result"}`,
      );
      continue;
    }
    const found = (report.diagnostics ?? []).filter(
      (diagnostic) => diagnostic.severity === "error",
    );
    const uninitialized =
      found.length > 0 &&
      found.every((diagnostic) =>
        /terraform init|Missing required provider|Module not installed/.test(
          `${diagnostic.summary} ${diagnostic.detail}`,
        ),
      );
    if (uninitialized) {
      skipped.push(`${label} (run \`terraform init\`)`);
      continue;
    }
    for (const module of calledModules(directory)) covered.add(module);
    if (report.valid) continue;
    for (const { summary, range } of found) {
      const file = range?.filename
        ? ` (${toPosixPath(join(label, range.filename))}:${range.start?.line ?? 1})`
        : ` (${label})`;
      errors.push(`${summary ?? "Invalid configuration"}${file}`);
    }
  }
  for (const directory of alone)
    if (!covered.has(directory))
      skipped.push(
        `${toPosixPath(relative(root, directory)) || "."} (validate the module that calls it)`,
      );

  if (errors.length > 0)
    return {
      ...createCheck(
        name,
        "fail",
        `${errors[0]}${errors.length > 1 ? ` +${errors.length - 1}` : ""}`,
      ),
      details: [
        ...errors,
        ...skipped.map((entry) => `not validated: ${entry}`),
      ],
    };
  if (skipped.length > 0)
    return createCheck(name, "skip", `Not validated: ${skipped.join(", ")}`);
  return createCheck(name, "pass", "Valid");
}

/** `terraform fmt -check` and `validate`: both read files and change nothing. */
export function checkTerraform(
  workspace: string,
  changes: TaskChanges | null,
): VerifyCheck[] {
  const skip = (reason: string) =>
    ["Terraform Format", "Terraform Validate"].map((name) =>
      createCheck(name, "skip", reason),
    );
  // Without Git nobody knows what changed: everything is checked.
  const root = changes?.root ?? workspace;
  const sources = (
    changes
      ? changes.files.map(({ path }) => path)
      : projectFiles(workspace, TERRAFORM_SKIPPED)
  ).filter(
    (path) =>
      TERRAFORM_SOURCE.test(path) && !/(?:^|\/)\.terraform\//.test(path),
  );
  if (sources.length === 0) return skip("No Terraform files changed");
  if (runCheckCommand("terraform", ["version"], workspace).exitCode !== 0)
    return skip("terraform is not available");
  return [
    checkTerraformFormat(root, sources),
    checkTerraformValidate(root, sources),
  ];
}

/** `-- irreversible: <reason>`, or the same after `#` or `//`. */
const IRREVERSIBLE = /^[ \t]*(?:--|#|\/\/)[ \t]*irreversible[ \t]*:[ \t]*\S/im;

function sqlStatements(sql: string): string {
  return sql
    .replace(/\/\*[\s\S]*?\*\//g, "")
    .replace(/--.*$/gm, "")
    .trim();
}

function undoesSql(file: string): boolean {
  if (!existsSync(file)) return false;
  const sql = readFileSync(file, "utf-8");
  return IRREVERSIBLE.test(sql) || sqlStatements(sql) !== "";
}

/** Whether a Python function does anything; `pass` and a docstring do not. */
function pythonDoes(source: string, name: string): boolean {
  const lines = source.replace(/("""|''')[\s\S]*?\1/g, "").split(/\r?\n/);
  const start = lines.findIndex((line) =>
    new RegExp(`^def ${name}\\s*\\(`).test(line),
  );
  if (start === -1) return false;
  const body = [lines[start]?.match(/\)[^:]*:(.*)$/)?.[1] ?? ""];
  for (const line of lines.slice(start + 1)) {
    if (line.trim() && !/^\s/.test(line)) break;
    body.push(line);
  }
  return body
    .map((line) => line.replace(/#.*$/, "").trim())
    .some(
      (line) => !/^(?:|pass|\.\.\.|raise NotImplementedError\b.*)$/.test(line),
    );
}

/** Whether `fn down` of a sea-orm migration does anything. */
function rustUndoes(source: string): boolean {
  const code = source.replace(/\/\*[\s\S]*?\*\//g, "").replace(/\/\/.*$/gm, "");
  const signature = code.search(/\bfn\s+down\s*\(/);
  if (signature === -1) return false;
  const open = code.indexOf("{", signature);
  let depth = 0;
  let end = open;
  for (; end < code.length; end++) {
    if (code[end] === "{") depth++;
    else if (code[end] === "}" && --depth === 0) break;
  }
  const body = code.slice(open + 1, end).trim();
  return !/^(?:(?:todo|unimplemented)!|(?:Ok\(\(\)\))?$)/.test(body);
}

function usesSqlx(root: string, path: string): boolean {
  for (let folder = dirname(path); ; folder = dirname(folder)) {
    const manifest = join(root, folder, "Cargo.toml");
    if (
      existsSync(manifest) &&
      /\bsqlx\b/.test(readFileSync(manifest, "utf-8"))
    )
      return true;
    if (folder === dirname(folder)) return false;
  }
}

/**
 * Whether a new migration can be undone, for the tools OMA's backend skill
 * sets up: Alembic, Prisma Migrate, SQLx and sea-orm-migration. Null for a
 * file that is not one of their migrations.
 */
function hasWayBack(root: string, path: string): boolean | null {
  const file = join(root, path);
  if (path.endsWith(".py")) {
    if (!/(?:^|\/)versions\//.test(path)) return null;
    const source = readFileSync(file, "utf-8");
    if (!/^down_revision\b/m.test(source)) return null;
    // Advanced Alchemy's template keeps the work in functions of its own.
    const [up, down] = /^def schema_upgrades\b/m.test(source)
      ? [
          ["schema_upgrades", "data_upgrades"],
          ["schema_downgrades", "data_downgrades"],
        ]
      : [["upgrade"], ["downgrade"]];
    const does = (name: string) => pythonDoes(source, name);
    // A merge revision changes nothing, so there is nothing to undo.
    return !up?.some(does) || IRREVERSIBLE.test(source) || !!down?.some(does);
  }
  if (path.endsWith(".rs")) {
    const source = readFileSync(file, "utf-8");
    if (!/\bimpl\s+MigrationTrait\s+for\b/.test(source)) return null;
    return IRREVERSIBLE.test(source) || rustUndoes(source);
  }
  const prisma =
    /(?:^|\/)migrations\/[^/]+\/migration\.sql$/.test(path) &&
    existsSync(join(dirname(dirname(file)), "migration_lock.toml"));
  const paired = path.endsWith(".up.sql");
  const sqlx =
    /(?:^|\/)migrations\/[^/]+\.sql$/.test(path) &&
    !path.endsWith(".down.sql") &&
    (paired || usesSqlx(root, path));
  if (!prisma && !sqlx) return null;
  const sql = readFileSync(file, "utf-8");
  if (!sqlStatements(sql) || IRREVERSIBLE.test(sql)) return true;
  if (prisma) return undoesSql(join(dirname(file), "down.sql"));
  return paired && undoesSql(file.replace(/\.up\.sql$/, ".down.sql"));
}

/** A new migration says how to undo it, or why that cannot be done. */
export function checkMigrations(changes: TaskChanges | null): VerifyCheck {
  const name = "Migrations";
  if (!changes) return createCheck(name, "skip", "Not a git repository");
  const added = changes.files
    .filter(({ status }) => status === "added")
    .map(({ path }) => ({ path, undone: hasWayBack(changes.root, path) }))
    .filter(({ undone }) => undone !== null);
  if (added.length === 0) return createCheck(name, "skip", "No new migrations");
  const stuck = added.filter(({ undone }) => !undone);
  if (stuck.length === 0)
    return createCheck(
      name,
      "pass",
      `${added.length} new, each can be undone or says why not`,
    );
  return {
    ...createCheck(
      name,
      "fail",
      stuck.length === 1
        ? "1 new migration has no way back"
        : `${stuck.length} new migrations have no way back`,
    ),
    details: [
      ...stuck.map(({ path }) => path),
      "Add the down part, or a comment `irreversible: <reason>` (after --, # or //).",
    ],
  };
}

const DECISION_OUTPUT = /(?:^|\/)(?:docs\/decisions|\.agents\/results)\//;

/**
 * An architecture task writes decisions. A warning only: some tasks ask for the
 * implementation too.
 */
export function checkDecisionFiles(changes: TaskChanges | null): VerifyCheck {
  const name = "Changed Files";
  if (!changes) return createCheck(name, "skip", "Not a git repository");
  const outside = changes.files.filter(
    ({ path }) => !DECISION_OUTPUT.test(path),
  );
  if (outside.length === 0)
    return createCheck(name, "pass", "None outside the decision records");
  return {
    ...createCheck(
      name,
      "warn",
      "outside docs/decisions/ and .agents/results/",
    ),
    details: outside.map(({ path }) => path),
  };
}
