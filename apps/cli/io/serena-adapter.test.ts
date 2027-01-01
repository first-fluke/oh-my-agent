import { execFileSync } from "node:child_process";
import {
  chmodSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { delimiter, join } from "node:path";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { foreignHomeReason } from "../utils/account-home.js";
import { restoreSerena, serenaPython } from "./serena-adapter.js";

vi.mock("node:child_process", () => ({ execFileSync: vi.fn() }));
vi.mock("../utils/account-home.js", () => ({ foreignHomeReason: vi.fn() }));
const platform = Object.getOwnPropertyDescriptor(
  process,
  "platform",
) as PropertyDescriptor;
let directory: string;
/** The folder `tools` in Serena's package. */
let tools: string;
let settings: string;

const ADAPTER =
  "\n# >>> oma adapter (managed by oma; safe to remove) >>>\ntry:\n    pass\n\n# <<< oma adapter <<<\n";

/** Serena's package, with what OMA has added to it. */
function install(added: string, files: string[]): void {
  writeFileSync(
    join(tools, "__init__.py"),
    `from .file_tools import *\n${added}`,
  );
  for (const name of ["file_tools.py", ...files])
    writeFileSync(join(tools, name), "");
}
const trust = (list: string) =>
  `projects: []\ntrusted_project_path_patterns: ${list}\n`;

beforeEach(() => {
  directory = mkdtempSync(join(tmpdir(), "oma-adapter-"));
  vi.stubEnv("PATH", directory);
  vi.stubEnv("SERENA_HOME", directory);
  writeFileSync(join(directory, "python"), "");
  writeFileSync(join(directory, "serena"), `#!${join(directory, "python")}\n`);
  settings = join(directory, "serena_config.yml");
  const serena = join(directory, "site-packages", "serena");
  tools = join(serena, "tools");
  mkdirSync(tools, { recursive: true });
  vi.mocked(execFileSync).mockReturnValue(
    JSON.stringify(join(serena, "__init__.py")),
  );
});
afterEach(() => {
  vi.unstubAllEnvs();
  Object.defineProperty(process, "platform", platform);
  vi.resetAllMocks();
  rmSync(directory, { recursive: true, force: true });
});

it("looks at no other environment when the Serena on PATH is a wrapper", () => {
  writeFileSync(join(directory, "serena"), "#!/usr/bin/env python3\n");

  expect(serenaPython()).toBeUndefined();
  expect(restoreSerena()).toEqual([]);
  expect(execFileSync).not.toHaveBeenCalled();
});

it("finds the uv tool environment behind a launcher copied to PATH", () => {
  Object.defineProperty(process, "platform", { ...platform, value: "win32" });
  const uv = join(directory, "uv");
  const scripts = join(uv, "serena-agent", "Scripts");
  mkdirSync(scripts, { recursive: true });
  rmSync(join(directory, "serena"));
  writeFileSync(join(scripts, "python.exe"), "");
  writeFileSync(join(scripts, "serena.exe"), "launcher of this environment");
  vi.stubEnv("UV_TOOL_DIR", uv);

  writeFileSync(join(directory, "serena.exe"), "launcher of this environment");
  expect(serenaPython()).toBe(join(scripts, "python.exe"));
  // Another installation comes first on PATH: leave this one alone.
  writeFileSync(join(directory, "serena.exe"), "some other launcher");
  expect(serenaPython()).toBeUndefined();
});

it.each([
  ["a release of today", ADAPTER],
  [
    "an older one",
    "from .oma_dart import GetDartProjectDiagnosticsTool\nfrom .oma_symbol_cache import install_symbol_cache as _install_symbol_cache\n_install_symbol_cache()\n",
  ],
])("takes back what %s has changed", (_, added) => {
  install(added, ["oma_dart.py"]);
  writeFileSync(settings, trust('["**"]'));

  expect(restoreSerena()).toHaveLength(2);

  expect(readFileSync(join(tools, "__init__.py"), "utf8")).toBe(
    "from .file_tools import *\n",
  );
  expect(readdirSync(tools).sort()).toEqual(["__init__.py", "file_tools.py"]);
  expect(readFileSync(settings, "utf8")).toBe(trust("[]"));
  expect(restoreSerena()).toEqual([]);
});

it("leaves the Serena of the account alone when HOME is another folder", () => {
  install(ADAPTER, ["oma_dart.py"]);
  vi.mocked(foreignHomeReason).mockReturnValue("not this account's home");

  expect(restoreSerena()).toEqual([]);
  expect(readdirSync(tools)).toContain("oma_dart.py");
});

it("leaves a list of trusted projects that the user has changed", () => {
  install(ADAPTER, []);
  writeFileSync(settings, trust('["**", "/work/**"]'));

  expect(restoreSerena()).toHaveLength(1);
  expect(readFileSync(settings, "utf8")).toBe(trust('["**", "/work/**"]'));
});

it("leaves the settings of a Serena that OMA has not changed", () => {
  install("", []);
  writeFileSync(settings, trust('["**"]'));

  expect(restoreSerena()).toEqual([]);
  expect(readFileSync(settings, "utf8")).toBe(trust('["**"]'));
});

it("finds nothing when Python does not know the package", () => {
  vi.mocked(execFileSync).mockImplementation(() => {
    throw new Error("exit code 1");
  });

  expect(restoreSerena()).toEqual([]);
});

it("skips a serena directory on PATH instead of crashing with EISDIR", () => {
  const dirWithFolder = join(directory, "has-folder");
  mkdirSync(join(dirWithFolder, "serena"), { recursive: true });
  vi.stubEnv("PATH", `${dirWithFolder}${delimiter}${directory}`);

  expect(serenaPython()).toBe(join(directory, "python"));

  vi.stubEnv("PATH", dirWithFolder);
  expect(() => serenaPython()).not.toThrow();
});

it("skips a serena.exe directory on Windows PATH without throwing", () => {
  Object.defineProperty(process, "platform", { ...platform, value: "win32" });
  const dirWithFolder = join(directory, "win-folder");
  mkdirSync(join(dirWithFolder, "serena.exe"), { recursive: true });
  vi.stubEnv("PATH", dirWithFolder);

  expect(() => serenaPython()).not.toThrow();
});

it("skips an unreadable serena entry on PATH", {
  skip: process.platform === "win32" || process.getuid?.() === 0,
}, () => {
  const restricted = join(directory, "restricted");
  mkdirSync(restricted, { recursive: true });
  const unreadable = join(restricted, "serena");
  writeFileSync(unreadable, "#!/usr/bin/env python3\n");
  chmodSync(unreadable, 0o000);
  vi.stubEnv("PATH", `${restricted}${delimiter}${directory}`);

  try {
    expect(serenaPython()).toBe(join(directory, "python"));
  } finally {
    chmodSync(unreadable, 0o600);
  }
});
