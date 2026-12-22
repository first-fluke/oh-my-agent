import { execFileSync } from "node:child_process";
import {
  existsSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { extractSessionId, normalizeInput } from "../commands/hook/adapters.js";
import {
  HANDLER_REGISTRY,
  renderHookResult,
  runConfiguredHookChain,
} from "../commands/hook/dispatch.js";

type Vendor = "antigravity" | "claude" | "codex" | "cursor" | "grok" | "qwen";
type CloseReopenVendor = Extract<
  Vendor,
  "claude" | "codex" | "cursor" | "qwen"
>;

async function runHook(
  vendor: Vendor,
  id: string,
  payload: Record<string, unknown>,
  env: Record<string, string>,
): Promise<string> {
  // These tests verify L1 events and injection shape, not semantic recall;
  // a developer's running AgentMemory must not be asked.
  vi.stubEnv("OMA_NO_AGENTMEMORY", "1");
  for (const [key, value] of Object.entries(env)) vi.stubEnv(key, value);
  const raw = JSON.stringify(payload);
  const event = String(payload.hook_event_name);
  const input = normalizeInput(vendor, event, raw);
  const handler = HANDLER_REGISTRY[id];
  if (!input || !handler) throw new Error(`no ${id} input for ${vendor}`);
  const result = await runConfiguredHookChain(
    [{ id, run: handler, timeoutMs: 5_000 }],
    input,
    {
      vendor,
      cwd: String(payload.cwd ?? Object.values(env)[0]),
      sid: extractSessionId(vendor, raw),
    },
  );
  return renderHookResult(result, vendor, "prompt", "UserPromptSubmit").output;
}

/**
 * Reduces a prompt-hook stdout to the vendor-specific envelope fields: the
 * `typeof` of each context field, plus the literal `hookEventName`. Returns
 * `null` for empty stdout so callers can assert on it directly.
 */
function promptEnvelopeShape(
  vendor: Vendor,
  raw: string,
): Record<string, string> | null {
  if (raw.trim() === "") return null;
  const parsed = JSON.parse(raw) as Record<string, unknown>;

  if (vendor === "claude") {
    return { additionalContext: typeof parsed.additionalContext };
  }

  if (vendor === "antigravity") {
    // agy injects via PreInvocation injectSteps[].ephemeralMessage (official contract)
    const steps = parsed.injectSteps as
      | Array<Record<string, unknown>>
      | undefined;
    return { ephemeralMessage: typeof steps?.[0]?.ephemeralMessage };
  }

  if (vendor === "cursor") {
    return {
      additionalContext: typeof parsed.additionalContext,
      additional_context: typeof parsed.additional_context,
    };
  }

  // Grok ignores passive prompt-hook stdout. Its hook still records the L1
  // state events asserted below, but it has no additional-context envelope.
  if (vendor === "grok") {
    return { hookSpecificOutput: typeof parsed.hookSpecificOutput };
  }

  const hookSpecificOutput = parsed.hookSpecificOutput as
    | Record<string, unknown>
    | undefined;
  return {
    additionalContext: typeof hookSpecificOutput?.additionalContext,
    hookEventName: String(hookSpecificOutput?.hookEventName),
  };
}

const EXPECTED_PROMPT_ENVELOPE: Record<Vendor, Record<string, string>> = {
  claude: { additionalContext: "string" },
  antigravity: { ephemeralMessage: "string" },
  cursor: { additionalContext: "string", additional_context: "string" },
  grok: { hookSpecificOutput: "undefined" },
  codex: { additionalContext: "string", hookEventName: "UserPromptSubmit" },
  qwen: { additionalContext: "string", hookEventName: "UserPromptSubmit" },
};

function getAdditionalContext(vendor: Vendor, raw: string): string {
  const parsed = JSON.parse(raw) as Record<string, unknown>;
  if (vendor === "claude") {
    return parsed.additionalContext as string;
  }
  if (vendor === "antigravity") {
    const steps = parsed.injectSteps as Array<Record<string, unknown>>;
    return steps[0]?.ephemeralMessage as string;
  }
  if (vendor === "cursor") {
    return parsed.additionalContext as string;
  }
  const hookSpecificOutput = parsed.hookSpecificOutput as Record<
    string,
    unknown
  >;
  return hookSpecificOutput.additionalContext as string;
}

import { eventsPath, indexPath, metaPath } from "../state/events.js";

function readIndex(projectDir: string): { active: Record<string, string> } {
  return JSON.parse(readFileSync(indexPath(projectDir), "utf-8"));
}

function readEvents(
  projectDir: string,
  sid: string,
): Record<string, unknown>[] {
  const path = eventsPath(projectDir, sid);
  return readFileSync(path, "utf-8")
    .trim()
    .split("\n")
    .map((line) => JSON.parse(line) as Record<string, unknown>);
}

describe("L1 hook vendor probe", () => {
  let projectDir: string;

  beforeEach(() => {
    projectDir = mkdtempSync(join(tmpdir(), "oma-l1-vendor-probe-"));
    execFileSync("git", ["init", "--quiet", "-b", "main"], {
      cwd: projectDir,
      stdio: "ignore",
    });
    writeFileSync(join(projectDir, ".gitignore"), ".agents/state/\n", "utf-8");
  });

  afterEach(() => {
    vi.unstubAllEnvs();
    rmSync(projectDir, { recursive: true, force: true });
  });

  function makeCase(vendor: Vendor): {
    input: Record<string, unknown>;
    env: Record<string, string>;
  } {
    const prompt = "work mode";
    switch (vendor) {
      case "antigravity":
        return {
          input: {
            hook_event_name: "PreInvocation",
            sessionId: "agy-session-1",
            cwd: projectDir,
            prompt,
          },
          env: { ANTIGRAVITY_PROJECT_DIR: projectDir },
        };
      case "claude":
        return {
          input: {
            hook_event_name: "UserPromptSubmit",
            sessionId: "claude-session-1",
            prompt,
          },
          env: { CLAUDE_PROJECT_DIR: projectDir },
        };
      case "codex":
        return {
          input: {
            hook_event_name: "UserPromptSubmit",
            session_id: "codex-session-1",
            cwd: projectDir,
            prompt,
          },
          env: {},
        };
      case "cursor":
        return {
          input: {
            hook_event_name: "beforeSubmitPrompt",
            sessionId: "cursor-session-1",
            cwd: projectDir,
            prompt,
          },
          env: {},
        };
      case "grok":
        return {
          input: {
            hook_event_name: "UserPromptSubmit",
            sessionId: "grok-session-1",
            prompt,
          },
          env: { GROK_WORKSPACE_ROOT: projectDir },
        };
      case "qwen":
        return {
          input: {
            hook_event_name: "UserPromptSubmit",
            sessionId: "qwen-session-1",
            prompt,
          },
          env: { QWEN_PROJECT_DIR: projectDir },
        };
    }
  }

  it.each<Vendor>(["antigravity", "claude", "codex", "cursor", "grok", "qwen"])(
    "%s runs keyword-detector -> state-boundary and records L1 events",
    async (vendor) => {
      const { input, env } = makeCase(vendor);
      const keywordOutput = await runHook(
        vendor,
        "keyword-detector",
        input,
        env,
      );
      expect(promptEnvelopeShape(vendor, keywordOutput)).toEqual(
        EXPECTED_PROMPT_ENVELOPE[vendor],
      );

      const boundaryOutput = await runHook(
        vendor,
        "state-boundary",
        input,
        env,
      );
      expect(promptEnvelopeShape(vendor, boundaryOutput)).toEqual(
        EXPECTED_PROMPT_ENVELOPE[vendor],
      );

      const skillOutput = await runHook(vendor, "skill-injector", input, env);
      // skill-injector may print nothing; when it prints, it is a valid envelope.
      expect([null, EXPECTED_PROMPT_ENVELOPE[vendor]]).toContainEqual(
        promptEnvelopeShape(vendor, skillOutput),
      );

      const index = readIndex(projectDir);
      const sid = index.active.main;
      expect(sid).toMatch(/^\d{4}-\d{2}-\d{2}_[A-Za-z0-9_-]{16}$/);
      if (!sid) throw new Error("expected active main sid");

      const events = readEvents(projectDir, sid);
      expect(events.map((event) => event.kind)).toEqual([
        "session.created",
        "boundary",
      ]);
      expect(events[0]).toMatchObject({
        sid,
        kind: "session.created",
        vendor,
      });
      expect(events[1]).toMatchObject({
        sid,
        kind: "boundary",
        vendor,
      });
      expect(existsSync(metaPath(projectDir, sid))).toBe(true);
    },
  );

  it.each<CloseReopenVendor>(["claude", "codex", "cursor", "qwen"])(
    "%s close-reopen keeps the OMA sid and flushes an L1-only snapshot",
    async (vendor) => {
      const caseByVendor = {
        claude: {
          env: { CLAUDE_PROJECT_DIR: projectDir },
          firstInput: {
            hook_event_name: "UserPromptSubmit",
            sessionId: "claude-session-1",
            prompt: "work mode",
          },
          reopenedInput: {
            hook_event_name: "UserPromptSubmit",
            sessionId: "claude-session-2",
            prompt: "continue",
          },
          firstVendorSid: "claude-session-1",
          reopenedVendorSid: "claude-session-2",
        },
        codex: {
          env: {},
          firstInput: {
            hook_event_name: "UserPromptSubmit",
            session_id: "codex-session-1",
            cwd: projectDir,
            prompt: "work mode",
          },
          reopenedInput: {
            hook_event_name: "UserPromptSubmit",
            session_id: "codex-session-2",
            cwd: projectDir,
            prompt: "continue",
          },
          firstVendorSid: "codex-session-1",
          reopenedVendorSid: "codex-session-2",
        },
        cursor: {
          env: {},
          firstInput: {
            hook_event_name: "beforeSubmitPrompt",
            sessionId: "cursor-session-1",
            cwd: projectDir,
            prompt: "work mode",
          },
          reopenedInput: {
            hook_event_name: "beforeSubmitPrompt",
            sessionId: "cursor-session-2",
            cwd: projectDir,
            prompt: "continue",
          },
          firstVendorSid: "cursor-session-1",
          reopenedVendorSid: "cursor-session-2",
        },
        qwen: {
          env: { QWEN_PROJECT_DIR: projectDir },
          firstInput: {
            hook_event_name: "UserPromptSubmit",
            sessionId: "qwen-session-1",
            prompt: "work mode",
          },
          reopenedInput: {
            hook_event_name: "UserPromptSubmit",
            sessionId: "qwen-session-2",
            prompt: "continue",
          },
          firstVendorSid: "qwen-session-1",
          reopenedVendorSid: "qwen-session-2",
        },
      } satisfies Record<
        CloseReopenVendor,
        {
          env: Record<string, string>;
          firstInput: Record<string, unknown>;
          reopenedInput: Record<string, unknown>;
          firstVendorSid: string;
          reopenedVendorSid: string;
        }
      >;
      const {
        env,
        firstInput,
        reopenedInput,
        firstVendorSid,
        reopenedVendorSid,
      } = caseByVendor[vendor];

      expect(
        promptEnvelopeShape(
          vendor,
          await runHook(vendor, "keyword-detector", firstInput, env),
        ),
      ).toEqual(EXPECTED_PROMPT_ENVELOPE[vendor]);
      expect(
        promptEnvelopeShape(
          vendor,
          await runHook(vendor, "state-boundary", firstInput, env),
        ),
      ).toEqual(EXPECTED_PROMPT_ENVELOPE[vendor]);

      const firstIndex = readIndex(projectDir);
      const sid = firstIndex.active.main;
      expect(sid).toMatch(/^\d{4}-\d{2}-\d{2}_[A-Za-z0-9_-]{16}$/);
      if (!sid) throw new Error("expected active main sid");

      const reopenedOutput = await runHook(
        vendor,
        "state-boundary",
        reopenedInput,
        env,
      );
      expect(promptEnvelopeShape(vendor, reopenedOutput)).toEqual(
        EXPECTED_PROMPT_ENVELOPE[vendor],
      );
      const additionalContext = getAdditionalContext(vendor, reopenedOutput);
      expect(additionalContext).toContain("[OMA STATE SNAPSHOT]");
      expect(additionalContext).toContain(`sid: ${sid}`);
      expect(additionalContext).toContain("boundary");

      const reopenedIndex = readIndex(projectDir);
      expect(reopenedIndex.active.main).toBe(sid);

      const events = readEvents(projectDir, sid);
      expect(events.map((event) => event.kind)).toEqual([
        "session.created",
        "boundary",
        "boundary",
      ]);
      expect(events[2]).toMatchObject({
        sid,
        kind: "boundary",
        vendor,
        vendorSid: reopenedVendorSid,
        payload: {
          reason: "vendor-session-transition",
          fromVendor: vendor,
          fromVendorSid: firstVendorSid,
          toVendor: vendor,
          toVendorSid: reopenedVendorSid,
          previousSid: sid,
        },
      });
    },
  );
});
