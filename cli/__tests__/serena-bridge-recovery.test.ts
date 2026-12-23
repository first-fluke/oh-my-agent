/**
 * A bridge must bring back a shared daemon that dies mid-session.
 *
 * The transport used to proxy a fixed URL: once the daemon was gone every
 * later call failed until the user reconnected the MCP server by hand. These
 * tests drive the real transport against a fake HTTP layer — the daemon
 * refuses connections, the bridge re-runs the ensure step, switches to the
 * new URL and replays the handshake, and the host's next call is answered.
 */

import { EventEmitter } from "node:events";
import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
  afterEach,
  beforeEach,
  describe,
  expect,
  it,
  type MockInstance,
  vi,
} from "vitest";
import {
  isCodeIntelligenceUnavailable,
  recordCodeIntelligenceUnavailable,
} from "../../.agents/hooks/core/code-intelligence-unavailable.ts";
import { clearBridgeRuntimeListeners } from "../io/mcp-bridge.js";
import { storeSerenaHandshake } from "../io/serena-daemon/handshake-ask.js";
import { _setOmaStateDirForTests } from "../io/serena-daemon/registry.js";

const mocks = vi.hoisted(() => ({
  ensureSerenaDaemon: vi.fn(),
  detachClient: vi.fn(),
  prepareSerenaRuntime: vi.fn<
    () => { runtimeRevision?: string; adapter?: { revision: string } }
  >(() => ({ runtimeRevision: undefined })),
  validateSerenaConfigs: vi.fn(),
  scheduleSerenaDaemonCleanup: vi.fn(),
  storeSerenaHandshakeDetached: vi.fn<(root: string) => Promise<void>>(),
  http: { get: vi.fn(), request: vi.fn() },
}));

vi.mock("../io/serena-daemon.js", async (importOriginal) => ({
  ...(await importOriginal<typeof import("../io/serena-daemon.js")>()),
  ensureSerenaDaemon: mocks.ensureSerenaDaemon,
  detachClient: mocks.detachClient,
}));

vi.mock("../io/serena-managed-runtime.js", () => ({
  prepareSerenaRuntime: mocks.prepareSerenaRuntime,
}));

vi.mock("../io/serena-config.js", () => ({
  validateSerenaConfigs: mocks.validateSerenaConfigs,
}));

vi.mock("../platform/serena-daemon-gc-service.js", () => ({
  scheduleSerenaDaemonCleanup: mocks.scheduleSerenaDaemonCleanup,
}));

vi.mock("../platform/serena-handshake.js", () => ({
  storeSerenaHandshakeDetached: mocks.storeSerenaHandshakeDetached,
}));

vi.mock("node:http", async () => ({ default: mocks.http, ...mocks.http }));
vi.mock("node:https", async () => ({ default: mocks.http, ...mocks.http }));

const { bridge } = await import("../commands/bridge/run.js");

const PROTOCOL = "2025-06-18";
const INITIALIZE = {
  jsonrpc: "2.0",
  id: 1,
  method: "initialize",
  params: { protocolVersion: PROTOCOL },
};
const INITIALIZED = {
  jsonrpc: "2.0",
  method: "notifications/initialized",
};
const call = (id: number) => ({
  jsonrpc: "2.0",
  id,
  method: "tools/call",
  params: { name: "serena_repl" },
});

interface FakeResponse extends EventEmitter {
  statusCode: number;
  headers: Record<string, string>;
  resume: () => void;
}

interface FakeRequest extends EventEmitter {
  options: Record<string, unknown>;
  written: string[];
  write: (chunk: string) => void;
  end: () => void;
  destroy: () => void;
  setTimeout: () => void;
  respond: (res: FakeResponse) => void;
}

function makeRequest(
  options: Record<string, unknown>,
  cb?: (res: FakeResponse) => void,
): FakeRequest {
  const req = new EventEmitter() as FakeRequest;
  req.options = options;
  req.written = [];
  req.write = (chunk: string) => {
    req.written.push(String(chunk));
  };
  req.end = () => {};
  req.destroy = () => {};
  req.setTimeout = () => {};
  req.respond = (res: FakeResponse) => {
    cb?.(res);
  };
  return req;
}

function makeResponse(
  statusCode = 200,
  headers: Record<string, string> = {},
): FakeResponse {
  const res = new EventEmitter() as FakeResponse;
  res.statusCode = statusCode;
  res.headers = { "content-type": "application/json", ...headers };
  res.resume = () => {};
  return res;
}

let root: string;
let projectDir: string;
let omaHomeDir: string;
let requests: FakeRequest[];
let stdinHandler: ((chunk: string) => void) | null;
let stdoutWrite: MockInstance;

function send(message: unknown): void {
  stdinHandler?.(`${JSON.stringify(message)}\n`);
}

function posts(): FakeRequest[] {
  return requests.filter((req) => req.options.method === "POST");
}

function lastPost(): FakeRequest {
  const last = posts().at(-1);
  if (!last) throw new Error("expected a POST request");
  return last;
}

function portOf(req: FakeRequest): number {
  return Number(req.options.port);
}

function bodyOf(req: FakeRequest): string {
  return req.written.at(-1) ?? "";
}

function reply(req: FakeRequest, message: unknown, sessionId?: string): void {
  const res = makeResponse(
    200,
    sessionId ? { "mcp-session-id": sessionId } : {},
  );
  req.respond(res);
  res.emit("data", JSON.stringify(message));
  res.emit("end");
}

function accept(req: FakeRequest): void {
  req.respond(makeResponse(202));
}

function replies(): Record<string, unknown>[] {
  return stdoutWrite.mock.calls.map(
    ([data]) => JSON.parse(String(data)) as Record<string, unknown>,
  );
}

function connectionRefused(): Error {
  return Object.assign(new Error("connect ECONNREFUSED 127.0.0.1"), {
    code: "ECONNREFUSED",
  });
}

async function openBridge(): Promise<void> {
  void bridge({ cwd: projectDir, context: "oma" }).catch(() => {});
  await vi.waitFor(() => {
    if (stdinHandler === null) throw new Error("bridge has not read stdin yet");
  });
}

/** Start the bridge on the shared-daemon path and complete the handshake. */
async function startBridge(): Promise<void> {
  await openBridge();
  send(INITIALIZE);
  reply(
    lastPost(),
    { jsonrpc: "2.0", id: 1, result: { protocolVersion: PROTOCOL } },
    "session-1",
  );
  send(INITIALIZED);
  accept(lastPost());
}

beforeEach(() => {
  vi.clearAllMocks();
  requests = [];
  stdinHandler = null;
  mocks.prepareSerenaRuntime.mockImplementation(() => ({
    runtimeRevision: undefined,
  }));
  mocks.http.request.mockImplementation(
    (options: Record<string, unknown>, cb?: (res: FakeResponse) => void) => {
      const req = makeRequest(options, cb);
      requests.push(req);
      return req;
    },
  );

  root = mkdtempSync(join(tmpdir(), "oma-bridge-recovery-"));
  projectDir = join(root, "project");
  omaHomeDir = join(root, "oma-home");
  mkdirSync(join(projectDir, ".agents"), { recursive: true });
  mkdirSync(join(projectDir, ".git"), { recursive: true });
  mkdirSync(omaHomeDir, { recursive: true });
  writeFileSync(
    join(projectDir, ".agents", "oma-config.yaml"),
    "providers:\n  code_intelligence: serena\n",
  );
  vi.stubEnv("OMA_HOME", omaHomeDir);

  const originalSetEncoding = process.stdin.setEncoding.bind(process.stdin);
  const originalOn = process.stdin.on.bind(process.stdin);
  vi.spyOn(process.stdin, "setEncoding").mockImplementation(
    originalSetEncoding,
  );
  vi.spyOn(process.stdin, "on").mockImplementation(
    (event: string | symbol, handler: (...args: unknown[]) => void) => {
      if (event === "data") stdinHandler = handler as (chunk: string) => void;
      return originalOn(event, handler);
    },
  );
  vi.spyOn(process.stdin, "resume").mockImplementation(() => process.stdin);
  vi.spyOn(console, "error").mockImplementation(() => {});
  stdoutWrite = vi
    .spyOn(process.stdout, "write")
    .mockImplementation(() => true);
});

afterEach(() => {
  clearBridgeRuntimeListeners();
  vi.restoreAllMocks();
  vi.unstubAllEnvs();
  rmSync(root, { recursive: true, force: true });
});

describe("bridge recovery after the shared daemon dies", () => {
  it("restarts the daemon, switches URL and answers the next call", async () => {
    mocks.ensureSerenaDaemon
      .mockResolvedValueOnce({
        url: "http://127.0.0.1:12341/mcp",
        port: 12341,
        started: false,
      })
      .mockResolvedValueOnce({
        url: "http://127.0.0.1:12342/mcp",
        port: 12342,
        started: true,
      });
    await startBridge();

    // A marker left by an earlier failure must be cleared once the daemon is back.
    recordCodeIntelligenceUnavailable(projectDir, "serena", "stale");

    // A call reaches the first daemon, which then dies mid-session.
    send(call(2));
    const failing = lastPost();
    expect(portOf(failing)).toBe(12341);
    failing.emit("error", connectionRefused());

    // The host keeps working while the daemon is being replaced.
    send(call(3));

    await vi.waitFor(() =>
      expect(mocks.ensureSerenaDaemon).toHaveBeenCalledTimes(2),
    );
    await vi.waitFor(() => {
      const post = lastPost();
      expect(portOf(post)).toBe(12342);
      expect(bodyOf(post)).toBe(JSON.stringify(INITIALIZE));
    });

    // New session on the new URL, then the queued call is forwarded.
    reply(
      lastPost(),
      { jsonrpc: "2.0", id: 1, result: { protocolVersion: PROTOCOL } },
      "session-2",
    );
    expect(bodyOf(lastPost())).toBe(JSON.stringify(INITIALIZED));
    accept(lastPost());

    const retried = lastPost();
    expect(portOf(retried)).toBe(12342);
    expect(bodyOf(retried)).toBe(JSON.stringify(call(3)));
    reply(retried, { jsonrpc: "2.0", id: 3, result: { ok: true } });

    const answered = replies();
    expect(answered).toEqual([
      expect.objectContaining({ id: 1, result: { protocolVersion: PROTOCOL } }),
      expect.objectContaining({ id: 2, error: expect.any(Object) }),
      expect.objectContaining({ id: 3, result: { ok: true } }),
    ]);
    expect(isCodeIntelligenceUnavailable(projectDir, "serena")).toBe(false);
  });

  it("records the marker and fails the queued call when the restart fails", async () => {
    mocks.ensureSerenaDaemon
      .mockResolvedValueOnce({
        url: "http://127.0.0.1:12341/mcp",
        port: 12341,
        started: false,
      })
      .mockResolvedValueOnce(null);

    await startBridge();

    send(call(2));
    lastPost().emit("error", connectionRefused());
    send(call(3));

    await vi.waitFor(() =>
      expect(mocks.ensureSerenaDaemon).toHaveBeenCalledTimes(2),
    );
    await vi.waitFor(() => {
      const answered = replies();
      expect(answered.some((r) => r.id === 2 && r.error)).toBe(true);
      expect(answered.some((r) => r.id === 3 && r.error)).toBe(true);
    });

    expect(isCodeIntelligenceUnavailable(projectDir, "serena")).toBe(true);
    expect(mocks.detachClient).toHaveBeenCalled();
  });

  it("runs one recovery attempt at a time", async () => {
    let release: (value: unknown) => void = () => {};
    const replacement = new Promise((resolve) => {
      release = resolve;
    });
    mocks.ensureSerenaDaemon
      .mockResolvedValueOnce({
        url: "http://127.0.0.1:12341/mcp",
        port: 12341,
        started: false,
      })
      .mockReturnValueOnce(replacement);

    await startBridge();

    send(call(2));
    const first = lastPost();
    send(call(3));
    const second = lastPost();
    first.emit("error", connectionRefused());
    second.emit("error", connectionRefused());

    await vi.waitFor(() =>
      expect(mocks.ensureSerenaDaemon).toHaveBeenCalledTimes(2),
    );
    release({
      url: "http://127.0.0.1:12342/mcp",
      port: 12342,
      started: true,
    });

    await vi.waitFor(() => {
      const post = lastPost();
      expect(portOf(post)).toBe(12342);
      expect(bodyOf(post)).toBe(JSON.stringify(INITIALIZE));
    });
    // The second failure joined the first attempt instead of starting its own.
    expect(mocks.ensureSerenaDaemon).toHaveBeenCalledTimes(2);
  });
});

describe("bridge without a running daemon", () => {
  const HANDSHAKE = { protocolVersion: PROTOCOL, serverInfo: { name: "S" } };
  const TOOLS = { tools: [{ name: "serena_repl" }] };
  const LIST = { jsonrpc: "2.0", id: 9, method: "tools/list" };
  const daemon = (port: number) => ({
    url: `http://127.0.0.1:${port}/mcp`,
    port,
    started: true,
  });

  const DISCOVER = {
    jsonrpc: "2.0",
    id: 0,
    method: "server/discover",
    params: {
      _meta: { "io.modelcontextprotocol/protocolVersion": "2026-07-28" },
    },
  };
  /** What the detached process does: ask Serena once and store the answers. */
  const storeAnswers = (folder: string, tools: unknown = TOOLS) =>
    storeSerenaHandshake(folder, "a1", {
      ask: async () => ({
        [`initialize@${PROTOCOL}`]: HANDSHAKE,
        "tools/list": tools as Record<string, unknown>,
      }),
    });

  beforeEach(() => {
    _setOmaStateDirForTests(join(root, "serena-state"));
    vi.stubEnv("SERENA_HOME", join(root, "serena-home"));
    mocks.prepareSerenaRuntime.mockImplementation(() => ({
      runtimeRevision: "r1",
      adapter: { revision: "a1" },
    }));
    mocks.storeSerenaHandshakeDetached.mockImplementation((folder) =>
      storeAnswers(folder),
    );
  });

  afterEach(() => _setOmaStateDirForTests(null));

  /** Answer the handshake the bridge replays against a daemon it started. */
  async function acceptReplay(port: number): Promise<void> {
    await vi.waitFor(() => {
      if (
        portOf(lastPost()) !== port ||
        bodyOf(lastPost()) !== JSON.stringify(INITIALIZE)
      )
        throw new Error("the handshake was not replayed yet");
    });
    reply(
      lastPost(),
      { jsonrpc: "2.0", id: 1, result: HANDSHAKE },
      `session-${port}`,
    );
    accept(lastPost());
  }

  it("answers a newer host's probe without starting Serena", async () => {
    // What the Antigravity CLI sends in a session that only reads its limits.
    await openBridge();
    send(DISCOVER);
    send(INITIALIZE);
    send(INITIALIZED);
    send(LIST);

    expect(replies()).toEqual([
      expect.objectContaining({
        id: 0,
        error: expect.objectContaining({ code: -32601 }),
      }),
      { jsonrpc: "2.0", id: 1, result: HANDSHAKE },
      { jsonrpc: "2.0", id: 9, result: TOOLS },
    ]);
    expect(requests).toEqual([]);
    expect(mocks.ensureSerenaDaemon).not.toHaveBeenCalled();
  });

  it("keeps Serena off after a first session that ended before the answers were stored", async () => {
    let finish = async (): Promise<void> => {};
    mocks.storeSerenaHandshakeDetached.mockImplementationOnce(
      (folder) =>
        // The session is gone; only the detached process goes on.
        new Promise(() => {
          finish = () => storeAnswers(folder);
        }),
    );
    void bridge({ cwd: projectDir, context: "oma" }).catch(() => {});
    await vi.waitFor(() =>
      expect(mocks.storeSerenaHandshakeDetached).toHaveBeenCalledTimes(1),
    );
    await finish();

    await openBridge();
    send(INITIALIZE);
    expect(replies()).toEqual([{ jsonrpc: "2.0", id: 1, result: HANDSHAKE }]);
    expect(mocks.storeSerenaHandshakeDetached).toHaveBeenCalledTimes(1);
    expect(mocks.ensureSerenaDaemon).not.toHaveBeenCalled();
  });

  it("does not wait again after asking Serena failed", async () => {
    mocks.storeSerenaHandshakeDetached.mockImplementation((folder) =>
      storeSerenaHandshake(folder, "a1", {
        ask: () => Promise.reject(new Error("no answer")),
      }).catch(() => {}),
    );
    mocks.ensureSerenaDaemon.mockResolvedValue(daemon(12341));
    await openBridge();
    stdinHandler = null;
    await openBridge();
    expect(mocks.storeSerenaHandshakeDetached).toHaveBeenCalledTimes(1);
    expect(mocks.ensureSerenaDaemon).toHaveBeenCalledTimes(2);
  });

  it("does not store what a running server answers", async () => {
    // It can be one that was started before an update.
    mocks.storeSerenaHandshakeDetached.mockResolvedValue();
    mocks.ensureSerenaDaemon.mockResolvedValue(daemon(12341));
    await startBridge();
    send(LIST);
    reply(lastPost(), { jsonrpc: "2.0", id: 9, result: TOOLS });

    stdinHandler = null;
    await openBridge();
    expect(mocks.ensureSerenaDaemon).toHaveBeenCalledTimes(2);
  });

  it("connects from the stored answers and starts Serena on the first call", async () => {
    await storeAnswers(projectDir);

    // Another folder with the same tools, which has never run Serena.
    const other = join(root, "other");
    mkdirSync(join(other, ".git"), { recursive: true });
    projectDir = other;
    await openBridge();
    send(INITIALIZE);
    send(INITIALIZED);
    send(LIST);
    send({ jsonrpc: "2.0", id: 10, method: "ping" });

    expect(replies()).toEqual([
      { jsonrpc: "2.0", id: 1, result: HANDSHAKE },
      { jsonrpc: "2.0", id: 9, result: TOOLS },
      { jsonrpc: "2.0", id: 10, result: {} },
    ]);
    expect(requests).toEqual([]);
    expect(mocks.ensureSerenaDaemon).not.toHaveBeenCalled();
    expect(mocks.storeSerenaHandshakeDetached).not.toHaveBeenCalled();
    // Nothing runs, so there is nothing to clean up either.
    expect(mocks.scheduleSerenaDaemonCleanup).not.toHaveBeenCalled();

    mocks.ensureSerenaDaemon.mockResolvedValueOnce(daemon(12350));
    send(call(2));
    await acceptReplay(12350);
    expect(mocks.ensureSerenaDaemon).toHaveBeenCalledWith(
      expect.objectContaining({ root: other }),
    );
    expect(mocks.scheduleSerenaDaemonCleanup).toHaveBeenCalledTimes(1);
    expect(bodyOf(lastPost())).toBe(JSON.stringify(call(2)));
    reply(lastPost(), { jsonrpc: "2.0", id: 2, result: { ok: true } });
    expect(replies().at(-1)).toEqual({
      jsonrpc: "2.0",
      id: 2,
      result: { ok: true },
    });
  });

  /** Open a bridge in a folder Serena set up itself, after one OMA set up. */
  async function openAfterOmaProject(settings = ""): Promise<void> {
    const setUp = (folder: string, yml: string) => {
      mkdirSync(join(folder, ".serena"), { recursive: true });
      writeFileSync(join(folder, ".serena", "project.yml"), yml);
    };
    setUp(
      projectDir,
      "project_name: repo\nagent_interface: REPL\nexcluded_tools:\n- write_memory\n- onboarding\n",
    );
    await storeAnswers(projectDir);

    projectDir = join(root, "brief");
    setUp(
      projectDir,
      `project_name: brief\nagent_interface:\nexcluded_tools: []\nread_only: false\n${settings}`,
    );
  }

  it("leaves Serena off for killed sessions in a folder that never stored answers", async () => {
    await openAfterOmaProject();

    for (const _session of ["first", "second"]) {
      stdoutWrite.mockClear();
      stdinHandler = null;
      await openBridge();
      send(INITIALIZE);
      send(INITIALIZED);
      send(LIST);
      expect(replies()).toEqual([
        { jsonrpc: "2.0", id: 1, result: HANDSHAKE },
        { jsonrpc: "2.0", id: 9, result: TOOLS },
      ]);
      // Killed hard: none of the bridge's exit handlers run.
      clearBridgeRuntimeListeners();
    }
    expect(requests).toEqual([]);
    expect(mocks.ensureSerenaDaemon).not.toHaveBeenCalled();
    expect(mocks.storeSerenaHandshakeDetached).not.toHaveBeenCalled();
  });

  it.each(["excluded_apis: [edit]\n", "included_apis: [ext]\n"])(
    "does not use answers stored for other REPL operations (%j)",
    async (settings) => {
      await openAfterOmaProject(settings);
      const others = { tools: [{ name: "other operations" }] };
      mocks.storeSerenaHandshakeDetached.mockImplementationOnce((folder) =>
        storeAnswers(folder, others),
      );
      await openBridge();
      send(LIST);
      expect(replies()).toEqual([{ jsonrpc: "2.0", id: 9, result: others }]);
    },
  );

  it("starts Serena at once for a host that asks for another protocol", async () => {
    await openBridge();
    mocks.ensureSerenaDaemon.mockResolvedValueOnce(daemon(12351));
    const older = {
      ...INITIALIZE,
      id: 20,
      params: { protocolVersion: "2024-11-05" },
    };
    send(older);
    await vi.waitFor(() => {
      expect(portOf(lastPost())).toBe(12351);
      expect(bodyOf(lastPost())).toBe(JSON.stringify(older));
    });
  });

  it("stays off after Serena ended while idle, until the next call", async () => {
    mocks.ensureSerenaDaemon.mockResolvedValueOnce(daemon(12341));
    await openBridge();
    send(INITIALIZE);
    send(INITIALIZED);
    send(call(2));
    await acceptReplay(12341);
    reply(lastPost(), { jsonrpc: "2.0", id: 2, result: { ok: true } });
    const stream = requests
      .filter((req) => req.options.method === "GET")
      .at(-1);
    const res = makeResponse(200, { "content-type": "text/event-stream" });
    stream?.respond(res);
    res.emit("end");

    send({ ...LIST, id: 11 });
    expect(replies().at(-1)).toEqual({ jsonrpc: "2.0", id: 11, result: TOOLS });
    expect(mocks.ensureSerenaDaemon).toHaveBeenCalledTimes(1);

    mocks.ensureSerenaDaemon.mockResolvedValueOnce(daemon(12352));
    send(call(3));
    await acceptReplay(12352);
    expect(bodyOf(lastPost())).toBe(JSON.stringify(call(3)));
  });

  it("says that the project folder is gone, and goes on once it is back", async () => {
    await openBridge();
    send(INITIALIZE);
    send(INITIALIZED);
    rmSync(projectDir, { recursive: true });
    send(call(4));
    await vi.waitFor(() =>
      expect(replies().at(-1)).toMatchObject({
        id: 4,
        error: {
          message: expect.stringContaining(
            `the project folder ${projectDir} was deleted or moved`,
          ),
        },
      }),
    );
    expect(mocks.ensureSerenaDaemon).not.toHaveBeenCalled();
    expect(existsSync(projectDir)).toBe(false);

    mkdirSync(join(projectDir, ".git"), { recursive: true });
    mocks.ensureSerenaDaemon.mockResolvedValueOnce(daemon(12354));
    send(call(5));
    await acceptReplay(12354);
    expect(bodyOf(lastPost())).toBe(JSON.stringify(call(5)));
  });

  it("tries again with the next call after a failed start", async () => {
    await openBridge();
    send(INITIALIZE);
    send(INITIALIZED);
    mocks.ensureSerenaDaemon.mockResolvedValueOnce(null);
    send(call(4));
    await vi.waitFor(() =>
      expect(replies().at(-1)).toEqual(
        expect.objectContaining({ id: 4, error: expect.any(Object) }),
      ),
    );
    expect(isCodeIntelligenceUnavailable(projectDir, "serena")).toBe(true);

    mocks.ensureSerenaDaemon.mockResolvedValueOnce(daemon(12353));
    send(call(5));
    await acceptReplay(12353);
    expect(bodyOf(lastPost())).toBe(JSON.stringify(call(5)));
    expect(isCodeIntelligenceUnavailable(projectDir, "serena")).toBe(false);
  });
});
