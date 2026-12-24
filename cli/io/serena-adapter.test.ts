import { execFileSync } from "node:child_process";
import {
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import {
  ensureSerenaAdapter,
  removeSerenaAdapter,
  SERENA_ASSETS,
  serenaPython,
} from "./serena-adapter.js";

vi.mock("node:child_process", () => ({ execFileSync: vi.fn() }));
const platform = Object.getOwnPropertyDescriptor(
  process,
  "platform",
) as PropertyDescriptor;
let directory: string;
beforeEach(() => {
  directory = mkdtempSync(join(tmpdir(), "oma-adapter-"));
  vi.stubEnv("PATH", directory);
  writeFileSync(join(directory, "python"), "");
  writeFileSync(join(directory, "serena"), `#!${join(directory, "python")}\n`);
});
afterEach(() => {
  vi.unstubAllEnvs();
  Object.defineProperty(process, "platform", platform);
  vi.resetAllMocks();
  rmSync(directory, { recursive: true, force: true });
});

it("uses Serena's owning Python for repair and read-only checks", () => {
  vi.mocked(execFileSync).mockReturnValue('{"status":"ready","revision":"v1"}');
  expect(ensureSerenaAdapter(true).status).toBe("ready");
  expect(execFileSync).toHaveBeenCalledWith(
    join(directory, "python"),
    [join(SERENA_ASSETS, "install.py"), "--check"],
    expect.objectContaining({ timeout: 15000 }),
  );
  expect(ensureSerenaAdapter().python).toBe(join(directory, "python"));
});
it("does not patch an unrelated uv environment when PATH Serena is a wrapper", () => {
  writeFileSync(join(directory, "serena"), "#!/usr/bin/env python3\n");
  expect(serenaPython()).toBeUndefined();
  expect(ensureSerenaAdapter().status).toBe("unavailable");
  expect(execFileSync).not.toHaveBeenCalled();
});
it("finds the uv tool environment behind a launcher copied to PATH", () => {
  Object.defineProperty(process, "platform", { ...platform, value: "win32" });
  const tools = join(directory, "tools");
  const scripts = join(tools, "serena-agent", "Scripts");
  mkdirSync(scripts, { recursive: true });
  rmSync(join(directory, "serena"));
  writeFileSync(join(scripts, "python.exe"), "");
  writeFileSync(join(scripts, "serena.exe"), "launcher of this environment");
  vi.stubEnv("UV_TOOL_DIR", tools);

  writeFileSync(join(directory, "serena.exe"), "launcher of this environment");
  expect(serenaPython()).toBe(join(scripts, "python.exe"));
  // Another installation comes first on PATH: leave this one alone.
  writeFileSync(join(directory, "serena.exe"), "some other launcher");
  expect(serenaPython()).toBeUndefined();
});
it.each([
  [
    "a release of today",
    "\n# >>> oma adapter (managed by oma; safe to remove) >>>\ntry:\n    pass\n\n# <<< oma adapter <<<\n",
  ],
  [
    "an older one",
    "from .oma_dart import GetDartProjectDiagnosticsTool\nfrom .oma_symbol_cache import install_symbol_cache as _install_symbol_cache\n_install_symbol_cache()\n",
  ],
])("takes out of Serena's package what %s has added", (_, added) => {
  const serena = join(directory, "site-packages", "serena");
  const tools = join(serena, "tools");
  mkdirSync(tools, { recursive: true });
  writeFileSync(
    join(tools, "__init__.py"),
    `from .file_tools import *\n${added}`,
  );
  writeFileSync(join(tools, "file_tools.py"), "");
  writeFileSync(join(tools, "oma_dart.py"), "");
  vi.mocked(execFileSync).mockReturnValue(
    JSON.stringify(join(serena, "__init__.py")),
  );

  expect(removeSerenaAdapter()).toBe(true);
  expect(readFileSync(join(tools, "__init__.py"), "utf8")).toBe(
    "from .file_tools import *\n",
  );
  expect(readdirSync(tools).sort()).toEqual(["__init__.py", "file_tools.py"]);
  expect(removeSerenaAdapter()).toBe(false);
});
it("has nothing to take out when Python does not find the package", () => {
  vi.mocked(execFileSync).mockImplementation(() => {
    throw new Error("exit code 1");
  });
  expect(removeSerenaAdapter()).toBe(false);
});
it("ships the installer, checker and adapter with the npm CLI", () => {
  const manifest = JSON.parse(
    readFileSync(new URL("../package.json", import.meta.url), "utf8"),
  );
  expect(manifest.files).toContain("assets/serena");
  for (const file of [
    "install.py",
    "oma_dart.py",
    "oma_symbol_cache.py",
    "oma_lifecycle.py",
    "oma_python.py",
    "oma_worktrees.py",
    "oma_outside.py",
    "dart_check.py",
  ])
    expect(readFileSync(join(SERENA_ASSETS, file), "utf8")).not.toBe("");
});
