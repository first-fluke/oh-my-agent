import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { runCapture } from "../internal/exec.js";
import type { Scene } from "../types.js";
import { OmaImageVisualProvider } from "./visual-image.js";

vi.mock("../internal/exec.js", () => ({
  resolveOmaInvocation: () => ({ bin: "oma", prefixArgs: [] }),
  runCapture: vi.fn(),
}));
vi.mock("../internal/readiness.js", () => ({
  checkOmaImage: async () => ({ ok: true }),
}));

const scene: Scene = {
  id: "scene-01",
  narration: "",
  onScreenText: [],
  visual: { kind: "still", prompt: "a red fox" },
  durationSec: 3,
};

describe("OmaImageVisualProvider pictures", () => {
  let base: string;
  let made: number;
  let price: number;

  beforeEach(() => {
    base = mkdtempSync(path.join(tmpdir(), "oma-video-pictures-"));
    made = 0;
    price = 0.03;
    vi.stubEnv("OMA_VIDEO_MOCK", "0");
    vi.mocked(runCapture).mockImplementation(async (_, args) => {
      if (args.includes("--dry-run")) {
        const plan = JSON.stringify({ costEstimate: price }, null, 2);
        return { code: 0, stdout: `[oma image] plan:\n${plan}\n`, stderr: "" };
      }
      made += 1;
      const file = path.join(base, `made-${made}.png`);
      writeFileSync(file, `picture ${made}`);
      const stdout = JSON.stringify({ runs: [{ files: [file] }] });
      return { code: 0, stdout, stderr: "" };
    });
  });

  afterEach(() => {
    vi.unstubAllEnvs();
    vi.mocked(runCapture).mockReset();
    rmSync(base, { recursive: true, force: true });
  });

  /** One run of one scene: its estimate, its asset and what it says. */
  async function run(name: string, of: Scene = scene, force = false) {
    const runDir = path.join(base, name);
    mkdirSync(runDir);
    const provider = new OmaImageVisualProvider();
    const opts = {
      runDir,
      seed: 1,
      aspect: "9:16" as const,
      timeoutMs: 1000,
      force,
    };
    const estimate = await provider.estimateCost({ scene: of, opts });
    const asset = await provider.produce(of, opts);
    return { estimate, asset, notes: provider.notes(runDir).join("\n") };
  }

  it("keeps the picture when only the duration changed, unless forced", async () => {
    const first = await run("run-1");
    expect(first.estimate.usd).toBe(0.03);
    expect(first.notes).toContain("1 made, about 0.03 USD");

    const second = await run("run-2", { ...scene, durationSec: 9 });
    expect(made).toBe(1);
    expect(second.estimate.usd).toBe(0);
    expect(second.asset.pathTaken).toBe("real");
    expect(second.notes).toContain("1 kept from an earlier run");

    await run("run-3", scene, true);
    expect(made).toBe(2);
  });

  it("makes a new picture for another prompt", async () => {
    await run("run-1");
    await run("run-2", {
      ...scene,
      visual: { kind: "still", prompt: "a blue fox" },
    });
    expect(made).toBe(2);
  });

  it("says a picture uses the plan where no price is counted", async () => {
    price = 0;
    const { estimate, notes } = await run("run-1");
    expect(estimate).toEqual({ usd: 0, basis: "uses your plan" });
    expect(notes).toContain("1 made, on your plan");
  });
});
