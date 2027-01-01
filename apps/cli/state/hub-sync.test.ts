import { EventEmitter } from "node:events";
import { basename, dirname, join } from "node:path";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { onBoundary } from "../../../.agents/hooks/core/state-boundary.ts";
import type {
  OmaEvent,
  StateIndex,
} from "../../../.agents/hooks/core/state-core.ts";
import { handleHubRequest } from "../io/hub-gateway.js";
import { accountSid, descriptor, otherSid } from "../test/hub-security.js";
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
  directories: new Set<string>(),
  windows: false,
  overrideHome: "",
  acl: new Map<string, Buffer>(),
  reparse: "",
  links: "",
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
  platform: () => (fake.windows ? "win32" : "darwin"),
  homedir: () => fake.overrideHome || fake.home,
  userInfo: () => ({ homedir: fake.home, uid: fake.windows ? -1 : 1000 }),
}));
vi.mock("node:path", async (original) => {
  const paths = await original<typeof import("node:path")>();
  const api = () => (fake.windows ? paths.win32 : paths.posix);
  return {
    ...paths,
    join: (...parts: string[]) => api().join(...parts),
    isAbsolute: (path: string) => api().isAbsolute(path),
    dirname: (path: string) => api().dirname(path),
    basename: (path: string) => api().basename(path),
  };
});
vi.mock("../io/hub-win32-native.js", () => ({
  windowsSecurityApi: () => ({
    account: accountSid,
    fixedDrive: () => true,
    attributes: (path: string) =>
      path === fake.reparse ? 0x410 : fake.files.has(path) ? 0x80 : 0x10,
    descriptor: (path: string) => fake.acl.get(path) ?? descriptor(),
  }),
}));
vi.mock("node:fs", async (original) => ({
  ...(await original<typeof import("node:fs")>()),
  existsSync: (path: string) =>
    fake.files.has(path) ||
    [...fake.files.keys()].some((k) => dirname(k) === path),
  lstatSync: (path: string) =>
    !fake.files.has(path) && !fake.directories.has(path)
      ? undefined
      : {
          isFile: () => fake.files.has(path),
          isDirectory: () => fake.directories.has(path),
          isSymbolicLink: () => false,
          nlink: path === fake.links ? 2 : 1,
          mode: fake.windows ? 0o666 : 0o600,
          uid: fake.windows ? -1 : 1000,
          size: fake.files.get(path)?.length ?? 0,
        },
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
  openSync: (path: string, flags: string) => {
    if (flags === "wx") {
      if (fake.files.has(path)) throw new Error("Already exists");
      fake.files.set(path, "");
    }
    return path;
  },
  renameSync: (from: string, to: string) => {
    fake.files.set(to, fake.files.get(from) ?? "");
    fake.files.delete(from);
  },
  fsyncSync: vi.fn(),
  closeSync: vi.fn(),
  unlinkSync: (path: string) => fake.files.delete(path),
  mkdirSync: (path: string) => fake.directories.add(path),
}));
vi.mock("../utils/oma-invocation.js", () => ({
  resolveOmaInvocation: () => ({
    command: "C:\\Node\\node.exe",
    prefixArgs: ["C:\\Tools\\oma\\cli.js"],
  }),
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
vi.mock("../../../.agents/hooks/core/session-storage.ts", async (original) => ({
  ...(await original<
    typeof import("../../../.agents/hooks/core/session-storage.ts")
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
vi.mock("../../../.agents/hooks/core/state-core.ts", async (original) => ({
  ...(await original<
    typeof import("../../../.agents/hooks/core/state-core.ts")
  >()),
  readIndex: () => structuredClone(fake.index),
  updateIndex: (_: string, mutate: (index: StateIndex) => void) =>
    mutate(fake.index),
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
  fake.windows = device === b;
  fake.home = join(fake.windows ? "C:\\Users" : "/account", device);
  fake.dir = join(fake.windows ? "D:\\checkout" : "/checkout", device);
  fake.index = { schemaVersion: 1, active: {} };
}
function enroll(device: string, url = origin) {
  select(device);
  fake.directories.add(join(fake.home, ".oma-hub"));
  fake.files.set(join(fake.home, ".oma", "u", fake.slot, "profile.json"), "{}");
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
  fake.directories.clear();
  fake.overrideHome = "";
  fake.acl.clear();
  fake.reparse = "";
  fake.links = "";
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

it("delivers all four summaries from macOS Claude into a cold Windows Codex card with no remote session or prompt traffic", async () => {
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

it("pushes a Windows journal back to macOS, with no shell or credentials in the hook", async () => {
  select(b);
  await capture("blocker.raised", { summary: "Windows fixture" });
  expect(fake.keyReads).toBe(0);
  expect(fake.spawn).toHaveBeenCalledWith(
    ["memory", "hub", "sync", "--target", expect.any(String)],
    fake.dir,
    ["C:\\Node\\node.exe", "C:\\Tools\\oma\\cli.js"],
  );
  expect(await sync()).toMatchObject({ status: "synced", delivered: 1 });
  expect(await prompt()).toBeNull();
  expect(fake.spawn).toHaveBeenCalledOnce();
  select(a);
  expect(await sync()).toMatchObject({ status: "synced" });
  expect(await prompt()).toContain("Windows fixture");
});

it("fails closed on missing or wrong-owner Windows policy, profile redirection and unsafe roots", async () => {
  select(b);
  const config = configPath();
  fake.overrideHome = "C:\\checkout";
  expect(await openHub(fake.dir, current())).toBeUndefined();
  fake.overrideHome = "";
  fake.reparse = join(fake.home, ".oma", "u");
  expect(await openHub(fake.dir, current())).toBeUndefined();
  fake.reparse = join(fake.home, ".oma", "u", fake.slot, "profile.json");
  expect(await openHub(fake.dir, current())).toBeUndefined();
  fake.reparse = join(fake.home, ".oma-hub");
  expect(await openHub(fake.dir, current())).toBeUndefined();
  fake.reparse = "";
  fake.acl.set(config, descriptor(otherSid));
  expect(await openHub(fake.dir, current())).toBeUndefined();
  fake.acl.set(config, descriptor(accountSid, [accountSid, otherSid]));
  expect(await openHub(fake.dir, current())).toBeUndefined();
  fake.acl.clear();
  fake.files.delete(config);
  await capture("decision.made", decision);
  expect(fake.logs.size).toBe(1);
  expect(fake.spawn).not.toHaveBeenCalled();
  expect(fake.requests).not.toHaveBeenCalled();
  expect(fake.keyReads).toBe(0);
});

it.each(["missing", "wrong owner", "shared", "reparse point", "hard link"])(
  "quarantines a Windows key before reading its contents (%s)",
  async (problem) => {
    select(b);
    const path = join(fake.home, ".oma-hub", `${b}.key`);
    if (problem === "missing") fake.files.delete(path);
    if (problem === "wrong owner") fake.acl.set(path, descriptor(otherSid));
    if (problem === "shared")
      fake.acl.set(path, descriptor(accountSid, [accountSid, otherSid]));
    if (problem === "reparse point") fake.reparse = path;
    if (problem === "hard link") fake.links = path;
    expect(await sync()).toMatchObject({ status: "quarantined" });
    expect(fake.requests).not.toHaveBeenCalled();
    expect(fake.keyReads).toBe(0);
  },
);

it("refuses an unsafe existing Windows journal or cache before writes, delivery or display", async () => {
  select(b);
  await capture("decision.made", decision);
  const { directory } = hubTarget(fake.dir, current());
  const journal = join(directory, `${digest("private-session")}.jsonl`);
  const original = fake.files.get(journal);
  expect(original).toBeTruthy();
  fake.acl.set(journal, descriptor(otherSid));
  await capture("blocker.raised", { summary: "Private" });
  expect(fake.files.get(journal)).toEqual(original);
  expect(await sync()).toMatchObject({ status: "quarantined" });
  expect(fake.requests).not.toHaveBeenCalled();
  fake.acl.clear();
  fake.reparse = directory;
  expect(await openHub(fake.dir, current())).toBeUndefined();
  fake.reparse = "";
  fake.acl.set(
    join(directory, "state.json"),
    descriptor(accountSid, [accountSid, otherSid]),
  );
  expect(await openHub(fake.dir, current())).toBeUndefined();
  expect(await sync()).toMatchObject({ status: "unavailable" });
  expect(fake.requests).not.toHaveBeenCalled();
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

const closeWork = () =>
  capture("work.checkpoint", { ...checkpoint, closed: true }, "closing");

it.each(["close first", "decision first"])(
  "drains the other local writer and quarantines a stale close (%s)",
  async (order) => {
    if (order === "close first") await closeWork();
    await capture("decision.made", decision, "other");
    if (order === "decision first") await closeWork();
    expect(await sync()).toMatchObject({
      status: "conflict",
      delivered: 1,
      revision: 1,
    });
    expect(ledger?.view).toMatchObject({
      closed: false,
      entries: [{ summary: { decision: decision.decision } }],
    });
    expect(await sync()).toMatchObject({ status: "quarantined" });
    const { readHubState } = await import("./hub-cache.js");
    const state = readHubState(hubTarget(fake.dir, current()));
    expect(state.view).toEqual(ledger?.view);
    expect(state.closeConflict).toBe(JSON.parse(bodies[1] ?? "{}").update.id);
    // The other writer committed again while the old conflict was reviewed.
    await capture("blocker.raised", { summary: "New blocker" }, "other");
    expect(await syncHub(fake.dir, { confirmClose: "1" })).toMatchObject({
      status: "conflict",
      delivered: 1,
      revision: 2,
    });
    expect(ledger?.view.entries).toHaveLength(2);
    expect(await syncHub(fake.dir, { confirmClose: "2" })).toMatchObject({
      status: "closed",
      remaining: 0,
    });
  },
);

it("preserves every writer across a lost ACK and a full drain before closing", async () => {
  await closeWork();
  for (let i = 0; i < 17; i++) {
    await capture(
      "decision.made",
      { ...decision, decision: `Choice ${i}` },
      "other",
    );
  }
  loseReply = true;
  expect(await sync()).toMatchObject({ status: "offline" });
  loseReply = false;
  expect(await syncHub(fake.dir, { recover: true })).toMatchObject({
    status: "synced",
    revision: 16,
    delivered: 16,
    remaining: 2,
  });
  expect(bodies[0]).toBe(bodies[1]);
  // A guessed future revision cannot pre-authorize the unseen seventeenth update.
  expect(await syncHub(fake.dir, { confirmClose: "17" })).toMatchObject({
    status: "conflict",
    delivered: 1,
    revision: 17,
  });
  expect(ledger?.view).toMatchObject({
    closed: false,
    entries: [{ seq: 17, summary: { decision: "Choice 16" } }],
  });
  expect(await syncHub(fake.dir, { confirmClose: "17" })).toMatchObject({
    status: "closed",
    remaining: 0,
  });
});

it("closes an uncontested writer after its own queued predecessor", async () => {
  await capture("decision.made", decision, "closing");
  await closeWork();
  expect(await sync()).toMatchObject({
    status: "closed",
    delivered: 2,
    remaining: 0,
  });
  expect(ledger?.view).toMatchObject({
    closed: true,
    revision: 2,
    entries: [],
  });
});

it("quarantines a post-close update in the same stream without reordering it", async () => {
  await closeWork();
  await capture("decision.made", decision, "closing");
  expect(await sync()).toMatchObject({ status: "quarantined", delivered: 0 });
  expect(fake.requests).not.toHaveBeenCalled();
  expect(fake.logs.get(join(fake.dir, "closing"))).toHaveLength(2);
});

it.each([
  {
    stage: "predecessor",
    result: { status: "conflict", delivered: 2, revision: 2 },
    subsequent: { status: "quarantined" },
    entries: 2,
  },
  {
    stage: "tombstone",
    result: { status: "closed", delivered: 1, remaining: 1 },
    subsequent: { status: "closed", remaining: 1 },
    entries: 0,
  },
])(
  "accounts for a local append while the $stage is in flight",
  async ({ stage, result, subsequent, entries }) => {
    if (stage === "predecessor")
      await capture("decision.made", decision, "closing");
    await closeWork();
    const sid = "late";
    const handoff = resolveHandoffScope(fake.dir, sid);
    const hub = await openHub(fake.dir, handoff);
    expect(hub).toBeDefined();
    const event: OmaEvent = {
      sid,
      handoff,
      writerPid: 1,
      eventId: "late-decision",
      ts: new Date().toISOString(),
      kind: "decision.made",
      payload: decision,
    };
    const save = vi.spyOn(store, "save").mockImplementationOnce((value) => {
      ledger = value;
      hub?.prepare(event);
      fake.logs.set(join(fake.dir, sid), [event]);
    });
    try {
      expect(await sync()).toMatchObject(result);
      expect(ledger?.view.entries).toHaveLength(entries);
      const count = fake.requests.mock.calls.length;
      expect(await sync()).toMatchObject(subsequent);
      expect(fake.requests).toHaveBeenCalledTimes(count);
    } finally {
      save.mockRestore();
    }
  },
);
