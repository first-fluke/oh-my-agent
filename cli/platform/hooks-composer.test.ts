import { spawnSync } from "node:child_process";
import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { homedir, tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { normalizedContentSha256 } from "../utils/hash.js";
import { HOOK_VARIANTS } from "./hooks-composer/variants.js";
import {
  generateOmaHookWrapper,
  type HookVariant,
  installHooksFromVariant,
  isOmaManagedHookGroup,
  mergeHookGroups,
  mergeMatchers,
} from "./hooks-composer.js";
import { _resetInstallContext, setInstallContext } from "./install-context.js";

const repoRoot = join(dirname(fileURLToPath(import.meta.url)), "..", "..");

describe("oma-hook wrapper duplicate handling", () => {
  it("has no time-window lock that could drop distinct events", () => {
    const wrapper = generateOmaHookWrapper();
    // The old preamble skipped ANY same-event run within 2s — parallel tool
    // calls and concurrent sessions included. Dedup now lives in `oma hook run`.
    expect(wrapper).not.toContain("/tmp/oma-hook-");
    expect(wrapper).not.toContain("__oma_dedup_lock");
    expect(wrapper).not.toContain("OMA_SESSION_ID");
    // An installed oma-code can finish an event itself, and only there may the
    // script end early. Otherwise the only fail-open exit is the final one; the
    // sole other one is the exit-2 deny for declared merge invariants when oma
    // is missing.
    const rest = wrapper.replace(
      / {4}__oma_try_hook\(\) \{\n[\s\S]*?\n {4}\}\n/,
      "",
    );
    expect(rest.match(/\bexit 0\b/g)).toHaveLength(1);
  });

  it("marks only a global install, so its hooks can yield to the project's", () => {
    expect(generateOmaHookWrapper()).not.toContain("OMA_HOOK_GLOBAL");
    expect(generateOmaHookWrapper("/home/u/.oma")).toContain(
      "export OMA_HOOK_GLOBAL=1",
    );
  });

  it("is identical for every vendor (no vendor-specific preamble)", () => {
    const vendors = ["claude", "codex", "qwen", "cursor"];
    const installed = vendors.map((vendor) => {
      const targetDir = mkdtempSync(join(tmpdir(), `oma-wrapper-${vendor}-`));
      try {
        const variant = JSON.parse(
          readFileSync(
            join(repoRoot, ".agents", "hooks", "variants", `${vendor}.json`),
            "utf-8",
          ),
        ) as HookVariant;
        installHooksFromVariant(repoRoot, targetDir, variant);
        return readFileSync(
          join(targetDir, variant.hookDir, "oma-hook.sh"),
          "utf-8",
        );
      } finally {
        rmSync(targetDir, { recursive: true, force: true });
      }
    });
    expect(installed).toEqual(vendors.map(() => generateOmaHookWrapper()));
  });
});

describe("Codex hook variant contract", () => {
  it("installs one oma-hook.sh entry per event and the wrapper (no feature flag)", () => {
    // Design 019: each event now emits ONE oma-hook.sh entry (the whole handler
    // chain runs in-process via `oma hook`). Per-handler bun script entries are gone.
    const targetDir = mkdtempSync(join(tmpdir(), "oma-codex-hooks-"));
    try {
      const variant = JSON.parse(
        readFileSync(
          join(repoRoot, ".agents", "hooks", "variants", "codex.json"),
          "utf-8",
        ),
      ) as HookVariant;

      installHooksFromVariant(repoRoot, targetDir, variant);

      const hooksJson = JSON.parse(
        readFileSync(join(targetDir, ".codex", "hooks.json"), "utf-8"),
      );

      // UserPromptSubmit — one entry, not three.
      const promptEntry = hooksJson.hooks.UserPromptSubmit[0];
      expect(promptEntry.hooks).toHaveLength(1);
      expect(promptEntry.hooks[0].name).toBe("oma-hook-UserPromptSubmit");
      // basePath is shell-quoted now (hookDir is variant-controlled, so the
      // wrapper path is single-quoted to neutralise injection).
      expect(promptEntry.hooks[0].command).toBe(
        "'.codex/hooks/oma-hook.sh' --vendor 'codex' --event 'UserPromptSubmit'",
      );
      // Timeout = sum of handler timeouts (5+5+3+3=16) + 5 margin = 21.
      expect(promptEntry.hooks[0].timeout).toBe(21);

      // PreToolUse includes edits so diagnostics can capture their baseline.
      expect(hooksJson.hooks.PreToolUse[0]).toMatchObject({
        matcher: "Bash|apply_patch|Edit|Write",
        hooks: [{ name: "oma-hook-PreToolUse" }],
      });
      expect(hooksJson.hooks.PreToolUse[0].hooks[0].command).toContain(
        "--vendor 'codex' --event 'PreToolUse' --matcher 'Bash|apply_patch|Edit|Write'",
      );

      // Stop — one entry.
      const stopEntry = hooksJson.hooks.Stop[0];
      expect(stopEntry.hooks).toHaveLength(1);
      expect(stopEntry.hooks[0].name).toBe("oma-hook-Stop");
      expect(stopEntry.hooks[0].command).toContain(
        "--vendor 'codex' --event 'Stop'",
      );

      // Hooks are stable/default-on in Codex 0.144+, so the variant no longer
      // carries featureFlags — the hooks install must not write config.toml.
      expect(existsSync(join(targetDir, ".codex", "config.toml"))).toBe(false);

      // oma-hook.sh wrapper must be present with its oma resolution.
      const wrapperPath = join(targetDir, ".codex", "hooks", "oma-hook.sh");
      expect(existsSync(wrapperPath)).toBe(true);
      const wrapperContent = readFileSync(wrapperPath, "utf-8");
      expect(wrapperContent).not.toContain("__oma_dedup_lock");
      expect(wrapperContent).toContain("command -v oma");
      expect(wrapperContent).toContain('"$__oma_bin" hook run "$@" || true');
      // Always fail-open: the wrapper must force exit 0 even if oma errors.
      expect(wrapperContent).toContain("exit 0");
    } finally {
      rmSync(targetDir, { recursive: true, force: true });
    }
  });
});

// ---------------------------------------------------------------------------
// isOmaManagedHookGroup — unit tests (Task 7 migration marker)
// ---------------------------------------------------------------------------

describe("Claude hook variant contract — PreToolUse matcher union", () => {
  it("unions Bash with the code-intelligence-guard Grep|Glob matcher", () => {
    const targetDir = mkdtempSync(join(tmpdir(), "oma-claude-hooks-"));
    try {
      const variant = JSON.parse(
        readFileSync(
          join(repoRoot, ".agents", "hooks", "variants", "claude.json"),
          "utf-8",
        ),
      ) as HookVariant;
      installHooksFromVariant(repoRoot, targetDir, variant);
      const settings = JSON.parse(
        readFileSync(join(targetDir, ".claude", "settings.json"), "utf-8"),
      );
      const entry = settings.hooks.PreToolUse[0];
      // scm-guard / test-filter filter on Bash; code-intelligence-guard also
      // needs native search tools; role-guard and diagnostic feedback need
      // native edits, the latter also the shells.
      expect(entry.matcher).toBe(
        "Bash|Grep|Glob|Edit|Write|NotebookEdit|MultiEdit|PowerShell",
      );
      expect(entry.hooks).toHaveLength(1);
      expect(entry.hooks[0].command).toContain(
        "--vendor 'claude' --event 'PreToolUse' --matcher 'Bash|Grep|Glob|Edit|Write|NotebookEdit|MultiEdit|PowerShell'",
      );
      // The guards (12) + diagnostic feedback (11) + startup margin (5).
      expect(entry.hooks[0].timeout).toBe(28);
    } finally {
      rmSync(targetDir, { recursive: true, force: true });
    }
  });
});

describe("commands that run without asking", () => {
  // README.md names them ("without asking"): change both together.
  it.each([
    ["claude", ["Bash(git add:*)", "Bash(ls *)", "Bash(oma *)"]],
    ["qwen", ["Bash(ls *)", "Bash(oma *)"]],
  ] as const)("keeps the list of %s short", (vendor, commands) => {
    const allow: string[] = HOOK_VARIANTS[vendor].extra?.permissions.allow;

    expect(allow.filter((rule) => rule.startsWith("Bash("))).toEqual(commands);
  });
});

describe("mergeMatchers", () => {
  it("returns undefined when no handler declares a matcher", () => {
    expect(mergeMatchers([undefined, undefined])).toBeUndefined();
  });

  it("keeps a single repeated matcher unchanged", () => {
    expect(mergeMatchers(["Bash", "Bash", undefined])).toBe("Bash");
  });

  it("unions distinct alternations without duplicates", () => {
    expect(mergeMatchers(["Bash", "Grep|Glob", "Bash|Grep"])).toBe(
      "Bash|Grep|Glob",
    );
  });
});

describe("isOmaManagedHookGroup", () => {
  it("detects new-style oma-hook.sh entry by command", () => {
    expect(
      isOmaManagedHookGroup({
        hooks: [
          {
            name: "oma-hook-UserPromptSubmit",
            type: "command",
            command:
              '"$CLAUDE_PROJECT_DIR/.claude/hooks/oma-hook.sh" --vendor claude --event UserPromptSubmit',
            timeout: 18,
          },
        ],
      }),
    ).toBe(true);
  });

  it("detects new-style entry by name prefix oma-hook-", () => {
    expect(
      isOmaManagedHookGroup({
        hooks: [
          {
            name: "oma-hook-Stop",
            type: "command",
            command: ".codex/hooks/oma-hook.sh --vendor codex --event Stop",
            timeout: 10,
          },
        ],
      }),
    ).toBe(true);
  });

  it("detects legacy bun keyword-detector.ts entry (quoted path)", () => {
    expect(
      isOmaManagedHookGroup({
        hooks: [
          {
            name: "keyword-detector",
            type: "command",
            command:
              'bun "$CLAUDE_PROJECT_DIR/.claude/hooks/keyword-detector.ts"',
            timeout: 5,
          },
        ],
      }),
    ).toBe(true);
  });

  it("detects legacy bun persistent-mode.ts entry (unquoted path)", () => {
    expect(
      isOmaManagedHookGroup({
        hooks: [
          {
            name: "persistent-mode",
            type: "command",
            command: "bun .codex/hooks/persistent-mode.ts",
            timeout: 5,
          },
        ],
      }),
    ).toBe(true);
  });

  it("detects legacy bun hud.ts entry", () => {
    expect(
      isOmaManagedHookGroup({
        hooks: [
          {
            name: "hud",
            type: "command",
            command: 'bun "$GEMINI_PROJECT_DIR/.gemini/hooks/hud.ts"',
            timeout: 3000,
          },
        ],
      }),
    ).toBe(true);
  });

  it("does NOT flag a user-added hook with an unrelated command", () => {
    expect(
      isOmaManagedHookGroup({
        hooks: [
          {
            name: "my-custom-hook",
            type: "command",
            command: "/usr/local/bin/my-custom-tool --arg",
            timeout: 5,
          },
        ],
      }),
    ).toBe(false);
  });

  it("does NOT flag a user bun hook that runs a non-OMA script", () => {
    expect(
      isOmaManagedHookGroup({
        hooks: [
          {
            name: "user-formatter",
            type: "command",
            command: "bun /home/user/.config/my-formatter.ts",
            timeout: 5,
          },
        ],
      }),
    ).toBe(false);
  });

  it("returns false for non-plain-object input", () => {
    expect(isOmaManagedHookGroup(null)).toBe(false);
    expect(isOmaManagedHookGroup([])).toBe(false);
    expect(isOmaManagedHookGroup("string")).toBe(false);
  });

  it("returns false for group with no hooks array", () => {
    expect(isOmaManagedHookGroup({ matcher: "Bash" })).toBe(false);
  });
});

// ---------------------------------------------------------------------------
// mergeHookGroups — unit tests (Task 7 merge algorithm)
// ---------------------------------------------------------------------------

describe("mergeHookGroups", () => {
  const newOmaGroup = {
    hooks: [
      {
        name: "oma-hook-UserPromptSubmit",
        type: "command",
        command:
          ".claude/hooks/oma-hook.sh --vendor claude --event UserPromptSubmit",
        timeout: 18,
      },
    ],
  };

  const legacyOmaGroup = {
    hooks: [
      {
        name: "keyword-detector",
        type: "command",
        command: 'bun "$CLAUDE_PROJECT_DIR/.claude/hooks/keyword-detector.ts"',
        timeout: 5,
      },
    ],
  };

  const userGroup = {
    hooks: [
      {
        name: "my-custom-hook",
        type: "command",
        command: "my-tool --flag",
        timeout: 10,
      },
    ],
  };

  it("strips legacy OMA group and appends new OMA group", () => {
    const result = mergeHookGroups([legacyOmaGroup], [newOmaGroup]);
    expect(result).toHaveLength(1);
    expect(result[0].hooks[0].name).toBe("oma-hook-UserPromptSubmit");
  });

  it("preserves user group when stripping legacy OMA group", () => {
    const result = mergeHookGroups([legacyOmaGroup, userGroup], [newOmaGroup]);
    expect(result).toHaveLength(2);
    // user group first (original order), then new OMA group
    expect(result[0].hooks[0].name).toBe("my-custom-hook");
    expect(result[1].hooks[0].name).toBe("oma-hook-UserPromptSubmit");
  });

  it("strips existing new-style OMA group on second install (idempotent)", () => {
    // Simulate second install: existing group is the new-style OMA group.
    const result = mergeHookGroups([userGroup, newOmaGroup], [newOmaGroup]);
    expect(result).toHaveLength(2);
    expect(result[0].hooks[0].name).toBe("my-custom-hook");
    expect(result[1].hooks[0].name).toBe("oma-hook-UserPromptSubmit");
  });

  it("handles undefined/null existing gracefully (clean install)", () => {
    const result = mergeHookGroups(undefined, [newOmaGroup]);
    expect(result).toHaveLength(1);
    expect(result[0].hooks[0].name).toBe("oma-hook-UserPromptSubmit");
  });

  it("handles non-array existing gracefully", () => {
    const result = mergeHookGroups("invalid", [newOmaGroup]);
    expect(result).toHaveLength(1);
  });
});

describe("generateOmaHookWrapper machine independence", () => {
  it("carries no install-time path — the script is identical everywhere", () => {
    const wrapper = generateOmaHookWrapper();

    // Nothing about THIS machine may end up in a file projects commit: not the
    // user's home, not the running binary, not the repo checkout.
    expect(wrapper).not.toContain(homedir());
    expect(wrapper).not.toContain(process.execPath);
    expect(wrapper).not.toContain(repoRoot);
    // Regenerating must be a no-op diff for every teammate.
    expect(generateOmaHookWrapper()).toBe(wrapper);
  });

  it("resolves oma at runtime: $OMA_BIN, then PATH, then known install dirs", () => {
    const wrapper = generateOmaHookWrapper();

    expect(wrapper).toContain(
      // biome-ignore lint/suspicious/noTemplateCurlyInString: Bash variable
      '[ -n "${OMA_BIN:-}" ] && [ -x "${OMA_BIN}" ]',
    );
    expect(wrapper).toContain("command -v oma >/dev/null 2>&1");
    expect(wrapper).toContain('"$HOME/.bun/bin/oma"');
    expect(wrapper).toContain('"$HOME/.local/share/mise/shims/oma"');
    expect(wrapper).toContain('"/opt/homebrew/bin/oma"');
    // $HOME is expanded by the wrapper's shell, never at generation time.
    expect(wrapper).toContain("$HOME");
  });

  it("runs the first candidate that exists and stays fail-open otherwise", {
    skip: process.platform === "win32",
  }, () => {
    const dir = mkdtempSync(join(tmpdir(), "oma-wrapper-run-"));
    try {
      const fakeOma = join(dir, "oma");
      writeFileSync(fakeOma, '#!/usr/bin/env bash\necho "ran: $*"\n', {
        mode: 0o755,
      });
      const wrapperPath = join(dir, "oma-hook.sh");
      writeFileSync(wrapperPath, generateOmaHookWrapper(), { mode: 0o755 });

      const run = (env: NodeJS.ProcessEnv) =>
        spawnSync("bash", [wrapperPath, "--vendor", "claude"], {
          encoding: "utf-8",
          env: { ...process.env, PATH: "/usr/bin:/bin", ...env },
        });

      // $OMA_BIN wins.
      const found = run({ OMA_BIN: fakeOma });
      expect(found.status).toBe(0);
      expect(found.stdout).toContain("ran: hook run --vendor claude");

      // Back-to-back runs both reach oma (no time-window suppression).
      expect(run({ OMA_BIN: fakeOma }).stdout).toContain("ran: hook run");

      // No oma anywhere it looks → still exit 0, no output.
      const missing = run({
        OMA_BIN: join(dir, "nope"),
        HOME: dir,
      });
      expect(missing.status).toBe(0);
      expect(missing.stdout).not.toContain("ran:");
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });
});

describe("installHooksFromVariant — no script copies", () => {
  let targetDir: string;
  let hooksDir: string;

  beforeEach(() => {
    targetDir = mkdtempSync(join(tmpdir(), "oma-hooks-copies-"));
    hooksDir = join(targetDir, ".claude", "hooks");
    mkdirSync(join(hooksDir, "oma"), { recursive: true });
  });
  afterEach(() => {
    rmSync(targetDir, { recursive: true, force: true });
  });

  it("runs the status line from .agents and installs only the wrapper", () => {
    writeFileSync(join(hooksDir, "user-lint.sh"), "echo user\n");
    installHooksFromVariant(repoRoot, targetDir, HOOK_VARIANTS.claude);
    const settings = JSON.parse(
      readFileSync(join(targetDir, ".claude/settings.json"), "utf8"),
    );
    expect(settings.statusLine.command).toBe(
      `'bun' "$CLAUDE_PROJECT_DIR/.agents/hooks/core/hud.ts"`,
    );
    expect(existsSync(join(repoRoot, ".agents/hooks/core/hud.ts"))).toBe(true);
    expect(readdirSync(hooksDir).sort()).toEqual([
      "oma",
      "oma-hook.sh",
      "user-lint.sh",
    ]);
  });

  it("removes the copies an earlier version recorded, keeping changed ones", () => {
    const files: Record<string, string> = {};
    for (const name of ["filter-test-output.sh", "hud.ts"]) {
      writeFileSync(join(hooksDir, "oma", name), `${name}\n`);
      files[name] = normalizedContentSha256(Buffer.from(`${name}\n`));
    }
    files["../user-lint.sh"] = normalizedContentSha256(Buffer.from("x"));
    writeFileSync(join(hooksDir, "user-lint.sh"), "x");
    writeFileSync(
      join(hooksDir, "oma", ".oma-hook-files.json"),
      JSON.stringify({ schemaVersion: 1, files }),
    );
    writeFileSync(join(hooksDir, "oma", "hud.ts"), "// mine\n");
    installHooksFromVariant(repoRoot, targetDir, HOOK_VARIANTS.claude);
    expect(readdirSync(join(hooksDir, "oma"))).toEqual(["hud.ts"]);
    expect(existsSync(join(hooksDir, "user-lint.sh"))).toBe(true);
  });
});

describe("isOmaManagedHookGroup — flat entries (flatHookEntries vendors)", () => {
  it("detects a flat oma-hook.sh entry (Cursor format)", () => {
    expect(
      isOmaManagedHookGroup({
        command:
          "'.cursor/hooks/oma-hook.sh' --vendor 'cursor' --event 'beforeSubmitPrompt'",
        timeout: 21,
      }),
    ).toBe(true);
  });

  it("detects a flat legacy bun core-script entry", () => {
    expect(
      isOmaManagedHookGroup({
        command: "bun .cursor/hooks/serena-primer.ts",
        timeout: 3,
      }),
    ).toBe(true);
  });

  it("preserves a user-added flat entry", () => {
    expect(
      isOmaManagedHookGroup({
        command: "./scripts/my-own-hook.sh",
        timeout: 5,
      }),
    ).toBe(false);
  });
});

describe("Cursor hook variant contract (flat entries)", () => {
  const loadCursor = (): HookVariant =>
    JSON.parse(
      readFileSync(
        join(repoRoot, ".agents", "hooks", "variants", "cursor.json"),
        "utf-8",
      ),
    ) as HookVariant;

  it("writes flat oma-hook entries per event with loop_limit on stop", () => {
    const targetDir = mkdtempSync(join(tmpdir(), "oma-cursor-hooks-"));
    try {
      installHooksFromVariant(repoRoot, targetDir, loadCursor());
      const hooksJson = JSON.parse(
        readFileSync(join(targetDir, ".cursor", "hooks.json"), "utf-8"),
      );

      // beforeSubmitPrompt — flat entry, no matcher, no loop_limit.
      const promptEntry = hooksJson.hooks.beforeSubmitPrompt[0];
      expect(promptEntry.command).toContain(
        "--vendor 'cursor' --event 'beforeSubmitPrompt'",
      );
      expect(promptEntry.matcher).toBeUndefined();
      expect("loop_limit" in promptEntry).toBe(false);

      // preToolUse — flat entry with matcher Shell.
      const preToolEntry = hooksJson.hooks.preToolUse[0];
      expect(preToolEntry.matcher).toBe("Shell");
      expect(preToolEntry.command).toContain(
        "--vendor 'cursor' --event 'preToolUse' --matcher 'Shell'",
      );

      // stop — flat entry carrying loop_limit: null (uncapped auto-resubmit).
      const stopEntry = hooksJson.hooks.stop[0];
      expect(stopEntry.command).toContain("--vendor 'cursor' --event 'stop'");
      expect("loop_limit" in stopEntry).toBe(true);
      expect(stopEntry.loop_limit).toBeNull();

      // sessionStart — one flat entry for the whole chain (serena + boundary).
      const sessionEntry = hooksJson.hooks.sessionStart[0];
      expect(sessionEntry.command).toContain(
        "--vendor 'cursor' --event 'sessionStart'",
      );
    } finally {
      rmSync(targetDir, { recursive: true, force: true });
    }
  });
});

describe("Kiro settings-merge skip (skipSettingsMerge)", () => {
  const loadKiro = (): HookVariant =>
    JSON.parse(
      readFileSync(
        join(repoRoot, ".agents", "hooks", "variants", "kiro.json"),
        "utf-8",
      ),
    ) as HookVariant;

  it("writes the wrapper + scripts but does NOT pollute cli.json with hooks", () => {
    const targetDir = mkdtempSync(join(tmpdir(), "oma-kiro-hooks-"));
    try {
      installHooksFromVariant(repoRoot, targetDir, loadKiro());

      // The agent-JSON commands reference this wrapper — it MUST still be written.
      expect(existsSync(join(targetDir, ".kiro", "hooks", "oma-hook.sh"))).toBe(
        true,
      );

      // cli.json (settingsFile) must NOT be created — Kiro never reads it, so the
      // generic hook-entry merge would be dead config.
      expect(existsSync(join(targetDir, ".kiro", "settings", "cli.json"))).toBe(
        false,
      );
    } finally {
      rmSync(targetDir, { recursive: true, force: true });
    }
  });
});

describe("global install single OMA_HOME hook wrapper", () => {
  afterEach(() => {
    _resetInstallContext();
  });

  it("writes ONE wrapper in OMA_HOME, registers it across hosts, and cleans up unmodified duplicates", () => {
    const scratch = mkdtempSync(join(tmpdir(), "oma-global-single-wrapper-"));
    try {
      const omaHome = join(scratch, "my oma's home");
      const home = join(scratch, "home");
      mkdirSync(omaHome, { recursive: true });
      mkdirSync(home, { recursive: true });
      setInstallContext({ mode: "global", installRoot: omaHome });

      // Seed old OMA-managed duplicates in vendor hook dirs + one user-modified copy.
      const claudeOld = join(home, ".claude", "hooks", "oma-hook.sh");
      const codexOld = join(home, ".codex", "hooks", "oma-hook.sh");
      const cursorOld = join(home, ".cursor", "hooks", "oma-hook.sh");
      mkdirSync(join(home, ".claude", "hooks"), { recursive: true });
      mkdirSync(join(home, ".codex", "hooks"), { recursive: true });
      mkdirSync(join(home, ".cursor", "hooks"), { recursive: true });
      writeFileSync(claudeOld, generateOmaHookWrapper(omaHome));
      writeFileSync(codexOld, generateOmaHookWrapper(omaHome));
      const userModified = `${generateOmaHookWrapper(omaHome)}# user edit\n`;
      writeFileSync(cursorOld, userModified);

      installHooksFromVariant(omaHome, home, HOOK_VARIANTS.claude);
      installHooksFromVariant(omaHome, home, HOOK_VARIANTS.codex);
      installHooksFromVariant(omaHome, home, HOOK_VARIANTS.cursor);
      installHooksFromVariant(omaHome, home, HOOK_VARIANTS.copilot);
      installHooksFromVariant(omaHome, home, HOOK_VARIANTS.grok);

      const sharedWrapper = join(omaHome, "hooks", "oma-hook.sh");
      expect(existsSync(sharedWrapper)).toBe(true);
      expect(readFileSync(sharedWrapper, "utf-8")).toBe(
        generateOmaHookWrapper(omaHome),
      );

      // Old unmodified duplicates are removed (and empty hooks/ dirs pruned).
      expect(existsSync(claudeOld)).toBe(false);
      expect(existsSync(join(home, ".claude", "hooks"))).toBe(false);
      expect(existsSync(codexOld)).toBe(false);
      expect(existsSync(join(home, ".codex", "hooks"))).toBe(false);
      expect(existsSync(join(home, ".copilot", "hooks", "oma-hook.sh"))).toBe(
        false,
      );
      expect(existsSync(join(home, ".copilot", "hooks", "oma.json"))).toBe(
        true,
      );
      expect(existsSync(join(home, ".grok", "hooks", "oma-hook.sh"))).toBe(
        false,
      );
      expect(existsSync(join(home, ".grok", "hooks", "oma-hooks.json"))).toBe(
        true,
      );

      // User-modified copy is preserved untouched.
      expect(readFileSync(cursorOld, "utf-8")).toBe(userModified);

      // Every host's settings point at the single OMA_HOME wrapper.
      const escapedBase = `${join(omaHome, "hooks").replaceAll("'", "'\\''")}/oma-hook.sh`;
      const extractCommands = (file: string): string[] => {
        const doc = JSON.parse(readFileSync(file, "utf-8")) as {
          hooks: Record<string, Array<Record<string, unknown>>>;
        };
        return Object.values(doc.hooks)
          .flat()
          .flatMap((entry) =>
            Array.isArray(entry.hooks)
              ? (entry.hooks as Array<Record<string, unknown>>)
              : [entry],
          )
          .map((h) => String(h.command ?? h.bash ?? ""));
      };
      for (const file of [
        join(home, ".claude", "settings.json"),
        join(home, ".codex", "hooks.json"),
        join(home, ".cursor", "hooks.json"),
        join(home, ".copilot", "hooks", "oma.json"),
        join(home, ".grok", "hooks", "oma-hooks.json"),
      ]) {
        const commands = extractCommands(file);
        expect(commands.length).toBeGreaterThan(0);
        for (const cmd of commands) {
          expect(cmd).toContain(escapedBase);
        }
      }

      // Codex commandWindows uses forward slashes and PowerShell single-quote doubling.
      const codexHooks = JSON.parse(
        readFileSync(join(home, ".codex", "hooks.json"), "utf-8"),
      );
      expect(codexHooks.hooks.Stop[0].hooks[0].commandWindows).toContain(
        `bash -- '${join(omaHome, "hooks").replaceAll("\\", "/").replaceAll("'", "''")}/oma-hook.sh'`,
      );
    } finally {
      rmSync(scratch, { recursive: true, force: true });
    }
  });

  it("keeps the old vendor wrapper when settings.json is invalid JSON", () => {
    const scratch = mkdtempSync(join(tmpdir(), "oma-global-invalid-settings-"));
    try {
      const omaHome = join(scratch, "oma");
      const home = join(scratch, "home");
      mkdirSync(join(home, ".claude", "hooks"), { recursive: true });
      mkdirSync(omaHome, { recursive: true });
      setInstallContext({ mode: "global", installRoot: omaHome });

      const claudeOld = join(home, ".claude", "hooks", "oma-hook.sh");
      writeFileSync(claudeOld, generateOmaHookWrapper(omaHome));
      writeFileSync(join(home, ".claude", "settings.json"), "{ invalid json");

      const warnSpy = vi.spyOn(console, "warn").mockImplementation(() => {});
      try {
        installHooksFromVariant(omaHome, home, HOOK_VARIANTS.claude);
      } finally {
        warnSpy.mockRestore();
      }

      // Settings could not be updated, so the old wrapper stays intact.
      expect(existsSync(claudeOld)).toBe(true);
    } finally {
      rmSync(scratch, { recursive: true, force: true });
    }
  });
});
