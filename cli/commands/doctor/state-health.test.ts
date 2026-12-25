import {
  appendFileSync,
  mkdirSync,
  mkdtempSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { setInstallContext } from "../../platform/install-context.js";
import { activateWorkflowSession, eventsPath } from "../../state/events.js";
import { collectStateDoctorCheck } from "./state-health.js";

describe("state event diagnostics", () => {
  let projectDir: string;
  beforeEach(() => {
    projectDir = mkdtempSync(join(tmpdir(), "oma-event-doctor-"));
    activateWorkflowSession({
      projectDir,
      sid: "oma-health",
      workflow: "review",
    });
  });
  afterEach(() => rmSync(projectDir, { recursive: true, force: true }));

  it("flags corrupt decision and terminal payloads without rejecting extension events", () => {
    const envelope = {
      eventId: "legacy-event",
      ts: "2026-10-02T00:00:00.000Z",
      sid: "oma-health",
      writerPid: 1,
    };
    const records = [
      {
        ...envelope,
        kind: "decision.made",
        payload: { subject: "review.severity-classification" },
      },
      { ...envelope, kind: "session.ended", payload: { status: "cancelled" } },
      { ...envelope, kind: "blocker.raised", payload: { summary: "  " } },
      { ...envelope, kind: "custom.extension", payload: {} },
    ];
    appendFileSync(
      eventsPath(projectDir, "oma-health"),
      `${records.map((record) => JSON.stringify(record)).join("\n")}\n`,
    );
    const check = collectStateDoctorCheck(projectDir);
    expect(check.sessions).toContainEqual({
      sid: "oma-health",
      metaOk: true,
      invalidEventLines: 3,
    });
    expect(check.issues).toContain(
      "state events contain 3 invalid line(s): oma-health",
    );
  });
});

describe("prompt hook order", () => {
  let projectDir: string;
  beforeEach(() => {
    projectDir = mkdtempSync(join(tmpdir(), "oma-hook-order-doctor-"));
  });
  afterEach(() => {
    vi.unstubAllEnvs();
    rmSync(projectDir, { recursive: true, force: true });
  });

  function writeSettings(path: string, hooks: Record<string, unknown>): void {
    const file = join(projectDir, ...path.split("/"));
    mkdirSync(dirname(file), { recursive: true });
    writeFileSync(file, JSON.stringify({ hooks }));
  }

  /** The single entry `oma install` writes for an event (design 019). */
  function wrapperGroup(vendor: string, hookDir: string, event: string) {
    return {
      hooks: [
        {
          name: `oma-hook-${event}`,
          type: "command",
          command: `'${hookDir}/oma-hook.sh' --vendor '${vendor}' --event '${event}'`,
          timeout: 21,
        },
      ],
    };
  }

  const CHAIN_PREFIX = ["keyword-detector", "state-boundary", "skill-injector"];

  it.each([
    ["claude", ".claude/settings.json", ".claude/hooks"],
    ["codex", ".codex/hooks.json", ".codex/hooks"],
    ["grok", ".grok/hooks/oma-hooks.json", ".grok/hooks"],
    ["qwen", ".qwen/settings.json", ".qwen/hooks"],
  ])(
    "accepts the single oma-hook.sh wrapper entry for %s",
    (vendor, path, hookDir) => {
      writeSettings(path, {
        UserPromptSubmit: [wrapperGroup(vendor, hookDir, "UserPromptSubmit")],
      });

      const check = collectStateDoctorCheck(projectDir);
      const order = check.hookOrder.find((entry) => entry.vendor === vendor);

      expect(order).toMatchObject({
        configured: true,
        promptEvent: "UserPromptSubmit",
        ok: true,
      });
      expect(order?.order.slice(0, 3)).toEqual(CHAIN_PREFIX);
      expect(check.issues).not.toContain(`hook order invalid: ${vendor}`);
    },
  );

  it("accepts cursor's flat wrapper entry beside a leftover UserPromptSubmit group", () => {
    writeSettings(".cursor/hooks.json", {
      UserPromptSubmit: [
        wrapperGroup("cursor", ".cursor/hooks", "UserPromptSubmit"),
      ],
      beforeSubmitPrompt: [
        {
          command:
            "'.cursor/hooks/oma-hook.sh' --vendor 'cursor' --event 'beforeSubmitPrompt'",
          timeout: 21,
        },
      ],
    });

    const check = collectStateDoctorCheck(projectDir);
    const order = check.hookOrder.find((entry) => entry.vendor === "cursor");

    expect(order).toMatchObject({
      configured: true,
      promptEvent: "beforeSubmitPrompt",
      ok: true,
    });
    expect(order?.order.slice(0, 3)).toEqual(CHAIN_PREFIX);
    expect(check.issues).not.toContain("hook order invalid: cursor");
  });

  it("reads the hooks of a global install in the folder that the host reads", () => {
    vi.stubEnv("CODEX_HOME", join(projectDir, "codex home"));
    setInstallContext({ mode: "global", installRoot: projectDir });
    const codex = () =>
      collectStateDoctorCheck(projectDir).hookOrder.find(
        (entry) => entry.vendor === "codex",
      );
    // Without oma in it, the order of the user's own hooks is their business.
    const own = { hooks: [{ command: "./my-hook.sh" }] };
    writeSettings("codex home/hooks.json", { UserPromptSubmit: [own] });
    expect(codex()?.configured).toBe(false);

    writeSettings("codex home/hooks.json", {
      UserPromptSubmit: [
        wrapperGroup("codex", "codex home/hooks", "UserPromptSubmit"),
        own,
      ],
    });
    expect(codex()).toMatchObject({ configured: true, ok: true });
  });

  it("still reports per-script entries registered out of order", () => {
    writeSettings(".claude/settings.json", {
      UserPromptSubmit: [
        {
          hooks: [
            { command: 'bun ".claude/hooks/state-boundary.ts"' },
            { command: 'bun ".claude/hooks/keyword-detector.ts"' },
            { command: 'bun ".claude/hooks/skill-injector.ts"' },
          ],
        },
      ],
    });

    const check = collectStateDoctorCheck(projectDir);

    expect(check.issues).toContain("hook order invalid: claude");
  });

  it("reports an agentmemory hook registered ahead of the wrapper", () => {
    writeSettings(".claude/settings.json", {
      UserPromptSubmit: [
        { hooks: [{ name: "agentmemory-recall", command: "agentmemory" }] },
        wrapperGroup("claude", ".claude/hooks", "UserPromptSubmit"),
      ],
    });

    const check = collectStateDoctorCheck(projectDir);

    expect(check.issues).toContain("hook order invalid: claude");
  });
});
