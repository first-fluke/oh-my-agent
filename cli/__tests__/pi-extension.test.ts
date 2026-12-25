import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import {
  afterAll,
  afterEach,
  beforeEach,
  describe,
  expect,
  it,
  vi,
} from "vitest";
import { HOST_OUTPUT } from "../../.agents/hooks/core/hook-output.ts";
import {
  installPiExtension,
  PI_EXTENSION_DIR,
} from "../platform/pi-extension-composer.js";
import { installPiPromptTemplates } from "../platform/skills-installer/workflow-links.js";
import { writeLauncher } from "../test/launcher.js";

const REPO_ROOT = join(__dirname, "../..");

describe("pi hook-output dialect", () => {
  it("context lifts context into additionalContext", () => {
    expect(HOST_OUTPUT.pi.context("CTX")).toBe(
      JSON.stringify({ additionalContext: "CTX" }),
    );
  });

  it("mutate returns a bare updatedInput for in-place rewrite", () => {
    expect(HOST_OUTPUT.pi.mutate({ command: "x" })).toBe(
      JSON.stringify({ updatedInput: { command: "x" } }),
    );
  });

  it("stop mirrors pi's native tool_call block shape", () => {
    expect(HOST_OUTPUT.pi.stop("R")).toBe(
      JSON.stringify({ block: true, reason: "R" }),
    );
  });
});

describe("installPiExtension", () => {
  let target: string;

  beforeEach(() => {
    target = mkdtempSync(join(tmpdir(), "oma-pi-"));
  });

  afterAll(() => {
    // mkdtemp dirs are individually cleaned in each test body below.
  });

  it("installs only the bridge", () => {
    installPiExtension(REPO_ROOT, target);
    expect(readdirSync(join(target, PI_EXTENSION_DIR))).toEqual(["index.ts"]);
    rmSync(target, { recursive: true, force: true });
  });

  it("is idempotent across repeated installs", () => {
    installPiExtension(REPO_ROOT, target);
    expect(() => installPiExtension(REPO_ROOT, target)).not.toThrow();
    expect(existsSync(join(target, PI_EXTENSION_DIR, "index.ts"))).toBe(true);
    rmSync(target, { recursive: true, force: true });
  });
});

describe("installPiPromptTemplates", () => {
  let target: string;

  beforeEach(() => {
    target = mkdtempSync(join(tmpdir(), "oma-pi-prompts-"));
  });

  it("materializes workflow slash-command wrappers", () => {
    const written = installPiPromptTemplates(REPO_ROOT, target);
    const workPrompt = join(target, ".pi", "prompts", "work.md");
    expect(written).toContain(join(".pi", "prompts", "work.md"));
    expect(existsSync(workPrompt)).toBe(true);
    rmSync(target, { recursive: true, force: true });
  });

  it("does not overwrite user-authored pi prompts", () => {
    const promptDir = join(target, ".pi", "prompts");
    const workPrompt = join(promptDir, "work.md");
    mkdirSync(promptDir, { recursive: true });
    writeFileSync(workPrompt, "custom user prompt");

    installPiPromptTemplates(REPO_ROOT, target);

    expect(readFileSync(workPrompt, "utf-8")).toBe("custom user prompt");
    rmSync(target, { recursive: true, force: true });
  });
});

describe("pi bridge handlers", () => {
  // The pi event handlers the bridge registers, typed by how the bridge
  // actually implements them (see the extension's index.ts).
  interface PiHandlers {
    before_agent_start: (
      input: { prompt: string; systemPrompt: string },
      ctx: unknown,
    ) => Promise<{ systemPrompt: string } | undefined>;
    tool_call: (event: {
      toolName: string;
      input: { command: string };
    }) => Promise<{ block?: boolean; reason?: string } | undefined>;
    agent_settled: (input: object, ctx: unknown) => Promise<void>;
    tool_result: (
      event: {
        toolName: string;
        input: Record<string, unknown>;
        isError?: boolean;
      },
      ctx: unknown,
    ) => Promise<undefined>;
  }

  let target: string;
  let extDir: string;
  let handlers: PiHandlers;
  let sent: string[];

  /** What the fake `oma hook run --raw` prints per event. */
  let results: Record<string, object>;
  const calls = () =>
    existsSync(join(target, "calls"))
      ? readFileSync(join(target, "calls"), "utf8")
          .trim()
          .split("\n")
          .map((line) => JSON.parse(line))
      : [];

  function answer(next: Record<string, object>): void {
    results = { ...results, ...next };
    writeFileSync(join(target, "results.json"), JSON.stringify(results));
  }

  /** Minimal pi ExtensionContext stub for handlers that read ctx. */
  function ctx(overrides: Record<string, unknown> = {}) {
    return {
      hasPendingMessages: () => false,
      sessionManager: { getSessionId: () => "sess-1" },
      ...overrides,
    };
  }

  beforeEach(async () => {
    target = mkdtempSync(join(tmpdir(), "oma-pi-bridge-"));
    const bin = writeLauncher(
      join(target, "oma"),
      "node",
      `const { appendFileSync, readFileSync } = require("node:fs");
const event = process.argv[process.argv.indexOf("--event") + 1];
const payload = JSON.parse(readFileSync(0, "utf8"));
appendFileSync(${JSON.stringify(join(target, "calls"))}, JSON.stringify({ event, ...payload }) + "\\n");
const result = JSON.parse(readFileSync(${JSON.stringify(join(target, "results.json"))}, "utf8"))[event];
if (result) console.log(JSON.stringify(result));
`,
    );
    vi.stubEnv("OMA_BIN", bin);
    results = {};
    answer({
      UserPromptSubmit: { type: "context", additionalContext: "[CONTEXT]" },
      PreToolUse: { type: "mutate", updatedInput: { command: "FILTERED" } },
    });
    installPiExtension(REPO_ROOT, target);
    extDir = join(target, PI_EXTENSION_DIR);

    handlers = await freshHandlers();
  });

  afterEach(() => {
    vi.unstubAllEnvs();
  });

  /**
   * Import the bridge module fresh and capture its handlers. Re-callable
   * inside a test after mutating env: the module reads configuration at
   * module scope, and the unique cache-buster forces re-evaluation.
   */
  let importSeq = 0;
  async function freshHandlers(): Promise<PiHandlers> {
    // Reset the once-guard so the freshly imported module registers handlers.
    (globalThis as Record<string, unknown>).__OMA_PI_EXT_REGISTERED = undefined;

    const captured: Record<string, unknown> = {};
    sent = [];
    const mod = await import(
      `${pathToFileURL(join(extDir, "index.ts")).href}?t=${target}-${importSeq++}`
    );
    mod.default({
      on: (event: string, handler: unknown) => {
        captured[event] = handler;
      },
      sendUserMessage: (content: string) => {
        sent.push(content);
      },
    });
    return captured as unknown as PiHandlers;
  }

  it("before_agent_start appends the returned context to the system prompt", async () => {
    const out = await handlers.before_agent_start(
      { prompt: "anything", systemPrompt: "BASE" },
      ctx(),
    );
    expect(out).toEqual({ systemPrompt: "BASE\n\n[CONTEXT]" });
    rmSync(target, { recursive: true, force: true });
  });

  const skill = `<skill name="plan" location="/p/.agents/skills/plan/SKILL.md">
References are relative to /p/.agents/skills/plan.

# Review the design
</skill>`;

  it.each([
    [`${skill}\n\nadd a page\n\nfor users`, "/plan add a page\n\nfor users"],
    [skill, "/plan"],
    [`What is this?\n${skill}`, `What is this?\n${skill}`],
  ])(
    "before_agent_start gives the hooks what the user typed (%#)",
    async (prompt, typed) => {
      await handlers.before_agent_start(
        { prompt, systemPrompt: "BASE" },
        ctx(),
      );
      expect(calls()).toMatchObject([{ prompt: typed }]);
      rmSync(target, { recursive: true, force: true });
    },
  );

  it("before_agent_start skips injection for its own re-entry turns", async () => {
    const out = await handlers.before_agent_start(
      { prompt: "[OMA PERSISTENT MODE: WORK] continue", systemPrompt: "BASE" },
      ctx(),
    );
    expect(out).toBeUndefined();
    rmSync(target, { recursive: true, force: true });
  });

  it("tool_call rewrites a bash command in place", async () => {
    const event = { toolName: "bash", input: { command: "bun run test" } };
    const out = await handlers.tool_call(event);
    expect(out).toBeUndefined();
    expect(event.input.command).toBe("FILTERED");
    rmSync(target, { recursive: true, force: true });
  });

  it("tool_call ignores non-bash tools", async () => {
    const event = { toolName: "edit", input: { command: "noop" } };
    await handlers.tool_call(event);
    expect(event.input.command).toBe("noop");
    rmSync(target, { recursive: true, force: true });
  });

  it("tool_call blocks `git add .env` through the real CLI", async () => {
    const launcher = writeLauncher(
      join(target, "oma-source-cli"),
      "bun",
      `import ${JSON.stringify(join(REPO_ROOT, "cli/cli.ts"))};\n`,
    );
    vi.stubEnv("OMA_BIN", launcher);
    vi.stubEnv("OMA_NO_AGENTMEMORY", "1");
    const event = { toolName: "bash", input: { command: "git add .env" } };
    const out = await handlers.tool_call(event);
    expect(out?.block).toBe(true);
    expect(out?.reason).toContain(".env");
    expect(event.input.command).toBe("git add .env");
    rmSync(target, { recursive: true, force: true });
  });

  it("tool_result forwards a SKILL.md read to skill-route and never alters the result", async () => {
    const out = await handlers.tool_result(
      {
        toolName: "read",
        input: { path: ".agents/skills/oma-design/SKILL.md" },
      },
      ctx(),
    );
    expect(out).toBeUndefined();
    expect(calls()).toEqual([
      expect.objectContaining({
        event: "PostToolUse",
        tool_name: "read",
        tool_input: { path: ".agents/skills/oma-design/SKILL.md" },
        sessionId: "sess-1",
      }),
    ]);
    rmSync(target, { recursive: true, force: true });
  });

  it("tool_result skips tools and inputs that cannot load a skill", async () => {
    await handlers.tool_result(
      { toolName: "read", input: { path: "src/index.ts" } },
      ctx(),
    );
    await handlers.tool_result(
      { toolName: "edit", input: { path: ".agents/skills/x/SKILL.md" } },
      ctx(),
    );
    expect(calls()).toEqual([]);
    rmSync(target, { recursive: true, force: true });
  });

  it("registers an agent_settled handler", () => {
    expect(typeof handlers.agent_settled).toBe("function");
    rmSync(target, { recursive: true, force: true });
  });

  it("agent_settled re-enters via sendUserMessage on a block decision", async () => {
    const reason = "[OMA PERSISTENT MODE: WORK] continue";
    answer({ Stop: { type: "block", reason } });
    await handlers.agent_settled({}, ctx());
    expect(sent).toEqual([reason]);
    rmSync(target, { recursive: true, force: true });
  });

  it("agent_settled does not re-enter when no workflow is active", async () => {
    await handlers.agent_settled({}, ctx());
    expect(sent).toEqual([]);
    rmSync(target, { recursive: true, force: true });
  });

  it("agent_settled skips re-entry when messages are pending", async () => {
    answer({ Stop: { type: "block", reason: "[OMA PERSISTENT MODE: WORK]" } });
    await handlers.agent_settled({}, ctx({ hasPendingMessages: () => true }));
    expect(sent).toEqual([]);
    rmSync(target, { recursive: true, force: true });
  });

  it("agent_settled honors the consecutive re-entry backstop", async () => {
    // Every re-entry is a real spawnSync, so this test's cost
    // is (cap + overshoot) sequential subprocess spawns. At the production cap
    // of 50 that took ~6s idle and blew the 30s timeout on a loaded machine
    // (flaked in full-suite runs). The cap semantics are what's under test,
    // not its magnitude — so prove them at a small env-injected cap.
    process.env.OMA_PI_MAX_REENTRIES = "5";
    try {
      handlers = await freshHandlers();
      answer({
        Stop: { type: "block", reason: "[OMA PERSISTENT MODE: WORK]" },
      });
      for (let i = 0; i < 8; i++) await handlers.agent_settled({}, ctx());
      expect(sent).toHaveLength(5);

      // A genuine user turn resets the backstop, allowing re-entry again.
      await handlers.before_agent_start(
        { prompt: "new user request", systemPrompt: "BASE" },
        ctx(),
      );
      await handlers.agent_settled({}, ctx());
      expect(sent).toHaveLength(6);
    } finally {
      delete process.env.OMA_PI_MAX_REENTRIES;
    }
    rmSync(target, { recursive: true, force: true });
  });
});
