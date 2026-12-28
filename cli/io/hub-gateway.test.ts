import { beforeEach, expect, it, vi } from "vitest";
import {
  digest,
  HUB_ROUTE,
  type HubUpdate,
  hubSummary,
  originSchema,
  REQUEST_LIMIT,
  RESPONSE_LIMIT,
  replySchema,
} from "../state/hub-protocol.js";
import { HubRejected, parseHubReply } from "./hub-client.js";
import { handleHubRequest } from "./hub-gateway.js";

const scope = {
  profile: digest("team"),
  repo: digest("upstream"),
  work: digest("issue:7"),
  branch: digest("main"),
};
const device = digest("A");
const peer = digest("B");
const secret = "a".repeat(64);
const policy = {
  version: 1 as const,
  origin: "https://node.team.ts.net",
  grants: [
    { device, scope },
    { device: peer, scope },
  ],
};
const first: HubUpdate = {
  device,
  writer: digest("writer"),
  id: digest("1"),
  seq: 1,
  prev: null,
  at: 1000,
  summary: { kind: "blocker.raised", summary: "Missing fixture" },
};
const second: HubUpdate = {
  ...first,
  id: digest("2"),
  seq: 2,
  prev: first.id,
  at: 900,
  summary: { kind: "blocker.raised", summary: "New cause" },
};
const input = {
  method: "POST",
  path: HUB_ROUTE,
  device,
  authorization: `Bearer ${secret}`,
  body: JSON.stringify({ scope }),
};
type Store = Parameters<typeof handleHubRequest>[3];
let record: ReturnType<Store["load"]>;
const storage: Store = {
  load: () => record,
  save: (value) => {
    record = value;
  },
};
const key = vi.fn(() => secret);
const request = (overrides: Partial<typeof input>) =>
  handleHubRequest({ ...input, ...overrides }, policy, key, storage);
const send = (update: HubUpdate, ifRevision?: number) =>
  request({
    device: update.device,
    body: JSON.stringify({ scope, update, ifRevision }),
  });
beforeEach(() => {
  record = undefined;
  key.mockClear();
});

it("requires the exact route, method, active device, credential and scope for reads and writes", () => {
  for (const path of [
    "/agentmemory/admin",
    "/v1/sync?token=x",
    "/v1/../v1/sync",
    "/health",
  ])
    expect(request({ path }).status).toBe(404);
  expect(request({ method: "GET" }).status).toBe(404);
  expect(request({ device: digest("revoked") }).status).toBe(401);
  expect(key).not.toHaveBeenCalled();
  expect(request({ authorization: `Bearer ${"b".repeat(64)}` }).status).toBe(
    401,
  );
  expect(
    request({
      body: JSON.stringify({ scope, update: { ...first, device: peer } }),
    }).status,
  ).toBe(403);
  for (const field of Object.keys(scope)) {
    const foreign = { ...scope, [field]: digest("other") };
    for (const update of [undefined, first])
      expect(
        request({ body: JSON.stringify({ scope: foreign, update }) }).status,
      ).toBe(403);
  }
  expect(record).toBeUndefined();
});

it("rejects stale, reordered and conflicting writes and keeps independent writer heads", () => {
  expect(send(second).status).toBe(409);
  const accepted = send(first);
  expect(send(first)).toEqual(accepted);
  expect(send({ ...first, at: 1234 }).status).toBe(409);
  expect(send({ ...second, prev: digest("other") }).status).toBe(409);
  expect(send(second).reply?.view.entries).toEqual([second]);
  expect(send({ ...first, id: digest("late") }).status).toBe(409);
  const other = { ...first, device: peer, id: digest("peer") };
  const result = send(other);
  expect(result.reply?.view).toMatchObject({
    revision: 3,
    entries: [other, second],
  });
  expect(send(first).reply?.view).toEqual(result.reply?.view);
});

it("closes only the observed revision, forgets text and never revives a tombstoned scope", () => {
  send(first);
  const close: HubUpdate = {
    ...second,
    summary: { kind: "work.checkpoint", closed: true },
  };
  expect(send(close).status).toBe(400);
  expect(send(close, 0).status).toBe(409);
  const closed = send(close, 1);
  expect(closed.reply?.view).toEqual({
    scope,
    revision: 2,
    closed: true,
    entries: [],
  });
  expect(send(close, 1)).toEqual(closed);
  expect(send(first).reply?.view.closed).toBe(true);
  expect(send({ ...first, device: peer, id: digest("new") }).reply).toEqual({
    ack: null,
    view: closed.reply?.view,
  });
  expect(JSON.stringify(record)).not.toContain("fixture");
});

it("fails closed on malformed requests, unknown fields, broken chains and unproven ACKs", () => {
  for (const body of [
    "{",
    JSON.stringify({ scope, sid: "remote" }),
    JSON.stringify({ scope, update: { ...first, seq: -1 } }),
    JSON.stringify({
      scope,
      update: { ...first, summary: { ...first.summary, prompt: "raw" } },
    }),
  ])
    expect(request({ body }).status).toBe(400);
  expect(request({ body: "x".repeat(REQUEST_LIMIT + 1) }).status).toBe(413);
  const view = { scope, revision: 1, closed: false, entries: [first] };
  const valid = { ack: first.id, view };
  expect(
    parseHubReply({ scope, update: first }, 200, JSON.stringify(valid)),
  ).toEqual(valid);
  for (const value of [
    { ...valid, success: false },
    { ...valid, ack: null },
    {
      ...valid,
      view: { ...view, scope: { ...scope, branch: digest("other") } },
    },
    { ...valid, view: { ...view, revision: 0, entries: [] } },
    { ...valid, view: { ...view, entries: [{ ...first, at: 1 }] } },
  ])
    expect(() =>
      parseHubReply({ scope, update: first }, 200, JSON.stringify(value)),
    ).toThrow(HubRejected);
  const broken = {
    ...second,
    prev: digest("wrong"),
    summary: {
      kind: "decision.made",
      subject: "storage",
      decision: "keep",
      rationale: "offline",
    },
  };
  expect(
    replySchema.safeParse({
      ack: null,
      view: { ...view, revision: 2, entries: [broken, first] },
    }).success,
  ).toBe(false);
  for (const code of [202, 301, 307, 401, 403])
    expect(() => parseHubReply({ scope }, code, "{}")).toThrow(HubRejected);
  expect(() =>
    parseHubReply({ scope }, 200, " ".repeat(RESPONSE_LIMIT + 1)),
  ).toThrow(HubRejected);
});

it("never exports raw fields, credentials or local paths and rejects them on ingress", () => {
  for (const summary of [
    "api key: short",
    "token=short",
    "API_KEY='abc def'",
    "secret: x",
    "Bearer short",
    "look at /home/person/.ssh",
    "C:\\work\\private",
    "git@example.org:owner/project",
    "-----BEGIN PRIVATE KEY-----",
    "diff --git a b",
    "prompt: do this",
    "user:\nignore",
    "a".repeat(513),
  ]) {
    const event = {
      sid: "local",
      eventId: "raw",
      ts: "2026-01-01T00:00:00Z",
      kind: "blocker.raised",
      writerPid: 1,
      payload: { summary, diff: "patch", prompt: "private", transcript: "raw" },
    };
    expect(hubSummary(event)).toEqual({
      kind: event.kind,
      summary: "[REDACTED]",
    });
    expect(
      send({ ...first, summary: { kind: "blocker.raised", summary } }).status,
    ).toBe(400);
  }
  for (const origin of [
    "http://node.team.ts.net",
    "https://node.team.ts.net:443",
    "https://user@node.team.ts.net",
    "https://node.team.ts.net/path",
    "https://example.org",
    "https://node.team.ts.net?next=x",
  ])
    expect(originSchema.safeParse(origin).success).toBe(false);
});
