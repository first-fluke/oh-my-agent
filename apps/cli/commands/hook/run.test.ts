import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { Readable } from "node:stream";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { readCommandLine } from "../../../../.agents/hooks/core/shell-command.js";
import {
  STANDALONE_HOOK_SCRIPTS,
  STANDALONE_HOOK_VENDORS,
} from "../../../../packages/hook-core/standalone-hooks.js";
import { withDiagnosticFeedbackHookEvents } from "../../platform/hooks-composer/diagnostic-feedback.js";
import {
  buildOmaHookArgs,
  mergeMatchers,
} from "../../platform/hooks-composer/hook-command.js";
import { withLifecycleHookEvents } from "../../platform/hooks-composer/lifecycle.js";
import { HOOK_VARIANTS } from "../../platform/hooks-composer/variants.js";
import { withQwenHookEvents } from "../../vendors/qwen/hooks.js";

const calls = vi.hoisted(() => [] as unknown[]);
const answer = vi.hoisted(() => async (call: unknown) => {
  calls.push(call);
  return { output: "told" };
});

vi.mock("./dispatch.js", () => ({
  runHookDispatch: answer,
  runBridgeHook: answer,
}));
vi.mock("./standalone.js", () => ({ runStandaloneHookScript: answer }));
vi.mock("./foreign-host.js", () => ({
  shouldYieldToHostRegistration: () => false,
  shouldYieldToProject: () => false,
}));

/** What an installation makes a host start, without `oma hook`. */
const INSTALLED = Object.values(HOOK_VARIANTS).flatMap((variant) => {
  const { vendor, events } = withLifecycleHookEvents(
    withDiagnosticFeedbackHookEvents(withQwenHookEvents(variant)),
  );
  return Object.entries(events).map(([event, handlers]) => {
    const matchers = [handlers].flat().map(({ matcher }) => matcher);
    return `run ${buildOmaHookArgs(vendor, event, mergeMatchers(matchers))}`;
  });
});
const BRIDGES = STANDALONE_HOOK_VENDORS.flatMap((vendor) => [
  `run --vendor ${vendor} --event PreToolUse --raw`,
  ...Object.keys(STANDALONE_HOOK_SCRIPTS).map(
    (script) => `script --vendor ${vendor} --script ${script}`,
  ),
]);

describe("runInstalledHook", () => {
  let root: string;

  /** Runs a line as a host does. Returns what the host gets, or `false`. */
  async function start(line: string, payload: object = {}) {
    const { runInstalledHook } = await import("./run.js");
    const stdin = Readable.from([Buffer.from(JSON.stringify(payload))]);
    vi.spyOn(process, "stdin", "get").mockReturnValue(
      stdin as typeof process.stdin,
    );
    const write = vi.spyOn(process.stdout, "write").mockReturnValue(true);
    const isKnown = await runInstalledHook(
      readCommandLine(line)[0]?.[0]?.words ?? [],
    );
    return isKnown && write.mock.calls.flat().join("");
  }

  beforeEach(() => {
    calls.length = 0;
    root = mkdtempSync(join(tmpdir(), "oma-hook-run-"));
    vi.spyOn(process, "cwd").mockReturnValue(root);
  });
  afterEach(() => {
    vi.restoreAllMocks();
    rmSync(root, { recursive: true, force: true });
  });

  it.each([...INSTALLED, ...BRIDGES])("knows %s", async (line) => {
    const [, , vendor, , name] = readCommandLine(line)[0]?.[0]?.words ?? [];

    expect(await start(line)).toBe("told");
    expect(calls).toMatchObject([
      line.startsWith("run")
        ? { vendor, nativeEvent: name, rawStdin: "{}" }
        : { vendor, script: name, rawStdin: "{}" },
    ]);
  });

  it.each([
    "",
    "--help",
    "probe",
    "cli-update",
    "run",
    "run --vendor claude",
    "run --vendor claude --event Stop --help",
    "run --vendor nobody --event Stop",
    // It loads oma in its own process, and says so by `--raw`.
    "run --vendor pi --event Stop",
    "script --vendor claude --script scm-guard.ts",
    "--vendor claude --event Stop",
  ])("leaves %j to the command line parser", async (line) => {
    expect(await start(line)).toBe(false);
    expect(calls).toEqual([]);
  });

  it("loads only what the event needs", async () => {
    const loaded: string[] = [];
    vi.doUnmock("./dispatch.js");
    vi.resetModules();
    for (const name of [
      "commander",
      "zod",
      "./lifecycle.js",
      "../../state/hook-memory-provider.js",
      "../../../../.agents/hooks/core/keyword-detector.js",
    ])
      vi.doMock(name, async (importOriginal) => {
        loaded.push(name);
        return importOriginal<object>();
      });
    mkdirSync(join(root, ".agents"));
    writeFileSync(
      join(root, ".agents", "oma-config.yaml"),
      "providers: { semantic_memory: none }\n",
    );
    const session = { session_id: "one", cwd: root };

    await start("run --vendor claude --event PreToolUse", {
      ...session,
      tool_name: "Bash",
      tool_input: { command: "ls" },
    });
    expect(loaded).toEqual([]);

    await start("run --vendor claude --event UserPromptSubmit", {
      ...session,
      prompt: "Thanks",
    });
    expect(loaded).toEqual([
      "../../../../.agents/hooks/core/keyword-detector.js",
    ]);
  });
});
