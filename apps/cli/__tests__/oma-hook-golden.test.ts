/**
 * Golden test suite for oma hook — Task 9 of plan 014.
 *
 * 1. Per-vendor x event dialect golden (unit-level, fast):
 *    For each of the 8 hook-model vendors, assert the dialect render of each
 *    HandlerResult variant matches the vendor's expected envelope shape.
 *    Uses hook-output.ts as the oracle.
 *
 * 2. Task-3b regression (deterministic strong-positive e2e):
 *    Copies .agents/hooks into a fresh temp dir (so keyword-detector has clean
 *    state) and asserts that running the bundled cli.js with
 *    prompt:"ultrawork this" produces [OMA WORKFLOW: ULTRAWORK] in a valid
 *    Claude dialect envelope — proving bundled triggers.json resolves via
 *    projectDir (the Task-3b fix).
 */

import { spawnSync } from "node:child_process";
import { cpSync, mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterAll, beforeAll, describe, expect, it } from "vitest";
import { HOST_OUTPUT } from "../../../.agents/hooks/core/hook-output.ts";

// ---------------------------------------------------------------------------
// Paths
// ---------------------------------------------------------------------------

const REPO_ROOT = join(__dirname, "..", "..", "..");
const CLI_BIN = join(REPO_ROOT, "apps/cli", "cli.ts");
const NODE = "bun";

// ---------------------------------------------------------------------------
// Part 1 — Per-vendor dialect golden (unit-level)
// ---------------------------------------------------------------------------

describe("hook-output golden — context (context/prompt)", () => {
  const ctx = "workflow context text";

  it("claude -> {additionalContext, hookSpecificOutput.additionalContext}", () => {
    // Official Claude Code contract is hookSpecificOutput.additionalContext
    // (code.claude.com/docs/en/hooks); the top-level field is kept for
    // back-compat with older builds.
    const out = JSON.parse(HOST_OUTPUT.claude.context(ctx)) as Record<
      string,
      unknown
    >;
    expect(out.additionalContext).toBe(ctx);
    const hso = out.hookSpecificOutput as Record<string, unknown>;
    expect(hso.hookEventName).toBe("UserPromptSubmit");
    expect(hso.additionalContext).toBe(ctx);
  });

  it("codex -> {hookSpecificOutput:{hookEventName,additionalContext}}", () => {
    const out = JSON.parse(HOST_OUTPUT.codex.context(ctx)) as Record<
      string,
      unknown
    >;
    const hso = out.hookSpecificOutput as Record<string, unknown>;
    expect(hso.hookEventName).toBe("UserPromptSubmit");
    expect(hso.additionalContext).toBe(ctx);
    // codex must NOT expose additionalContext at root level
    expect(out.additionalContext).toBeUndefined();
  });

  it("qwen -> {hookSpecificOutput:{hookEventName:'UserPromptSubmit',additionalContext}}", () => {
    const out = JSON.parse(HOST_OUTPUT.qwen.context(ctx)) as Record<
      string,
      unknown
    >;
    const hso = out.hookSpecificOutput as Record<string, unknown>;
    expect(hso.hookEventName).toBe("UserPromptSubmit");
    expect(hso.additionalContext).toBe(ctx);
  });

  it("cursor -> {additionalContext, additional_context, hookSpecificOutput}", () => {
    const out = JSON.parse(HOST_OUTPUT.cursor.context(ctx)) as Record<
      string,
      unknown
    >;
    expect(out.additionalContext).toBe(ctx);
    expect(out.additional_context).toBe(ctx);
    const hso = out.hookSpecificOutput as Record<string, unknown>;
    expect(hso.hookEventName).toBe("UserPromptSubmit");
    expect(hso.additionalContext).toBe(ctx);
  });

  it("grok -> nothing for a prompt, {hookSpecificOutput} for a tool call", () => {
    expect(HOST_OUTPUT.grok.context(ctx)).toBe("");
    for (const hookEventName of ["PreToolUse", "PostToolUse"]) {
      expect(
        JSON.parse(HOST_OUTPUT.grok.context(ctx, hookEventName)),
      ).toStrictEqual({
        hookSpecificOutput: { hookEventName, additionalContext: ctx },
      });
    }
  });

  it("kiro -> plain string (not a JSON object envelope)", () => {
    const out = HOST_OUTPUT.kiro.context(ctx);
    // kiro receives raw plain-text stdout — must equal the context string exactly
    expect(out).toBe(ctx);
  });

  it("kiro postToolUse -> {hookSpecificOutput}, the only form it reads there", () => {
    expect(
      JSON.parse(HOST_OUTPUT.kiro.context(ctx, "postToolUse")),
    ).toStrictEqual({
      hookSpecificOutput: {
        hookEventName: "PostToolUse",
        additionalContext: ctx,
      },
    });
  });

  it("antigravity -> {injectSteps:[{ephemeralMessage}]}", () => {
    const out = JSON.parse(HOST_OUTPUT.antigravity.context(ctx)) as Record<
      string,
      unknown
    >;
    const steps = out.injectSteps as Array<Record<string, unknown>>;
    expect(Array.isArray(steps)).toBe(true);
    expect(steps.length).toBeGreaterThanOrEqual(1);
    expect(steps[0]?.ephemeralMessage).toBe(ctx);
  });

  it("commandcode SessionStart -> hookSpecificOutput.hookEventName='SessionStart'", () => {
    // commandcode injects context on SessionStart; dispatch passes the event.
    const out = JSON.parse(
      HOST_OUTPUT.commandcode.context(ctx, "SessionStart"),
    ) as Record<string, unknown>;
    expect(out.additionalContext).toBe(ctx);
    const hso = out.hookSpecificOutput as Record<string, unknown>;
    expect(hso.hookEventName).toBe("SessionStart");
    expect(hso.additionalContext).toBe(ctx);
  });

  it.each(["SessionStart", "UserPromptSubmit"])(
    "minimax %s -> hookSpecificOutput alone (mcode refuses any other key)",
    (event) => {
      expect(JSON.parse(HOST_OUTPUT.minimax.context(ctx, event))).toEqual({
        hookSpecificOutput: { hookEventName: event, additionalContext: ctx },
      });
    },
  );

  it("cursor sessionStart -> additional_context + hookEventName='SessionStart'", () => {
    const out = JSON.parse(
      HOST_OUTPUT.cursor.context(ctx, "SessionStart"),
    ) as Record<string, unknown>;
    // Cursor reads top-level additional_context on sessionStart.
    expect(out.additional_context).toBe(ctx);
    const hso = out.hookSpecificOutput as Record<string, unknown>;
    expect(hso.hookEventName).toBe("SessionStart");
  });

  it("claude SessionStart -> hookEventName='SessionStart' + reloadSkills:true", () => {
    // Claude Code re-scans skill/command dirs after SessionStart hooks when the
    // output sets reloadSkills (docs: code.claude.com/docs/en/hooks). Emitted
    // only for claude's SessionStart, and only because context runs
    // solely when context was injected.
    const out = JSON.parse(
      HOST_OUTPUT.claude.context(ctx, "SessionStart"),
    ) as Record<string, unknown>;
    expect(out.additionalContext).toBe(ctx);
    const hso = out.hookSpecificOutput as Record<string, unknown>;
    expect(hso.hookEventName).toBe("SessionStart");
    expect(hso.additionalContext).toBe(ctx);
    expect(hso.reloadSkills).toBe(true);
  });

  it("claude UserPromptSubmit -> no reloadSkills (SessionStart-only)", () => {
    const out = JSON.parse(HOST_OUTPUT.claude.context(ctx)) as Record<
      string,
      unknown
    >;
    const hso = out.hookSpecificOutput as Record<string, unknown>;
    expect(hso.hookEventName).toBe("UserPromptSubmit");
    expect(hso.reloadSkills).toBeUndefined();
  });

  it("commandcode SessionStart -> no reloadSkills (claude-only feature)", () => {
    const out = JSON.parse(
      HOST_OUTPUT.commandcode.context(ctx, "SessionStart"),
    ) as Record<string, unknown>;
    const hso = out.hookSpecificOutput as Record<string, unknown>;
    expect(hso.reloadSkills).toBeUndefined();
  });
});

describe("hook-output golden — stop (stop/block)", () => {
  const reason = "persistent mode active";

  it("claude -> {decision:'block',reason}", () => {
    const out = JSON.parse(HOST_OUTPUT.claude.stop(reason)) as Record<
      string,
      unknown
    >;
    expect(out).toStrictEqual({ decision: "block", reason });
  });

  it("codex -> {decision:'block',reason}", () => {
    const out = JSON.parse(HOST_OUTPUT.codex.stop(reason)) as Record<
      string,
      unknown
    >;
    expect(out).toStrictEqual({ decision: "block", reason });
  });

  it("qwen -> {decision:'block',reason}", () => {
    const out = JSON.parse(HOST_OUTPUT.qwen.stop(reason)) as Record<
      string,
      unknown
    >;
    expect(out).toStrictEqual({ decision: "block", reason });
  });

  it("cursor -> {followup_message} (stop ignores Claude {decision:'block'})", () => {
    const out = JSON.parse(HOST_OUTPUT.cursor.stop(reason)) as Record<
      string,
      unknown
    >;
    // Cursor's stop hook re-enters the loop via followup_message (auto-submitted
    // as the next turn), not the Claude-style block decision.
    expect(out).toStrictEqual({ followup_message: reason });
  });

  it("grok -> {decision:'block',reason}", () => {
    const out = JSON.parse(HOST_OUTPUT.grok.stop(reason)) as Record<
      string,
      unknown
    >;
    expect(out.decision).toBe("block");
    expect(out.reason).toBe(reason);
  });

  it("kiro -> {decision:'block',reason}", () => {
    const out = JSON.parse(HOST_OUTPUT.kiro.stop(reason)) as Record<
      string,
      unknown
    >;
    expect(out).toStrictEqual({ decision: "block", reason });
  });

  it("antigravity -> {decision:'continue',reason} (re-enter loop = block the stop)", () => {
    const out = JSON.parse(HOST_OUTPUT.antigravity.stop(reason)) as Record<
      string,
      unknown
    >;
    expect(out.decision).toBe("continue");
    expect(out.reason).toBe(reason);
  });
});

describe("hook-output golden — mutate (pre_tool/mutate)", () => {
  const updatedInput = { command: "echo safe", timeout: 30 };

  it("claude -> {hookSpecificOutput:{hookEventName:'PreToolUse',updatedInput}}", () => {
    const out = JSON.parse(HOST_OUTPUT.claude.mutate(updatedInput)) as Record<
      string,
      unknown
    >;
    const hso = out.hookSpecificOutput as Record<string, unknown>;
    expect(hso.hookEventName).toBe("PreToolUse");
    expect(hso.updatedInput).toStrictEqual(updatedInput);
  });

  it("codex -> {hookSpecificOutput:{hookEventName:'PreToolUse',updatedInput}}", () => {
    const out = JSON.parse(HOST_OUTPUT.codex.mutate(updatedInput)) as Record<
      string,
      unknown
    >;
    const hso = out.hookSpecificOutput as Record<string, unknown>;
    expect(hso.hookEventName).toBe("PreToolUse");
    expect(hso.updatedInput).toStrictEqual(updatedInput);
  });

  it("qwen -> {hookSpecificOutput:{hookEventName:'PreToolUse',updatedInput}}", () => {
    const out = JSON.parse(HOST_OUTPUT.qwen.mutate(updatedInput)) as Record<
      string,
      unknown
    >;
    const hso = out.hookSpecificOutput as Record<string, unknown>;
    expect(hso.hookEventName).toBe("PreToolUse");
    expect(hso.updatedInput).toStrictEqual(updatedInput);
  });

  it("cursor -> {updated_input, hookSpecificOutput:{hookEventName:'PreToolUse',updatedInput}}", () => {
    const out = JSON.parse(HOST_OUTPUT.cursor.mutate(updatedInput)) as Record<
      string,
      unknown
    >;
    expect(out.updated_input).toStrictEqual(updatedInput);
    const hso = out.hookSpecificOutput as Record<string, unknown>;
    expect(hso.hookEventName).toBe("PreToolUse");
    expect(hso.updatedInput).toStrictEqual(updatedInput);
  });

  it("grok -> {hookSpecificOutput:{hookEventName:'PreToolUse',updatedInput}}", () => {
    expect(JSON.parse(HOST_OUTPUT.grok.mutate(updatedInput))).toStrictEqual({
      hookSpecificOutput: { hookEventName: "PreToolUse", updatedInput },
    });
  });

  it("kiro -> {hookSpecificOutput:{hookEventName:'PreToolUse',updatedInput}}", () => {
    const out = JSON.parse(HOST_OUTPUT.kiro.mutate(updatedInput)) as Record<
      string,
      unknown
    >;
    const hso = out.hookSpecificOutput as Record<string, unknown>;
    expect(hso.hookEventName).toBe("PreToolUse");
    expect(hso.updatedInput).toStrictEqual(updatedInput);
  });

  it("antigravity -> {decision:'allow',overwrite:updatedInput}", () => {
    const out = JSON.parse(
      HOST_OUTPUT.antigravity.mutate(updatedInput),
    ) as Record<string, unknown>;
    expect(out.decision).toBe("allow");
    expect(out.overwrite).toStrictEqual(updatedInput);
  });
});

// ---------------------------------------------------------------------------
// Part 2 — Task-3b regression (deterministic strong-positive e2e)
//
// Copies .agents/hooks into a fresh temp dir so keyword-detector starts with
// clean state (no reinforcement suppression) and reliably fires for the
// "ultrawork" keyword. The bundled cli.js resolves triggers.json via
// ctx.cwd (projectDir) because inside the bundle import.meta.dirname points
// to apps/cli/bin/, not .agents/hooks/core/ — that is the Task-3b fix being
// verified here.
// ---------------------------------------------------------------------------

describe("Task-3b regression — bundled triggers.json resolves via projectDir (e2e)", () => {
  let tmpRoot: string;

  beforeAll(() => {
    // 1. Create an isolated temp project root
    tmpRoot = mkdtempSync(join(tmpdir(), "oma-hook-golden-3b-"));

    // 2. Git marker so resolveProjectRoot pins here (not the real repo root)
    mkdirSync(join(tmpRoot, ".git"), { recursive: true });

    // 3. Copy .agents/hooks (variant JSONs + core with triggers.json) into tmpRoot
    const srcHooks = join(REPO_ROOT, ".agents", "hooks");
    const dstHooks = join(tmpRoot, ".agents", "hooks");
    mkdirSync(join(tmpRoot, ".agents"), { recursive: true });
    cpSync(srcHooks, dstHooks, { recursive: true });
  });

  afterAll(() => {
    if (tmpRoot) {
      rmSync(tmpRoot, { recursive: true, force: true });
    }
  });

  it("ultrawork keyword -> [OMA WORKFLOW: ULTRAWORK] in Claude dialect (bundled triggers.json via projectDir)", () => {
    const payload = JSON.stringify({
      prompt: "ultrawork this",
      cwd: tmpRoot,
    });

    const result = spawnSync(
      NODE,
      [
        CLI_BIN,
        "hook",
        "run",
        "--vendor",
        "claude",
        "--event",
        "UserPromptSubmit",
      ],
      {
        input: payload,
        encoding: "utf-8",
        cwd: tmpRoot,
        timeout: 20_000,
      },
    );

    // fail-open guarantee
    expect(result.status, `stderr: ${result.stderr}`).toBe(0);

    // stdout must be non-empty — fresh state guarantees keyword fires
    const out = result.stdout.trim();
    expect(
      out.length,
      `stdout was empty. triggers.json was NOT resolved via projectDir. stderr: ${result.stderr}`,
    ).toBeGreaterThan(0);

    // must be valid JSON (Claude dialect)
    let parsed: Record<string, unknown> = {};
    expect(
      () => {
        parsed = JSON.parse(out) as Record<string, unknown>;
      },
      `stdout must be valid JSON; got: ${out.slice(0, 300)}`,
    ).not.toThrow();

    // Claude dialect: top-level {additionalContext: string}
    expect(
      typeof parsed.additionalContext,
      "expected Claude dialect {additionalContext: string}",
    ).toBe("string");

    // Task-3b core assertion: bundled triggers.json resolved correctly
    const context = parsed.additionalContext as string;
    expect(
      context,
      `expected [OMA WORKFLOW: ULTRAWORK] in context. triggers.json NOT resolved via projectDir. Got: ${context.slice(0, 400)}`,
    ).toContain("[OMA WORKFLOW: ULTRAWORK]");
  }, 20_000);
});
