import { execFileSync } from "node:child_process";
import {
  type Dirent,
  existsSync,
  lstatSync,
  readdirSync,
  readFileSync,
  statSync,
} from "node:fs";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
import type { VerifyCheck } from "../../types/index.js";
import {
  checkCommandResult,
  createCheck,
  findBinary,
  runCheckCommand,
} from "./check-utils.js";

/**
 * What Git tracks below `workspace` and what it does not ignore, relative to
 * it. Null without Git, and for a folder that Git ignores as a whole.
 */
function gitFiles(workspace: string): string[] | null {
  const git = (args: string[]) =>
    execFileSync("git", args, {
      cwd: workspace,
      encoding: "utf-8",
      stdio: "pipe",
      maxBuffer: 64 * 1024 * 1024,
    });
  const list = (...args: string[]) =>
    String(git(["ls-files", "-z", ...args]))
      .split("\0")
      .filter(Boolean);
  try {
    const files = [
      ...list("--cached", "--recurse-submodules"),
      ...list("--others", "--exclude-standard"),
    ];
    if (files.length > 0) return files;
  } catch {
    return null;
  }
  try {
    git(["check-ignore", "-q", "."]);
    return null;
  } catch {
    return [];
  }
}

/** Every file below `workspace`, for a folder that Git cannot list. */
function walkedFiles(
  workspace: string,
  skipped: ReadonlySet<string>,
  strict: boolean,
): string[] {
  const files: string[] = [];
  const pending = [""];
  while (pending.length > 0) {
    const directory = pending.pop() as string;
    let entries: Dirent[];
    try {
      entries = readdirSync(join(workspace, directory), {
        withFileTypes: true,
      });
    } catch (error) {
      if (strict) throw error;
      continue;
    }
    for (const entry of entries) {
      const path = directory ? `${directory}/${entry.name}` : entry.name;
      if (entry.isFile()) files.push(path);
      else if (entry.isDirectory() && !skipped.has(entry.name))
        pending.push(path);
    }
  }
  return files;
}

function isRegularFile(path: string): boolean {
  try {
    return lstatSync(path).isFile();
  } catch {
    return false;
  }
}

/**
 * The project's own files below `workspace`, outside the `skipped` folders.
 * With `strict` a folder that cannot be read is an error, not an empty one.
 */
export function projectFiles(
  workspace: string,
  skipped: ReadonlySet<string>,
  strict = false,
): string[] {
  const listed = gitFiles(workspace);
  if (!listed) return walkedFiles(workspace, skipped, strict);
  return listed.filter(
    (file) =>
      !file
        .split("/")
        .slice(0, -1)
        .some((directory) => skipped.has(directory)) &&
      isRegularFile(join(workspace, file)),
  );
}

export function checkHardcodedSecrets(workspace: string): VerifyCheck {
  const excludedDirectories = new Set([
    ".git",
    "node_modules",
    "test",
    "tests",
    "__tests__",
    "example",
    "examples",
  ]);
  const secretPattern =
    /(?:^|[\s;,.({[])[\w$]*(?:password|secret|api_key|token)\s*=\s*(['"])[^'"\r\n]{8,}\1/;

  try {
    for (const file of projectFiles(workspace, excludedDirectories, true)) {
      const name = file.slice(file.lastIndexOf("/") + 1);
      // Match fixture names, not substrings in production paths or values.
      if (
        !/\.(py|ts|tsx|js|dart)$/.test(name) ||
        /(?:^|[._-])(?:test|spec|example)(?:[._-]|$)/.test(name)
      ) {
        continue;
      }
      if (secretPattern.test(readFileSync(join(workspace, file), "utf8"))) {
        return createCheck("Hardcoded Secrets", "fail", `Found in: ${file}`);
      }
    }
  } catch (error) {
    return createCheck(
      "Hardcoded Secrets",
      "fail",
      `Could not scan source files: ${error instanceof Error ? error.message : String(error)}`,
    );
  }
  return createCheck("Hardcoded Secrets", "pass", "None detected");
}

/**
 * In-process line counting replacing the old POSIX `grep -rn ... | grep -v ...
 * | wc -l` pipelines, which silently no-oped on Windows (no grep → null → 0 →
 * false "pass"). Reads the project's files with the given extensions and applies
 * exclude terms with grep -v semantics (matched against the whole
 * path:line:content output line). Unreadable files and symlinks are skipped;
 * node_modules/.git never count.
 */
function countSourceMatches(
  workspace: string,
  extensions: string[],
  pattern: RegExp,
  excludeTerms: string[],
): number {
  let count = 0;
  const skipped = new Set(["node_modules", ".git"]);
  for (const file of projectFiles(workspace, skipped)) {
    if (!extensions.some((ext) => file.endsWith(ext))) continue;
    let content: string;
    try {
      const full = join(workspace, file);
      if (statSync(full).size > 5 * 1024 * 1024) continue;
      content = readFileSync(full, "utf-8");
    } catch {
      continue;
    }
    const lines = content.split("\n");
    for (let i = 0; i < lines.length; i++) {
      const text = lines[i] ?? "";
      if (!pattern.test(text)) continue;
      const grepLine = `./${file}:${i + 1}:${text}`;
      if (excludeTerms.some((term) => grepLine.includes(term))) continue;
      count++;
    }
  }
  return count;
}

export function checkTodoComments(workspace: string): VerifyCheck {
  const count = countSourceMatches(
    workspace,
    [".py", ".ts", ".tsx", ".js", ".dart"],
    /TODO|FIXME|HACK|XXX/,
    [".agents/"],
  );
  if (count > 0) {
    return createCheck("TODO/FIXME Comments", "warn", `${count} found`);
  }
  return createCheck("TODO/FIXME Comments", "pass", "None found");
}

export function checkPythonTests(workspace: string): VerifyCheck {
  const hasUv = findBinary("uv") !== null;
  const hasPyproject = existsSync(join(workspace, "pyproject.toml"));
  if (!hasUv || !hasPyproject) {
    return createCheck(
      "Python Tests",
      "skip",
      !hasUv ? "uv not available" : "pyproject.toml not found",
    );
  }
  return checkCommandResult(
    "Python Tests",
    runCheckCommand("uv", ["run", "pytest", "-q", "--tb=no"], workspace),
    "Tests pass",
    "Tests failed",
  );
}

export function checkTypeScript(workspace: string): VerifyCheck {
  if (!existsSync(join(workspace, "tsconfig.json"))) {
    return createCheck("TypeScript", "skip", "Not configured");
  }
  return checkCommandResult(
    "TypeScript",
    runCheckCommand("npx", ["--no-install", "tsc", "--noEmit"], workspace),
    "Type check clean",
    "Type check failed",
  );
}

export function checkInlineStyles(workspace: string): VerifyCheck {
  const count = countSourceMatches(
    workspace,
    [".tsx", ".jsx"],
    /style=\{\{/,
    [],
  );
  if (count > 0) {
    return createCheck(
      "Inline Styles",
      "warn",
      `${count} found (prefer Tailwind)`,
    );
  }
  return createCheck("Inline Styles", "pass", "None found");
}

export function checkAnyTypes(workspace: string): VerifyCheck {
  const count = countSourceMatches(workspace, [".ts", ".tsx"], /: any/, [
    ".d.ts",
  ]);
  if (count > 3)
    return createCheck("Any Types", "fail", `${count} found (limit: 3)`);
  if (count > 0) return createCheck("Any Types", "warn", `${count} found`);
  return createCheck("Any Types", "pass", "None found");
}

export function checkFrontendTests(workspace: string): VerifyCheck {
  if (!existsSync(join(workspace, "package.json"))) {
    return createCheck("Frontend Tests", "skip", "No package.json");
  }
  try {
    if (!hasVitest(workspace)) {
      return createCheck("Frontend Tests", "skip", "Vitest not configured");
    }
  } catch {
    return createCheck("Frontend Tests", "fail", "Could not read package.json");
  }
  return checkCommandResult(
    "Frontend Tests",
    runCheckCommand(
      "npx",
      ["--no-install", "vitest", "run", "--reporter=verbose"],
      workspace,
    ),
    "Tests pass",
    "Tests failed",
  );
}

function hasVitest(workspace: string): boolean {
  const packagePath = join(workspace, "package.json");
  const pkg = JSON.parse(readFileSync(packagePath, "utf8"));
  if (
    pkg?.dependencies?.vitest ||
    pkg?.devDependencies?.vitest ||
    Object.values(pkg?.scripts ?? {}).some(
      (script) => typeof script === "string" && /\bvitest\b/.test(script),
    )
  )
    return true;
  if (
    ["ts", "mts", "cts", "js", "mjs", "cjs"].some((ext) =>
      existsSync(join(workspace, `vitest.config.${ext}`)),
    )
  )
    return true;
  try {
    createRequire(resolve(packagePath)).resolve("vitest/package.json");
    return true;
  } catch {
    return false;
  }
}

export function checkFlutterAnalysis(workspace: string): VerifyCheck {
  const hasFlutter = findBinary("flutter") !== null;
  if (!hasFlutter) {
    const hasDart = findBinary("dart") !== null;
    if (!hasDart) {
      return createCheck("Flutter/Dart Analysis", "skip", "Not available");
    }
    return checkCommandResult(
      "Dart Analysis",
      runCheckCommand("dart", ["analyze"], workspace),
      "Clean",
      "Analysis failed",
    );
  }
  return checkCommandResult(
    "Flutter Analysis",
    runCheckCommand("flutter", ["analyze"], workspace),
    "Clean",
    "Analysis failed",
  );
}

export function checkFlutterTests(workspace: string): VerifyCheck {
  const hasFlutter = findBinary("flutter") !== null;
  if (!hasFlutter)
    return createCheck("Flutter Tests", "skip", "Flutter not available");
  return checkCommandResult(
    "Flutter Tests",
    runCheckCommand("flutter", ["test"], workspace),
    "All tests pass",
    "Tests failed",
  );
}
