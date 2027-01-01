/**
 * Regression tests for buildExternalInvocation — cursor read-only bypass fix.
 *
 * Coverage:
 * (a) cursor + readOnly:true + no restriction flag → rejects
 * (b) cursor + readOnly:true + read_only_flag defined → appends it
 * (c) cursor + readOnly:true + NO read_only_flag → rejects before dispatch
 * (d) cursor + readOnly:false (default) → --yolo present (back-compat)
 * (e) cursor + readOnly:false + custom auto_approve_flag → custom flag present
 * (f) table-driven: kiro/grok/codex/claude/gemini external with readOnly:true each suppress auto-approve
 */
import { afterEach, describe, expect, it, vi } from "vitest";
import type { VendorConfig } from "../../platform/agent-config.js";
import {
  buildExternalInvocation,
  buildNativeInvocation,
  type InvocationOptions,
  isSafeIsolationEnvKey,
} from "./invocations.js";

const programs = vi.hoisted(() => ({ missing: [] as string[] }));

vi.mock("../../utils/find-executable.js", async (original) => ({
  ...(await original<typeof import("../../utils/find-executable.js")>()),
  findExecutable: (name: string) =>
    programs.missing.includes(name) ? undefined : `/usr/bin/${name}`,
}));

// Base cursor vendorConfig used across tests
const cursorConfig = (): VendorConfig => ({
  command: "cursor",
  auto_approve_flag: undefined,
  read_only_flag: undefined,
  model_flag: "--model",
  default_model: "gpt-4o",
  output_format_flag: undefined,
  output_format: undefined,
  subcommand: undefined,
  isolation_flags: undefined,
  isolation_env: undefined,
  prompt_flag: undefined,
});

describe("buildExternalInvocation — cursor read-only bypass regression", () => {
  afterEach(() => {
    vi.restoreAllMocks();
  });

  // -------------------------------------------------------------------------
  // (a) cursor + readOnly:true + no restriction flag → reject
  // -------------------------------------------------------------------------
  it("cursor readOnly:true: rejects when no read_only_flag is defined", () => {
    const cfg = cursorConfig();
    expect(() =>
      buildExternalInvocation("cursor", cfg, null, "do work", undefined, {
        readOnly: true,
      }),
    ).toThrow(/cursor.*read-only|read-only.*cursor/i);
  });

  // -------------------------------------------------------------------------
  // (b) cursor + readOnly:true + read_only_flag defined → appends it
  // -------------------------------------------------------------------------
  it("cursor readOnly:true: appends read_only_flag when defined", () => {
    const cfg: VendorConfig = {
      ...cursorConfig(),
      read_only_flag: "--read-only-mode",
    };
    const inv = buildExternalInvocation(
      "cursor",
      cfg,
      null,
      "do work",
      undefined,
      {
        readOnly: true,
      },
    );
    expect(inv.args).toContain("--read-only-mode");
    expect(inv.args).not.toContain("--yolo");
  });

  // -------------------------------------------------------------------------
  // (c) cursor + readOnly:true + NO read_only_flag → reject
  // -------------------------------------------------------------------------
  it("cursor readOnly:true + no read_only_flag: rejects unsupported read-only dispatch", () => {
    const cfg = cursorConfig(); // no read_only_flag
    expect(() =>
      buildExternalInvocation("cursor", cfg, null, "analyze", undefined, {
        readOnly: true,
      }),
    ).toThrow(/cursor.*read-only|read-only.*cursor/i);
  });

  // -------------------------------------------------------------------------
  // (d) cursor + readOnly:false (default) → --yolo present (back-compat)
  // -------------------------------------------------------------------------
  it("cursor readOnly:false (default): --yolo is appended when no auto_approve_flag", () => {
    const cfg = cursorConfig();
    const inv = buildExternalInvocation(
      "cursor",
      cfg,
      null,
      "build it",
      undefined,
      {
        readOnly: false,
      },
    );
    expect(inv.args).toContain("--yolo");
  });

  // -------------------------------------------------------------------------
  // (e) cursor + readOnly:false + custom auto_approve_flag → custom flag, no --yolo
  // -------------------------------------------------------------------------
  it("cursor readOnly:false + custom auto_approve_flag: uses custom flag, not --yolo", () => {
    const cfg: VendorConfig = {
      ...cursorConfig(),
      auto_approve_flag: "--force",
    };
    const inv = buildExternalInvocation("cursor", cfg, null, "run", undefined, {
      readOnly: false,
    });
    expect(inv.args).toContain("--force");
    expect(inv.args).not.toContain("--yolo");
  });

  // -------------------------------------------------------------------------
  // (f) cursor + readOnly:true + custom auto_approve_flag → auto_approve suppressed
  // -------------------------------------------------------------------------
  it("cursor readOnly:true + custom auto_approve_flag: auto_approve suppressed, read_only_flag used", () => {
    const cfg: VendorConfig = {
      ...cursorConfig(),
      auto_approve_flag: "--force",
      read_only_flag: "--safe-mode",
    };
    const inv = buildExternalInvocation(
      "cursor",
      cfg,
      null,
      "read only work",
      undefined,
      {
        readOnly: true,
      },
    );
    expect(inv.args).not.toContain("--force");
    expect(inv.args).not.toContain("--yolo");
    expect(inv.args).toContain("--safe-mode");
  });
});

describe("buildExternalInvocation — table-driven: all external vendors suppress auto-approve under readOnly", () => {
  afterEach(() => {
    vi.restoreAllMocks();
  });

  const vendors: Array<{
    vendor: string;
    autoApproveFlag: string;
    readOnlyFlag?: string;
    promptFlag: string | null;
    extraConfig?: Partial<VendorConfig>;
  }> = [
    {
      vendor: "cursor",
      autoApproveFlag: "--yolo",
      readOnlyFlag: "--cursor-ro",
      promptFlag: null,
    },
    {
      vendor: "kiro",
      autoApproveFlag: "--trust-all-tools",
      readOnlyFlag: "--kiro-ro",
      promptFlag: null,
    },
    {
      vendor: "grok",
      autoApproveFlag: "--yolo",
      readOnlyFlag: "--grok-ro",
      promptFlag: "-p",
    },
    {
      vendor: "gemini",
      autoApproveFlag: "--approval-mode=yolo",
      readOnlyFlag: "--gemini-ro",
      promptFlag: "-p",
    },
    {
      vendor: "codex",
      autoApproveFlag: "--full-auto",
      readOnlyFlag: "--sandbox read-only",
      promptFlag: null,
      extraConfig: { subcommand: "exec" },
    },
  ];

  for (const {
    vendor,
    autoApproveFlag,
    readOnlyFlag,
    promptFlag,
    extraConfig,
  } of vendors) {
    it(`${vendor}: readOnly:true suppresses auto-approve flag '${autoApproveFlag}'`, () => {
      const warnSpy = vi.spyOn(console, "warn").mockImplementation(() => {});
      const cfg: VendorConfig = {
        command: vendor === "kiro" ? "kiro-cli" : vendor,
        auto_approve_flag: autoApproveFlag,
        read_only_flag: readOnlyFlag,
        model_flag: undefined,
        default_model: undefined,
        output_format_flag: undefined,
        output_format: undefined,
        subcommand: undefined,
        isolation_flags: undefined,
        isolation_env: undefined,
        prompt_flag: undefined,
        ...extraConfig,
      };
      const opts: InvocationOptions = { readOnly: true };
      const inv = buildExternalInvocation(
        vendor,
        cfg,
        promptFlag,
        "task prompt",
        undefined,
        opts,
      );

      // auto-approve must be absent
      expect(inv.args).not.toContain(autoApproveFlag);
      // For --approval-mode=yolo style flags that aren't split, check full string
      const argsStr = inv.args.join(" ");
      expect(argsStr).not.toContain(autoApproveFlag);

      warnSpy.mockRestore();
    });
  }

  it.each<{
    vendor: string;
    promptFlag: string | null;
    expectedAutoApprove: string;
    extraConfig?: Partial<VendorConfig>;
  }>([
    { vendor: "cursor", promptFlag: null, expectedAutoApprove: "--yolo" },
    {
      vendor: "kiro",
      promptFlag: null,
      expectedAutoApprove: "--trust-all-tools",
    },
    { vendor: "grok", promptFlag: "-p", expectedAutoApprove: "--yolo" },
  ])(
    "external $vendor: readOnly:false emits auto-approve flags (back-compat)",
    ({ vendor, promptFlag, expectedAutoApprove, extraConfig }) => {
      const cfg: VendorConfig = {
        command: vendor === "kiro" ? "kiro-cli" : vendor,
        auto_approve_flag: undefined,
        read_only_flag: undefined,
        model_flag: undefined,
        default_model: undefined,
        output_format_flag: undefined,
        output_format: undefined,
        subcommand: undefined,
        isolation_flags: undefined,
        isolation_env: undefined,
        prompt_flag: undefined,
        ...extraConfig,
      };
      const inv = buildExternalInvocation(
        vendor,
        cfg,
        promptFlag,
        "do work",
        undefined,
        {
          readOnly: false,
        },
      );
      expect(inv.args).toContain(expectedAutoApprove);
    },
  );
});

describe("buildExternalInvocation — opencode", () => {
  afterEach(() => {
    vi.restoreAllMocks();
  });

  const opencodeConfig = (): VendorConfig => ({
    command: "opencode",
    auto_approve_flag: undefined,
    read_only_flag: undefined,
    model_flag: "-m",
    default_model: "opencode-go/deepseek-v4-flash",
    output_format_flag: undefined,
    output_format: undefined,
    subcommand: undefined,
    isolation_flags: undefined,
    isolation_env: undefined,
    prompt_flag: undefined,
  });

  it("opencode: args start with ['run', '-m', ...]", () => {
    const cfg = opencodeConfig();
    const inv = buildExternalInvocation(
      "opencode",
      cfg,
      null,
      "my prompt",
      "pm",
    );
    expect(inv.command).toBe("opencode");
    expect(inv.args[0]).toBe("run");
    expect(inv.args[1]).toBe("-m");
    expect(inv.args[2]).toBe("opencode-go/deepseek-v4-flash");
  });

  it("opencode: prompt is the LAST positional arg and -p is never used as prompt flag", () => {
    const cfg = opencodeConfig();
    const inv = buildExternalInvocation(
      "opencode",
      cfg,
      null,
      "my prompt",
      "pm",
    );
    // Prompt must be last
    expect(inv.args[inv.args.length - 1]).toBe("my prompt");
    // -p must never appear (it means --password in opencode)
    expect(inv.args).not.toContain("-p");
  });

  it("opencode: --agent and --dir are included when agentId is provided", () => {
    const cfg = opencodeConfig();
    const inv = buildExternalInvocation(
      "opencode",
      cfg,
      null,
      "my prompt",
      "pm",
    );
    const agentIdx = inv.args.indexOf("--agent");
    expect(agentIdx).toBeGreaterThan(-1);
    expect(inv.args[agentIdx + 1]).toBe("pm");
    expect(inv.args).toContain("--dir");
  });

  it("opencode: targets the requested workspace instead of the parent cwd", () => {
    const workspace = "/separate/worktree";
    const inv = buildExternalInvocation(
      "opencode",
      opencodeConfig(),
      null,
      "my prompt",
      "pm",
      { workspace },
    );
    expect(inv.args[inv.args.indexOf("--dir") + 1]).toBe(workspace);
  });

  it("opencode: --dangerously-skip-permissions present when readOnly:false", () => {
    const cfg = opencodeConfig();
    const inv = buildExternalInvocation(
      "opencode",
      cfg,
      null,
      "my prompt",
      "pm",
      { readOnly: false },
    );
    expect(inv.args).toContain("--dangerously-skip-permissions");
  });

  it("opencode: readOnly:true rejects when no read_only_flag is defined", () => {
    const cfg = opencodeConfig();
    expect(() =>
      buildExternalInvocation("opencode", cfg, null, "my prompt", "pm", {
        readOnly: true,
      }),
    ).toThrow(/opencode.*read-only|read-only.*opencode/i);
  });

  it("opencode: readOnly:true + read_only_flag defined → appends it", () => {
    const cfg: VendorConfig = {
      ...opencodeConfig(),
      read_only_flag: "--read-only-mode",
    };
    const inv = buildExternalInvocation(
      "opencode",
      cfg,
      null,
      "my prompt",
      "pm",
      { readOnly: true },
    );
    expect(inv.args).not.toContain("--dangerously-skip-permissions");
    expect(inv.args).toContain("--read-only-mode");
  });

  it("opencode: readOnly:true + no read_only_flag → rejects unsupported read-only dispatch", () => {
    const cfg = opencodeConfig(); // no read_only_flag
    expect(() =>
      buildExternalInvocation("opencode", cfg, null, "my prompt", "pm", {
        readOnly: true,
      }),
    ).toThrow(/opencode.*read-only|read-only.*opencode/i);
  });

  it("opencode: --agent is omitted when agentId is not provided", () => {
    const cfg = opencodeConfig();
    const inv = buildExternalInvocation(
      "opencode",
      cfg,
      null,
      "my prompt",
      undefined,
    );
    expect(inv.args).not.toContain("--agent");
  });

  it("opencode: uses vendorConfig.command when set", () => {
    const cfg: VendorConfig = { ...opencodeConfig(), command: "opencode-dev" };
    const inv = buildExternalInvocation("opencode", cfg, null, "my prompt");
    expect(inv.command).toBe("opencode-dev");
  });

  it("opencode: model slug passes through opaquely", () => {
    const cfg: VendorConfig = {
      ...opencodeConfig(),
      default_model: "opencode-go/deepseek-v4-flash",
    };
    const inv = buildExternalInvocation("opencode", cfg, null, "my prompt");
    const mIdx = inv.args.indexOf("-m");
    expect(inv.args[mIdx + 1]).toBe("opencode-go/deepseek-v4-flash");
  });
});

describe("buildExternalInvocation — kilo (opencode family)", () => {
  it("builds `kilo run -m <model> --agent <id> --dir <ws> --auto <prompt>`", () => {
    const inv = buildExternalInvocation(
      "kilo",
      { default_model: "kilo/~anthropic/claude-sonnet-latest" },
      null,
      "my prompt",
      "pm",
      { workspace: "/separate/worktree" },
    );
    expect(inv.command).toBe("kilo");
    expect(inv.args).toEqual([
      "run",
      "-m",
      "kilo/~anthropic/claude-sonnet-latest",
      "--agent",
      "pm",
      "--dir",
      "/separate/worktree",
      "--auto",
      "my prompt",
    ]);
    // kilo run has no --dangerously-skip-permissions, and -p is --password.
    expect(inv.args).not.toContain("--dangerously-skip-permissions");
    expect(inv.args).not.toContain("-p");
  });

  it("honors vendorConfig.command and omits --agent without an agent id", () => {
    const inv = buildExternalInvocation(
      "kilo",
      { command: "kilocode" },
      null,
      "my prompt",
    );
    expect(inv.command).toBe("kilocode");
    expect(inv.args).not.toContain("--agent");
    expect(inv.args.at(-1)).toBe("my prompt");
  });

  it("readOnly requires an explicit read_only_flag and drops --auto", () => {
    expect(() =>
      buildExternalInvocation("kilo", {}, null, "my prompt", "pm", {
        readOnly: true,
      }),
    ).toThrow(/kilo.*read-only|read-only.*kilo/i);
    const inv = buildExternalInvocation(
      "kilo",
      { read_only_flag: "--agent plan" },
      null,
      "my prompt",
      undefined,
      { readOnly: true },
    );
    expect(inv.args).not.toContain("--auto");
    expect(inv.args).toContain("plan");
  });
});

describe("buildExternalInvocation — cursor regression (byte-identical check)", () => {
  afterEach(() => {
    vi.restoreAllMocks();
  });

  it("cursor readOnly:false: produces ['agent','-p','--yolo','--trust', prompt] with default config", () => {
    const cfg: VendorConfig = {
      command: "cursor",
      auto_approve_flag: undefined,
      read_only_flag: undefined,
      model_flag: undefined,
      default_model: undefined,
      output_format_flag: undefined,
      output_format: undefined,
      subcommand: undefined,
      isolation_flags: undefined,
      isolation_env: undefined,
      prompt_flag: undefined,
    };
    const inv = buildExternalInvocation(
      "cursor",
      cfg,
      null,
      "do work",
      undefined,
      { readOnly: false },
    );
    expect(inv.command).toBe("cursor");
    expect(inv.args).toEqual(["agent", "-p", "--yolo", "--trust", "do work"]);
  });
});

describe("Cursor's CLI without the editor", () => {
  afterEach(() => {
    programs.missing = [];
  });

  it.each([
    [
      "another host",
      () => buildExternalInvocation("cursor", cursorConfig(), null, "do work"),
    ],
    [
      "Cursor",
      () =>
        buildNativeInvocation("cursor", "backend", "do work", cursorConfig()),
    ],
  ])("starts `cursor-agent -p` from %s", (_host, build) => {
    programs.missing = ["cursor"];
    const { command, args } = build();
    expect(command).toBe("cursor-agent");
    expect(args[0]).toBe("-p");
    expect(args).not.toContain("agent");
  });
});

describe("isolation_env hardening", () => {
  it("applies a safe isolation_env key with $$ pid substitution", () => {
    // gemini takes the generic build path, which is where isolation_env applies.
    const cfg = { ...cursorConfig(), isolation_env: "OMA_SANDBOX_ID=run-$$" };
    const inv = buildExternalInvocation("gemini", cfg, null, "task");
    expect(inv.env.OMA_SANDBOX_ID).toBe(`run-${process.pid}`);
  });

  it("refuses loader-hijack env keys from config", () => {
    const warn = vi.spyOn(console, "warn").mockImplementation(() => {});
    try {
      for (const dangerous of [
        "LD_PRELOAD=/tmp/evil.so",
        "DYLD_INSERT_LIBRARIES=/tmp/evil.dylib",
        "PATH=/evil/bin",
        "NODE_OPTIONS=--require /tmp/evil.js",
        "PYTHONPATH=/tmp/evil",
      ]) {
        const key = dangerous.split("=")[0] as string;
        const before = process.env[key];
        const cfg = { ...cursorConfig(), isolation_env: dangerous };
        const inv = buildExternalInvocation("gemini", cfg, null, "task");
        expect(inv.env[key]).toBe(before);
      }
      expect(warn).toHaveBeenCalled();
    } finally {
      warn.mockRestore();
    }
  });

  it("isSafeIsolationEnvKey accepts benign keys and rejects malformed ones", () => {
    expect(isSafeIsolationEnvKey("OMA_SESSION_ID")).toBe(true);
    expect(isSafeIsolationEnvKey("ld_preload")).toBe(false);
    expect(isSafeIsolationEnvKey("1BAD")).toBe(false);
    expect(isSafeIsolationEnvKey("BAD-KEY")).toBe(false);
  });
});

describe("buildExternalInvocation — kimi", () => {
  afterEach(() => {
    vi.restoreAllMocks();
  });

  const kimiConfig = (extra: Partial<VendorConfig> = {}): VendorConfig => ({
    command: "kimi",
    auto_approve_flag: undefined,
    read_only_flag: undefined,
    model_flag: undefined,
    default_model: undefined,
    output_format_flag: undefined,
    output_format: undefined,
    subcommand: undefined,
    isolation_flags: undefined,
    isolation_env: undefined,
    prompt_flag: undefined,
    ...extra,
  });

  it("dispatches `kimi -p <prompt>` and NEVER appends --yolo/--auto (mutually exclusive with -p)", () => {
    const inv = buildExternalInvocation("kimi", kimiConfig(), "-p", "do work");
    expect(inv.command).toBe("kimi");
    expect(inv.args).toEqual(["-p", "do work"]);
    expect(inv.args).not.toContain("--yolo");
    expect(inv.args).not.toContain("--auto");
  });

  it("prepends the model flag before -p when configured", () => {
    const inv = buildExternalInvocation(
      "kimi",
      kimiConfig({ model_flag: "--model", default_model: "kimi-for-coding" }),
      "-p",
      "do work",
    );
    expect(inv.args).toEqual(["--model", "kimi-for-coding", "-p", "do work"]);
  });

  it("readOnly:true with no read_only_flag rejects unsupported read-only dispatch", () => {
    expect(() =>
      buildExternalInvocation(
        "kimi",
        kimiConfig(),
        "-p",
        "do work",
        undefined,
        { readOnly: true },
      ),
    ).toThrow(/kimi.*read-only|read-only.*kimi/i);
  });

  it("readOnly:true appends a configured read_only_flag", () => {
    const inv = buildExternalInvocation(
      "kimi",
      kimiConfig({ read_only_flag: "--kimi-ro" }),
      "-p",
      "do work",
      undefined,
      { readOnly: true },
    );
    expect(inv.args).toEqual(["--kimi-ro", "-p", "do work"]);
  });
});

describe("buildExternalInvocation — codex hook-trust bypass", () => {
  afterEach(() => {
    vi.restoreAllMocks();
  });

  const codexConfig = (): VendorConfig => ({
    command: "codex",
    auto_approve_flag: "--full-auto",
    read_only_flag: "--sandbox read-only",
    model_flag: undefined,
    default_model: undefined,
    output_format_flag: undefined,
    output_format: undefined,
    subcommand: "exec",
    isolation_flags: undefined,
    isolation_env: undefined,
    prompt_flag: undefined,
  });

  it("passes --dangerously-bypass-hook-trust for oma-spawned codex invocations", () => {
    // Verified against codex 0.144.1: the flag runs enabled-but-stale-hash
    // hooks; the BYPASS_HOOK_TRUST env var is NOT honored.
    const inv = buildExternalInvocation(
      "codex",
      codexConfig(),
      null,
      "do work",
      undefined,
      { readOnly: false },
    );
    expect(inv.args).toContain("--dangerously-bypass-hook-trust");
    expect(inv.args).toContain("workspace-write");
    expect(inv.args).not.toContain(
      "--dangerously-bypass-approvals-and-sandbox",
    );
    expect(inv.args).not.toContain("--full-auto");
    // The flag must precede the positional prompt.
    expect(inv.args.indexOf("--dangerously-bypass-hook-trust")).toBeLessThan(
      inv.args.indexOf("do work"),
    );
    expect(inv.env.BYPASS_HOOK_TRUST).toBeUndefined();
  });

  it("does not pass the bypass flag for non-codex vendors", () => {
    const inv = buildExternalInvocation(
      "gemini",
      cursorConfig(),
      null,
      "do work",
      undefined,
      { readOnly: false },
    );
    expect(inv.args).not.toContain("--dangerously-bypass-hook-trust");
  });
});
