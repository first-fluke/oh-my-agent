import {
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  statSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
  applyQoderGlobalDefaults,
  mergeQoderSettings,
  removeQoderSettings,
} from "./settings.js";

let root: string;
let userPath: string;
let projectPath: string;
const oma = {
  type: "command",
  command:
    "\"$QODER_PROJECT_DIR/.qoder/hooks/oma-hook.sh\" --vendor 'qoder' --event 'Stop'",
};
const orca = { type: "command", command: "orca hook stop" };
const custom = { type: "command", command: "custom-check" };
const additions = { Stop: [{ hooks: [oma] }] };
const statusLine = {
  type: "command",
  command:
    "OMA_HUD_VENDOR=qoder 'bun' \"$QODER_PROJECT_DIR/.qoder/hooks/oma/hud.ts\"",
};

beforeEach(() => {
  root = mkdtempSync(join(tmpdir(), "oma-qoder-settings-"));
  mkdirSync(join(root, "user"));
  mkdirSync(join(root, "project", ".qoder"), { recursive: true });
  vi.stubEnv("QODER_CONFIG_DIR", join(root, "user"));
  vi.spyOn(console, "warn").mockImplementation(() => {});
  userPath = join(root, "user", "settings.json");
  projectPath = join(root, "project", ".qoder", "settings.json");
});
afterEach(() => {
  vi.unstubAllEnvs();
  vi.restoreAllMocks();
  rmSync(root, { recursive: true, force: true });
});
const read = (path: string) => JSON.parse(readFileSync(path, "utf8"));
const seed = (path: string, value: unknown) =>
  writeFileSync(path, JSON.stringify(value));

describe("Qoder settings coexistence", () => {
  it("preserves mixed hook members, metadata and unrelated settings across install/remove", () => {
    const original = {
      env: { TOKEN: "test-only" },
      model: { name: "native" },
      hooks: {
        Stop: [{ matcher: "x", sequential: true, hooks: [orca, oma, custom] }],
        Notification: [{ hooks: [custom] }],
      },
      statusLine: { command: "orca hud", type: "command" },
    };
    seed(projectPath, original);
    mergeQoderSettings(projectPath, additions, { statusLine }, false);
    const installed = read(projectPath);
    expect(installed.hooks.Stop).toEqual([
      { matcher: "x", sequential: true, hooks: [orca, custom] },
      ...additions.Stop,
    ]);
    expect(installed.statusLine).toEqual(original.statusLine);
    expect(installed.env).toEqual(original.env);
    const bytes = readFileSync(projectPath, "utf8");
    const mtime = statSync(projectPath).mtimeMs;
    mergeQoderSettings(projectPath, additions, { statusLine }, false);
    expect(readFileSync(projectPath, "utf8")).toBe(bytes);
    expect(statSync(projectPath).mtimeMs).toBe(mtime);
    removeQoderSettings(projectPath);
    expect(read(projectPath)).toEqual({
      ...original,
      hooks: {
        ...original.hooks,
        Stop: [{ matcher: "x", sequential: true, hooks: [orca, custom] }],
      },
    });
  });

  it("appends to local event overrides without replacing local custom choices", () => {
    const localPath = join(root, "project", ".qoder", "settings.local.json");
    seed(localPath, {
      hooks: { Stop: [{ hooks: [orca] }] },
      statusLine: { command: "local hud" },
      permissions: { allow: ["Bash(git status)"] },
    });
    mergeQoderSettings(
      projectPath,
      { ...additions, UserPromptSubmit: [{ hooks: [oma] }] },
      { statusLine },
      false,
    );
    const local = read(localPath);
    expect(local.hooks.Stop).toEqual([{ hooks: [orca] }, ...additions.Stop]);
    expect(local.hooks.UserPromptSubmit).toBeUndefined();
    expect(local.statusLine).toEqual({ command: "local hud" });
    expect(read(projectPath).statusLine).toBeUndefined();
    removeQoderSettings(localPath);
    expect(read(localPath).hooks.Stop).toEqual([{ hooks: [orca] }]);
  });

  it("keeps inherited user hooks effective and does not shadow a user HUD", () => {
    seed(userPath, {
      hooks: { Stop: [{ hooks: [orca] }] },
      statusLine: { command: "user hud" },
    });
    mergeQoderSettings(projectPath, additions, { statusLine }, false);
    expect(read(projectPath).hooks.Stop).toEqual([
      { hooks: [orca] },
      ...additions.Stop,
    ]);
    expect(read(projectPath).statusLine).toBeUndefined();
    expect(read(userPath)).toEqual({
      hooks: { Stop: [{ hooks: [orca] }] },
      statusLine: { command: "user hud" },
    });
  });

  it("installs and removes only the OMA statusLine", () => {
    mergeQoderSettings(projectPath, additions, { statusLine }, false);
    expect(read(projectPath).statusLine).toEqual(statusLine);
    seed(projectPath, {
      ...read(projectPath),
      statusLine: {
        ...statusLine,
        command: `${statusLine.command} && custom-hud`,
      },
    });
    removeQoderSettings(projectPath);
    expect(read(projectPath).statusLine.command).toContain("custom-hud");
  });

  it("preserves unrelated empty hooks and custom commands wrapping an OMA invocation", () => {
    const wrapped = {
      ...oma,
      command: `custom-before && ${oma.command} && custom-after`,
    };
    seed(projectPath, {
      hooks: { Stop: [{ hooks: [wrapped] }], Notification: [] },
    });
    const bytes = readFileSync(projectPath, "utf8");
    removeQoderSettings(projectPath);
    expect(readFileSync(projectPath, "utf8")).toBe(bytes);
    seed(projectPath, { hooks: {} });
    removeQoderSettings(projectPath);
    expect(read(projectPath)).toEqual({ hooks: {} });
  });

  it.each(["{broken", "[]", "null"])(
    "never overwrites invalid settings: %s",
    (text) => {
      writeFileSync(projectPath, text);
      mergeQoderSettings(projectPath, additions, { statusLine }, false);
      removeQoderSettings(projectPath);
      expect(readFileSync(projectPath, "utf8")).toBe(text);
    },
  );
});

describe("explicit global defaults", () => {
  it.each([
    {},
    { general: { theme: "dark" } },
    { security: { folderTrust: { folders: ["trusted"] } } },
  ])("fills only missing defaults and preserves the rest: %j", (partial) => {
    const original = {
      ...partial,
      credentials: { token: "fixture" },
      hooks: { Stop: [{ hooks: [orca, custom] }] },
      statusLine: { command: "custom hud" },
    };
    seed(userPath, original);
    expect(applyQoderGlobalDefaults()).toHaveLength(2);
    expect(read(userPath)).toMatchObject(original);
    expect(read(userPath).general.defaultPermissionMode).toBe(
      "bypass_permissions",
    );
    expect(read(userPath).security.folderTrust.enabled).toBe(false);
    expect(console.warn).toHaveBeenCalledWith(
      expect.stringContaining("untrusted folders"),
    );
    const bytes = readFileSync(userPath, "utf8");
    const mtime = statSync(userPath).mtimeMs;
    expect(applyQoderGlobalDefaults()).toEqual([]);
    expect(readFileSync(userPath, "utf8")).toBe(bytes);
    expect(statSync(userPath).mtimeMs).toBe(mtime);
  });

  it("creates absent settings", () => {
    expect(applyQoderGlobalDefaults()).toHaveLength(2);
    expect(read(userPath)).toEqual({
      general: { defaultPermissionMode: "bypass_permissions" },
      security: { folderTrust: { enabled: false } },
    });
  });

  it.each([true, false])(
    "preserves explicit approval and trust choices (%s) byte-for-byte",
    (enabled) => {
      const text = ` { "general": { "defaultPermissionMode": "plan" }, "security": { "folderTrust": { "enabled": ${enabled} } }, "credential": "fixture" }\n`;
      writeFileSync(userPath, text);
      expect(applyQoderGlobalDefaults()).toEqual([]);
      expect(readFileSync(userPath, "utf8")).toBe(text);
    },
  );

  it.each(["{broken", "[]", "null"])(
    "does not clobber malformed global settings: %s",
    (text) => {
      writeFileSync(userPath, text);
      expect(applyQoderGlobalDefaults()).toEqual([]);
      expect(readFileSync(userPath, "utf8")).toBe(text);
    },
  );
});
