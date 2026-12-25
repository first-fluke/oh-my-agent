import { execFile } from "node:child_process";
import {
  mkdirSync,
  mkdtempSync,
  readFileSync,
  realpathSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { buildLiveDispatchFn, canWorkInProject } from "./dispatch.js";
import type { LiveAccess } from "./types.js";

vi.mock("node:child_process", () => ({
  execFile: vi.fn(
    (
      _command: string,
      _args: string[],
      _options: unknown,
      callback: (error: null, stdout: string, stderr: string) => void,
    ) => {
      queueMicrotask(() => callback(null, "Done.", ""));
      return { stdin: { on() {}, end() {} } };
    },
  ),
}));
vi.mock("../../../platform/agent-config.js", () => ({
  resolveVendor: () => ({ vendor: "claude", config: {} }),
  resolvePromptFlag: () => null,
}));
vi.mock("../../../io/runtime-dispatch.js", () => ({
  planDispatch: () => ({
    invocation: {
      command: "claude",
      args: ["--model", "measured"],
      env: { PATH: "/bin", ORCA_TERMINAL_HANDLE: "t1", ORCA_CLI_COMMAND: "o" },
    },
  }),
}));

describe("the agents of a measured workflow", () => {
  let root: string;
  let run: string;

  const write = (path: string, text: string) => {
    const file = join(root, path);
    mkdirSync(dirname(file), { recursive: true });
    writeFileSync(file, text);
  };
  /** Start one arm and return how the CLI was called. */
  const start = async (access: LiveAccess) => {
    await buildLiveDispatchFn(root)("treatment", "Do it.", run, access);
    const [, args, options] = vi.mocked(execFile).mock.lastCall as unknown as [
      string,
      string[],
      { env: NodeJS.ProcessEnv },
    ];
    const optionOf = (flag: string) => args[args.indexOf(flag) + 1] ?? "";
    return { args, optionOf, env: options.env };
  };

  beforeEach(() => {
    root = realpathSync(mkdtempSync(join(tmpdir(), "oma-team-")));
    run = join(root, "run");
    mkdirSync(join(run, ".agents"), { recursive: true });
    write(
      ".agents/agents/qa-reviewer.md",
      "---\nname: qa-reviewer\ndescription: Reviews a change\nskills:\n  - oma-qa\n---\n\nYou review.\n",
    );
    write(
      ".agents/agents/variants/claude.json",
      JSON.stringify({
        vendor: "claude",
        destDir: ".claude/agents",
        modelDefault: "inherit",
        maxTurnsDefault: 100,
        toolsDefault: "",
        agents: {
          "qa-reviewer": { extra: { disallowedTools: "Write, Edit" } },
        },
      }),
    );
  });

  afterEach(() => {
    vi.clearAllMocks();
    rmSync(root, { recursive: true, force: true });
  });

  it("starts the roles of the workspace on the measured model, and no others", async () => {
    const { args, optionOf } = await start("team");
    expect(optionOf("--tools").split(",")).toContain("Agent");
    const roles = JSON.parse(optionOf("--agents"));
    expect(Object.keys(roles)).toEqual(["qa-reviewer"]);
    expect(roles["qa-reviewer"]).toMatchObject({
      description: "Reviews a change",
      maxTurns: 100,
      disallowedTools: ["Write", "Edit"],
    });
    expect(roles["qa-reviewer"].prompt).toContain("You review.");
    for (const field of ["model", "tools", "skills"])
      expect(roles["qa-reviewer"]).not.toHaveProperty(field);
    // Safe mode hides these agents as well.
    expect(args).not.toContain("--safe-mode");
    expect(args).toContain("--restricted");
    expect(optionOf("--setting-sources")).toBe("");
  });

  it("keeps the records in the folder of the run and hides that Orca started the measurement", async () => {
    const { env } = await start("team");
    expect(env.OMA_HOME).toBe(join(run, ".agents", "state", "home"));
    expect(Object.keys(env).filter((name) => /^ORCA_/.test(name))).toEqual([]);
    const config = join(run, ".agents", "oma-config.yaml");
    expect(readFileSync(config, "utf-8")).toBe("model_preset: claude\n");
    writeFileSync(config, "language: ko\n");
    await start("team");
    expect(readFileSync(config, "utf-8")).toBe("language: ko\n");
  });

  it("leaves a single agent alone", async () => {
    const { args, optionOf, env } = await start("work");
    expect(optionOf("--tools").split(",")).not.toContain("Agent");
    expect(args).not.toContain("--agents");
    expect(args).toContain("--safe-mode");
    expect(env.OMA_HOME).toBeUndefined();
  });

  it("knows which CLI keeps a team in its folder", () => {
    expect(canWorkInProject("claude", true)).toBe(true);
    expect(canWorkInProject("codex")).toBe(true);
    expect(canWorkInProject("codex", true)).toBe(false);
  });
});
