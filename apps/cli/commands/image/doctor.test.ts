import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { runDoctor } from "./doctor.js";
import { AntigravityProvider } from "./providers/antigravity.js";
import { CodexProvider } from "./providers/codex.js";
import { PollinationsProvider } from "./providers/pollinations.js";
import type { HealthResult, VendorProvider } from "./types.js";

const state = vi.hoisted(() => ({ entries: [] as unknown[] }));
vi.mock("./registry.js", () => ({
  defaultRegistry: () => ({ listHealthy: async () => state.entries }),
}));

function entry(provider: VendorProvider, health: HealthResult) {
  return { provider, health };
}

describe("oma image doctor", () => {
  beforeEach(() => {
    vi.spyOn(console, "log").mockImplementation(() => {});
    state.entries = [
      entry(new CodexProvider(), { ok: true, supportedModels: [] }),
      entry(new AntigravityProvider(), { ok: true, supportedModels: [] }),
      entry(new PollinationsProvider(), {
        ok: false,
        reason: "not-authenticated",
        hint: "Set POLLINATIONS_API_KEY",
      }),
    ];
  });

  afterEach(() => {
    vi.restoreAllMocks();
  });

  function lines(): string[] {
    return vi.mocked(console.log).mock.calls.map((call) => String(call[0]));
  }

  it("says what each vendor can do and what a picture costs", async () => {
    expect(await runDoctor({ opts: {} })).toBe(0);
    const text = lines().join("\n");
    expect(text).toContain("reference pictures: up to 5");
    expect(text).toContain("reference pictures: up to 3");
    // Also for the vendor that is not ready.
    expect(text).toContain("no reference pictures");
    expect(text).toContain("flux $0.002, zimage $0.004");
    expect(text).toContain("--size: WxH");
    expect(text).toContain("edits pictures");
    expect(text).toContain("cannot edit pictures");
  });

  it("adds what a vendor can do and costs to the JSON, beside its health", async () => {
    await runDoctor({ opts: { format: "json" } });
    const { vendors, limits } = JSON.parse(lines()[0] ?? "");
    expect(vendors[0]).toMatchObject({
      name: "codex",
      health: { ok: true, supportedModels: [] },
      capabilities: {
        maxReferences: 5,
        size: "hint",
        models: [],
        edit: true,
      },
      cost: { usdPerImage: 0.03 },
    });
    expect(vendors[2]).toMatchObject({
      name: "pollinations",
      health: { ok: false, hint: "Set POLLINATIONS_API_KEY" },
      capabilities: { edit: false },
      cost: { usdPerModel: { flux: 0.002 } },
    });
    expect(limits.reference).toContain("5 MB");
  });
});
