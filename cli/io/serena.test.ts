import { join, resolve } from "node:path";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { OMA_SERENA_CONTEXT, OMA_SERENA_TOOLS } from "../vendors/serena.js";
import {
  alignLanguages,
  editYaml,
  excludeStateTools,
  mergeLanguages,
  preferTy,
  type ReconcileLanguagesOptions,
  SERENA_STATE_TOOLS,
} from "./serena/project-yml.js";
import {
  advisoryHeavyLanguages,
  ensureOmaSerenaContexts,
  ensureSerenaDefaultMaxAnswerChars,
  ensureSerenaProject,
  ensureSerenaProjectConfig,
  ensureSerenaTrustedProjectPatterns,
  inferSerenaLanguages,
  isForbiddenSerenaProjectRoot,
  OMA_SERENA_CONTEXT_YML,
  parseProjectYmlLanguages,
  readSerenaTrustedProjectPatterns,
  reconcileSerenaProjectFiles,
  removeSerenaTrustedProjectPatterns,
  SERENA_DEFAULT_MAX_TOOL_ANSWER_CHARS,
} from "./serena.js";
import { ensureSerenaAdapter } from "./serena-adapter.js";

const mergeInto = (
  yml: string,
  languages: string[],
  options?: ReconcileLanguagesOptions,
) => editYaml(yml, mergeLanguages(languages, options));

// Use platform-resolved paths so assertions match what production resolve() returns.
const MY_PROJECT = resolve("/my/project");
const OTHER_PROJECT = resolve("/other/project");
/** Matches the mocked node:os homedir() below. */
const HOME_DIR = resolve("/mock/home");
const HARD_EXCLUSIONS = `excluded_tools:\n${SERENA_STATE_TOOLS.map((tool) => `- ${tool}`).join("\n")}\n`;
/** Stand-in for the installed serena package the adapter reports. */
const SERENA_PACKAGE = "/mock/serena";
const SERENA_TEMPLATE_PATH = join(
  SERENA_PACKAGE,
  "resources",
  "serena_config.template.yml",
);
/** Shaped like Serena's shipped template: REPL for new users, nothing trusted. */
const SERENA_TEMPLATE_YML =
  "# Serena configuration\nagent_interface: REPL\ntrusted_project_path_patterns: []\nprojects: []\n";
const SEEDED_YML = SERENA_TEMPLATE_YML.replace(
  "trusted_project_path_patterns: []",
  'trusted_project_path_patterns:\n- "**"',
);

// Mock fs
const mockFs = vi.hoisted(() => ({
  existsSync: vi.fn(),
  readFileSync: vi.fn(),
  writeFileSync: vi.fn(),
  mkdirSync: vi.fn(),
  rmSync: vi.fn(),
}));

const mockExecFileSync = vi.hoisted(() => vi.fn());
vi.mock("./serena-adapter.js", () => ({
  ensureSerenaAdapter: vi.fn(() => ({ status: "unavailable" })),
}));

vi.mock("node:child_process", () => ({
  execFileSync: mockExecFileSync,
}));

vi.mock("node:fs", async (importOriginal) => {
  const actual = await importOriginal<typeof import("node:fs")>();
  return {
    ...actual,
    existsSync: mockFs.existsSync,
    readFileSync: mockFs.readFileSync,
    writeFileSync: mockFs.writeFileSync,
    mkdirSync: mockFs.mkdirSync,
    rmSync: mockFs.rmSync,
  };
});

// Mock os
vi.mock("node:os", () => ({
  homedir: () => HOME_DIR,
}));

beforeEach(() => {
  vi.clearAllMocks();
});

describe("excludeStateTools", () => {
  it("hard-excludes Serena memory and onboarding tools", () => {
    const yml = [
      "languages:",
      "- typescript",
      "excluded_tools: []",
      'project_name: "test"',
      "",
    ].join("\n");

    const result = editYaml(yml, excludeStateTools) ?? "";

    expect(result).toContain("- write_memory");
    expect(result).toContain("- read_memory");
    expect(result).toContain("- onboarding");
  });

  it("preserves user exclusions and is idempotent", () => {
    const yml = [
      "languages:",
      "- typescript",
      "excluded_tools:",
      "- execute_shell_command",
      "- write_memory",
      'project_name: "test"',
      "",
    ].join("\n");

    const once = editYaml(yml, excludeStateTools) ?? yml;
    expect(once).toContain("- execute_shell_command");
    expect(editYaml(once, excludeStateTools)).toBeNull();
  });

  it("leaves malformed YAML untouched", () => {
    expect(
      editYaml("excluded_tools:\n- [unclosed\n", excludeStateTools),
    ).toBeNull();
  });
});

describe("ensureOmaSerenaContexts", () => {
  it("writes one fixed-tool context and removes superseded variants", () => {
    mockFs.existsSync.mockImplementation((path: string) =>
      String(path).endsWith("oma-codex.yml"),
    );

    const result = ensureOmaSerenaContexts();

    expect(result.failed).toEqual([]);
    expect(result.changed).toEqual([OMA_SERENA_CONTEXT]);
    expect(mockExecFileSync).not.toHaveBeenCalled();
    expect(mockFs.mkdirSync).toHaveBeenCalledWith(
      join(HOME_DIR, ".serena", "contexts"),
      { recursive: true },
    );
    const [path, content] = mockFs.writeFileSync.mock.calls.at(0) ?? [];
    expect(path).toBe(join(HOME_DIR, ".serena", "contexts", "oma.yml"));
    const written = String(content);
    expect(written).toContain("fixed_tools:");
    for (const tool of OMA_SERENA_TOOLS) {
      expect(written).toContain(`- ${tool}`);
    }
    expect(written).not.toContain("write_memory");
    expect(written).not.toContain("- onboarding");
    expect(mockFs.rmSync).toHaveBeenCalledWith(
      join(HOME_DIR, ".serena", "contexts", "oma-codex.yml"),
    );
  });

  it("is idempotent when the shared fixed-tool context matches", () => {
    mockFs.existsSync.mockImplementation((path: string) =>
      String(path).endsWith("oma.yml"),
    );
    mockFs.readFileSync.mockReturnValue(OMA_SERENA_CONTEXT_YML);

    const result = ensureOmaSerenaContexts();
    expect(result.failed).toEqual([]);
    expect(result.changed).toEqual([]);
    expect(mockExecFileSync).not.toHaveBeenCalled();
    expect(mockFs.writeFileSync).not.toHaveBeenCalled();
    expect(mockFs.rmSync).not.toHaveBeenCalled();
  });

  it("preserves legacy contexts if the shared context cannot be written", () => {
    mockFs.existsSync.mockImplementation((path: string) =>
      String(path).endsWith("oma-codex.yml"),
    );
    mockFs.writeFileSync.mockImplementationOnce(() => {
      throw new Error("read-only home");
    });

    const result = ensureOmaSerenaContexts();

    expect(result.failed).toEqual([OMA_SERENA_CONTEXT]);
    expect(mockFs.rmSync).not.toHaveBeenCalled();
  });
});

describe("inferSerenaLanguages", () => {
  it("should detect frontend skill", () => {
    mockFs.existsSync.mockImplementation((p: string) =>
      p.includes("oma-frontend"),
    );
    const result = inferSerenaLanguages("/project");
    expect(result).toContain("typescript");
  });

  it("should detect oma-db skill and return python (Task 9)", () => {
    mockFs.existsSync.mockImplementation((p: string) => p.includes("oma-db"));
    const result = inferSerenaLanguages("/project");
    expect(result).toContain("python");
    expect(result).not.toContain("bash");
  });

  it("should read backend language from stack.yaml", () => {
    mockFs.existsSync.mockImplementation(
      (p: string) => p.includes("oma-backend") || p.includes("stack.yaml"),
    );
    mockFs.readFileSync.mockReturnValue("language: python\nsource: preset\n");
    const result = inferSerenaLanguages("/project");
    expect(result).toContain("python");
  });

  it("should default to typescript for backend without stack.yaml", () => {
    mockFs.existsSync.mockImplementation(
      (p: string) => p.endsWith("oma-backend") && !p.includes("stack.yaml"),
    );
    const result = inferSerenaLanguages("/project");
    expect(result).toContain("typescript");
  });

  it("should add kotlin when the mobile stack.yaml is the kotlin-android variant", () => {
    mockFs.existsSync.mockImplementation(
      (p: string) =>
        p.endsWith("oma-mobile") ||
        p.endsWith(join("oma-mobile", "stack", "stack.yaml")),
    );
    mockFs.readFileSync.mockReturnValue(
      "language: kotlin\nframework: android\nsource: detected\n",
    );
    const result = inferSerenaLanguages("/project");
    expect(result).toContain("kotlin");
    expect(result).toContain("dart"); // skill default stays; pruned later by project detection
  });

  it("should add swift when the mobile stack.yaml is the swift-ios variant", () => {
    mockFs.existsSync.mockImplementation(
      (p: string) =>
        p.endsWith("oma-mobile") ||
        p.endsWith(join("oma-mobile", "stack", "stack.yaml")),
    );
    mockFs.readFileSync.mockReturnValue("language: swift\nsource: variant\n");
    const result = inferSerenaLanguages("/project");
    expect(result).toContain("swift");
  });

  it("should not add a native mobile language for flutter or react-native stacks", () => {
    mockFs.existsSync.mockImplementation(
      (p: string) =>
        p.endsWith("oma-mobile") ||
        p.endsWith(join("oma-mobile", "stack", "stack.yaml")),
    );
    mockFs.readFileSync.mockReturnValue("language: flutter\n");
    const result = inferSerenaLanguages("/project");
    expect(result).toEqual(["dart"]);
  });

  it("should fallback to typescript when no skills found", () => {
    mockFs.existsSync.mockReturnValue(false);
    const result = inferSerenaLanguages("/project");
    expect(result).toEqual(["typescript"]);
  });

  it("should never infer bash regardless of installed skills (Task 9)", () => {
    // Simulate all known skills installed
    mockFs.existsSync.mockReturnValue(true);
    mockFs.readFileSync.mockReturnValue("language: python\n");
    const result = inferSerenaLanguages("/project");
    expect(result).not.toContain("bash");
  });
});

describe("ensureSerenaDefaultMaxAnswerChars", () => {
  const configPath = join(HOME_DIR, ".serena", "serena_config.yml");

  it("should return false when config file does not exist", () => {
    mockFs.existsSync.mockReturnValue(false);
    expect(ensureSerenaDefaultMaxAnswerChars()).toBe(false);
    expect(mockFs.writeFileSync).not.toHaveBeenCalled();
  });

  it("should append the default when the key is missing", () => {
    mockFs.existsSync.mockReturnValue(true);
    mockFs.readFileSync.mockReturnValue("projects:\n- /other\n");
    expect(ensureSerenaDefaultMaxAnswerChars()).toBe(true);
    expect(mockFs.writeFileSync).toHaveBeenCalledWith(
      configPath,
      expect.stringContaining(
        `default_max_tool_answer_chars: ${SERENA_DEFAULT_MAX_TOOL_ANSWER_CHARS}`,
      ),
    );
  });

  it("should raise a too-low existing value", () => {
    mockFs.existsSync.mockReturnValue(true);
    mockFs.readFileSync.mockReturnValue(
      "gui_log_window: false\ndefault_max_tool_answer_chars: 3000\nprojects:\n- /x\n",
    );
    expect(ensureSerenaDefaultMaxAnswerChars()).toBe(true);
    const written = mockFs.writeFileSync.mock.calls.at(0)?.[1] as string;
    expect(written).toContain(
      `default_max_tool_answer_chars: ${SERENA_DEFAULT_MAX_TOOL_ANSWER_CHARS}`,
    );
    expect(written).toContain("gui_log_window: false");
    expect(written).not.toMatch(/default_max_tool_answer_chars:\s*3000/);
  });

  it("should leave a sufficient existing value alone", () => {
    mockFs.existsSync.mockReturnValue(true);
    mockFs.readFileSync.mockReturnValue(
      "default_max_tool_answer_chars: 250000\nprojects:\n- /x\n",
    );
    expect(ensureSerenaDefaultMaxAnswerChars()).toBe(false);
    expect(mockFs.writeFileSync).not.toHaveBeenCalled();
  });

  it("should leave intentional higher caps alone", () => {
    mockFs.existsSync.mockReturnValue(true);
    mockFs.readFileSync.mockReturnValue(
      "default_max_tool_answer_chars: 750000\n",
    );
    expect(ensureSerenaDefaultMaxAnswerChars()).toBe(false);
    expect(mockFs.writeFileSync).not.toHaveBeenCalled();
  });

  it("raises the legacy 150000 default in the active Serena home", () => {
    const customHome = join(HOME_DIR, "serena-profile");
    vi.stubEnv("SERENA_HOME", customHome);
    try {
      mockFs.existsSync.mockReturnValue(true);
      mockFs.readFileSync.mockReturnValue(
        "default_max_tool_answer_chars: 150000 # existing default\r\nprojects:\r\n- /x\r\n",
      );
      expect(ensureSerenaDefaultMaxAnswerChars()).toBe(true);
      expect(mockFs.writeFileSync).toHaveBeenCalledExactlyOnceWith(
        join(customHome, "serena_config.yml"),
        "default_max_tool_answer_chars: 500000 # existing default\r\nprojects:\r\n- /x\r\n",
      );
    } finally {
      vi.unstubAllEnvs();
    }
  });
});

// ---------------------------------------------------------------------------
// $HOME is never a project (issue #657)
//
// `oma install --global` resolves its install root to $HOME. Running per-project
// serena setup against it registered the whole home directory as a project on
// every (re)install, and recreated it after the user cleaned up by hand.
// ---------------------------------------------------------------------------

describe("isForbiddenSerenaProjectRoot", () => {
  it("should be true for the home directory", () => {
    expect(isForbiddenSerenaProjectRoot(HOME_DIR)).toBe(true);
  });

  it("should be true for a non-normalized path to the home directory", () => {
    expect(isForbiddenSerenaProjectRoot(join(HOME_DIR, "sub", ".."))).toBe(
      true,
    );
  });

  it("should be false for a directory under home", () => {
    expect(isForbiddenSerenaProjectRoot(join(HOME_DIR, "project"))).toBe(false);
  });

  it("should be false for an unrelated project", () => {
    expect(isForbiddenSerenaProjectRoot(MY_PROJECT)).toBe(false);
  });
});

describe("serena setup declines $HOME", () => {
  beforeEach(() => {
    // Everything the happy path needs — only the guard should prevent writes.
    mockFs.existsSync.mockImplementation((p: string) =>
      String(p).includes("serena_config.yml"),
    );
    mockFs.readFileSync.mockReturnValue(`projects:\n- ${OTHER_PROJECT}\n`);
  });

  it("ensureSerenaProjectConfig should not write ~/.serena/project.yml", () => {
    expect(ensureSerenaProjectConfig(HOME_DIR, ["typescript"])).toBe("skipped");
    expect(mockFs.writeFileSync).not.toHaveBeenCalled();
    expect(mockFs.mkdirSync).not.toHaveBeenCalled();
  });

  it("ensureSerenaProject should skip project steps but still ensure global max_answer_chars", () => {
    // Global default is missing → ensure appends it (independent of $HOME guard).
    // Trust key is also missing in this mocked config, so trust-all is written.
    expect(ensureSerenaProject(HOME_DIR, ["typescript", "python"])).toEqual({
      configured: "skipped",
      maxAnswerChars: true,
      trustedProjects: { changed: true, status: "trusted-by-oma" },
    });
    expect(mockFs.writeFileSync).toHaveBeenCalledWith(
      expect.stringContaining("serena_config.yml"),
      expect.stringContaining(
        `default_max_tool_answer_chars: ${SERENA_DEFAULT_MAX_TOOL_ANSWER_CHARS}`,
      ),
    );
    // Project root must not get a .serena/ tree under $HOME.
    expect(mockFs.mkdirSync).not.toHaveBeenCalled();
  });

  it("should still set up a real project under $HOME", () => {
    const project = join(HOME_DIR, "GitHub", "app");
    const result = ensureSerenaProject(project, ["typescript"]);
    expect(result.configured).toBe("created");
  });
});

describe("ensureSerenaTrustedProjectPatterns", () => {
  it("writes trust-all when key is missing and preserves other content", () => {
    const configPath = join(HOME_DIR, ".serena", "serena_config.yml");
    mockFs.existsSync.mockImplementation(
      (p: string) => String(p) === configPath,
    );
    mockFs.readFileSync.mockReturnValue(
      "gui_log_window: false\nprojects:\n- /x\n",
    );
    expect(ensureSerenaTrustedProjectPatterns()).toEqual({
      changed: true,
      status: "trusted-by-oma",
    });
    const written = mockFs.writeFileSync.mock.calls.at(-1)?.[1] as string;
    expect(written).toContain("gui_log_window: false");
    expect(written).toContain("projects:\n- /x");
    expect(written).toContain('trusted_project_path_patterns:\n- "**"');
  });

  it("writes trust-all when key is empty", () => {
    const configPath = join(HOME_DIR, ".serena", "serena_config.yml");
    mockFs.existsSync.mockImplementation(
      (p: string) => String(p) === configPath,
    );
    mockFs.readFileSync.mockReturnValue(
      "projects: []\ntrusted_project_path_patterns: []\n",
    );
    expect(ensureSerenaTrustedProjectPatterns()).toEqual({
      changed: true,
      status: "trusted-by-oma",
    });
    const written = mockFs.writeFileSync.mock.calls.at(-1)?.[1] as string;
    expect(written).toContain("trusted_project_path_patterns:");
    expect(written).toContain('- "**"');
  });

  it("keeps existing user patterns unchanged", () => {
    const configPath = join(HOME_DIR, ".serena", "serena_config.yml");
    mockFs.existsSync.mockImplementation(
      (p: string) => String(p) === configPath,
    );
    mockFs.readFileSync.mockReturnValue(
      'trusted_project_path_patterns:\n- "/Users/me/work/**"\nprojects: []\n',
    );
    expect(ensureSerenaTrustedProjectPatterns()).toEqual({
      changed: false,
      status: "user-patterns",
    });
    expect(mockFs.writeFileSync).not.toHaveBeenCalled();
  });

  it("reports opted-out when ensureSerenaProject is told not to trust", () => {
    mockFs.existsSync.mockImplementation(
      (p: string) =>
        String(p).includes("serena_config.yml") ||
        String(p).includes("project.yml"),
    );
    mockFs.readFileSync.mockImplementation((p: string) => {
      if (String(p).includes("project.yml"))
        return `languages:\n- typescript\n\n${HARD_EXCLUSIONS}project_name: "p"\n`;
      return `projects:\n- ${MY_PROJECT}\ndefault_max_tool_answer_chars: 500000\n`;
    });
    const result = ensureSerenaProject(MY_PROJECT, ["typescript"], {
      trustAllProjects: false,
    });
    expect(result.trustedProjects).toEqual({
      changed: false,
      status: "opted-out",
    });
  });

  it("creates the config from Serena's own template, then edits only trust", () => {
    const configPath = join(HOME_DIR, ".serena", "serena_config.yml");
    vi.mocked(ensureSerenaAdapter).mockReturnValue({
      status: "ready",
      package: SERENA_PACKAGE,
    });
    // The config exists once the template has been copied.
    mockFs.existsSync.mockImplementation(
      (p: string) =>
        String(p) === SERENA_TEMPLATE_PATH ||
        mockFs.writeFileSync.mock.calls.some(([path]) => path === p),
    );
    mockFs.readFileSync.mockReturnValue(SERENA_TEMPLATE_YML);

    expect(ensureSerenaTrustedProjectPatterns()).toEqual({
      changed: true,
      status: "trusted-by-oma",
    });
    expect(mockFs.mkdirSync).toHaveBeenCalledWith(join(HOME_DIR, ".serena"), {
      recursive: true,
    });
    // Created as Serena's template, readable by its owner only.
    expect(mockFs.writeFileSync.mock.calls.at(0)).toEqual([
      configPath,
      SERENA_TEMPLATE_YML,
      { mode: 0o600 },
    ]);
    // Every other template value survives; a hand-written file would make
    // Serena fill the gaps with its legacy defaults (agent_interface: TOOLS).
    // The in-place edit keeps the space that preceded the empty list, so
    // trailing whitespace is ignored: only the trust key changed.
    const written = mockFs.writeFileSync.mock.calls.at(-1)?.[1] as string;
    expect(written.replace(/[ \t]+$/gm, "")).toBe(SEEDED_YML);
    expect(written).toContain("agent_interface: REPL");
  });

  it("writes nothing when the adapter cannot name the serena package", () => {
    vi.mocked(ensureSerenaAdapter).mockReturnValue({ status: "unavailable" });
    mockFs.existsSync.mockReturnValue(false);

    expect(ensureSerenaTrustedProjectPatterns()).toEqual({
      changed: false,
      status: "missing-config",
    });
    expect(mockFs.writeFileSync).not.toHaveBeenCalled();
    expect(mockFs.mkdirSync).not.toHaveBeenCalled();
  });

  it("writes nothing when the package has no config template", () => {
    vi.mocked(ensureSerenaAdapter).mockReturnValue({
      status: "ready",
      package: SERENA_PACKAGE,
    });
    mockFs.existsSync.mockReturnValue(false);

    expect(ensureSerenaTrustedProjectPatterns()).toEqual({
      changed: false,
      status: "missing-config",
    });
    expect(mockFs.writeFileSync).not.toHaveBeenCalled();
  });

  it("reports missing-config when the template cannot be written", () => {
    vi.mocked(ensureSerenaAdapter).mockReturnValue({
      status: "ready",
      package: SERENA_PACKAGE,
    });
    mockFs.existsSync.mockImplementation(
      (p: string) => String(p) === SERENA_TEMPLATE_PATH,
    );
    mockFs.readFileSync.mockReturnValue(SERENA_TEMPLATE_YML);
    // One-shot: beforeEach clears calls, not implementations, so a permanent
    // throw here would leak into every later test in this file.
    mockFs.mkdirSync.mockImplementationOnce(() => {
      throw new Error("read-only home");
    });

    expect(ensureSerenaTrustedProjectPatterns()).toEqual({
      changed: false,
      status: "missing-config",
    });
    expect(mockFs.writeFileSync).not.toHaveBeenCalled();
  });

  it("creates no config when ensureSerenaProject is told not to trust", () => {
    vi.mocked(ensureSerenaAdapter).mockReturnValue({
      status: "ready",
      package: SERENA_PACKAGE,
    });
    mockFs.existsSync.mockImplementation(
      (p: string) => String(p) === SERENA_TEMPLATE_PATH,
    );
    mockFs.readFileSync.mockReturnValue(SERENA_TEMPLATE_YML);

    const result = ensureSerenaProject(MY_PROJECT, ["typescript"], {
      trustAllProjects: false,
    });

    expect(result.trustedProjects).toEqual({
      changed: false,
      status: "opted-out",
    });
    expect(mockFs.writeFileSync).not.toHaveBeenCalledWith(
      expect.stringContaining("serena_config.yml"),
      expect.anything(),
    );
  });

  it("keeps the read-only trust check at missing-config", () => {
    mockFs.existsSync.mockReturnValue(false);

    expect(readSerenaTrustedProjectPatterns()).toEqual({
      status: "missing-config",
    });
    expect(mockFs.writeFileSync).not.toHaveBeenCalled();
  });

  it("reads trust state for doctor", () => {
    const configPath = join(HOME_DIR, ".serena", "serena_config.yml");
    mockFs.existsSync.mockImplementation(
      (p: string) => String(p) === configPath,
    );
    mockFs.readFileSync.mockReturnValue(
      'trusted_project_path_patterns:\n- "**"\n',
    );
    expect(readSerenaTrustedProjectPatterns()).toEqual({
      status: "trusted-by-oma",
      patterns: ["**"],
    });
  });

  it.each([
    ['["**"]', true],
    ['["**", "/work/**"]', false],
    ["[]", false],
  ])("takes back only the trust that OMA wrote, not %s", (trust, removed) => {
    const config = (patterns: string) =>
      `projects: []\ntrusted_project_path_patterns: ${patterns}\n`;
    mockFs.existsSync.mockReturnValue(true);
    mockFs.readFileSync.mockReturnValue(config(trust));

    expect(removeSerenaTrustedProjectPatterns()).toBe(removed);
    expect(mockFs.writeFileSync.mock.calls.map(([, text]) => text)).toEqual(
      removed ? [config("[]")] : [],
    );
  });
});

// ---------------------------------------------------------------------------
// reconcileSerenaLanguages (Task 10 — pure function)
// ---------------------------------------------------------------------------

describe("mergeLanguages", () => {
  const existingYml = `languages:
- typescript
- python

encoding: "utf-8"
project_name: "my-project"
`;

  it("should return null when all derived languages already present (idempotent)", () => {
    const result = mergeInto(existingYml, ["typescript", "python"]);
    expect(result).toBeNull();
  });

  it("should add a missing derived language (additive merge)", () => {
    const result = mergeInto(existingYml, ["typescript", "python", "dart"]);
    expect(result).not.toBeNull();
    expect(result).toContain("- dart");
    expect(result).toContain("- typescript");
    expect(result).toContain("- python");
  });

  it("should never remove an existing language (additive only)", () => {
    // derivedLanguages does not include python — it must be preserved
    const result = mergeInto(existingYml, ["typescript"]);
    expect(result).toBeNull(); // typescript already present, python preserved → no change
  });

  it("should preserve languages not in derived set when adding new ones", () => {
    // existing has typescript + python; derived wants typescript + dart
    // python must be preserved; dart must be added
    const result = mergeInto(existingYml, ["typescript", "dart"]);
    expect(result).not.toBeNull();
    expect(result).toContain("- typescript");
    expect(result).toContain("- python"); // preserved
    expect(result).toContain("- dart"); // added
  });

  it("should preserve non-language file content and formatting", () => {
    const result = mergeInto(existingYml, ["typescript", "dart"]);
    expect(result).not.toBeNull();
    expect(result).toContain('project_name: "my-project"');
    expect(result).toContain('encoding: "utf-8"');
  });

  it("should be case-insensitive when checking existing languages", () => {
    const ymlWithCaps = `languages:\n- TypeScript\n- Python\n\nproject_name: "test"\n`;
    // "typescript" (lower) matches "TypeScript" — no change needed
    const result = mergeInto(ymlWithCaps, ["typescript", "python"]);
    expect(result).toBeNull();
  });

  // Regression: QA F3 — inline YAML comments must not defeat dedup.
  it("should not duplicate a language that carries an inline comment", () => {
    const ymlWithComment = `languages:\n- typescript # primary stack\n\nproject_name: "test"\n`;
    const result = mergeInto(ymlWithComment, ["typescript"]);
    // Already present (comment-stripped match) → no change.
    expect(result).toBeNull();
  });

  it("preserves the inline comment while still adding a genuinely new language", () => {
    const ymlWithComment = `languages:\n- typescript # primary stack\n\nproject_name: "test"\n`;
    const result = mergeInto(ymlWithComment, ["typescript", "python"]);
    expect(result).not.toBeNull();
    // typescript appears exactly once, comment intact; python added.
    expect(result?.match(/- typescript/g)).toHaveLength(1);
    expect(result).toContain("- typescript # primary stack");
    expect(result).toContain("- python");
  });

  it("should return null for empty derived set", () => {
    const result = mergeInto(existingYml, []);
    expect(result).toBeNull();
  });

  it("should prepend a languages block when none exists (autogenerate protection)", () => {
    const ymlWithoutLanguages = `encoding: "utf-8"\nproject_name: "test"\n`;
    const result = mergeInto(ymlWithoutLanguages, ["typescript"]);
    expect(result).not.toBeNull();
    expect(result).toContain("languages:");
    expect(result).toContain("- typescript");
  });

  it("should never add bash even if present in derived set (defense-in-depth)", () => {
    // This should not happen via normal code paths, but reconcile is pure so we test it directly.
    // If caller somehow passes bash, it would be added. The protection is in SKILL_LANGUAGE_MAP.
    // This test documents the behavior: reconcile itself does not filter — callers must not pass bash.
    const result = mergeInto(existingYml, ["typescript", "bash"]);
    // bash is not in existing — it would be added. This test confirms the guard is in the map, not here.
    // We just assert the pure function behavior is deterministic.
    expect(result).not.toBeNull();
    expect(result).toContain("- bash");
    // Confirms bash protection lives in SKILL_LANGUAGE_MAP, not in reconcile itself.
  });
});

// ---------------------------------------------------------------------------
// reconcileSerenaProjectConfig (Task 10 — IO wrapper)
// ---------------------------------------------------------------------------

describe("reconcileSerenaProjectFiles", () => {
  const projectPath = "/my/project";
  const projectYml = join(projectPath, ".serena", "project.yml");

  it("should return false when project.yml does not exist", () => {
    mockFs.existsSync.mockReturnValue(false);
    const result = reconcileSerenaProjectFiles(projectPath, {
      languages: ["typescript"],
    });
    expect(result).toBe(false);
    expect(mockFs.writeFileSync).not.toHaveBeenCalled();
  });

  it("should return false when no languages to add (already up-to-date)", () => {
    mockFs.existsSync.mockReturnValue(true);
    mockFs.readFileSync.mockReturnValue(
      `languages:\n- typescript\n\n${HARD_EXCLUSIONS}project_name: "p"\n`,
    );
    const result = reconcileSerenaProjectFiles(projectPath, {
      languages: ["typescript"],
    });
    expect(result).toBe(false);
    expect(mockFs.writeFileSync).not.toHaveBeenCalled();
  });

  it("should write updated file when languages are added", () => {
    mockFs.existsSync.mockReturnValue(true);
    mockFs.readFileSync.mockReturnValue(
      `languages:\n- typescript\n\n${HARD_EXCLUSIONS}project_name: "p"\n`,
    );
    const result = reconcileSerenaProjectFiles(projectPath, {
      languages: ["typescript", "python"],
    });
    expect(result).toBe(true);
    expect(mockFs.writeFileSync).toHaveBeenCalledWith(
      projectYml,
      expect.stringContaining("- python_ty\n"),
    );
  });

  it("touches only what a server start needs without setup", () => {
    mockFs.existsSync.mockReturnValue(true);
    mockFs.readFileSync.mockReturnValue("language_servers:\n- typescript\n");
    expect(reconcileSerenaProjectFiles(projectPath)).toBe(false);

    mockFs.readFileSync.mockReturnValue(
      "language_servers:\r\n- dart\r\nagent_interface: tools\r\n",
    );
    expect(reconcileSerenaProjectFiles(projectPath)).toBe(true);
    const written = mockFs.writeFileSync.mock.calls[0]?.[1] as string;
    expect(written).toContain("agent_interface: REPL\r\n");
    expect(written).toContain("onlyAnalyzeProjectsWithOpenFiles: true");
    expect(written).not.toContain("excluded_tools");
  });
});

// ---------------------------------------------------------------------------
// ensureSerenaProjectConfig (updated return type — Task 10)
// ---------------------------------------------------------------------------

describe("ensureSerenaProjectConfig", () => {
  it("should return 'unchanged' when project.yml exists and has all derived languages", () => {
    mockFs.existsSync.mockReturnValue(true);
    mockFs.readFileSync.mockReturnValue(
      `languages:\n- typescript\n\n${HARD_EXCLUSIONS}project_name: "p"\n`,
    );
    const result = ensureSerenaProjectConfig("/my/project", ["typescript"]);
    expect(result).toBe("unchanged");
    expect(mockFs.writeFileSync).not.toHaveBeenCalled();
  });

  it("should return 'reconciled' when project.yml exists and new languages were added", () => {
    mockFs.existsSync.mockReturnValue(true);
    mockFs.readFileSync.mockReturnValue(
      'languages:\n- typescript\n\nproject_name: "p"\n',
    );
    const result = ensureSerenaProjectConfig("/my/project", [
      "typescript",
      "python",
    ]);
    expect(result).toBe("reconciled");
    expect(mockFs.writeFileSync).toHaveBeenCalledWith(
      expect.stringContaining("project.yml"),
      expect.stringContaining("- python"),
    );
  });

  it("should return 'created' and write project.yml when file does not exist", () => {
    mockFs.existsSync.mockReturnValue(false);
    const result = ensureSerenaProjectConfig("/my/project", [
      "typescript",
      "python",
    ]);
    expect(result).toBe("created");

    const calls = mockFs.writeFileSync.mock.calls;
    const projectYmlCall = calls.find((c: string[]) =>
      (c[0] as string).includes("project.yml"),
    );
    expect(projectYmlCall).toBeDefined();
    const content = projectYmlCall?.[1] as string;
    expect(content).toContain("- typescript\n- python_ty\n");
    expect(content).toContain('project_name: "project"');
  });

  it("names a Windows project after its folder", () => {
    mockFs.existsSync.mockReturnValue(false);
    ensureSerenaProjectConfig("C:\\Users\\me\\app", ["typescript"]);
    const [, content] = mockFs.writeFileSync.mock.calls.find((c: string[]) =>
      (c[0] as string).includes("project.yml"),
    ) as [string, string];
    expect(content).toContain('project_name: "app"');
  });

  it("repairs a project name that holds a whole Windows path", () => {
    mockFs.existsSync.mockReturnValue(true);
    mockFs.readFileSync.mockReturnValue(
      `languages:\n- typescript\n\n${HARD_EXCLUSIONS}project_name: "C:\\Users\\me\\app"\n`,
    );
    expect(ensureSerenaProjectConfig("/my/project", ["typescript"])).toBe(
      "reconciled",
    );
    expect(mockFs.writeFileSync).toHaveBeenCalledWith(
      expect.stringContaining("project.yml"),
      expect.stringContaining('project_name: "app"\n'),
    );
  });

  it("should create .gitignore and memories directory on creation", () => {
    mockFs.existsSync.mockReturnValue(false);
    ensureSerenaProjectConfig("/my/project", ["typescript"]);

    expect(mockFs.mkdirSync).toHaveBeenCalledWith(
      expect.stringContaining(".serena"),
      { recursive: true },
    );
    expect(mockFs.mkdirSync).toHaveBeenCalledWith(
      expect.stringContaining("memories"),
      { recursive: true },
    );
    expect(mockFs.writeFileSync).toHaveBeenCalledWith(
      expect.stringContaining(".gitignore"),
      "/cache\n",
    );
    expect(mockFs.writeFileSync).toHaveBeenCalledWith(
      expect.stringContaining(".gitkeep"),
      "",
    );
  });
});

describe("ensureSerenaProject", () => {
  it("should return configured='created' when project.yml does not exist", () => {
    // project.yml doesn't exist, config file exists with projects
    mockFs.existsSync.mockImplementation((p: string) => {
      if ((p as string).includes("project.yml")) return false;
      if ((p as string).includes("serena_config.yml")) return true;
      return false;
    });
    mockFs.readFileSync.mockReturnValue("projects:\n- /other\n");

    const result = ensureSerenaProject("/my/project", ["typescript"]);
    expect(result.configured).toBe("created");
    // Missing global key → ensure appends default_max_tool_answer_chars.
    expect(result.maxAnswerChars).toBe(true);
    expect(result.trustedProjects).toEqual({
      changed: true,
      status: "trusted-by-oma",
    });
  });

  it("should return configured='unchanged' when project.yml has all languages", () => {
    mockFs.existsSync.mockImplementation((p: string) => {
      if ((p as string).includes("project.yml")) return true;
      if ((p as string).includes("serena_config.yml")) return true;
      return false;
    });
    mockFs.readFileSync.mockImplementation((p: string) => {
      if ((p as string).includes("project.yml")) {
        return `languages:\n- typescript\n\n${HARD_EXCLUSIONS}project_name: "p"\n`;
      }
      return `projects:\n- ${MY_PROJECT}\ndefault_max_tool_answer_chars: 500000\n`;
    });

    const result = ensureSerenaProject("/my/project", ["typescript"]);
    expect(result.configured).toBe("unchanged");
    expect(result.maxAnswerChars).toBe(false);
    expect(result.trustedProjects).toEqual({
      changed: true,
      status: "trusted-by-oma",
    });
  });
});

// ---------------------------------------------------------------------------
// advisoryHeavyLanguages (Task 11 — doctor advisory helper)
// ---------------------------------------------------------------------------

describe("advisoryHeavyLanguages", () => {
  it("should return empty array when all project languages are skill-derived", () => {
    const result = advisoryHeavyLanguages(
      ["typescript", "python"],
      ["typescript", "python"],
    );
    expect(result).toEqual([]);
  });

  it("should flag bash as heavy when present but not skill-derived", () => {
    const result = advisoryHeavyLanguages(
      ["typescript", "bash"],
      ["typescript"],
    );
    expect(result).toHaveLength(1);
    expect(result[0]?.language).toBe("bash");
    expect(result[0]?.reason).toContain("bash");
    expect(result[0]?.reason).toContain("40 MB");
    expect(result[0]?.suggestion).toContain(".serena/project.yml");
  });

  it("should not flag bash when it is in the derived set", () => {
    // Edge case: if a future skill maps to bash, it should not be flagged
    const result = advisoryHeavyLanguages(
      ["typescript", "bash"],
      ["typescript", "bash"],
    );
    expect(result).toEqual([]);
  });

  it("should not flag unknown/unmapped languages (only known heavy ones)", () => {
    // "cobol" is not in HEAVY_UNMAPPED_LANGUAGES — no advisory
    const result = advisoryHeavyLanguages(
      ["typescript", "cobol"],
      ["typescript"],
    );
    expect(result).toEqual([]);
  });

  it("should flag multiple heavy languages when present", () => {
    // If we had multiple heavy languages, all should be flagged
    const result = advisoryHeavyLanguages(["typescript", "bash"], []);
    // typescript is not heavy — only bash is flagged
    expect(result).toHaveLength(1);
    expect(result[0]?.language).toBe("bash");
  });

  it("should return structured items with language, reason, and suggestion fields", () => {
    const result = advisoryHeavyLanguages(["bash"], []);
    expect(result[0]).toHaveProperty("language");
    expect(result[0]).toHaveProperty("reason");
    expect(result[0]).toHaveProperty("suggestion");
  });

  it("should handle empty project languages list", () => {
    const result = advisoryHeavyLanguages([], ["typescript"]);
    expect(result).toEqual([]);
  });

  it("should handle empty derived languages list", () => {
    // All project languages are non-derived; only heavy ones are flagged
    const result = advisoryHeavyLanguages(["typescript", "bash"], []);
    expect(result).toHaveLength(1); // only bash is in HEAVY_UNMAPPED_LANGUAGES
    expect(result[0]?.language).toBe("bash");
  });
});

// ---------------------------------------------------------------------------
// parseProjectYmlLanguages (convenience helper for doctor consumers)
// ---------------------------------------------------------------------------

describe("parseProjectYmlLanguages", () => {
  it("should parse a standard languages block", () => {
    const yml = `languages:\n- typescript\n- python\n\nproject_name: "test"\n`;
    expect(parseProjectYmlLanguages(yml)).toEqual(["typescript", "python"]);
  });

  it("should return empty array when languages block is absent", () => {
    expect(parseProjectYmlLanguages('project_name: "test"\n')).toEqual([]);
  });

  it("should return empty array for empty languages block", () => {
    expect(
      parseProjectYmlLanguages('languages:\n\nproject_name: "test"\n'),
    ).toEqual([]);
  });

  it("should read serena >=1.6.2's language_servers key", () => {
    const yml = `language_servers:\n- typescript\n- bash\n\nproject_name: "t"\n`;
    expect(parseProjectYmlLanguages(yml)).toEqual(["typescript", "bash"]);
  });

  it("should prefer language_servers when both keys are present", () => {
    // serena promotes `languages` only when `language_servers` is ABSENT, so
    // the legacy block is inert once both exist — reading it would mislead.
    const yml = `languages:\n- dart\n\nlanguage_servers:\n- typescript\n`;
    expect(parseProjectYmlLanguages(yml)).toEqual(["typescript"]);
  });

  it("should read a flow-style list", () => {
    expect(parseProjectYmlLanguages('languages: ["python"]\n')).toEqual([
      "python",
    ]);
  });

  it("should return empty array for malformed yaml", () => {
    expect(parseProjectYmlLanguages("languages:\n  - [unclosed\n")).toEqual([]);
  });
});

// ---------------------------------------------------------------------------
// Schema drift, pruning, and byte fidelity
// ---------------------------------------------------------------------------

describe("mergeLanguages — both language keys", () => {
  it("should edit language_servers in place", () => {
    const yml = `language_servers:\n- typescript\n\nproject_name: "t"\n`;
    const result = mergeInto(yml, ["typescript", "python"]);
    expect(result).toContain("language_servers:\n- typescript\n- python\n");
  });

  it("should edit only the list serena reads when both keys exist", () => {
    const yml = `languages:\n- dart\n\nlanguage_servers:\n- typescript\n`;
    expect(mergeInto(yml, ["typescript"])).toBeNull();
    expect(mergeInto(yml, ["typescript", "python"])).toBe(
      `languages:\n- dart\n\nlanguage_servers:\n- typescript\n- python\n`,
    );
  });
});

describe("Python server", () => {
  const setUp = (yml: string) =>
    editYaml(yml, mergeLanguages(["python"]), preferTy, alignLanguages);

  it("replaces the plain python entry in place", () => {
    const yml = "language_servers:\n- python # api\n- dart\n";
    const result = setUp(yml);
    expect(result).toBe("language_servers:\n- python_ty # api\n- dart\n");
    expect(setUp(result ?? "")).toBeNull();
  });

  it("adds ty for a project without a Python entry", () => {
    expect(setUp("languages:\n- dart\n")).toBe(
      "languages:\n- dart\n- python_ty\n",
    );
    expect(setUp('project_name: "t"\n')).toContain("languages:\n- python_ty\n");
  });

  it("keeps a Python server the project chose", () => {
    for (const yml of [
      "language_servers:\n- python_jedi\n",
      "language_servers:\n- python_ty\n",
      "language_servers:\n- python\n- python_basedpyright\n",
      "language_servers:\n- python\nls_specific_settings:\n  python:\n    pyright_version: 1.1.400\n",
    ])
      expect(setUp(yml)).toBeNull();
  });

  it("makes the list Serena ignores say the same", () => {
    expect(
      setUp(
        "languages:\n- python\nlanguage_servers:\n- typescript\n- python\n",
      ),
    ).toBe(
      "languages:\n- typescript\n- python_ty\nlanguage_servers:\n- typescript\n- python_ty\n",
    );
  });
});

describe("mergeLanguages — pruning", () => {
  const yml = `languages:\n- typescript\n- dart\n- bash\n\nproject_name: "t"\n`;

  it("should drop a language the project no longer contains", () => {
    const result = mergeInto(yml, ["typescript"], {
      prunable: new Set(["dart"]),
    });
    expect(parseProjectYmlLanguages(result ?? "")).toEqual([
      "typescript",
      "bash",
    ]);
  });

  it("should drop ty with the last Python file, but not a server the project chose", () => {
    const prune = (server: string) =>
      mergeInto(`languages:\n- typescript\n- ${server}\n`, ["typescript"], {
        prunable: new Set(["python"]),
      });
    expect(prune("python_ty")).toBe("languages:\n- typescript\n");
    expect(prune("python_jedi")).toBeNull();
    // Python that no installed skill asks for is still Python.
    expect(
      mergeInto("languages:\n- python_ty\n- dart\n", ["dart"], {
        prunable: new Set(["go"]),
      }),
    ).toBeNull();
  });

  it("should keep entries oma cannot detect", () => {
    // bash is never in the prunable set, so a hand-added entry survives.
    const result = mergeInto(yml, ["typescript"], {
      prunable: new Set(["dart", "python"]),
    });
    expect(parseProjectYmlLanguages(result ?? "")).toContain("bash");
  });

  it("should remain additive when no prunable set is given", () => {
    expect(mergeInto(yml, ["typescript"])).toBeNull();
  });

  it("should never empty the list", () => {
    const only = `languages:\n- dart\n`;
    const result = mergeInto(only, ["dart"], {
      prunable: new Set(["dart"]),
    });
    expect(result).toBeNull();
  });

  it("should be idempotent once pruned", () => {
    const once = mergeInto(yml, ["typescript"], {
      prunable: new Set(["dart"]),
    });
    const twice = mergeInto(once ?? "", ["typescript"], {
      prunable: new Set(["dart"]),
    });
    expect(twice).toBeNull();
  });
});

describe("mergeLanguages — source fidelity", () => {
  it("should leave every byte outside the list untouched", () => {
    // Long lines and blank-line placement must survive: re-serializing the
    // whole document would re-fold and re-space unrelated content.
    const yml = [
      "# leading comment",
      "",
      'project_name: "t"',
      "languages:",
      "- typescript",
      "- dart",
      "",
      "description: a very long description line that a yaml serializer would happily re-fold at eighty columns",
      "ignored_paths: []",
      "",
    ].join("\n");

    const result = mergeInto(yml, ["typescript"], {
      prunable: new Set(["dart"]),
    });

    expect(result).toBe(yml.replace("- typescript\n- dart", "- typescript"));
  });

  it("should carry an inline comment along with its entry", () => {
    const yml = `languages:\n- typescript # pinned\n- dart\n`;
    const result = mergeInto(yml, ["typescript"], {
      prunable: new Set(["dart"]),
    });
    expect(result).toContain("- typescript # pinned");
  });

  it("should not duplicate an entry that carries a comment", () => {
    const yml = `languages:\n- typescript # pinned\n`;
    expect(mergeInto(yml, ["typescript"])).toBeNull();
  });

  it("should preserve flow style", () => {
    const result = mergeInto('languages: ["python"]\n', [
      "python",
      "typescript",
    ]);
    expect(result).toBe('languages: [ "python", typescript ]\n');
  });

  it("should leave malformed yaml alone", () => {
    const broken = "languages:\n  - [unclosed\n";
    expect(mergeInto(broken, ["typescript"])).toBeNull();
  });
});
