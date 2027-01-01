import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import os from "node:os";
import path from "node:path";
import { Command } from "commander";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { runGenerate } from "./generate.js";
import { registerImageCommand } from "./index.js";
import type { ManifestRun, VendorError, VendorProvider } from "./types.js";

const state = vi.hoisted(() => ({
  vendors: [] as unknown[],
  ran: [] as string[],
}));
vi.mock("./registry.js", () => ({
  defaultRegistry: () => ({ list: () => state.vendors }),
}));

/** Stands in for a vendor that delivers, fails, or is not ready at all. */
function vendor(
  name: string,
  problem?: VendorError | "not ready",
  maxReferences = 0,
): VendorProvider {
  return {
    name,
    capabilities: { maxReferences, size: "hint", models: [] },
    billing: "test",
    health: async () =>
      problem === "not ready"
        ? { ok: false, reason: "not-authenticated", hint: "log in" }
        : { ok: true, supportedModels: [] },
    generate: async () => {
      state.ran.push(name);
      if (problem) throw problem;
      return [
        {
          vendor: name,
          model: "",
          strategy: "test",
          strategyAttempts: [],
          filePath: `${name}.png`,
          mime: "image/png",
          durationMs: 1,
        },
      ];
    },
  };
}

describe("oma image generate", () => {
  let dir: string;

  beforeEach(() => {
    dir = mkdtempSync(path.join(os.tmpdir(), "oma-image-generate-"));
    state.ran = [];
    vi.stubEnv("OMA_IMAGE_DEFAULT_VENDOR", "");
    vi.stubEnv("OMA_IMAGE_DEFAULT_OUT", dir);
    vi.spyOn(console, "log").mockImplementation(() => {});
    vi.spyOn(console, "error").mockImplementation(() => {});
  });

  afterEach(() => {
    vi.unstubAllEnvs();
    vi.restoreAllMocks();
    rmSync(dir, { recursive: true, force: true });
  });

  function printed() {
    return JSON.parse(String(vi.mocked(console.log).mock.lastCall?.[0]));
  }

  async function generate(
    vendors: VendorProvider[],
    opts: Record<string, unknown>,
  ): Promise<{ exitCode: number; statuses: string[] }> {
    state.vendors = vendors;
    const exitCode = await runGenerate({
      prompt: "a red cup",
      opts: { allowExternalOut: true, format: "json", ...opts },
    });
    return {
      exitCode,
      statuses: printed().runs.map((run: ManifestRun) => run.status),
    };
  }

  it("makes the image with the first vendor that is ready", async () => {
    const result = await generate(
      [vendor("a", "not ready"), vendor("b"), vendor("c")],
      { vendor: "auto" },
    );
    expect(result).toEqual({ exitCode: 0, statuses: ["ok"] });
    expect(state.ran).toEqual(["b"]);
  });

  function pictures(count: number): string[] {
    return Array.from({ length: count }, (_, i) => {
      const file = path.join(dir, `ref-${i}.png`);
      writeFileSync(file, Buffer.from("\x89PNG\r\n\x1a\n", "latin1"));
      return file;
    });
  }

  it("leaves out a vendor that takes fewer pictures than are given", async () => {
    const result = await generate(
      [vendor("a", undefined, 1), vendor("b", undefined, 2)],
      { vendor: "auto", reference: pictures(2) },
    );
    expect(result).toEqual({ exitCode: 0, statuses: ["ok"] });
    expect(state.ran).toEqual(["b"]);
  });

  it.each(["a", "all"])(
    "refuses too many pictures before anything runs with --vendor %s",
    async (name) => {
      state.vendors = [vendor("a", undefined, 1), vendor("b", undefined, 2)];
      const exitCode = await runGenerate({
        prompt: "a red cup",
        opts: {
          vendor: name,
          reference: pictures(2),
          allowExternalOut: true,
        },
      });
      expect(exitCode).toBe(4);
      expect(String(vi.mocked(console.error).mock.lastCall?.[0])).toContain(
        "a takes at most 1 reference pictures, not 2. Use --vendor b.",
      );
      expect(state.ran).toEqual([]);
    },
  );

  it("goes on to the next vendor when one fails", async () => {
    const result = await generate(
      [vendor("a", { kind: "other" }), vendor("b"), vendor("c")],
      { vendor: "auto" },
    );
    expect(result).toEqual({ exitCode: 0, statuses: ["failed", "ok"] });
    expect(state.ran).toEqual(["a", "b"]);
  });

  it("leaves a manifest.json that is there and writes the next one", async () => {
    const taken = path.join(dir, "manifest.json");
    writeFileSync(taken, "of the app");
    await generate([vendor("a")], { vendor: "auto", out: dir });
    expect(readFileSync(taken, "utf8")).toBe("of the app");
    expect(printed().manifestPath).toBe(path.join(dir, "manifest-2.json"));
  });

  it("does not take a refused prompt to the next vendor", async () => {
    const refused: VendorError = { kind: "safety-refused", message: "no" };
    const result = await generate([vendor("a", refused), vendor("b")], {
      vendor: "auto",
    });
    expect(result).toEqual({ exitCode: 2, statuses: ["safety-refused"] });
    expect(state.ran).toEqual(["a"]);
  });

  it("compares the images of every vendor with --vendor all", async () => {
    const result = await generate(
      [vendor("a", { kind: "other" }), vendor("b"), vendor("c")],
      { vendor: "all" },
    );
    expect(result).toEqual({ exitCode: 0, statuses: ["failed", "ok", "ok"] });
    expect(state.ran).toEqual(["a", "b", "c"]);
  });

  it("plans one vendor, at the price of the dearest that may have to run", async () => {
    state.vendors = [vendor("antigravity"), vendor("pollinations")];
    await runGenerate({
      prompt: "a red cup",
      opts: {
        vendor: "auto",
        model: "kontext",
        count: "2",
        allowExternalOut: true,
        dryRun: true,
      },
    });
    expect(printed()).toMatchObject({
      vendors: ["antigravity"],
      compare: false,
      outDir: expect.not.stringMatching(/-compare$/),
      costEstimate: 0.06,
    });
  });

  it("uses the default vendor of the user when --vendor is missing", async () => {
    vi.stubEnv("OMA_IMAGE_DEFAULT_VENDOR", "b");
    state.vendors = [vendor("a"), vendor("b")];
    const program = new Command();
    registerImageCommand(program);
    await program.parseAsync(
      ["image", "generate", "a red cup", "--allow-external-out"],
      { from: "user" },
    );
    expect(state.ran).toEqual(["b"]);
  });
});
