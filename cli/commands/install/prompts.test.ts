import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { CliVendor } from "../../types/index.js";

const prompts = vi.hoisted(() => ({
  confirm: vi.fn(),
  select: vi.fn(),
  isCancel: vi.fn(() => false),
  cancel: vi.fn(),
  log: { info: vi.fn() },
}));
vi.mock("@clack/prompts", () => prompts);

import { promptDevToolsBrowsers, promptModelPreset } from "./prompts.js";

let root: string;
beforeEach(() => {
  vi.clearAllMocks();
  prompts.isCancel.mockReturnValue(false);
  root = mkdtempSync(join(tmpdir(), "oma-prompts-"));
  mkdirSync(join(root, ".agents"));
});
afterEach(() => rmSync(root, { recursive: true, force: true }));

function savePreset(preset: string): void {
  writeFileSync(
    join(root, ".agents", "oma-config.yaml"),
    `model_preset: ${preset}\n`,
  );
}

describe("promptModelPreset", () => {
  it.each<CliVendor[][]>([[["opencode"]], [["claude", "codex"]]])(
    "defaults an unattended fresh install to auto (%s)",
    async (vendors) => {
      expect(await promptModelPreset(root, vendors, true, vi.fn())).toBe(
        "auto",
      );
    },
  );

  it.each(["antigravity", "opencode-local"])(
    "keeps the saved preset %s on re-install",
    async (preset) => {
      savePreset(preset);
      expect(await promptModelPreset(root, ["opencode"], true, vi.fn())).toBe(
        preset,
      );
    },
  );

  it("makes the step optional when no selected host has its own preset", async () => {
    prompts.confirm.mockResolvedValue(false);

    expect(
      await promptModelPreset(root, ["opencode", "kilo"], false, vi.fn()),
    ).toBe("auto");
    expect(prompts.select).not.toHaveBeenCalled();
  });

  it("asks for the preset directly when a selected host has one", async () => {
    savePreset("opencode-local");
    prompts.select.mockResolvedValue("claude");

    expect(
      await promptModelPreset(root, ["kilo", "claude"], false, vi.fn()),
    ).toBe("claude");
    expect(prompts.confirm).not.toHaveBeenCalled();
    // A custom preset stays selectable.
    expect(prompts.select).toHaveBeenCalledWith(
      expect.objectContaining({
        initialValue: "opencode-local",
        options: expect.arrayContaining([
          expect.objectContaining({ value: "opencode-local" }),
        ]),
      }),
    );
  });

  it("cleans up and exits when the prompt is cancelled", async () => {
    const exit = vi.spyOn(process, "exit").mockImplementation(() => {
      throw new Error("exit");
    });
    prompts.isCancel.mockReturnValue(true);
    const cleanup = vi.fn();

    await expect(
      promptModelPreset(root, ["claude"], false, cleanup),
    ).rejects.toThrow("exit");
    expect(cleanup).toHaveBeenCalledOnce();
    expect(exit).toHaveBeenCalledWith(0);
    exit.mockRestore();
  });
});

describe("promptDevToolsBrowsers", () => {
  it("defaults to no browser MCP in non-interactive mode", async () => {
    expect(await promptDevToolsBrowsers(true, () => {})).toEqual([]);
  });
});
