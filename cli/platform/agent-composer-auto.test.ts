import {
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { installVendorAgents } from "./agent-composer.js";

describe("native agent configuration with auto", () => {
  let source: string;
  let target: string;
  beforeEach(() => {
    source = mkdtempSync(join(tmpdir(), "oma-auto-source-"));
    target = mkdtempSync(join(tmpdir(), "oma-auto-target-"));
    mkdirSync(join(source, ".agents", "agents", "variants"), {
      recursive: true,
    });
    mkdirSync(join(target, ".agents"));
    writeFileSync(
      join(source, ".agents", "oma-config.yaml"),
      "model_preset: antigravity\n",
    );
    writeFileSync(
      join(source, ".agents", "agents", "backend-engineer.md"),
      "---\nname: backend-engineer\ndescription: Backend work\n---\nImplement the assigned backend task.\n",
    );
    writeFileSync(
      join(source, ".agents", "agents", "variants", "codex.json"),
      JSON.stringify({
        vendor: "codex",
        destDir: ".codex/agents",
        modelDefault: "vendor-model",
        effortDefault: "medium",
        toolsDefault: [],
        protocolPath:
          ".agents/skills/_shared/runtime/execution-protocols/codex.md",
        agents: {},
      }),
    );
  });
  afterEach(() => {
    rmSync(source, { recursive: true, force: true });
    rmSync(target, { recursive: true, force: true });
  });

  function generate(config: string): { installed: number; output: string } {
    writeFileSync(join(target, ".agents", "oma-config.yaml"), config);
    const installed = installVendorAgents(source, target, "codex");
    const output = readFileSync(
      join(target, ".codex", "agents", "backend-engineer.toml"),
      "utf8",
    );
    return { installed, output };
  }

  it("keeps vendor agent definitions when no model is explicitly overridden", () => {
    const { installed, output } = generate("model_preset: auto\n");
    expect(installed).toBe(1);
    expect(output).toContain('model = "vendor-model"');
    expect(output).toContain('model_reasoning_effort = "medium"');
  });

  it("applies the installed project's same-vendor override over native defaults", () => {
    const { installed, output } = generate(
      "model_preset: auto\nagents:\n  backend:\n    model: openai/gpt-5.5\n    effort: high\n",
    );
    expect(installed).toBe(1);
    expect(output).toContain('model = "gpt-5.5"');
    expect(output).toContain('model_reasoning_effort = "high"');
  });

  it("keeps cross-vendor model overrides out of incompatible native files", () => {
    const { installed, output } = generate(
      "model_preset: auto\nagents:\n  backend:\n    model: anthropic/claude-sonnet-4-6\n",
    );
    expect(installed).toBe(1);
    expect(output).toContain('model = "vendor-model"');
    expect(output).not.toContain("claude-sonnet");
  });
});

describe("native agent configuration with a pinned preset", () => {
  let source: string;
  let target: string;
  beforeEach(() => {
    source = mkdtempSync(join(tmpdir(), "oma-preset-source-"));
    target = mkdtempSync(join(tmpdir(), "oma-preset-target-"));
    const agents = join(source, ".agents", "agents");
    mkdirSync(join(agents, "variants"), { recursive: true });
    mkdirSync(join(target, ".agents"));
    writeFileSync(
      join(source, ".agents", "oma-config.yaml"),
      "model_preset: auto\n",
    );
    for (const [name, role] of [
      ["backend-engineer", "Backend work"],
      ["architecture-reviewer", "Architecture review"],
    ]) {
      writeFileSync(
        join(agents, `${name}.md`),
        `---\nname: ${name}\ndescription: ${role}\n---\nDo the assigned task.\n`,
      );
    }
    writeFileSync(
      join(agents, "variants", "codex.json"),
      JSON.stringify({
        vendor: "codex",
        destDir: ".codex/agents",
        modelDefault: "inherit",
        effortDefault: "medium",
        toolsDefault: [],
        agents: {},
      }),
    );
    writeFileSync(
      join(agents, "variants", "claude.json"),
      JSON.stringify({
        vendor: "claude",
        destDir: ".claude/agents",
        modelDefault: "sonnet",
        toolsDefault: [],
        agents: {},
      }),
    );
  });
  afterEach(() => {
    rmSync(source, { recursive: true, force: true });
    rmSync(target, { recursive: true, force: true });
  });

  function generate(
    config: string,
    vendor: "codex" | "claude",
    file: string,
  ): { installed: number; output: string } {
    writeFileSync(join(target, ".agents", "oma-config.yaml"), config);
    const installed = installVendorAgents(source, target, vendor);
    const output = readFileSync(
      join(target, `.${vendor}`, "agents", file),
      "utf8",
    );
    return { installed, output };
  }

  it("pins the preset's routed Codex model and effort instead of the variant default", () => {
    const { installed, output } = generate(
      "model_preset: codex\n",
      "codex",
      "backend-engineer.toml",
    );
    expect(installed).toBe(2);
    expect(output).toContain('model = "gpt-6.1-terra"');
    expect(output).toContain('model_reasoning_effort = "high"');
  });

  it("applies an agents override on top of the preset", () => {
    const { installed, output } = generate(
      "model_preset: codex\nagents:\n  backend:\n    model: openai/gpt-6-luna\n    effort: low\n",
      "codex",
      "backend-engineer.toml",
    );
    expect(installed).toBe(2);
    expect(output).toContain('model = "gpt-6-luna"');
    expect(output).toContain('model_reasoning_effort = "low"');
  });

  it("inherits the parent model for a role the preset routes to another vendor", () => {
    const { installed, output } = generate(
      "model_preset: mixed\n",
      "codex",
      "architecture-reviewer.toml",
    );
    expect(installed).toBe(2);
    expect(output).not.toMatch(/^model = /m);
  });

  it("pins the preset's Claude model per role", () => {
    const { installed, output } = generate(
      "model_preset: claude\n",
      "claude",
      "architecture-reviewer.md",
    );
    expect(installed).toBe(2);
    expect(output).toMatch(/^model: claude-opus-5-6$/m);
  });

  it("leaves the effort of a role out of its Claude file and says who reads it", () => {
    const warn = vi.spyOn(console, "warn").mockImplementation(() => {});
    const { output } = generate(
      "model_preset: auto\nagents:\n  default:\n    effort: low\n  backend:\n    model: anthropic/claude-opus-5-6\n    effort: xhigh\n",
      "claude",
      "backend-engineer.md",
    );
    expect(output).toMatch(/^model: claude-opus-5-6$/m);
    expect(output).not.toMatch(/^effort:/m);
    expect(
      warn.mock.calls.map(String).filter((line) => line.includes("effort")),
    ).toEqual([
      expect.stringContaining("backend-engineer: `effort` is not written"),
    ]);
    warn.mockRestore();
  });

  describe("with the shipped claude.json", () => {
    beforeEach(() => {
      writeFileSync(
        join(source, ".agents", "agents", "variants", "claude.json"),
        readFileSync(
          new URL("../../.agents/agents/variants/claude.json", import.meta.url),
        ),
      );
    });

    it("leaves the Claude agents on the session's model with auto", () => {
      for (const file of ["backend-engineer.md", "architecture-reviewer.md"]) {
        const { output } = generate("model_preset: auto\n", "claude", file);
        expect(output).toMatch(/^model: inherit$/m);
      }
    });

    it("replaces a model that an earlier install pinned", () => {
      const file = join(target, ".claude", "agents", "backend-engineer.md");
      mkdirSync(join(target, ".claude", "agents"), { recursive: true });
      writeFileSync(file, "---\nmodel: sonnet\n---\nOld.\n");
      const { output } = generate(
        "model_preset: auto\n",
        "claude",
        "backend-engineer.md",
      );
      expect(output).toMatch(/^model: inherit$/m);
    });

    it("still pins the fixed claude preset", () => {
      const { output } = generate(
        "model_preset: claude\n",
        "claude",
        "backend-engineer.md",
      );
      expect(output).toMatch(/^model: claude-sonnet-5-6$/m);
    });

    it("still applies an agents override with auto", () => {
      const { output } = generate(
        "model_preset: auto\nagents:\n  backend:\n    model: anthropic/claude-sonnet-5-5\n",
        "claude",
        "backend-engineer.md",
      );
      expect(output).toMatch(/^model: claude-sonnet-5-5$/m);
    });
  });

  it("inherits the parent model when the preset cannot be resolved", () => {
    const { installed, output } = generate(
      "model_preset: missing-preset\n",
      "codex",
      "backend-engineer.toml",
    );
    expect(installed).toBe(2);
    expect(output).not.toMatch(/^model = /m);
  });
});
