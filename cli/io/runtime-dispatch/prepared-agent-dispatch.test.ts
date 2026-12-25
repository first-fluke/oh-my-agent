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
import { reviewerLaunch } from "./reviewer-launch.js";

// Its own tests say what each CLI gets.
vi.mock("./reviewer-launch.js", async (original) => ({
  ...(await original<typeof import("./reviewer-launch.js")>()),
  reviewerLaunch: vi.fn(() => ({
    args: ["--change-nothing"],
    env: { REVIEWER: "1" },
  })),
}));

describe("prepareAgentDispatch", () => {
  let workspace: string;
  beforeEach(() => {
    vi.clearAllMocks();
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

  const prepare = (
    vendor: string,
    options: Partial<Parameters<typeof prepareAgentDispatch>[0]> = {},
  ) =>
    prepareAgentDispatch({
      agentId: "qa-reviewer",
      vendor,
      vendorConfig: {},
      promptFlag: null,
      promptContent: "review it",
      sessionId: "sess-1",
      workspace,
      ...options,
    });

  it.each([
    ["opencode", ".opencode"],
    ["kilo", ".kilo"],
  ])("runs %s through a primary agent that delegates", (vendor, dir) => {
    const { dispatch, opencodeWrapper, cleanup } = prepare(vendor, {
      model: "some/model",
    });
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

  it.each(["codex", "claude", "qwen", "grok"])(
    "starts a read-only %s with the options of a reviewer",
    (vendor) => {
      const { invocation } = prepare(vendor, { readOnly: true }).dispatch;

      expect(reviewerLaunch).toHaveBeenCalledWith(vendor, vendor, workspace);
      expect(invocation.args).toContain("--change-nothing");
      expect(invocation.env).toMatchObject({ REVIEWER: "1" });
      expect(prepare(vendor).dispatch.invocation.args).not.toContain(
        "--change-nothing",
      );
    },
  );

  it("takes the read_only_flag that the user has configured", () => {
    const { invocation } = prepare("claude", {
      readOnly: true,
      vendorConfig: { read_only_flag: "--permission-mode plan" },
    }).dispatch;

    expect(invocation.args.join(" ")).toContain("--permission-mode plan");
    expect(reviewerLaunch).not.toHaveBeenCalled();
  });

  it("refuses a CLI that has no read-only mode", () => {
    expect(() => prepare("kilo", { readOnly: true })).toThrow(
      "read-only mode for vendor 'kilo'",
    );
  });
});
