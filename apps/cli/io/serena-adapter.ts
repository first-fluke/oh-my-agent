import { execFileSync } from "node:child_process";
import {
  existsSync,
  readdirSync,
  readFileSync,
  rmSync,
  statSync,
  writeFileSync,
} from "node:fs";
import { homedir } from "node:os";
import { delimiter, dirname, join } from "node:path";
import { isDeepStrictEqual } from "node:util";
import { parseDocument } from "yaml";
import { foreignHomeReason } from "../utils/account-home.js";
import { atomicWriteFileSync } from "../utils/safe-write.js";

/** What OMA up to version 28 changed in the user's Serena, and its way back. */

/** True when `filePath` exists and resolves to a regular file. */
function isRegularFile(filePath: string): boolean {
  try {
    return statSync(filePath).isFile();
  } catch {
    return false;
  }
}

/**
 * The interpreter behind a `serena.exe` on PATH. In a venv it sits next to it.
 * `uv tool install` copies only the launcher to its bin directory; the launcher
 * in the tool environment it was copied from is identical, and proves that the
 * environment is the one PATH starts.
 */
function windowsSerenaPython(launcher: string): string | undefined {
  const { APPDATA, UV_TOOL_DIR } = process.env;
  const adjacent = join(dirname(launcher), "python.exe");
  if (isRegularFile(adjacent)) return adjacent;
  for (const tools of [
    UV_TOOL_DIR,
    APPDATA && join(APPDATA, "uv", "tools"),
    APPDATA && join(APPDATA, "uv", "data", "tools"),
  ]) {
    if (!tools) continue;
    const scripts = join(tools, "serena-agent", "Scripts");
    const [python, original] = ["python.exe", "serena.exe"].map((name) =>
      join(scripts, name),
    ) as [string, string];
    if (isRegularFile(python) && isRegularFile(original)) {
      try {
        if (readFileSync(original).equals(readFileSync(launcher)))
          return python;
      } catch {
        // Unreadable launcher or tool binary; keep scanning.
      }
    }
  }
  return undefined;
}

/** Follow the actual Serena entrypoint, not the system Python's packages. */
export function serenaPython(): string | undefined {
  for (const directory of (process.env.PATH ?? "").split(delimiter)) {
    if (!directory) continue;
    const launcher = join(directory, "serena.exe");
    if (process.platform === "win32" && isRegularFile(launcher))
      return windowsSerenaPython(launcher);
    const executable = join(directory, "serena");
    let firstLine: string;
    try {
      if (!statSync(executable).isFile()) continue;
      firstLine = readFileSync(executable, "utf8").split("\n")[0] ?? "";
    } catch {
      continue;
    }
    const interpreter = firstLine.startsWith("#!")
      ? firstLine.slice(2).trim()
      : "";
    if (
      interpreter &&
      !interpreter.includes("/env ") &&
      isRegularFile(interpreter)
    ) {
      return interpreter;
    }
    return undefined;
  }
  const candidate = join(
    homedir(),
    ".local/share/uv/tools/serena-agent",
    process.platform === "win32" ? "Scripts/python.exe" : "bin/python3",
  );
  return isRegularFile(candidate) ? candidate : undefined;
}

/** What OMA added to the package, and the lines from before it had marks. */
const ADAPTER_LINES =
  /^# >>> oma adapter [\s\S]*?# <<< oma adapter <<<\r?\n?|^(?:from \.oma_\w+ import .+|_install_symbol_cache\(\))\r?\n?/gm;

/**
 * Take back what OMA changed in Serena, and say what that was. Without the
 * adapter in its package it is a Serena that OMA has never looked after.
 */
export function restoreSerena(): string[] {
  const python = serenaPython();
  if (!python) return [];
  let tools: string;
  let text: string;
  try {
    const where =
      "import importlib.util, json; print(json.dumps(importlib.util.find_spec('serena').origin))";
    // -P: a folder `serena` in the current directory is not the package.
    const origin = execFileSync(python, ["-P", "-c", where], {
      encoding: "utf8",
      timeout: 15_000,
      stdio: ["ignore", "pipe", "ignore"],
      windowsHide: true,
    });
    tools = join(dirname(JSON.parse(origin)), "tools");
    text = readFileSync(join(tools, "__init__.py"), "utf8");
  } catch {
    return [];
  }
  const upstream = text.replace(ADAPTER_LINES, "");
  const files = readdirSync(tools).filter((name) => name.startsWith("oma_"));
  if (upstream === text && files.length === 0) return [];
  // From another home folder, PATH still leads to the Serena of the account.
  if (foreignHomeReason()) return [];
  // The adapter goes last: a step that failed has to find it again.
  const trust = removeTrust();
  if (upstream !== text)
    atomicWriteFileSync(join(tools, "__init__.py"), `${upstream.trimEnd()}\n`);
  for (const name of files) rmSync(join(tools, name));
  return [
    "serena-agent (removed OMA's changes to the package)",
    ...(trust
      ? ["serena_config.yml (Serena no longer trusts every project)"]
      : []),
  ];
}

/** Stop trusting every project, where the list is exactly the one OMA wrote. */
function removeTrust(): boolean {
  const home = process.env.SERENA_HOME?.trim() || join(homedir(), ".serena");
  const path = join(home, "serena_config.yml");
  const key = "trusted_project_path_patterns";
  if (!existsSync(path)) return false;
  const text = readFileSync(path, "utf8");
  const doc = parseDocument(text);
  if (doc.errors.length > 0 || !isDeepStrictEqual(doc.toJS()?.[key], ["**"]))
    return false;
  doc.set(key, []);
  // Write lists the way Serena does and leave long lines as they are.
  const changed = doc.toString({ lineWidth: 0, indentSeq: false });
  writeFileSync(
    path,
    text.includes("\r\n") ? changed.replace(/\r?\n/g, "\r\n") : changed,
  );
  return true;
}
