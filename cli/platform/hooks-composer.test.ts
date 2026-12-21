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
import { describe, expect, it } from "vitest";
import {
  generateOmaHookWrapper,
  type HookVariant,
  installHooksFromVariant,
  isOmaManagedHookGroup,
  mergeHookGroups,
  mergeMatchers,
  requiredVariantScripts,
} from "./hooks-composer.js";

const repoRoot = join(dirname(fileURLToPath(import.meta.url)), "..", "..");

describe("oma-hook wrapper duplicate handling", () => {
  it("has no time-window lock that could drop distinct events", () => {
    const wrapper = generateOmaHookWrapper();
    // The old preamble skipped ANY same-event run within 2s — parallel tool
    // calls and concurrent sessions included. Dedup now lives in `oma hook run`.
    expect(wrapper).not.toContain("/tmp/oma-hook-");
    expect(wrapper).not.toContain("__oma_dedup_lock");
    expect(wrapper).not.toContain("OMA_SESSION_ID");
    // The only fail-open exit is the final one; the sole early exit is the
    // exit-2 deny for declared merge invariants when oma is missing.
    expect(wrapper.match(/\bexit 0\b/g)).toHaveLength(1);
  });

  it("passes its own path so oma can tell a double registration from a repeat", () => {
    expect(generateOmaHookWrapper()).toContain(
      'OMA_HOOK_WRAPPER="$0" "$__oma_bin" hook run "$@" || true',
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

      // oma-hook.sh wrapper must be present with its identity export and oma resolution.
      const wrapperPath = join(targetDir, ".codex", "hooks", "oma-hook.sh");
      expect(existsSync(wrapperPath)).toBe(true);
      const wrapperContent = readFileSync(wrapperPath, "utf-8");
      expect(wrapperContent).not.toContain("__oma_dedup_lock");
      expect(wrapperContent).toContain("command -v oma");
      expect(wrapperContent).toContain(
        'OMA_HOOK_WRAPPER="$0" "$__oma_bin" hook run "$@" || true',
      );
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
      // needs native search tools; diagnostic feedback needs native edits.
      expect(entry.matcher).toBe("Bash|Grep|Glob|Edit|Write|MultiEdit");
      expect(entry.hooks).toHaveLength(1);
      expect(entry.hooks[0].command).toContain(
        "--vendor 'claude' --event 'PreToolUse' --matcher 'Bash|Grep|Glob|Edit|Write|MultiEdit'",
      );
      // Existing handlers (10) + diagnostic feedback (11) + startup margin (5).
      expect(entry.hooks[0].timeout).toBe(26);
    } finally {
      rmSync(targetDir, { recursive: true, force: true });
    }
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
      writeFileSync(
        fakeOma,
        '#!/usr/bin/env bash\necho "ran: $* via $OMA_HOOK_WRAPPER"\n',
        { mode: 0o755 },
      );
      const wrapperPath = join(dir, "oma-hook.sh");
      writeFileSync(wrapperPath, generateOmaHookWrapper(), { mode: 0o755 });

      const run = (env: NodeJS.ProcessEnv) =>
        spawnSync("bash", [wrapperPath, "--vendor", "claude"], {
          encoding: "utf-8",
          env: { ...process.env, PATH: "/usr/bin:/bin", ...env },
        });

      // $OMA_BIN wins, and oma learns which wrapper launched it.
      const found = run({ OMA_BIN: fakeOma });
      expect(found.status).toBe(0);
      expect(found.stdout).toContain(
        `ran: hook run --vendor claude via ${wrapperPath}`,
      );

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

// ---------------------------------------------------------------------------
// requiredVariantScripts — per-variant hook materialization whitelist
// ---------------------------------------------------------------------------

describe("requiredVariantScripts", () => {
  const variantsDir = join(repoRoot, ".agents", "hooks", "variants");
  const coreDir = join(repoRoot, ".agents", "hooks", "core");

  const loadVariant = (name: string): HookVariant =>
    JSON.parse(
      readFileSync(join(variantsDir, `${name}.json`), "utf-8"),
    ) as HookVariant;

  const allVendorVariants = (): HookVariant[] =>
    readdirSync(variantsDir, { withFileTypes: true })
      .filter(
        (e) =>
          e.isFile() &&
          e.name.endsWith(".json") &&
          e.name !== "hook-variant.schema.json",
      )
      .map((e) => loadVariant(e.name.replace(/\.json$/, "")));

  it("claude requires only hud.ts (statusLine) and filter-test-output.sh (test-filter)", () => {
    expect(requiredVariantScripts(loadVariant("claude"))).toEqual(
      new Set(["hud.ts", "filter-test-output.sh"]),
    );
  });

  it("cursor requires filter-test-output.sh (preToolUse test-filter; no statusLine)", () => {
    expect(requiredVariantScripts(loadVariant("cursor"))).toEqual(
      new Set(["filter-test-output.sh"]),
    );
  });

  it("codex requires only filter-test-output.sh (test-filter, no statusLine)", () => {
    expect(requiredVariantScripts(loadVariant("codex"))).toEqual(
      new Set(["filter-test-output.sh"]),
    );
  });

  it("every required script exists in .agents/hooks/core for every variant", () => {
    const required = allVendorVariants().flatMap((variant) =>
      [...requiredVariantScripts(variant)].map((script) => ({
        vendor: variant.vendor,
        script,
      })),
    );
    expect(required.length).toBeGreaterThan(0);
    const missing = required
      .filter(({ script }) => !existsSync(join(coreDir, script)))
      .map(({ vendor, script }) => `${vendor}: ${script}`);
    expect(missing, "required variant scripts missing from core").toEqual([]);
  });

  it("required .ts scripts have no runtime sibling imports outside the required set", () => {
    // The whitelist copies only the required scripts, so any RUNTIME (non
    // type-only) relative import of a sibling that is not also required would
    // break at `bun <hookDir>/<script>` execution. `import type` is erased by
    // bun at transpile time and is therefore safe.
    const runtimeSiblingImport = /^import\s+(?!type\b)[^;]*?from\s+["']\.\//m;
    const tsScripts = [
      ...new Set(
        allVendorVariants().flatMap((variant) => [
          ...requiredVariantScripts(variant),
        ]),
      ),
    ].filter((script) => script.endsWith(".ts"));
    expect(tsScripts.length).toBeGreaterThan(0);
    const offenders = tsScripts.filter((script) =>
      runtimeSiblingImport.test(readFileSync(join(coreDir, script), "utf-8")),
    );
    expect(
      offenders,
      "scripts with a runtime sibling import — add it to requiredVariantScripts or the copy whitelist",
    ).toEqual([]);
  });

  it("installHooksFromVariant preserves legacy scripts without ownership evidence", () => {
    const targetDir = mkdtempSync(join(tmpdir(), "oma-hooks-whitelist-"));
    try {
      // Simulate an older full-copy install: stale handler scripts on disk.
      const hooksDir = join(targetDir, ".claude", "hooks");
      mkdirSync(hooksDir, { recursive: true });
      writeFileSync(join(hooksDir, "keyword-detector.ts"), "// stale\n");
      writeFileSync(join(hooksDir, "persistent-mode.ts"), "// stale\n");
      writeFileSync(join(hooksDir, "triggers.json"), "{}\n");

      installHooksFromVariant(repoRoot, targetDir, loadVariant("claude"));

      const materialized = readdirSync(hooksDir).sort();
      expect(materialized).toEqual([
        "keyword-detector.ts",
        "oma",
        "oma-hook.sh",
        "persistent-mode.ts",
        "triggers.json",
      ]);
      expect(readdirSync(join(hooksDir, "oma")).sort()).toEqual([
        ".oma-hook-files.json",
        "filter-test-output.sh",
        "hud.ts",
      ]);
    } finally {
      rmSync(targetDir, { recursive: true, force: true });
    }
  });

  it("upgrades a legacy HUD through the OMA namespace while preserving shared hook files", () => {
    const targetDir = mkdtempSync(join(tmpdir(), "oma-hooks-upgrade-"));
    try {
      const hooksDir = join(targetDir, ".claude/hooks");
      const coreDir = join(targetDir, "release/.agents/hooks/core");
      mkdirSync(hooksDir, { recursive: true });
      mkdirSync(coreDir, { recursive: true });
      writeFileSync(join(hooksDir, "hud.ts"), "// old release HUD\n");
      writeFileSync(join(hooksDir, "user-lint.sh"), "echo user\n");
      writeFileSync(join(coreDir, "hud.ts"), "// new release HUD\n");
      installHooksFromVariant(
        join(targetDir, "release"),
        targetDir,
        loadVariant("claude"),
      );
      const settings = JSON.parse(
        readFileSync(join(targetDir, ".claude/settings.json"), "utf8"),
      );
      expect(settings.statusLine.command).toContain(".claude/hooks/oma/hud.ts");
      expect(readFileSync(join(hooksDir, "oma/hud.ts"), "utf8")).toBe(
        "// new release HUD\n",
      );
      expect(readFileSync(join(hooksDir, "hud.ts"), "utf8")).toBe(
        "// old release HUD\n",
      );
      expect(readFileSync(join(hooksDir, "user-lint.sh"), "utf8")).toBe(
        "echo user\n",
      );
      rmSync(join(hooksDir, "oma/.oma-hook-files.json"));
      writeFileSync(join(coreDir, "hud.ts"), "// next release HUD\n");
      installHooksFromVariant(
        join(targetDir, "release"),
        targetDir,
        loadVariant("claude"),
      );
      expect(readFileSync(join(hooksDir, "oma/hud.ts"), "utf8")).toBe(
        "// next release HUD\n",
      );
    } finally {
      rmSync(targetDir, { recursive: true, force: true });
    }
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

      // filter-test-output.sh must be materialized for the preToolUse rewrite.
      expect(
        existsSync(
          join(targetDir, ".cursor", "hooks", "oma", "filter-test-output.sh"),
        ),
      ).toBe(true);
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
