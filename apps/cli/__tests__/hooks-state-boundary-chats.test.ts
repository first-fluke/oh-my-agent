/**
 * Several chats in one project. The index names one active session, but every
 * chat that runs a workflow has a session of its own, and the workflow texts
 * record their decisions under it. So the snapshot has to name it.
 */

import { mkdirSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { run as runKeywordDetector } from "../../../.agents/hooks/core/keyword-detector.ts";
import { run as runStateBoundary } from "../../../.agents/hooks/core/state-boundary.ts";
import { emitEvent } from "../../../.agents/hooks/core/state-core.ts";
import type { HandlerCtx } from "../../../.agents/hooks/core/types.ts";

const OWN = "workflow of this chat";
const OTHER = "vendor/session boundary";

describe("state snapshot with several chats", () => {
  let projectDir: string;

  beforeEach(() => {
    projectDir = mkdtempSync(join(tmpdir(), "oma-boundary-chats-"));
    mkdirSync(join(projectDir, ".git"), { recursive: true });
  });

  afterEach(() => {
    rmSync(projectDir, { recursive: true, force: true });
  });

  /** What the agent of a chat is told about sessions on one event. */
  async function tell(chat: string, prompt: string, source?: "compact") {
    const ctx: HandlerCtx = { vendor: "claude", cwd: projectDir, sid: chat };
    const input = {
      kind: "prompt" as const,
      prompt,
      cwd: projectDir,
      ...(source ? { source } : {}),
    };
    await runKeywordDetector(input, ctx);
    const result = await runStateBoundary(input, ctx);
    const text = result?.type === "context" ? result.additionalContext : "";
    const own = [...text.matchAll(/^sid: (\S+)\nreason: (.+)$/gm)].map(
      ([, sid, reason]) => ({ sid, reason }),
    );
    const prior = [
      ...text.matchAll(/^> prior sid: (\S+) \(vendor\/session boundary\)$/gm),
    ].map(([, sid]) => ({ sid, reason: OTHER }));
    return [...prior, ...own];
  }

  /** The start of a chat: hosts run the handler there with an empty prompt. */
  const start = (chat: string) => tell(chat, "");

  function ownSid(chat: string, workflow = "work"): string {
    const file = join(
      projectDir,
      ".agents",
      "state",
      `${workflow}-state-${chat}.json`,
    );
    return JSON.parse(readFileSync(file, "utf-8")).omaSid;
  }

  it("names the session of a workflow that starts in a known chat", async () => {
    expect(await start("chat-1")).toEqual([]);
    expect(await tell("chat-1", "/work build the login page")).toEqual([
      { sid: ownSid("chat-1"), reason: OWN },
    ]);
    expect(await tell("chat-1", "go on")).toEqual([]);
  });

  it("names the own session of each chat while another one is active", async () => {
    await start("chat-1");
    await tell("chat-1", "/work build the login page");
    await start("chat-2");

    const second = await tell("chat-2", "/work build the billing page");
    expect(second).toContainEqual({ sid: ownSid("chat-2"), reason: OWN });
    expect(ownSid("chat-2")).not.toBe(ownSid("chat-1"));

    // Interleaving other chats does not evict this chat's handoff marker.
    expect(await tell("chat-1", "go on")).toEqual([]);
    expect(await tell("chat-2", "go on")).toEqual([]);
  });

  it("names the own session again after a compaction", async () => {
    await tell("chat-1", "/work build the login page");
    await tell("chat-2", "/work build the billing page");
    expect(await tell("chat-2", "", "compact")).toContainEqual({
      sid: ownSid("chat-2"),
      reason: OWN,
    });
  });

  it("still hands over the active session to a chat that continues it", async () => {
    await tell("chat-1", "/work build the login page");
    const active = { sid: ownSid("chat-1"), reason: OTHER };

    expect(await start("chat-2")).toEqual([active]);
    // The first prompt of a chat without a start event can name a workflow.
    expect(await tell("chat-3", "/work continue the login page")).toEqual([
      active,
      { sid: ownSid("chat-3"), reason: OWN },
    ]);
  });

  it("names the newest workflow of a chat, and none that has ended", async () => {
    await tell("chat-1", "/work build the login page");
    expect(await tell("chat-1", "/ultrawork build the login page")).toEqual([
      { sid: ownSid("chat-1", "ultrawork"), reason: OWN },
    ]);

    emitEvent(projectDir, ownSid("chat-1", "ultrawork"), {
      kind: "session.ended",
      payload: { status: "completed" },
    });
    expect(await tell("chat-1", "", "compact")).toEqual([
      { sid: ownSid("chat-1"), reason: OWN },
    ]);
  });
});
