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

  it("matches VENDOR_CAPABILITIES and has valid descriptor fields for every vendor", () => {
    expect.hasAssertions();
    for (const vendor of ALL_CLI_VENDORS) {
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

      if (descriptor?.agent.nativeVariantFallback) {
        expect(descriptor.agent.nativeVariantFallback.vendor).toBe(vendor);
        expect(VENDOR_CAPABILITIES[vendor].agents.dir).toBe(
          descriptor.agent.nativeVariantFallback.destDir,
        );
      }

      if (descriptor?.docs.targetFile) {
        expect(descriptor.docs.targetFile).toBe("AGENTS.md");
        expect(
          descriptor.docs.subagentSpawnInstruction?.trim().length,
        ).toBeGreaterThan(0);
      }
    }
  });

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
