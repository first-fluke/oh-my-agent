import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { prepareAgentDispatch } from "./prepared-agent-dispatch.js";

describe("prepareAgentDispatch — OpenCode primary wrapper (#583)", () => {
  let workspace: string;
  beforeEach(() => {
    workspace = mkdtempSync(join(tmpdir(), "oma-opencode-wrapper-"));
    mkdirSync(join(workspace, ".agents"));
    writeFileSync(
      join(workspace, ".agents", "oma-config.yaml"),
      "language: en\nmodel_preset: auto\n",
    );
    vi.spyOn(process, "cwd").mockReturnValue(workspace);
    vi.stubEnv("OMA_RUNTIME_VENDOR", "claude");
  });
  afterEach(() => {
    vi.restoreAllMocks();
    vi.unstubAllEnvs();
    rmSync(workspace, { recursive: true, force: true });
  });

  const prepare = (vendor: string, model?: string) =>
    prepareAgentDispatch({
      agentId: "qa-reviewer",
      vendor,
      vendorConfig: {},
      promptFlag: null,
      promptContent: "review it",
      sessionId: "sess-1",
      workspace,
      model,
    });

  it.each([
    ["opencode", ".opencode"],
    ["kilo", ".kilo"],
  ])("runs %s through a primary agent that delegates", (vendor, dir) => {
    const { dispatch, opencodeWrapper, cleanup } = prepare(
      vendor,
      "some/model",
    );
    const file = join(
      workspace,
      dir,
      "agents",
      "oma-spawn-qa-reviewer-sess-1.md",
    );
    const { args } = dispatch.invocation;
    expect(args[args.indexOf("--agent") + 1]).toBe(opencodeWrapper?.name);
    expect(args.at(-1)).toBe("review it");
    const content = readFileSync(file, "utf8");
    expect(content).toContain("mode: primary\nmodel: some/model\n---");
    expect(content).toContain('subagent_type: "qa-reviewer"');

    cleanup();
    expect(existsSync(file)).toBe(false);
    expect(cleanup).not.toThrow();
  });

  it("pins no model when the launch has none", () => {
    const { opencodeWrapper } = prepare("opencode");
    expect(readFileSync(opencodeWrapper?.file ?? "", "utf8")).not.toContain(
      "model:",
    );
  });

  it("writes no wrapper for other CLIs", () => {
    expect(prepare("grok").opencodeWrapper).toBeUndefined();
  });
});
