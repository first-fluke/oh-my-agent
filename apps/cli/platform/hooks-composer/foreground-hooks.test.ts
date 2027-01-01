import { createHash } from "node:crypto";
import { join, resolve } from "node:path";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { migrateForegroundHooks } from "../../commands/migrations/051-foreground-hooks.js";
import { files } from "../../test/files-in-memory.js";
import { installHooksFromVariant } from "../hooks-composer.js";
import { _resetInstallContext, setInstallContext } from "../install-context.js";
import { foregroundGroups } from "./foreground-hooks.js";
import {
  generateOmaHookWrapper,
  isOmaWrapperScript,
} from "./oma-hook-wrapper.js";
import { HOOK_VARIANTS } from "./variants.js";

const state = vi.hoisted(() => ({
  active: false,
  blocked: "",
  definition: "",
}));
vi.mock("../../utils/hook-protocol.js", () => ({
  supportsHookFront: () => state.active,
}));
vi.mock(
  "node:fs",
  async () => (await import("../../test/files-in-memory.js")).fsInMemory,
);
vi.mock("node:child_process", () => ({ spawnSync: () => ({ status: 1 }) }));
vi.mock("../../utils/link-text.js", () => ({
  linkTextInTheWay: (file: string) =>
    file === state.blocked ? file : undefined,
  isLinkText: () => false,
}));
vi.mock("../../utils/definition-link.js", () => ({
  isDefinition: (_: string, file: string) => file === state.definition,
}));
vi.mock("../../utils/safe-write.js", async () => {
  const { files } = await import("../../test/files-in-memory.js");
  return {
    atomicWriteFileSync: (path: string, text: string) => {
      if (path !== state.blocked) files.set(path, text);
    },
    safeWriteJson: (path: string, value: unknown) =>
      files.set(path, JSON.stringify(value)),
  };
});

const root = resolve("/project");
const home = resolve("/O'Malley’s $home");
type Host = "claude" | "codex" | "qoder";
const wrapper = (vendor: Host) =>
  join(root, HOOK_VARIANTS[vendor].hookDir, "oma-hook.sh");
const settings = (vendor: Host) =>
  join(root, HOOK_VARIANTS[vendor].settingsFile);

function install(vendor: Host, source = root) {
  installHooksFromVariant(source, root, HOOK_VARIANTS[vendor]);
  return JSON.parse(files.get(settings(vendor)) ?? "{}").hooks;
}
beforeEach(() => {
  files.clear();
  Object.assign(state, { active: true, blocked: "", definition: "" });
});
afterEach(() => {
  _resetInstallContext();
  vi.restoreAllMocks();
});

it("checks Bun's global bin symlink alongside npm's Unix layouts", () => {
  expect(generateOmaHookWrapper()).toContain(
    '"$__oma_dir/../install/global/node_modules/oh-my-agent/bin/cli.js"',
  );
});

it("leaves the 0.3.5 script and Codex commands byte-for-byte unchanged", () => {
  state.active = false;
  const hooks = install("codex");
  const text = files.get(wrapper("codex")) ?? "";
  expect(createHash("sha256").update(text).digest("hex")).toBe(
    "63f6c53c79f5a03f1d681c2c592dbc05f4a606c0df1a2930a09cfe226d56b2c2",
  );
  expect(hooks.PreToolUse).toHaveLength(1);
  expect(hooks.PreToolUse[0].hooks[0].commandWindows).toBe(
    "bash -- '.codex/hooks/oma-hook.sh' --vendor 'codex' --event 'PreToolUse' --matcher 'Bash|apply_patch|Edit|Write'",
  );
});

it.each(["codex", "claude"] as const)(
  "updates %s once, keeps the user's hook and leaves background commands alone",
  (vendor) => {
    files.set(
      settings(vendor),
      JSON.stringify({
        hooks: { PreToolUse: [{ hooks: [{ command: "mine" }] }] },
      }),
    );
    state.active = false;
    const old = install(vendor);
    state.active = true;
    const refresh = () =>
      migrateForegroundHooks.up(root, { vendors: [vendor] });
    expect(migrateForegroundHooks.up(root, { vendors: [] })).toEqual([]);
    expect(refresh()).toHaveLength(1);
    const hooks = install(vendor);
    expect(refresh()).toEqual([]);
    expect(install(vendor)).toEqual(hooks);
    expect(hooks.PreToolUse[0].hooks).toEqual([{ command: "mine" }]);
    const [, fast, slow] = hooks.PreToolUse;
    const claude = vendor === "claude";
    expect(fast.matcher).toBe(claude ? "Bash|Grep|Glob|PowerShell" : "Bash");
    expect(slow.matcher).toBe(
      claude ? "Edit|Write|NotebookEdit|MultiEdit" : "apply_patch|Edit|Write",
    );
    for (const {
      matcher,
      hooks: [handler],
    } of [fast, slow]) {
      expect(handler.command).toContain(
        `--vendor '${vendor}' --event 'PreToolUse' --matcher '${matcher}'`,
      );
      expect(handler.timeout).toBe(old.PreToolUse[1].hooks[0].timeout);
    }
    for (const event of [
      "SessionStart",
      "SessionEnd",
      "PostToolUseFailure",
      "Stop",
    ])
      expect(hooks[event]).toEqual(old[event]);
    expect(hooks.PostToolUse.at(-1)).toEqual(old.PostToolUse.at(-1));
    expect(
      hooks.PostToolUse.map((group: { matcher: string }) => group.matcher),
    ).toEqual(
      claude
        ? ["Read", "Skill|Edit|Write|MultiEdit", "Bash|PowerShell"]
        : ["apply_patch|Edit|Write", "Bash"],
    );
    expect(fast.hooks[0].commandWindows).toEqual(
      claude
        ? undefined
        : expect.stringContaining('oma-code.exe" hook $node $cli'),
    );
    expect(slow.hooks[0].commandWindows).toEqual(
      claude ? undefined : expect.stringMatching(/^bash -- /),
    );
    state.active = false;
    expect(refresh()).toHaveLength(1);
    expect(install(vendor)).toEqual(old);
    expect(refresh()).toEqual([]);
  },
);

it("does not split a custom matcher", () => {
  const matcher = "Bash|Ed.*|Write";
  expect(foregroundGroups("codex", "PreToolUse", matcher)).toEqual([
    { matcher, front: false },
  ]);
});

it.each(["qoder", "codex", "claude"] as const)(
  "upgrades a known CRLF %s script and preserves a hand edit",
  (vendor) => {
    const path = wrapper(vendor);
    state.active = false;
    files.set(path, generateOmaHookWrapper(home).replaceAll("\n", "\r\n"));
    state.active = true;
    expect(isOmaWrapperScript(path)).toBe(true);
    install(vendor);
    expect(files.get(path)).toContain("hook-v2");
    const custom = `${generateOmaHookWrapper()}echo mine\n`;
    files.set(path, custom);
    vi.spyOn(console, "warn").mockImplementation(() => {});
    install(vendor);
    expect(isOmaWrapperScript(path)).toBe(false);
    expect(files.get(path)).toBe(custom);
  },
);

it("binds global OMA_HOME and the yield flag in both paths", () => {
  setInstallContext({ mode: "global", installRoot: home });
  const shared = join(home, "hooks/oma-hook.sh");
  state.active = false;
  files.set(shared, generateOmaHookWrapper(home).replaceAll("\n", "\r\n"));
  state.active = true;
  const hooks = install("codex", home);
  expect(files.get(shared)).toContain("hook-v2");
  expect(files.get(shared)).toContain("export OMA_HOOK_GLOBAL=1");
  expect(hooks.PreToolUse[0].hooks[0].commandWindows).toContain(
    "O''Malley’’s $home'; $env:OMA_HOOK_GLOBAL='1'",
  );
  files.set(shared, "echo mine\n");
  vi.spyOn(console, "warn").mockImplementation(() => {});
  install("codex", home);
  expect(files.get(shared)).toBe("echo mine\n");
});

it.each(["blocked", "definition"] as const)(
  "skips a %s wrapper during migration and install",
  (kind) => {
    state.active = false;
    const old = install("claude");
    state.active = true;
    state[kind] = wrapper("claude");
    expect(migrateForegroundHooks.up(root, { vendors: ["claude"] })).toEqual(
      [],
    );
    expect(install("claude").PreToolUse).toEqual(old.PreToolUse);
    expect(files.get(wrapper("claude"))).not.toContain("hook-v2");
  },
);
