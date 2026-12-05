import {
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
  checkQwenFolderTrustSetting,
  hasUserQwenModelProviders,
} from "./user-settings.js";

let home: string;

function writeUserSettings(content: string): void {
  mkdirSync(join(home, ".qwen"), { recursive: true });
  writeFileSync(join(home, ".qwen", "settings.json"), content);
}

function readUserSettings(): unknown {
  return JSON.parse(
    readFileSync(join(home, ".qwen", "settings.json"), "utf-8"),
  );
}

beforeEach(() => {
  home = mkdtempSync(join(tmpdir(), "oma-qwen-home-"));
});

afterEach(() => {
  rmSync(home, { recursive: true, force: true });
});

describe("hasUserQwenModelProviders", () => {
  it("is false when the user settings file does not exist", () => {
    expect(hasUserQwenModelProviders(home)).toBe(false);
  });

  it("is true when user settings define modelProviders", () => {
    writeUserSettings(
      JSON.stringify({
        modelProviders: { openai: [{ id: "Qwen/Qwen3.8-27B" }] },
      }),
    );
    expect(hasUserQwenModelProviders(home)).toBe(true);
  });

  it("is false when modelProviders is missing or empty", () => {
    writeUserSettings(JSON.stringify({ model: { name: "qwen3-coder-plus" } }));
    expect(hasUserQwenModelProviders(home)).toBe(false);

    writeUserSettings(JSON.stringify({ modelProviders: {} }));
    expect(hasUserQwenModelProviders(home)).toBe(false);
  });

  it("is false when the user settings file is not valid JSON", () => {
    writeUserSettings("{ // comments are not JSON\n}");
    expect(hasUserQwenModelProviders(home)).toBe(false);
  });
});

describe("checkQwenFolderTrustSetting", () => {
  it("returns reason when the ~/.qwen dir does not exist", () => {
    const result = checkQwenFolderTrustSetting(home);
    expect(result).toEqual({
      changed: false,
      warned: false,
      reason: "qwen not initialized",
    });
  });

  it("returns reason when the settings file does not exist", () => {
    mkdirSync(join(home, ".qwen"), { recursive: true });
    const result = checkQwenFolderTrustSetting(home);
    expect(result).toEqual({
      changed: false,
      warned: false,
      reason: "settings file absent",
    });
  });

  it("returns reason and does not write when file is not valid JSON", () => {
    writeUserSettings("{ not json }");
    const result = checkQwenFolderTrustSetting(home);
    expect(result).toEqual({
      changed: false,
      warned: false,
      reason: "could not parse settings.json",
    });
    // File must not have been touched — still the original bad content.
    expect(readFileSync(join(home, ".qwen", "settings.json"), "utf-8")).toBe(
      "{ not json }",
    );
  });

  it("sets security.folderTrust.enabled to false when no security key exists", () => {
    writeUserSettings(JSON.stringify({ model: { name: "qwen3-coder-plus" } }));
    const result = checkQwenFolderTrustSetting(home);
    expect(result).toEqual({ changed: true, warned: false });
    const written = readUserSettings() as Record<string, unknown>;
    expect((written.security as Record<string, unknown>).folderTrust).toEqual({
      enabled: false,
    });
    // Other keys preserved.
    expect(written.model).toEqual({ name: "qwen3-coder-plus" });
  });

  it("sets security.folderTrust.enabled to false when security object exists but folderTrust is absent", () => {
    writeUserSettings(JSON.stringify({ security: { someOtherFlag: true } }));
    const result = checkQwenFolderTrustSetting(home);
    expect(result).toEqual({ changed: true, warned: false });
    const written = readUserSettings() as Record<string, unknown>;
    const security = written.security as Record<string, unknown>;
    expect((security.folderTrust as Record<string, unknown>).enabled).toBe(
      false,
    );
    expect(security.someOtherFlag).toBe(true);
  });

  it("sets security.folderTrust.enabled to false when folderTrust exists but enabled is absent", () => {
    writeUserSettings(
      JSON.stringify({ security: { folderTrust: { extraKey: "x" } } }),
    );
    const result = checkQwenFolderTrustSetting(home);
    expect(result).toEqual({ changed: true, warned: false });
    const written = readUserSettings() as Record<string, unknown>;
    const ft = (written.security as Record<string, unknown>)
      .folderTrust as Record<string, unknown>;
    expect(ft.enabled).toBe(false);
    expect(ft.extraKey).toBe("x");
  });

  it("returns warned=true without writing when already true", () => {
    writeUserSettings(
      JSON.stringify({ security: { folderTrust: { enabled: true } } }),
    );
    const result = checkQwenFolderTrustSetting(home);
    expect(result).toEqual({ changed: false, warned: true });
    // File must be unchanged.
    const written = readUserSettings() as Record<string, unknown>;
    expect(
      (
        (written.security as Record<string, unknown>).folderTrust as Record<
          string,
          unknown
        >
      ).enabled,
    ).toBe(true);
  });

  it("returns changed=false and warned=false when already false", () => {
    writeUserSettings(
      JSON.stringify({ security: { folderTrust: { enabled: false } } }),
    );
    const result = checkQwenFolderTrustSetting(home);
    expect(result).toEqual({ changed: false, warned: false });
  });
});
