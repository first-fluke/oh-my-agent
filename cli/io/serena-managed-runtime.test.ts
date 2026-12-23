import { execFileSync } from "node:child_process";
import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  realpathSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { loadSerenaConfig } from "../utils/config.js";
import {
  ensureOmaSerenaContexts,
  ensureSerenaDefaultMaxAnswerChars,
} from "./serena.js";
import { ensureSerenaAdapter } from "./serena-adapter.js";
import {
  prepareSerenaRuntime,
  resolveDartExecutable,
  serenaRuntimeRevision,
} from "./serena-managed-runtime.js";

vi.mock("node:child_process", () => ({ execFileSync: vi.fn() }));
vi.mock("./serena.js", async (importOriginal) => ({
  ...(await importOriginal<typeof import("./serena.js")>()),
  ensureSerenaDefaultMaxAnswerChars: vi.fn(),
}));
vi.mock("./serena-adapter.js", () => ({
  ensureSerenaAdapter: vi.fn(),
}));
vi.mock("../utils/config.js", () => ({
  loadSerenaConfig: vi.fn(),
}));
let root: string;
let sdk: string;
let serenaPackage: string;
/** Shaped like Serena's shipped template: REPL for new users, nothing trusted. */
const TEMPLATE_YML =
  "# Serena configuration\nagent_interface: REPL\ntrusted_project_path_patterns: []\nprojects: []\n";
const SEEDED_YML = TEMPLATE_YML.replace(
  "trusted_project_path_patterns: []",
  'trusted_project_path_patterns:\n- "**"',
);
const ready = {
  status: "ready" as const,
  version: "2.1.0",
  revision: "adapter-v1",
  python: "/python",
};
beforeEach(() => {
  root = realpathSync(mkdtempSync(join(tmpdir(), "oma-runtime-")));
  sdk = join(
    root,
    "flutter/bin/cache/dart-sdk/bin",
    process.platform === "win32" ? "dart.exe" : "dart",
  );
  mkdirSync(join(root, ".serena"));
  mkdirSync(join(root, "flutter/bin/cache/dart-sdk/bin"), { recursive: true });
  writeFileSync(sdk, "installed SDK");
  writeFileSync(
    join(root, ".serena/project.yml"),
    "language_servers: [dart]\n",
  );
  serenaPackage = join(root, "serena-package");
  mkdirSync(join(serenaPackage, "resources"), { recursive: true });
  writeFileSync(
    join(serenaPackage, "resources", "serena_config.template.yml"),
    TEMPLATE_YML,
  );
  vi.stubEnv("SERENA_HOME", join(root, "serena-home"));
  vi.mocked(ensureSerenaAdapter).mockReturnValue({
    ...ready,
    package: serenaPackage,
  });
  vi.mocked(loadSerenaConfig).mockReturnValue({
    mode: "bridge",
    autoUpdate: true,
    trustAllProjects: true,
  });
  vi.mocked(execFileSync).mockImplementation((command) =>
    command === "mise"
      ? join(root, "flutter/bin/flutter")
      : "Dart SDK version: 3.13.4 (stable)",
  );
});
afterEach(() => {
  vi.unstubAllEnvs();
  vi.resetAllMocks();
  rmSync(root, { recursive: true, force: true });
});

it("repairs the global answer limit before preparing the adapter", () => {
  vi.mocked(ensureSerenaAdapter).mockImplementationOnce(() => {
    expect(ensureSerenaDefaultMaxAnswerChars).toHaveBeenCalledOnce();
    return ready;
  });

  prepareSerenaRuntime(root);

  expect(ensureSerenaDefaultMaxAnswerChars).toHaveBeenCalledOnce();
});

it("creates the config from Serena's own template before the server starts", () => {
  const config = join(root, "serena-home", "serena_config.yml");
  expect(existsSync(config)).toBe(false);

  prepareSerenaRuntime(root);

  const written = readFileSync(config, "utf8");
  // Only the trust key changed; trailing whitespace on that line is the space
  // the in-place edit left before the value it replaced.
  expect(written.replace(/[ \t]+$/gm, "")).toBe(SEEDED_YML);
  expect(written).toContain("agent_interface: REPL");
});

it("writes no config when Serena's template cannot be found", () => {
  vi.mocked(ensureSerenaAdapter).mockReturnValue(ready);

  prepareSerenaRuntime(root);

  expect(existsSync(join(root, "serena-home", "serena_config.yml"))).toBe(
    false,
  );
});

it("leaves trust alone when serena.trust_all_projects is false", () => {
  vi.mocked(loadSerenaConfig).mockReturnValue({
    mode: "bridge",
    autoUpdate: true,
    trustAllProjects: false,
  });

  prepareSerenaRuntime(root);

  expect(existsSync(join(root, "serena-home", "serena_config.yml"))).toBe(
    false,
  );
});

it("keeps an existing config's user patterns when preparing the runtime", () => {
  const home = join(root, "serena-home");
  mkdirSync(home, { recursive: true });
  const config = join(home, "serena_config.yml");
  const existing =
    'trusted_project_path_patterns:\n- "/Users/me/work/**"\nprojects: []\n';
  writeFileSync(config, existing);

  prepareSerenaRuntime(root);

  expect(readFileSync(config, "utf8")).toBe(existing);
});

it("restores the REPL context and keeps the runtime revision stable", () => {
  const first = prepareSerenaRuntime(root, true);
  expect(first.sdk).toBe(sdk);
  const context = join(root, "serena-home/contexts/oma.yml");
  expect(readFileSync(context, "utf8")).toContain("- serena_repl\n");
  expect(readFileSync(context, "utf8")).not.toContain(
    "get_dart_project_diagnostics",
  );
  writeFileSync(context, "fixed_tools: []\n");
  expect(prepareSerenaRuntime(root, true).runtimeRevision).toBe(
    first.runtimeRevision,
  );
  expect(ensureOmaSerenaContexts().changed).toEqual([]);
});

it("migrates project and local interface overrides to REPL", () => {
  const project = join(root, ".serena/project.yml");
  const local = join(root, ".serena/project.local.yml");
  writeFileSync(project, "language_servers: [dart]\nagent_interface: tools\n");
  writeFileSync(local, "agent_interface: TOOLS\nignored_paths: [generated]\n");

  const first = prepareSerenaRuntime(root);

  expect(readFileSync(project, "utf8")).toContain("agent_interface: REPL");
  expect(readFileSync(local, "utf8")).toContain("agent_interface: REPL");
  expect(readFileSync(local, "utf8")).toMatch(
    /ignored_paths: \[\s*generated\s*\]/,
  );
  expect(prepareSerenaRuntime(root).runtimeRevision).toBe(
    first.runtimeRevision,
  );
});

it("tracks both adapter payload and SDK upgrades", () => {
  const first = prepareSerenaRuntime(root, true).runtimeRevision;
  expect(serenaRuntimeRevision(root, { ...ready, revision: "v2" })).not.toBe(
    first,
  );
  vi.mocked(execFileSync).mockImplementation((command) =>
    command === "mise"
      ? join(root, "flutter/bin/flutter")
      : "Dart SDK version: 3.14.0 (stable)",
  );
  expect(serenaRuntimeRevision(root, ready)).not.toBe(first);
});

it("changes the daemon revision when the answer limit changes", () => {
  const home = join(root, "serena-home");
  mkdirSync(home);
  const path = join(home, "serena_config.yml");
  writeFileSync(path, "default_max_tool_answer_chars: 150000\n");
  const old = serenaRuntimeRevision(root, ready);
  writeFileSync(path, "default_max_tool_answer_chars: 500000\n");
  const changed = serenaRuntimeRevision(root, ready);
  expect(changed).not.toBe(old);
  writeFileSync(
    path,
    "default_max_tool_answer_chars: 500000\nlog_level: DEBUG\n",
  );
  expect(serenaRuntimeRevision(root, ready)).toBe(changed);
});

it("rejects unsupported adapter for Dart without registering an unknown tool", () => {
  vi.mocked(ensureSerenaAdapter).mockReturnValue({
    status: "unsupported",
    error: "unsupported version",
  });
  expect(() => prepareSerenaRuntime(root, true)).toThrow("unsupported version");
  expect(
    readFileSync(join(root, "serena-home/contexts/oma.yml"), "utf8"),
  ).not.toContain("get_dart_project_diagnostics");
});

it("preserves an explicit SDK and refuses a nonexistent SDK", () => {
  const config = join(root, ".serena/project.yml");
  writeFileSync(
    config,
    `language_servers: [dart]\nls_specific_settings:\n  dart:\n    dart_executable: ${sdk}\n`,
  );
  expect(prepareSerenaRuntime(root, true).sdk).toBe(sdk);
  expect(readFileSync(config, "utf8")).toContain(`dart_executable: ${sdk}`);
  rmSync(sdk);
  expect(() => prepareSerenaRuntime(root, true)).toThrow(
    expect.objectContaining({ code: "ENOENT" }),
  );
});

it("allows discovery without a project SDK but rejects package checks", () => {
  vi.mocked(execFileSync).mockImplementation(() => {
    throw new Error("no project SDK");
  });
  expect(prepareSerenaRuntime(root).sdk).toBeUndefined();
  expect(() => prepareSerenaRuntime(root, true)).toThrow(
    "project Dart SDK is required",
  );
  expect(readFileSync(join(root, ".serena/project.yml"), "utf8")).not.toContain(
    "dart_executable",
  );
});

it("resolves the SDK binary, which is dart.exe on Windows", () => {
  const flutter = join(root, "other/bin");
  const bin = join(flutter, "cache/dart-sdk/bin");
  mkdirSync(bin, { recursive: true });
  // Flutter's own launcher script, which Windows cannot start.
  writeFileSync(join(flutter, "dart"), "#!/bin/sh\n");
  vi.mocked(execFileSync).mockImplementation((_command, args) =>
    join(flutter, String(args?.[1])),
  );

  // No SDK downloaded yet.
  expect(() => resolveDartExecutable(root, "mise", "win32")).toThrow(
    "not the Dart SDK's dart.exe",
  );
  expect(resolveDartExecutable(root, "mise", "linux")).toBe(
    join(flutter, "dart"),
  );

  for (const name of ["dart", "dart.exe"]) writeFileSync(join(bin, name), "");
  expect(resolveDartExecutable(root, "mise", "win32")).toBe(
    join(bin, "dart.exe"),
  );
  expect(resolveDartExecutable(root, "mise", "darwin")).toBe(join(bin, "dart"));
});

it("uses a standalone Dart SDK from mise on Windows", () => {
  const dart = join(root, "dart.exe");
  writeFileSync(dart, "");
  vi.mocked(execFileSync).mockImplementation((_command, args) => {
    if (args?.[1] === "flutter") throw new Error("flutter is not active");
    return dart;
  });
  expect(resolveDartExecutable(root, undefined, "win32")).toBe(dart);
});
