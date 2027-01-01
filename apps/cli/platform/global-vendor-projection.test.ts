import { spawnSync } from "node:child_process";
import {
  chmodSync,
  cpSync,
  existsSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { parse as parseToml } from "smol-toml";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { createPersistentFixture } from "../test/persistent-fixture.js";
import { installKimiHooks } from "../vendors/kimi/hooks.js";
import { applyKiroOmaHooksAgent } from "../vendors/kiro/settings.js";
import { type AgentVariant, installVendorAgents } from "./agent-composer.js";
import { shellQuote } from "./hooks-composer/hook-command.js";
import {
  generateOmaHookWrapper,
  type HookVariant,
  installHooksFromVariant,
} from "./hooks-composer.js";
import { _resetInstallContext, setInstallContext } from "./install-context.js";
import {
  installOpencodePlugin,
  registerOpencodePlugin,
} from "./opencode-plugin-composer.js";
import { installPiExtension } from "./pi-extension-composer.js";
import {
  applyCursorRules,
  generateClaudeRules,
  mergeRulesIndexForVendor,
} from "./rules.js";

// Generated commands/text join with "/"; compare separator-agnostically.
const slash = (path: string): string => path.replace(/\\/g, "/");

const repository = join(
  dirname(fileURLToPath(import.meta.url)),
  "..",
  "..",
  "..",
);
describe("global definitions and native vendor projections", () => {
  let root: string;
  let home: string;
  let oma: string;
  beforeEach(() => {
    root = createPersistentFixture("oma-global-projections-");
    home = join(root, "native-home");
    oma = join(root, "custom '$& oma");
    mkdirSync(home);
    cpSync(
      join(repository, ".agents", "hooks", "variants"),
      join(oma, ".agents", "hooks", "variants"),
      { recursive: true },
    );
    vi.stubEnv("OMA_HOME", oma);
    _resetInstallContext();
    setInstallContext({ mode: "global", installRoot: oma });
  });
  afterEach(() => {
    _resetInstallContext();
    vi.unstubAllEnvs();
    rmSync(root, { recursive: true, force: true });
  });

  it("pins a custom global home when a GUI-launched wrapper has no OMA_HOME", () => {
    const wrapper = join(home, "wrapper.sh");
    const fakeOma = join(home, "fake-oma");
    writeFileSync(wrapper, generateOmaHookWrapper(oma));
    writeFileSync(fakeOma, "#!/bin/sh\nprintf '%s' \"$OMA_HOME\"\n");
    chmodSync(fakeOma, 0o755);
    const env: NodeJS.ProcessEnv = { ...process.env, OMA_BIN: fakeOma };
    delete env.OMA_HOME;
    const result = spawnSync(
      "bash",
      [wrapper, "--vendor", "codex", "--event", "SessionStart"],
      { env, cwd: home, encoding: "utf8" },
    );
    expect(result.status).toBe(0);
    expect(result.stdout).toBe(oma);
  });

  it("writes ONE global wrapper in OMA_HOME and points Codex, Kiro and Kimi to it", () => {
    const variant = JSON.parse(
      readFileSync(
        join(repository, ".agents", "hooks", "variants", "codex.json"),
        "utf8",
      ),
    ) as HookVariant;
    installHooksFromVariant(oma, home, variant);
    const sharedWrapper = join(oma, "hooks", "oma-hook.sh");
    const quotedSharedWrapper = shellQuote(sharedWrapper);
    const config = JSON.parse(
      readFileSync(join(home, ".codex", "hooks.json"), "utf8"),
    );
    expect(slash(config.hooks.UserPromptSubmit[0].hooks[0].command)).toContain(
      slash(shellQuote(`${join(oma, "hooks")}/oma-hook.sh`)),
    );
    expect(existsSync(join(home, ".codex", "hooks", "oma-hook.sh"))).toBe(
      false,
    );
    expect(readFileSync(sharedWrapper, "utf8")).toBe(
      generateOmaHookWrapper(oma),
    );
    applyKiroOmaHooksAgent(home, oma);
    const kiro = JSON.parse(
      readFileSync(join(home, ".kiro", "agents", "oma-hooks.json"), "utf8"),
    );
    expect(slash(kiro.hooks.userPromptSubmit[0].command)).toContain(
      slash(quotedSharedWrapper),
    );
    expect(existsSync(join(home, ".kiro", "hooks", "oma-hook.sh"))).toBe(false);
    vi.stubEnv("KIMI_CODE_HOME", join(home, ".kimi-code"));
    mkdirSync(join(home, ".kimi-code"));
    expect(installKimiHooks(oma).installed).toBe(true);
    expect(existsSync(join(home, ".kimi-code", "hooks", "oma-hook.sh"))).toBe(
      false,
    );
    const kimiConfig = parseToml(
      readFileSync(join(home, ".kimi-code", "config.toml"), "utf8"),
    ) as { hooks: Array<{ command: string }> };
    expect(slash(kimiConfig.hooks[0]?.command ?? "")).toContain(
      slash(quotedSharedWrapper),
    );
    expect(existsSync(join(oma, ".codex"))).toBe(false);
  });

  it("projects the bridges of pi and opencode into their native global locations", () => {
    installPiExtension(oma, home);
    installOpencodePlugin(oma, home);
    registerOpencodePlugin(home);
    for (const bridge of [
      join(home, ".pi", "agent", "extensions", "oma", "index.ts"),
      join(home, ".config", "opencode", "plugins", "oma", "oma.ts"),
    ]) {
      expect(readFileSync(bridge, "utf8")).toContain(
        `const OMA_HOME = ${JSON.stringify(oma)};`,
      );
    }
    expect(
      existsSync(join(home, ".config", "opencode", "opencode.jsonc")),
    ).toBe(true);
    expect(existsSync(join(oma, ".pi"))).toBe(false);
    expect(existsSync(join(oma, ".config"))).toBe(false);
  });

  it("follows the variables of pi, OpenCode, Kilo and Kiro to other folders", () => {
    cpSync(
      join(repository, ".agents", "agents"),
      join(oma, ".agents", "agents"),
      { recursive: true },
    );
    const other = join(root, "other folders");
    vi.stubEnv("PI_CODING_AGENT_DIR", join(other, "pi"));
    vi.stubEnv("XDG_CONFIG_HOME", join(other, "config"));
    vi.stubEnv("KIRO_HOME", join(other, "kiro"));

    installPiExtension(oma, home);
    for (const host of ["opencode", "kilo"] as const) {
      installOpencodePlugin(oma, home, host);
      registerOpencodePlugin(home, host);
      installVendorAgents(oma, home, host);
    }
    applyKiroOmaHooksAgent(home);
    installVendorAgents(oma, home, "kiro");

    const files = [
      "pi/extensions/oma/index.ts",
      "config/opencode/opencode.jsonc",
      "config/opencode/plugins/oma/oma.ts",
      "config/opencode/agents/backend-engineer.md",
      "config/kilo/kilo.jsonc",
      "config/kilo/plugins/oma/oma.ts",
      "config/kilo/agents/backend-engineer.md",
      "kiro/settings/cli.json",
      "kiro/agents/oma-hooks.json",
      "kiro/agents/backend-engineer.md",
    ];
    expect(files.filter((file) => !existsSync(join(other, file)))).toEqual([]);
    expect(readdirSync(home)).toEqual([]);
  });

  it("binds agent definitions while leaving plan, result and state output in the project", () => {
    const body =
      "Read .agents/skills/oma-pm/SKILL.md and .agents/rules/backend.md. Write .agents/results/plan-session.json, .agents/results/architecture/adr.md and .agents/state/progress.json.";
    const definition = {
      agentKey: "pm-planner",
      entry: "pm-planner.md",
      frontmatter: { name: "pm-planner", skills: ["oma-pm"] },
      body,
    };
    const variant: AgentVariant = {
      vendor: "codex",
      destDir: ".codex/agents",
      modelDefault: "gpt-6",
      toolsDefault: [],
      agents: {},
    };
    const definitions = join(oma, ".agents");
    const agents = join(definitions, "agents");
    mkdirSync(join(agents, "variants"), { recursive: true });
    writeFileSync(
      join(agents, definition.entry),
      `---\nname: pm-planner\nskills: [oma-pm]\n---\n${definition.body}`,
    );
    for (const vendor of ["codex", "claude"]) {
      writeFileSync(
        join(agents, "variants", `${vendor}.json`),
        JSON.stringify({
          ...variant,
          vendor,
          destDir: `.${vendor}/agents`,
          agents: { "pm-planner": {} },
        }),
      );
      expect(installVendorAgents(oma, home, vendor)).toBe(1);
    }
    const codex = readFileSync(
      join(home, ".codex", "agents", "pm-planner.toml"),
      "utf8",
    );
    const markdown = readFileSync(
      join(home, ".claude", "agents", "pm-planner.md"),
      "utf8",
    );
    for (const content of [codex, markdown]) {
      expect(content).toContain(`${definitions}/skills/oma-pm/SKILL.md`);
      expect(content).toContain(`${definitions}/rules/backend.md`);
      expect(content).toContain(".agents/results/plan-session.json");
      expect(content).toContain(".agents/results/architecture/adr.md");
      expect(content).toContain(".agents/state/progress.json");
      expect(content).not.toContain(`${definitions}/results/`);
      expect(content).not.toContain(`${definitions}/state/`);
    }
  });

  it("exports rules from H and leaves their project output references local", () => {
    const rules = join(oma, ".agents", "rules");
    mkdirSync(rules);
    writeFileSync(
      join(rules, "backend.md"),
      "---\ndescription: Backend\nalwaysApply: true\n---\nRead .agents/skills/oma-backend/SKILL.md. Write .agents/results/review.md and .agents/state/progress.json.\n",
    );
    applyCursorRules(home, oma);
    generateClaudeRules(home, oma);
    mergeRulesIndexForVendor(home, "codex", [], oma);
    for (const file of [
      join(home, ".cursor", "rules", "backend.mdc"),
      join(home, ".claude", "rules", "backend.md"),
    ]) {
      const content = readFileSync(file, "utf8");
      expect(slash(content)).toContain(
        slash(join(oma, ".agents", "skills", "oma-backend", "SKILL.md")),
      );
      expect(content).toContain(".agents/results/review.md");
      expect(content).toContain(".agents/state/progress.json");
    }
    expect(slash(readFileSync(join(home, "AGENTS.md"), "utf8"))).toContain(
      slash(join(oma, ".agents", "rules", "backend.md")),
    );
  });
});
