import { describe, expect, it } from "vitest";
import { VENDOR_CAPABILITIES } from "../constants/vendor-capabilities.js";
import { ALL_CLI_VENDORS } from "../constants/vendors.js";
import {
  DOC_VENDOR_ORDER,
  getVendorDescriptor,
  VENDOR_ADAPTER_DESCRIPTORS,
} from "./descriptors.js";

describe("VENDOR_ADAPTER_DESCRIPTORS", () => {
  it("covers every vendor in ALL_CLI_VENDORS with no missing or extra entries", () => {
    const descriptorKeys = Object.keys(VENDOR_ADAPTER_DESCRIPTORS).sort();
    expect(descriptorKeys).toEqual([...ALL_CLI_VENDORS].sort());
  });

  it.each(ALL_CLI_VENDORS)(
    "matches VENDOR_CAPABILITIES and has valid descriptor fields for %s",
    (vendor) => {
      const descriptor = getVendorDescriptor(vendor);
      expect(descriptor).toBeDefined();
      expect(VENDOR_CAPABILITIES[vendor]).toBeDefined();

      expect(typeof descriptor?.agent.supportsSkillsFrontmatter).toBe(
        "boolean",
      );
      expect(typeof descriptor?.agent.presetPinnedInherit).toBe("boolean");
      expect(typeof descriptor?.agent.toolMapping).toBe("object");
      expect([
        "standard",
        "copilot",
        "grok",
        "qoder",
        "skip-settings-merge",
      ]).toContain(descriptor?.hooks.settingsStyle);
    },
  );

  const fallbackVendors = ALL_CLI_VENDORS.filter(
    (vendor) => getVendorDescriptor(vendor)?.agent.nativeVariantFallback,
  );
  const docTargetVendors = ALL_CLI_VENDORS.filter(
    (vendor) => getVendorDescriptor(vendor)?.docs.targetFile,
  );

  it("has vendors with a native variant fallback and vendors with a docs target", () => {
    expect(fallbackVendors.length).toBeGreaterThan(0);
    expect(docTargetVendors.length).toBeGreaterThan(0);
  });

  it.each(fallbackVendors)(
    "points the %s native variant fallback at its own agents dir",
    (vendor) => {
      const fallback = getVendorDescriptor(vendor)?.agent.nativeVariantFallback;
      expect(fallback?.vendor).toBe(vendor);
      expect(VENDOR_CAPABILITIES[vendor].agents.dir).toBe(fallback?.destDir);
    },
  );

  it.each(docTargetVendors)(
    "writes %s docs to AGENTS.md with a subagent spawn instruction",
    (vendor) => {
      const docs = getVendorDescriptor(vendor)?.docs;
      expect(docs?.targetFile).toBe("AGENTS.md");
      expect(docs?.subagentSpawnInstruction?.trim().length).toBeGreaterThan(0);
    },
  );

  it("uses the unified antigravity subagent spawn instruction and preserves pi --vendor", () => {
    expect(
      VENDOR_ADAPTER_DESCRIPTORS.antigravity.docs.subagentSpawnInstruction,
    ).toBe(
      "Same-vendor native dispatch via `invoke_subagent` tool (with `define_subagent` when needed) when using the session's model; `oma agent spawn ... --vendor antigravity --model-id <model>` (over `agy acp`) when pinning a model or dispatching cross-vendor",
    );
    expect(
      VENDOR_ADAPTER_DESCRIPTORS.pi.docs.subagentSpawnInstruction,
    ).toContain("--vendor pi");
  });

  it("returns undefined for unknown vendor names", () => {
    expect(getVendorDescriptor("nonexistent")).toBeUndefined();
    expect(getVendorDescriptor("toString")).toBeUndefined();
  });

  it("preserves canonical doc vendor order", () => {
    expect(DOC_VENDOR_ORDER).toEqual([
      "claude",
      "codex",
      "cursor",
      "qoder",
      "qwen",
      "pi",
      "kilo",
      "antigravity",
      "minimax",
    ]);
  });
});
