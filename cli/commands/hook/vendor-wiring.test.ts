/**
 * Vendor wiring contract — recurrence prevention for "variant JSON added but
 * dispatch never wired" (this is exactly how commandcode shipped with hooks
 * registered by the installer but an empty `oma hook` chain).
 *
 * For EVERY `.agents/hooks/variants/<vendor>.json` this suite asserts the
 * full dispatch path is wired:
 *
 *   1. The vendor is in the core `VENDORS` SSOT (drives the `Vendor` type;
 *      exhaustive switches in hook-output.ts / vendor-renderer.ts then fail
 *      typecheck until every dialect case exists).
 *   2. `VARIANT_ROUTES` (the table `oma hook` dispatches from) has an
 *      embedded route for the vendor — and vice versa, every route has a
 *      variant JSON (no phantom vendors).
 *   3. test-filter's `getHookDir(vendor)` agrees with the variant's
 *      `hookDir` (it cannot import variant JSONs — pi runs it as a
 *      standalone subprocess — so the duplicate is locked here instead).
 *   4. `PROBE_VENDORS` covers the vendor so `oma hook:probe` exercises it.
 *   5. Every handler (non-hud) event maps to a HookInput kind
 *      (complements adapters.test.ts, which also walks the variant JSONs).
 *
 * Adding a new vendor variant JSON makes this file fail until every layer
 * above is wired — that is the point.
 */

import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { VENDORS } from "../../../.agents/hooks/core/constants.js";
import { getHookDir } from "../../../.agents/hooks/core/vendor-detect.js";
import { nativeEventToKind } from "./adapters.js";
import { coreHookVendor } from "./copilot.js";
import { VARIANT_ROUTES } from "./dispatch.js";
import { PROBE_VENDORS } from "./probe.js";
import type { Vendor } from "./types.js";

const variantsDir = join(
  __dirname,
  "..",
  "..",
  "..",
  ".agents",
  "hooks",
  "variants",
);

interface VariantFile {
  vendor: string;
  hookDir: string;
  events: Record<string, { hook: string } | Array<{ hook: string }>>;
}

/** All vendor variant JSONs (excludes the schema file and the pi subdir). */
function loadVariantFiles(): VariantFile[] {
  return readdirSync(variantsDir, { withFileTypes: true })
    .filter(
      (e) =>
        e.isFile() &&
        e.name.endsWith(".json") &&
        e.name !== "hook-variant.schema.json",
    )
    .map(
      (e) =>
        JSON.parse(
          readFileSync(join(variantsDir, e.name), "utf-8"),
        ) as VariantFile,
    );
}

describe("vendor wiring contract (variant JSON ↔ dispatch)", () => {
  const variants = loadVariantFiles();

  it("found vendor variant JSONs to validate", () => {
    expect(variants.length).toBeGreaterThan(0);
  });

  it.each(variants)(
    "$vendor resolves to a core runtime or a CLI compatibility adapter",
    (v) => {
      expect(
        VENDORS,
        `${v.vendor}: add it to .agents/hooks/core/constants.ts VENDORS — ` +
          `the Vendor type and the exhaustive dialect switches derive from it`,
      ).toContain(coreHookVendor(v.vendor as Vendor));
    },
  );

  it.each(variants)("$vendor has an embedded route in VARIANT_ROUTES", (v) => {
    expect(
      VARIANT_ROUTES[v.vendor as keyof typeof VARIANT_ROUTES],
      `${v.vendor}: import the variant JSON in dispatch.ts and add it to ` +
        `VARIANT_ROUTES — without it the installer registers hooks but ` +
        `\`oma hook\` dispatches an empty chain`,
    ).toBeDefined();
  });

  it("every VARIANT_ROUTES entry has a backing variant JSON (no phantom vendors)", () => {
    const fileVendors = new Set(variants.map((v) => v.vendor));
    const phantoms = Object.keys(VARIANT_ROUTES).filter(
      (vendor) => !fileVendors.has(vendor),
    );
    expect(
      phantoms,
      "VARIANT_ROUTES vendors without a .agents/hooks/variants/<vendor>.json",
    ).toEqual([]);
  });

  // Copilot uses CLI-normalized handlers and rewrites test-filter's
  // Claude wrapper path in renderCopilotHookResult (copilot.test.ts).
  it("copilot keeps its own hookDir and runs the claude core handlers", () => {
    const copilot = variants.find((v) => v.vendor === "copilot");
    expect(coreHookVendor("copilot")).toBe("claude");
    expect(copilot?.hookDir).toBe(".github/hooks");
  });

  it.each(variants.filter((v) => v.vendor !== "copilot"))(
    "test-filter getHookDir($vendor) matches the variant's hookDir",
    (v) => {
      expect(
        getHookDir(coreHookVendor(v.vendor as Vendor)),
        `${v.vendor}: getHookDir in .agents/hooks/core/test-filter.ts must ` +
          `return "${v.hookDir}" (mirrors the variant JSON; it cannot import ` +
          `the JSON because pi runs it as a standalone subprocess)`,
      ).toBe(v.hookDir);
    },
  );

  it("PROBE_VENDORS covers every variant vendor that registers a prompt-submit event", () => {
    // The probe simulates the prompt-SUBMIT injection flow (UserPromptSubmit /
    // beforeSubmitPrompt / …), so vendors whose only prompt-kind event is
    // session-start (commandcode: SessionStart; the rest of its surface is
    // PreToolUse/Stop) have no prompt-submit channel to probe and are exempt.
    const SESSION_START_EVENTS = new Set(["SessionStart", "sessionStart"]);
    const promptSubmitVendors = variants
      // Copilot command prompt-submission stdout is ignored by its runtime;
      // its supported injection channel is SessionStart (copilot.test.ts).
      .filter((v) => v.vendor !== "copilot")
      .filter((v) =>
        Object.keys(v.events).some(
          (eventName) =>
            nativeEventToKind(v.vendor as Vendor, eventName) === "prompt" &&
            !SESSION_START_EVENTS.has(eventName),
        ),
      )
      .map((v) => v.vendor);
    expect(promptSubmitVendors.length).toBeGreaterThan(0);
    const unprobed = promptSubmitVendors.filter(
      (vendor) => !(PROBE_VENDORS as readonly string[]).includes(vendor),
    );
    expect(
      unprobed,
      "add a VendorCase + PROBE_VENDORS entry in probe.ts so " +
        "`oma hook:probe` exercises the vendor",
    ).toEqual([]);
  });

  it.each(variants)(
    "every $vendor handler (non-hud) event maps to a HookInput kind",
    (v) => {
      const unmapped = Object.entries(v.events)
        .filter(([, rawConfig]) => {
          const configs = Array.isArray(rawConfig) ? rawConfig : [rawConfig];
          return !configs.every((c) => c.hook === "hud.ts");
        })
        .map(([eventName]) => eventName)
        .filter(
          (eventName) =>
            nativeEventToKind(v.vendor as Vendor, eventName) === null,
        );
      expect(
        unmapped,
        `${v.vendor} events with handlers but no kind mapping in adapters.ts`,
      ).toEqual([]);
    },
  );
});
