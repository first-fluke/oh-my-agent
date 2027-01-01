import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { findOmaCode } from "../../../.agents/hooks/core/oma-code.ts";
import { placeOmaCode } from "./fake-oma-code.js";

describe("findOmaCode", () => {
  let home: string;

  beforeEach(() => {
    home = mkdtempSync(join(tmpdir(), "oma-code-"));
    vi.stubEnv("OMA_HOME", home);
  });
  afterEach(() => {
    vi.unstubAllEnvs();
    rmSync(home, { recursive: true, force: true });
  });

  it("takes the pinned version and never another one", () => {
    placeOmaCode(home, "999.0.0");
    expect(findOmaCode()).toBeUndefined();

    const pinned = placeOmaCode(home);
    expect(findOmaCode()).toBe(pinned);
  });

  it("takes OMA_CODE_BIN, and nothing else when that is gone", () => {
    placeOmaCode(home);
    const own = placeOmaCode(join(home, "own"));

    vi.stubEnv("OMA_CODE_BIN", own);
    expect(findOmaCode()).toBe(own);
    rmSync(own);
    expect(findOmaCode()).toBeUndefined();
  });
});
