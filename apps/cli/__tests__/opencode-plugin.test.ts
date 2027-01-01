import {
  copyFileSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import {
  afterAll,
  afterEach,
  beforeEach,
  describe,
  expect,
  it,
  vi,
} from "vitest";
import {
  installOpencodePlugin,
  OPENCODE_PLUGIN_DIR,
  OPENCODE_PLUGIN_ENTRY,
  registerOpencodePlugin,
} from "../platform/opencode-plugin-composer.js";
import { writeLauncher } from "../test/launcher.js";

const REPO_ROOT = join(__dirname, "../../..");

describe("installOpencodePlugin", () => {
  let target: string;

  beforeEach(() => {
    target = mkdtempSync(join(tmpdir(), "oma-opencode-"));
  });

  afterAll(() => {
    // Individual test bodies clean up their own temp dirs.
  });

  it("installs only the bridge and its 2.x entry", () => {
    installOpencodePlugin(REPO_ROOT, target);
    expect(readdirSync(join(target, OPENCODE_PLUGIN_DIR)).sort()).toEqual([
      "index.ts",
      "oma.ts",
    ]);
    rmSync(target, { recursive: true, force: true });
  });

  it("adds the OpenCode 2.x directory entry for opencode but not for Kilo", () => {
    // OpenCode 2.x skips the configured oma.ts file path and loads the
    // auto-discovered plugins/oma/ directory through its index module.
    installOpencodePlugin(REPO_ROOT, target);
    const entry = join(target, OPENCODE_PLUGIN_DIR, "index.ts");
    expect(existsSync(entry)).toBe(true);
    const src = readFileSync(entry, "utf-8");
    expect(src).toContain('const PLUGIN_ID = "oh-my-agent"');
    expect(src).toContain("id: identity.id");
    expect(src).toContain("async setup(");
    expect(src).toContain('import legacy from "./oma.ts"');

    installOpencodePlugin(REPO_ROOT, target, "kilo");
    expect(existsSync(join(target, ".kilo", "plugins", "oma", "oma.ts"))).toBe(
      true,
    );
    expect(
      existsSync(join(target, ".kilo", "plugins", "oma", "index.ts")),
    ).toBe(false);
    rmSync(target, { recursive: true, force: true });
  });

  it("copies bridge to correct dir: .opencode/plugins/oma/oma.ts", () => {
    installOpencodePlugin(REPO_ROOT, target);
    const bridgePath = join(target, OPENCODE_PLUGIN_DIR, "oma.ts");
    expect(existsSync(bridgePath)).toBe(true);
    rmSync(target, { recursive: true, force: true });
  });

  it("is idempotent across repeated installs", () => {
    installOpencodePlugin(REPO_ROOT, target);
    expect(() => installOpencodePlugin(REPO_ROOT, target)).not.toThrow();
    expect(existsSync(join(target, OPENCODE_PLUGIN_DIR, "oma.ts"))).toBe(true);
    rmSync(target, { recursive: true, force: true });
  });

  it("second install produces byte-identical bridge content", () => {
    installOpencodePlugin(REPO_ROOT, target);
    const bridgePath = join(target, OPENCODE_PLUGIN_DIR, "oma.ts");
    const first = readFileSync(bridgePath, "utf-8");

    installOpencodePlugin(REPO_ROOT, target);
    const second = readFileSync(bridgePath, "utf-8");

    expect(first).toBe(second);
    rmSync(target, { recursive: true, force: true });
  });
});

describe("opencode 2.x entry — one active install per session", () => {
  // OpenCode 2.x loads the global config dir plus the `.opencode` of every
  // ancestor of the session directory and fails a second plugin whose id is
  // taken ("Duplicate plugin ID"). Each case lays the real entry out the way
  // the installer does and imports it from there, since the entry derives its
  // identity from its own path.
  const ENTRY_SOURCE_DIR = join(
    REPO_ROOT,
    ".agents",
    "hooks",
    "variants",
    "opencode",
  );
  const V2_HOOKS = [
    "session:prompt",
    "session:context",
    "tool:execute.before",
    "tool:execute.after",
    "session:experimental.idle",
  ];
  const SHADOWED_ID = /^oh-my-agent\.shadowed-[0-9a-f]{8}$/;

  type Entry = { id: string; setup: (ctx: unknown) => Promise<void> };

  let root: string;
  let importSeq = 0;

  beforeEach(() => {
    root = mkdtempSync(join(tmpdir(), "oma-opencode-entry-"));
    // Keep a developer's real global install out of the picture.
    vi.stubEnv("XDG_CONFIG_HOME", join(root, "xdg"));
  });

  afterEach(() => {
    vi.unstubAllEnvs();
    rmSync(root, { recursive: true, force: true });
  });

  /** Copy the entry (and optionally only the pre-2.x bridge) into a dir. */
  function place(pluginDir: string, files = ["index.ts", "oma.ts"]): string {
    mkdirSync(pluginDir, { recursive: true });
    for (const file of files) {
      copyFileSync(join(ENTRY_SOURCE_DIR, file), join(pluginDir, file));
    }
    return pluginDir;
  }

  function placeProject(projectRoot: string, files?: string[]): string {
    return place(join(projectRoot, OPENCODE_PLUGIN_DIR), files);
  }

  function placeGlobal(): string {
    return place(join(root, "xdg", "opencode", "plugins", "oma"));
  }

  /** Import an installed entry fresh: its identity is fixed at module scope. */
  async function load(pluginDir: string): Promise<Entry> {
    const href = pathToFileURL(join(pluginDir, "index.ts")).href;
    const mod = await import(`${href}?t=${importSeq++}`);
    return mod.default as Entry;
  }

  /** Run `setup` against a stub v2 context and return the hooks it registered. */
  async function registeredHooks(
    entry: Entry,
    directory: string,
  ): Promise<string[]> {
    const hooks: string[] = [];
    const domain = (name: string) => ({
      hook: async (hook: string) => {
        hooks.push(`${name}:${hook}`);
      },
    });
    await entry.setup({
      location: { directory },
      session: domain("session"),
      tool: domain("tool"),
    });
    return hooks;
  }

  it("keeps the plain id and registers every hook for a lone project install", async () => {
    const project = join(root, "project");
    const entry = await load(placeProject(project));

    expect(entry.id).toBe("oh-my-agent");
    expect(await registeredHooks(entry, project)).toEqual(V2_HOOKS);
  });

  it("scopes the id of a worktree nested in a checkout that has its own install", async () => {
    const checkout = join(root, "checkout");
    const worktree = join(checkout, "worktree");
    const outer = await load(placeProject(checkout));
    const inner = await load(placeProject(worktree));

    expect(outer.id).toBe("oh-my-agent");
    expect(inner.id).toMatch(SHADOWED_ID);
    // The checkout's install serves the worktree session; the nested one
    // must not run every hook a second time.
    expect(await registeredHooks(outer, worktree)).toEqual(V2_HOOKS);
    expect(await registeredHooks(inner, worktree)).toEqual([]);
  });

  it("finds an outer install across directories that have none", async () => {
    const outerRoot = join(root, "workspace");
    const project = join(outerRoot, "group", "team", "project");
    placeProject(outerRoot);

    expect((await load(placeProject(project))).id).toMatch(SHADOWED_ID);
  });

  it("gives every shadowed install on one ancestor chain a distinct id", async () => {
    const checkout = join(root, "checkout");
    const worktree = join(checkout, "worktree");
    const nested = join(worktree, "nested");
    const ids = [
      (await load(placeProject(checkout))).id,
      (await load(placeProject(worktree))).id,
      (await load(placeProject(nested))).id,
    ];

    expect(ids[0]).toBe("oh-my-agent");
    expect(new Set(ids).size).toBe(3);
  });

  it("shadows a project install next to a global one, never the global one", async () => {
    const project = join(root, "project");
    const globalEntry = await load(placeGlobal());
    const projectEntry = await load(placeProject(project));

    expect(globalEntry.id).toBe("oh-my-agent");
    expect(projectEntry.id).toMatch(SHADOWED_ID);
    expect(await registeredHooks(globalEntry, project)).toEqual(V2_HOOKS);
    expect(await registeredHooks(projectEntry, project)).toEqual([]);
  });

  it("ignores an outer install that predates the 2.x entry", async () => {
    // OpenCode 2.x never loads a plugins/oma/ without index.ts, so the nested
    // install is the only one running and must stay active.
    const checkout = join(root, "checkout");
    const worktree = join(checkout, "worktree");
    placeProject(checkout, ["oma.ts"]);
    const inner = await load(placeProject(worktree));

    expect(inner.id).toBe("oh-my-agent");
    expect(await registeredHooks(inner, worktree)).toEqual(V2_HOOKS);
  });

  it("keeps the plain id for the npm package even below a project install", async () => {
    const project = join(root, "project");
    placeProject(project);
    const packageEntry = await load(
      place(join(project, "node_modules", "oh-my-agent-opencode")),
    );

    expect(packageEntry.id).toBe("oh-my-agent");
  });
});

describe("opencode bridge source — locked event names", () => {
  it("bridge source contains chat.message handler", () => {
    const bridgeSrc = readFileSync(
      join(REPO_ROOT, ".agents", "hooks", "variants", "opencode", "oma.ts"),
      "utf-8",
    );
    expect(bridgeSrc).toContain('"chat.message"');
  });

  it("bridge source contains tool.execute.before handler", () => {
    const bridgeSrc = readFileSync(
      join(REPO_ROOT, ".agents", "hooks", "variants", "opencode", "oma.ts"),
      "utf-8",
    );
    expect(bridgeSrc).toContain('"tool.execute.before"');
  });

  it("bridge source records skill loads in tool.execute.after without mutating output", () => {
    const bridgeSrc = readFileSync(
      join(REPO_ROOT, ".agents", "hooks", "variants", "opencode", "oma.ts"),
      "utf-8",
    );
    const start = bridgeSrc.indexOf('"tool.execute.after"');
    expect(start).toBeGreaterThan(-1);
    const body = bridgeSrc.slice(
      start,
      bridgeSrc.indexOf("event: async", start),
    );
    expect(body).toContain('"PostToolUse"');
    // Observation only: the handler takes no output argument.
    expect(body).not.toContain("output");
  });

  it("bridge source contains session.idle handler", () => {
    const bridgeSrc = readFileSync(
      join(REPO_ROOT, ".agents", "hooks", "variants", "opencode", "oma.ts"),
      "utf-8",
    );
    expect(bridgeSrc).toContain('"session.idle"');
  });

  it("bridge source documents non-blocking / best-effort Stop semantics", () => {
    const bridgeSrc = readFileSync(
      join(REPO_ROOT, ".agents", "hooks", "variants", "opencode", "oma.ts"),
      "utf-8",
    );
    // The BEST-EFFORT comment is the machine-checkable contract.
    expect(bridgeSrc).toContain("BEST-EFFORT");
  });
});

describe("opencode bridge behaviour", () => {
  let dir: string;

  beforeEach(() => {
    dir = mkdtempSync(join(tmpdir(), "oma-opencode-bridge-"));
    copyFileSync(
      join(REPO_ROOT, ".agents/hooks/variants/opencode/oma.ts"),
      join(dir, "oma.ts"),
    );
  });

  afterEach(() => {
    vi.unstubAllEnvs();
    rmSync(dir, { recursive: true, force: true });
  });

  /** Let the bridge call an `oma` that answers `hook run --event <event>`. */
  function fakeOma(results: Record<string, object>): void {
    const bin = writeLauncher(
      join(dir, "oma"),
      "node",
      `const { appendFileSync } = require("node:fs");
const event = process.argv[process.argv.indexOf("--event") + 1];
appendFileSync(${JSON.stringify(join(dir, "calls"))}, event + "\\n");
const result = ${JSON.stringify(results)}[event];
if (result) console.log(JSON.stringify(result));
`,
    );
    vi.stubEnv("OMA_BIN", bin);
  }

  const calls = () => readFileSync(join(dir, "calls"), "utf8").trim();

  async function bridge(prompts: string[] = []) {
    const mod = await import(pathToFileURL(join(dir, "oma.ts")).href);
    return mod.default({
      directory: dir,
      client: {
        session: {
          prompt: async (options: {
            body: { parts: Array<{ text: string }> };
          }) => {
            prompts.push(options.body.parts[0]?.text ?? "");
          },
        },
      },
    });
  }

  it.each(["bash", "shell"])("guards the %s tool", async (tool) => {
    fakeOma({ PreToolUse: { type: "block", reason: "no secrets" } });
    const hooks = await bridge();
    await expect(
      hooks["tool.execute.before"](
        { tool },
        { args: { command: "git add .env" } },
      ),
    ).rejects.toThrow("no secrets");
  });

  it("rewrites a command, injects context and stays silent without oma", async () => {
    fakeOma({
      PreToolUse: { type: "mutate", updatedInput: { command: "filtered" } },
      UserPromptSubmit: { type: "context", additionalContext: "ctx" },
    });
    const hooks = await bridge();
    const run = async () => {
      const args = { command: "npm test" };
      await hooks["tool.execute.before"]({ tool: "bash" }, { args });
      await hooks["chat.message"](
        { sessionID: "s1" },
        { parts: [{ type: "text", text: "hello" }] },
      );
      const system: string[] = [];
      await hooks["experimental.chat.system.transform"](
        { sessionID: "s1" },
        { system },
      );
      return [args.command, ...system];
    };
    expect(await run()).toEqual(["filtered", "ctx"]);
    // One call per event.
    expect(calls()).toBe("PreToolUse\nUserPromptSubmit");
    vi.stubEnv("OMA_BIN", join(dir, "missing"));
    expect(await run()).toEqual(["npm test"]);
  });

  it("does not treat its own re-entry as a user turn", async () => {
    const reason = '[OMA PERSISTENT MODE: WORK]\nsay "workflow done"';
    fakeOma({ Stop: { type: "block", reason } });
    const prompts: string[] = [];
    const hooks = await bridge(prompts);
    await hooks.event({
      event: { type: "session.idle", properties: { sessionID: "s1" } },
    });
    expect(prompts).toEqual([reason]);

    const turn = (text: string) =>
      hooks["chat.message"](
        { sessionID: "s1" },
        { parts: [{ type: "text", text }] },
      );
    await turn(reason);
    expect(calls()).toBe("Stop");
    await turn("a real prompt");
    expect(calls()).toBe("Stop\nUserPromptSubmit");
  });
});

// Regression (issue #571): the nested bridge is invisible to opencode's flat
// plugin auto-discovery, so link must register it explicitly in opencode.jsonc.
describe("registerOpencodePlugin", () => {
  let target: string;

  beforeEach(() => {
    target = mkdtempSync(join(tmpdir(), "oma-opencode-cfg-"));
  });

  function readConfig(t: string): Record<string, unknown> {
    return JSON.parse(
      readFileSync(join(t, ".opencode", "opencode.jsonc"), "utf-8"),
    );
  }

  it("creates opencode.jsonc with the bridge entry and $schema", () => {
    registerOpencodePlugin(target);
    const cfg = readConfig(target);
    expect(cfg.plugin).toEqual([OPENCODE_PLUGIN_ENTRY]);
    expect(cfg.$schema).toBe("https://opencode.ai/config.json");
    rmSync(target, { recursive: true, force: true });
  });

  it("is idempotent — no duplicate entries, byte-identical on rerun", () => {
    registerOpencodePlugin(target);
    const first = readFileSync(
      join(target, ".opencode", "opencode.jsonc"),
      "utf-8",
    );
    registerOpencodePlugin(target);
    const second = readFileSync(
      join(target, ".opencode", "opencode.jsonc"),
      "utf-8",
    );
    expect(second).toBe(first);
    expect(readConfig(target).plugin).toEqual([OPENCODE_PLUGIN_ENTRY]);
    rmSync(target, { recursive: true, force: true });
  });

  it("preserves existing config keys and other plugin entries", () => {
    mkdirSync(join(target, ".opencode"), { recursive: true });
    writeFileSync(
      join(target, ".opencode", "opencode.jsonc"),
      [
        "{",
        "  // user config",
        '  "$schema": "https://opencode.ai/config.json",',
        '  "theme": "opencode",',
        '  "plugin": ["some-npm-plugin"],',
        "}",
      ].join("\n"),
    );
    registerOpencodePlugin(target);
    const cfg = readConfig(target);
    expect(cfg.theme).toBe("opencode");
    expect(cfg.plugin).toEqual(["some-npm-plugin", OPENCODE_PLUGIN_ENTRY]);
    rmSync(target, { recursive: true, force: true });
  });

  it("updates opencode.json in place when it already exists", () => {
    mkdirSync(join(target, ".opencode"), { recursive: true });
    writeFileSync(
      join(target, ".opencode", "opencode.json"),
      JSON.stringify({ plugin: [] }),
    );
    registerOpencodePlugin(target);
    // Should NOT create a competing .jsonc; it updates the existing .json.
    expect(existsSync(join(target, ".opencode", "opencode.jsonc"))).toBe(false);
    const cfg = JSON.parse(
      readFileSync(join(target, ".opencode", "opencode.json"), "utf-8"),
    );
    expect(cfg.plugin).toEqual([OPENCODE_PLUGIN_ENTRY]);
    rmSync(target, { recursive: true, force: true });
  });
});
