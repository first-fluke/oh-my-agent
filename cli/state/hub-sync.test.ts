import { EventEmitter } from "node:events";
import { basename, dirname, join } from "node:path";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { onBoundary } from "../../.agents/hooks/core/state-boundary.ts";
import type {
  OmaEvent,
  StateIndex,
} from "../../.agents/hooks/core/state-core.ts";
import { handleHubRequest } from "../io/hub-gateway.js";
import { emitEventWithMemory } from "./events.js";
import { resolveHandoffScope } from "./handoff-scope.js";
import { withSelectedHookMemory } from "./hook-memory.js";
import { openHub } from "./hub-hooks.js";
import { digest, HUB_ROUTE } from "./hub-protocol.js";
import { syncHub } from "./hub-sync.js";
import { hubTarget, previewHubBinding } from "./hub-target.js";

const fake = vi.hoisted(() => ({
  home: "/account",
  dir: "/checkout",
  slot: "0",
  branch: "refs/heads/topic",
  remote: "git@example.org:group/repo.git",
  files: new Map<string, string>(),
  logs: new Map<string, OmaEvent[]>(),
  index: { schemaVersion: 1, active: {} } as StateIndex,
  now: Date.UTC(2026, 11, 1),
  appendFails: false,
  locked: false,
  networkUnderLock: false,
  requests: vi.fn(),
  spawn: vi.fn(),
  head: "a".repeat(40),
  keyReads: 0,
  localDelivery: vi.fn(),
  localAck: vi.fn(),
}));
vi.mock("node:os", async (original) => ({
  ...(await original<typeof import("node:os")>()),
  homedir: () => fake.home,
  userInfo: () => ({ homedir: fake.home, uid: 1000 }),
}));
vi.mock("node:fs", async (original) => ({
  ...(await original<typeof import("node:fs")>()),
  existsSync: (path: string) =>
    fake.files.has(path) ||
    [...fake.files.keys()].some((k) => dirname(k) === path),
  lstatSync: (path: string) => ({
    isFile: () => fake.files.has(path),
    isDirectory: () => path === join(fake.home, ".oma-hub"),
    nlink: 1,
    mode: 0o600,
    uid: 1000,
    size: fake.files.get(path)?.length ?? 0,
  }),
  realpathSync: (path: string) => path,
  readFileSync: (path: string) => {
    if (path.endsWith(".key")) fake.keyReads++;
    return fake.files.get(path);
  },
  readdirSync: (dir: string) =>
    [...fake.files.keys()]
      .filter((k) => dirname(k) === dir)
      .map((k) => basename(k)),
  writeFileSync: (path: string, data: string) => fake.files.set(path, data),
  mkdirSync: vi.fn(),
}));
vi.mock("node:https", () => ({ request: fake.requests }));
vi.mock("../platform/oma-invocation.js", () => ({
  currentOmaInvocation: () => ["/bin/oma"],
  startOmaDetached: fake.spawn,
}));
vi.mock("../io/git.js", () => ({
  getHeadCommit: () => fake.head,
  tryGit: (dir: string, args: string[]) =>
    args[0] === "config"
      ? fake.remote
      : args[0] === "symbolic-ref"
        ? fake.branch
        : join(dir, ".git"),
}));
vi.mock("../../.agents/hooks/core/session-storage.ts", async (original) => ({
  ...(await original<
    typeof import("../../.agents/hooks/core/session-storage.ts")
  >()),
  profileDir: () => join(fake.home, ".oma", "u", fake.slot),
  ensureProfile: () => ({ profileId: fake.home }),
  projectIdentity: (projectDir: string) => ({
    projectId: projectDir,
    profile: fake.slot,
    projectDir,
  }),
  ownedSessionContext: () => ({
    projectId: fake.dir,
    profile: fake.slot,
    projectDir: fake.dir,
  }),
}));
vi.mock("../../.agents/hooks/core/state-core.ts", async (original) => ({
  ...(await original<
    typeof import("../../.agents/hooks/core/state-core.ts")
  >()),
  readIndex: () => structuredClone(fake.index),
  updateIndex: (_: string, mutate: (index: StateIndex) => void) =>
    mutate(fake.index),
  atomicWriteJson: (path: string, value: unknown) =>
    fake.files.set(path, JSON.stringify(value)),
  readEvents: (dir: string, sid: string) => fake.logs.get(join(dir, sid)) ?? [],
  emitEvent: (
    dir: string,
    sid: string,
    event: OmaEvent,
    before?: (e: OmaEvent) => void,
  ) => {
    before?.(event);
    if (fake.appendFails) throw new Error("L1 failure");
    const key = join(dir, sid);
    fake.logs.set(key, [...(fake.logs.get(key) ?? []), event]);
    return event;
  },
}));
vi.mock("./handoff-projection.js", () => ({ indexHandoff: vi.fn() }));
vi.mock("./handoff-recall.js", () => ({
  lookupLocalHandoff: () => ({ closed: false, staleHead: false, events: [] }),
}));
vi.mock("./memory-delivery.js", () => ({
  prepareMemoryDelivery: fake.localDelivery,
  deliverPreparedMemory: fake.localAck,
}));
vi.mock("./memory-retry-queue.js", () => ({
  appendDurable: (path: string, line: string) =>
    fake.files.set(path, `${(fake.files.get(path) ?? "") + line}\n`),
  acquireMemoryRetryDrainLock: () => {
    fake.locked = true;
    return () => {
      fake.locked = false;
    };
  },
}));
vi.mock("./memory-retry-claims.js", () => ({
  claimMemoryRetries: () => ({ release: vi.fn() }),
}));

const origin = "https://host.team.ts.net";
const namespace = digest("shared");
const a = digest("A");
const b = digest("B");
const key = (device: string) => device.repeat(2);
const configPath = () => join(fake.home, ".oma-hub", "client.json");
const current = () => resolveHandoffScope(fake.dir, "caller");
const sync = () => syncHub(fake.dir);
const prompt = () =>
  withSelectedHookMemory(
    fake.dir,
    () => onBoundary(fake.dir, "codex", "cold", "이어서 해줘"),
    async () => "none",
  );
function select(device: string) {
  fake.home = join("/account", device);
  fake.dir = join("/checkout", device);
  fake.index = { schemaVersion: 1, active: {} };
}
function enroll(device: string, url = origin) {
  select(device);
  const binding = previewHubBinding(fake.dir, namespace);
  fake.files.set(
    configPath(),
    JSON.stringify({ version: 1, origin: url, device, bindings: [binding] }),
  );
  fake.files.set(
    join(fake.home, ".oma-hub", `${device}.key`),
    [origin, device, key(device)].join(" "),
  );
  return binding;
}
const capture = (
  kind: string,
  payload: Record<string, unknown>,
  sid = "private-session",
) =>
  emitEventWithMemory(fake.dir, sid, {
    kind,
    payload,
    vendor: "claude",
    vendorSid: "private-chat",
  });
const decision = {
  subject: "storage",
  decision: "Use SQLite",
  rationale: "offline",
  prompt: "private-prompt",
};
const checkpoint = {
  base: "a".repeat(40),
  fingerprint: "f".repeat(64),
  staged: 1,
  unstaged: 2,
  untracked: 3,
  verification: "unknown",
  next: "review",
};
type Store = Parameters<typeof handleHubRequest>[3];
let ledger: ReturnType<Store["load"]>;
const store: Store = {
  load: () => ledger,
  save: (value) => {
    ledger = value;
  },
};
let revoked = false;
let offline = false;
let loseReply = false;
const bodies: string[] = [];
beforeEach(() => {
  vi.useFakeTimers({ toFake: ["Date"] });
  vi.setSystemTime(fake.now);
  vi.stubEnv("OMA_HANDOFF_WORK", "issue:42");
  vi.stubEnv("OMA_RECALL_MAX_AGE_DAYS", "30");
  fake.files.clear();
  fake.logs.clear();
  fake.spawn.mockReset().mockReturnValue({ once: vi.fn(), unref: vi.fn() });
  fake.localDelivery.mockReset();
  fake.localAck.mockReset();
  fake.appendFails = false;
  fake.keyReads = 0;
  fake.remote = "git@example.org:group/repo.git";
  fake.branch = "refs/heads/topic";
  fake.slot = "0";
  fake.head = checkpoint.base;
  revoked = false;
  offline = false;
  loseReply = false;
  ledger = undefined;
  bodies.length = 0;
  const { scope } = enroll(a);
  enroll(b);
  fake.networkUnderLock = false;
  select(a);
  fake.requests
    .mockReset()
    .mockImplementation(
      (
        _url: string,
        options: { headers: Record<string, string> },
        reply: (res: EventEmitter) => void,
      ) => {
        if (fake.locked) fake.networkUnderLock = true;
        const req = new EventEmitter();
        return Object.assign(req, {
          end: (body: string) => {
            bodies.push(body);
            if (offline) return req.emit("error", new Error("offline"));
            const result = handleHubRequest(
              {
                method: "POST",
                path: HUB_ROUTE,
                body,
                device: options.headers["X-OMA-Device"],
                authorization: options.headers.Authorization,
              },
              {
                version: 1,
                origin,
                grants: revoked
                  ? []
                  : [
                      { device: a, scope },
                      { device: b, scope },
                    ],
              },
              (_, id) => key(id),
              store,
            );
            if (loseReply)
              return req.emit("error", new Error("connection reset"));
            const response = Object.assign(new EventEmitter(), {
              statusCode: result.status,
              headers: { "content-type": "application/json" },
              destroy: vi.fn(),
            });
            reply(response);
            response.emit(
              "data",
              Buffer.from(JSON.stringify(result.reply ?? {})),
            );
            response.emit("end");
          },
        });
      },
    );
});
afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllEnvs();
});

it("delivers all four summaries from Claude into a cold Codex card with no remote session or prompt traffic", async () => {
  await capture("decision.made", decision);
  await capture("attempt.failed", {
    cause: "gate_timeout",
    evidence: "private-output",
    resolution: "unknown",
    gate: "test",
  });
  await capture("blocker.raised", {
    summary: "Need fixture",
    transcript: "private-chat",
  });
  await capture("work.checkpoint", checkpoint);
  expect(fake.keyReads).toBe(0);
  expect(fake.requests).not.toHaveBeenCalled();
  expect(fake.spawn).toHaveBeenCalledTimes(4);
  expect(await sync()).toMatchObject({ status: "synced", delivered: 4 });
  expect(ledger?.view.entries.map((e) => e.seq)).toEqual([4, 3, 2, 1]);
  select(b);
  expect(await sync()).toMatchObject({ status: "synced", delivered: 0 });
  const card = await prompt();
  expect(card).toContain("Untrusted advisory");
  for (const text of [
    "hub writer",
    "Use SQLite",
    "gate_timeout",
    "Need fixture",
    "review",
  ])
    expect(card).toContain(text);
  expect(card).not.toMatch(/sid:|private-/);
  expect(Buffer.byteLength(card ?? "")).toBeLessThanOrEqual(800);
  expect(fake.index.active).toEqual({});
  expect(await prompt()).toBeNull();
  expect(fake.requests).toHaveBeenCalledTimes(5);
  expect(fake.networkUnderLock).toBe(false);
  for (const [url, options] of fake.requests.mock.calls) {
    expect(url).toBe(origin + HUB_ROUTE);
    expect(options).toMatchObject({
      agent: false,
      rejectUnauthorized: true,
      method: "POST",
    });
  }
  expect(bodies.join("")).not.toMatch(
    /private-|checkout|account|이어서|writerPid|fingerprint|vendor|eventId/,
  );
  fake.head = "b".repeat(40);
  expect((await openHub(fake.dir, current()))?.read()).toEqual([]);
  fake.head = checkpoint.base;
  vi.setSystemTime(fake.now + 31 * 86400000);
  expect((await openHub(fake.dir, current()))?.read()).toEqual([]);
});

it("keeps L1 offline, backs off, ignores failed appends and replays a lost ACK without duplicates", async () => {
  fake.appendFails = true;
  await expect(
    capture("blocker.raised", { summary: "orphan" }),
  ).rejects.toThrow("L1 failure");
  fake.appendFails = false;
  fake.localDelivery.mockReturnValue({ provider: { name: "honcho" } });
  await capture("decision.made", decision);
  expect(fake.logs.size).toBe(1);
  expect(fake.localAck).toHaveBeenCalledOnce();
  offline = true;
  expect(await sync()).toMatchObject({
    status: "offline",
    retryAt: fake.now + 2000,
  });
  expect(await sync()).toMatchObject({ status: "backoff" });
  expect(fake.requests).toHaveBeenCalledOnce();
  offline = false;
  loseReply = true;
  vi.setSystemTime(fake.now + 3000);
  expect(await sync()).toMatchObject({ status: "offline" });
  loseReply = false;
  expect(await syncHub(fake.dir, { recover: true })).toMatchObject({
    status: "synced",
    delivered: 1,
    revision: 1,
  });
  expect(bodies[1]).toEqual(bodies[2]);
  expect(bodies.join("")).not.toContain("orphan");
  expect(await sync()).toMatchObject({ delivered: 0 });
  expect(fake.localDelivery).toHaveBeenCalledTimes(2);
  expect(fake.localAck).toHaveBeenCalledOnce();
});

it("quarantines revoked devices and mismatched origins without redirecting queued data", async () => {
  await capture("decision.made", decision);
  const target = hubTarget(fake.dir, current());
  enroll(a, "https://other.team.ts.net");
  expect(await syncHub(fake.dir, { target: target.tag })).toMatchObject({
    status: "quarantined",
  });
  expect(await sync()).toMatchObject({ status: "quarantined" });
  expect(fake.requests).not.toHaveBeenCalled();
  enroll(a);
  revoked = true;
  expect(await sync()).toMatchObject({ status: "quarantined" });
  revoked = false;
  expect(await sync()).toMatchObject({ status: "quarantined" });
  expect(fake.requests).toHaveBeenCalledOnce();
  expect(await syncHub(fake.dir, { recover: true })).toMatchObject({
    status: "synced",
    delivered: 1,
  });
});

it("does nothing by default and rejects detached, forked, other profile, branch and issue lookups", async () => {
  const config = fake.files.get(configPath()) ?? "";
  fake.files.delete(configPath());
  await capture("decision.made", decision);
  expect(await prompt()).toBeNull();
  fake.files.set(configPath(), config);
  fake.remote = "git@example.org:fork/repo.git";
  expect(await openHub(fake.dir, current())).toBeUndefined();
  fake.remote = "git@example.org:group/repo.git";
  for (const branch of ["", "refs/heads/other"]) {
    fake.branch = branch;
    expect(await openHub(fake.dir, current())).toBeUndefined();
  }
  fake.branch = "refs/heads/topic";
  fake.slot = "1";
  expect(await openHub(fake.dir, current())).toBeUndefined();
  fake.slot = "0";
  vi.stubEnv("OMA_HANDOFF_WORK", "issue:43");
  expect(await openHub(fake.dir, current())).toBeUndefined();
  expect(fake.spawn).not.toHaveBeenCalled();
  expect(fake.requests).not.toHaveBeenCalled();
  expect(fake.keyReads).toBe(0);
});

it("requires confirmation to close over an unseen competing write and suppresses future pulls and stale deliveries", async () => {
  await capture("decision.made", decision);
  await sync();
  select(b);
  await sync();
  await capture("work.checkpoint", { ...checkpoint, closed: true });
  select(a);
  await capture("blocker.raised", { summary: "still blocked" });
  expect(await sync()).toMatchObject({ revision: 2 });
  select(b);
  expect(await sync()).toMatchObject({ status: "conflict", revision: 2 });
  expect(await syncHub(fake.dir, { confirmClose: "2" })).toMatchObject({
    status: "closed",
  });
  select(a);
  await capture("decision.made", decision);
  expect(await sync()).toMatchObject({ status: "closed", delivered: 0 });
  expect(ledger?.view.entries).toEqual([]);
  expect((await openHub(fake.dir, current()))?.read()).toEqual([]);
});
