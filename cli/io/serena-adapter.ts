import { execFileSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync, rmSync } from "node:fs";
import { homedir } from "node:os";
import { delimiter, dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { atomicWriteFileSync } from "../utils/safe-write.js";

// Source: cli/io -> cli/assets. Bundle: cli/bin -> cli/assets.
export const SERENA_ASSETS = fileURLToPath(
  new URL("../assets/serena/", import.meta.url),
);

/** One adapter part the last Serena start could not install. */
export interface SerenaAdapterDisabledPart {
  part: string;
  reason: string;
}

export interface SerenaAdapterStatus {
  status: "ready" | "missing" | "unsupported" | "unavailable" | "error";
  python?: string;
  revision?: string;
  version?: string;
  changed?: boolean;
  error?: string;
  /** Directory of the installed `serena` package, when the installer found it. */
  package?: string;
  /**
   * Present when an upstream rename disabled part of the adapter at the last
   * Serena start. Serena itself keeps running; `oma serena check` reports it.
   */
  degraded?: string;
  disabled?: SerenaAdapterDisabledPart[];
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
  if (existsSync(adjacent)) return adjacent;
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
    if (
      existsSync(python) &&
      existsSync(original) &&
      readFileSync(original).equals(readFileSync(launcher))
    )
      return python;
  }
  return undefined;
}

/** Follow the actual Serena entrypoint, not the system Python's packages. */
export function serenaPython(): string | undefined {
  for (const directory of (process.env.PATH ?? "").split(delimiter)) {
    const launcher = join(directory, "serena.exe");
    if (process.platform === "win32" && existsSync(launcher))
      return windowsSerenaPython(launcher);
    const executable = join(directory, "serena");
    if (!existsSync(executable)) continue;
    const firstLine = readFileSync(executable, "utf8").split("\n")[0] ?? "";
    const interpreter = firstLine.startsWith("#!")
      ? firstLine.slice(2).trim()
      : "";
    if (
      interpreter &&
      !interpreter.includes("/env ") &&
      existsSync(interpreter)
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
  return existsSync(candidate) ? candidate : undefined;
}

export function ensureSerenaAdapter(checkOnly = false): SerenaAdapterStatus {
  try {
    const python = serenaPython();
    if (!python)
      return {
        status: "unavailable",
        error: "Serena's Python interpreter was not found",
      };
    const raw = execFileSync(
      python,
      [join(SERENA_ASSETS, "install.py"), ...(checkOnly ? ["--check"] : [])],
      {
        encoding: "utf8",
        timeout: 15_000,
        maxBuffer: 32_768,
        stdio: ["ignore", "pipe", "pipe"],
      },
    );
    const result = JSON.parse(raw) as SerenaAdapterStatus;
    if (!["ready", "missing", "unsupported", "error"].includes(result.status)) {
      throw new Error("Invalid adapter installer response");
    }
    return { ...result, python };
  } catch (error) {
    return {
      status: "error",
      error: error instanceof Error ? error.message : String(error),
    };
  }
}

/** What install.py adds to the package, and the lines from before it had marks. */
const ADAPTER_LINES =
  /^# >>> oma adapter [\s\S]*?# <<< oma adapter <<<\r?\n?|^(?:from \.oma_\w+ import .+|_install_symbol_cache\(\))\r?\n?/gm;

/** Take the adapter out of Serena's package. False when it is not there. */
export function removeSerenaAdapter(): boolean {
  const python = serenaPython();
  if (!python) return false;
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
    return false;
  }
  const upstream = text.replace(ADAPTER_LINES, "");
  if (upstream !== text)
    atomicWriteFileSync(join(tools, "__init__.py"), `${upstream.trimEnd()}\n`);
  const files = readdirSync(tools).filter((name) => name.startsWith("oma_"));
  for (const name of files) rmSync(join(tools, name));
  return upstream !== text || files.length > 0;
}
