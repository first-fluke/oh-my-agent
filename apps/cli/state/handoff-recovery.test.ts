import { basename, dirname, join, resolve } from "node:path";
import { beforeEach, expect, it, vi } from "vitest";
import type { OmaEvent } from "../../../.agents/hooks/core/state-core.ts";
import { readHandoffs, rebuildHandoffIndex } from "./handoff-projection.js";
import { deriveHandoffScope, resolveHandoffScope } from "./handoff-scope.js";
import {
  memoryOutboxDir,
  reconcileMemoryDeliveryOutbox,
  writeMemoryDeliveryIntent,
} from "./memory-outbox.js";

const fake = vi.hoisted(() => ({
  files: new Map<string, string>(),
  events: [] as OmaEvent[],
  enqueue: vi.fn(),
  common: "",
  git: vi.fn(),
  own: true,
}));
vi.mock("node:fs", async (original) => ({
  ...(await original<typeof import("node:fs")>()),
  existsSync: (path: string) =>
    [...fake.files.keys()].some((key) => key === path || dirname(key) === path),
  readFileSync: (path: string) => fake.files.get(path),
  mkdirSync: vi.fn(),
  closeSync: vi.fn(),
  fsyncSync: vi.fn(),
  openSync: (path: string) => path,
  linkSync: (from: string, to: string) =>
    fake.files.set(to, fake.files.get(from) ?? ""),
  writeFileSync: (path: string, data: string) => fake.files.set(path, data),
  unlinkSync: (path: string) => fake.files.delete(path),
  readdirSync: (path: string, options?: unknown) =>
    [...fake.files.keys()]
      .filter((key) => dirname(key) === path)
      .map((key) =>
        options ? { name: basename(key), isFile: () => true } : basename(key),
      ),
}));
vi.mock("../io/git.js", () => ({ tryGit: fake.git }));
vi.mock("../../../.agents/hooks/core/state-core.ts", async (original) => ({
  ...(await original<
    typeof import("../../../.agents/hooks/core/state-core.ts")
  >()),
  readEvents: () => fake.events,
}));
vi.mock("../../../.agents/hooks/core/session-storage.ts", async (original) => ({
  ...(await original<
    typeof import("../../../.agents/hooks/core/session-storage.ts")
  >()),
  profileDir: () => resolve("profile"),
  profileSlot: () => "0",
  ensureProfile: () => ({ profileId: "namespace" }),
  projectIdentity: () => owner,
  profileSessionIds: () => ["sid"],
  ownedSessionContext: () => (fake.own ? owner : null),
}));
vi.mock("./memory-retry-queue.js", () => ({
  enqueueMemoryRetry: fake.enqueue,
  hasMemoryRetryEvent: () => fake.enqueue.mock.calls.length > 0,
}));
vi.mock("./project-runtime.js", () => ({
  runtimeStateDir: () => resolve("retry"),
}));
const owner = {
  projectDir: resolve("removed-tree"),
  projectId: "a".repeat(64),
  profile: "0",
};
const target = {
  ...owner,
  version: 1 as const,
  provider: "agentmemory" as const,
  destination: { endpoint: "https://memory.invalid" },
};
const handoff = deriveHandoffScope({
  ...owner,
  namespace: "namespace",
  sid: "sid",
  origin: null,
  commonDir: resolve("common"),
  branch: "refs/heads/main",
});
const event = {
  eventId: "event-id",
  sid: "sid",
  ts: "2026-10-01T00:00:00.000Z",
  kind: "blocker.raised",
  writerPid: 2,
  handoff,
  payload: {
    summary: "missing input",
    diff: "raw patch",
    transcript: "private",
  },
};
const delivery = { observe: true, remember: true };
beforeEach(() => {
  fake.files.clear();
  fake.events = [event];
  fake.git.mockReset();
  fake.enqueue.mockReset();
  fake.own = true;
});
it("rebuilds from a deleted worktree without consulting current Git and rechecks the owner at lookup", () => {
  rebuildHandoffIndex();
  expect(readHandoffs(handoff)).toMatchObject([{ eventId: event.eventId }]);
  fake.own = false;
  expect(readHandoffs(handoff)).toEqual([]);
  fake.own = true;
  fake.events = [{ ...event, handoff: { ...handoff, writer: "0".repeat(32) } }];
  expect(readHandoffs(handoff)).toEqual([]);
  expect(fake.git).not.toHaveBeenCalled();
});
it("accepts linked trees but not a second clone claiming the same origin", () => {
  fake.common = resolve("common");
  fake.git.mockImplementation((_: string, args: string[]) =>
    args[0] === "config"
      ? "https://example.org/team/repo"
      : args[0] === "symbolic-ref"
        ? "refs/heads/main"
        : fake.common,
  );
  const first = resolveHandoffScope(owner.projectDir, "sid");
  expect(resolveHandoffScope(owner.projectDir, "another").repo).toBe(
    first.repo,
  );
  fake.common = resolve("clone");
  expect(resolveHandoffScope(owner.projectDir, "another").repo).not.toBe(
    first.repo,
  );
});
it("reconciles only the exact commit, even when different source events have identical safe projections", () => {
  const path = writeMemoryDeliveryIntent(
    owner.projectDir,
    event,
    delivery,
    target,
  );
  expect(fake.files.get(path)).not.toMatch(/raw patch|private/);
  fake.events = [{ ...event, payload: { ...event.payload, diff: "other" } }];
  reconcileMemoryDeliveryOutbox(owner.projectDir);
  expect(fake.enqueue).not.toHaveBeenCalled();
  fake.events = [event];
  reconcileMemoryDeliveryOutbox(owner.projectDir);
  reconcileMemoryDeliveryOutbox(owner.projectDir);
  expect(fake.enqueue).toHaveBeenCalledTimes(1);
  expect(fake.enqueue.mock.calls[0]?.[1].payload).toEqual({
    summary: "missing input",
  });
  expect(fake.files.has(path)).toBe(false);
});
it("recovers an unscoped v1 intent to its original target without assigning the current branch", () => {
  const legacy = { ...event, handoff: undefined };
  fake.events = [legacy];
  fake.files.set(
    join(memoryOutboxDir(owner.projectDir), `${"a".repeat(64)}.json`),
    JSON.stringify({ version: 1, event: legacy, target, delivery }),
  );
  reconcileMemoryDeliveryOutbox(owner.projectDir);
  expect(fake.enqueue).toHaveBeenCalledWith(
    owner.projectDir,
    expect.objectContaining({
      eventId: event.eventId,
      payload: { summary: "missing input" },
    }),
    delivery,
    target,
  );
  expect(fake.enqueue.mock.calls[0]?.[1].handoff).toBeUndefined();
  expect(fake.git).not.toHaveBeenCalled();
});
