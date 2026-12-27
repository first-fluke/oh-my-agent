import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { parse } from "smol-toml";
import { afterEach, beforeEach, expect, it, vi } from "vitest";

vi.mock("node:os", async (original) => ({
  ...(await original<typeof import("node:os")>()),
  homedir: () => join(root, "test-home"),
}));
/** The file descriptors that are a terminal. */
const terminals = vi.hoisted(() => new Set<number>());
vi.mock("node:tty", async (original) => ({
  ...(await original<typeof import("node:tty")>()),
  isatty: (fd: number) => terminals.has(fd),
}));

import { setInstallContext } from "../../platform/install-context.js";
import { loadDevToolsBrowsers } from "../../utils/config.js";
import { ensureAsideInstalled } from "../../vendors/aside.js";
import { updateMcp } from "./mcp.js";

const prompt = vi.hoisted(() => vi.fn());
vi.mock("../../platform/browser-prompts.js", () => ({
  promptDevToolsBrowsers: prompt,
}));
vi.mock("@clack/prompts", () => ({
  log: { success: vi.fn(), info: vi.fn(), warn: vi.fn(), error: vi.fn() },
}));
let root: string;
beforeEach(() => {
  root = mkdtempSync(join(tmpdir(), "oma-update-mcp-"));
  vi.stubEnv("HERMES_HOME", join(root, "test-home", ".hermes"));
  mkdirSync(join(root, ".agents", "skills"), { recursive: true });
  writeFileSync(
    join(root, ".agents", "oma-config.yaml"),
    "language: ko\nvendors: [codex, claude]\n",
  );
  setInstallContext({ installRoot: root, mode: "project" });
  prompt.mockReset();
  vi.mocked(ensureAsideInstalled).mockReset();
  terminals.clear();
});
afterEach(() => {
  vi.unstubAllEnvs();
  rmSync(root, { recursive: true, force: true });
});

it("saves selection and updates recorded vendors without downloading a release", async () => {
  prompt.mockResolvedValue(["aside", "firefox"]);
  await updateMcp();
  // No saved selection: the prompt owns the interactive Aside pre-selection.
  expect(prompt).toHaveBeenCalledWith(
    expect.any(Boolean),
    expect.any(Function),
    undefined,
    undefined,
  );
  expect(loadDevToolsBrowsers(root)).toEqual(["aside", "firefox"]);
  expect(existsSync(join(root, "test-home", ".hermes", "config.yaml"))).toBe(
    false,
  );
  expect(existsSync(join(root, ".pi", "settings.json"))).toBe(false);
  const config = parse(
    readFileSync(join(root, ".codex", "config.toml"), "utf-8"),
  );
  expect(config.mcp_servers).toMatchObject({
    aside: { command: "aside", args: ["mcp"] },
  });
  prompt.mockResolvedValue([]);
  await updateMcp();
  expect(prompt).toHaveBeenLastCalledWith(
    expect.any(Boolean),
    expect.any(Function),
    ["aside", "firefox"],
    undefined,
  );
  expect(loadDevToolsBrowsers(root)).toEqual([]);
  expect(
    JSON.parse(readFileSync(join(root, ".mcp.json"), "utf-8")).mcpServers,
  ).toEqual({ "oma-code": { command: "oma-code", args: ["mcp"] } });
});

it("switches code providers without fetching a release or starting a server", async () => {
  prompt.mockResolvedValue([]);
  for (const provider of [
    "oma-code",
    "serena",
    "gortex",
    "serena",
    "oma-code",
  ]) {
    writeFileSync(
      join(root, ".agents/oma-config.yaml"),
      `vendors: [claude, codex]\nproviders:\n  code_intelligence: ${provider}\n`,
    );
    await updateMcp({ yes: true });
    const claude = JSON.parse(readFileSync(join(root, ".mcp.json"), "utf8"));
    const codex = parse(readFileSync(join(root, ".codex/config.toml"), "utf8"));
    expect(Object.keys(claude.mcpServers)).toEqual([provider]);
    expect(codex.mcp_servers).toEqual(claude.mcpServers);
    expect(claude.mcpServers[provider].command).toBe(provider);
  }
});

it("repairs only the selected project's rejected provider", async () => {
  prompt.mockResolvedValue([]);
  writeFileSync(
    join(root, ".agents/oma-config.yaml"),
    "vendors: [claude]\nproviders: {code_intelligence: serena}\n",
  );
  mkdirSync(join(root, ".claude"));
  const local = join(root, ".claude/settings.local.json");
  writeFileSync(
    local,
    JSON.stringify({ disabledMcpjsonServers: ["serena", "other"] }),
  );
  await updateMcp({ yes: true });
  expect(JSON.parse(readFileSync(local, "utf8"))).toEqual({
    disabledMcpjsonServers: ["other"],
    enabledMcpjsonServers: ["serena"],
  });
});

it("seeds the browser bundle and persists an explicit install preset", async () => {
  prompt.mockResolvedValue(["chrome"]);

  await updateMcp({ yes: true, preset: "marketing" });

  expect(prompt).toHaveBeenCalledWith(true, expect.any(Function), undefined, [
    "chrome",
  ]);
  expect(loadDevToolsBrowsers(root)).toEqual(["chrome"]);
  expect(
    readFileSync(join(root, ".agents", "oma-config.yaml"), "utf-8"),
  ).toContain("preset: marketing");
});

it("re-applies a saved install preset when no browser is stored", async () => {
  writeFileSync(
    join(root, ".agents", "oma-config.yaml"),
    "language: ko\npreset: researcher\n",
  );
  prompt.mockResolvedValue([]);

  await updateMcp({ yes: true });

  expect(prompt).toHaveBeenCalledWith(
    true,
    expect.any(Function),
    undefined,
    [],
  );
  expect(loadDevToolsBrowsers(root)).toEqual([]);
});

it("does not change preferences when a vendor config is malformed", async () => {
  mkdirSync(join(root, ".codex"));
  writeFileSync(join(root, ".codex", "config.toml"), "[broken");
  prompt.mockResolvedValue(["aside"]);
  await expect(updateMcp({ yes: true })).rejects.toThrow(
    /Invalid TOML document/,
  );
  expect(loadDevToolsBrowsers(root)).toBeUndefined();
});

it.each([
  ["opencode", "opencode.jsonc"],
  ["pi", ".pi/mcp.json"],
  ["copilot", ".github/mcp.json"],
  ["commandcode", ".mcp.json"],
  ["hermes", "test-home/.hermes/config.yaml"],
  ["zcode", ".zcode/config.json"],
])("update mcp reaches recorded %s installations", async (vendor, path) => {
  writeFileSync(
    join(root, ".agents/oma-config.yaml"),
    `language: ko\nvendors: [${vendor}]\n`,
  );
  prompt.mockResolvedValue(["aside"]);
  await updateMcp({ yes: true });
  expect(readFileSync(join(root, path), "utf-8")).toContain("aside");
  expect(existsSync(join(root, ".codex/config.toml"))).toBe(false);
});

it("update mcp registers the pi MCP adapter package for pi installations", async () => {
  writeFileSync(
    join(root, ".agents/oma-config.yaml"),
    "language: ko\nvendors: [pi]\n",
  );
  prompt.mockResolvedValue(["aside"]);
  await updateMcp({ yes: true });
  expect(readFileSync(join(root, ".pi/settings.json"), "utf-8")).toContain(
    "npm:pi-mcp-adapter",
  );
});

vi.mock("../../vendors/aside.js", () => ({
  ensureAsideInstalled: vi.fn(),
  resolveAsideCommand: () => "aside",
}));

it("asks a person at a terminal", async () => {
  vi.stubEnv("CI", "");
  vi.stubEnv("OMA_YES", "");
  terminals.add(0).add(1);
  prompt.mockResolvedValue([]);
  await updateMcp();
  expect(prompt).toHaveBeenCalledWith(
    false,
    expect.any(Function),
    undefined,
    undefined,
  );
});

it.each([
  ["--yes", { yes: true }, {}],
  ["CI=true", {}, { CI: "true" }],
  ["no terminal", {}, { CI: "", OMA_YES: "" }],
])(
  "non-interactive (%s) update without a saved selection does not opt into Aside",
  async (_label, options, env) => {
    for (const [key, value] of Object.entries(env)) vi.stubEnv(key, value);
    const actual = await vi.importActual<
      typeof import("../../platform/browser-prompts.js")
    >("../../platform/browser-prompts.js");
    prompt.mockImplementation(actual.promptDevToolsBrowsers);
    await updateMcp(options);
    expect(ensureAsideInstalled).not.toHaveBeenCalledWith(["aside"]);
    expect(ensureAsideInstalled).toHaveBeenCalledExactlyOnceWith([]);
    expect(loadDevToolsBrowsers(root)).toEqual([]);
  },
);

it("leaves preferences and vendor configurations untouched when Aside installation fails", async () => {
  prompt.mockResolvedValue(["aside"]);
  vi.mocked(ensureAsideInstalled).mockRejectedValueOnce(
    new Error("Aside installation failed"),
  );
  await expect(updateMcp()).rejects.toThrow("Aside installation failed");
  expect(loadDevToolsBrowsers(root)).toBeUndefined();
  expect(existsSync(join(root, ".codex/config.toml"))).toBe(false);
  expect(existsSync(join(root, ".mcp.json"))).toBe(false);
  await updateMcp(); // Failure also releases the install lock.
  expect(loadDevToolsBrowsers(root)).toEqual(["aside"]);
});
