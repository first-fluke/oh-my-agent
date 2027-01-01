import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import {
  readingTools,
  VENDOR_DESCRIPTORS,
  vendorDescriptor,
} from "./descriptors.js";

describe("VENDOR_DESCRIPTORS", () => {
  it("has a built-in variant only for the hosts that need one", () => {
    const builtIn = Object.entries(VENDOR_DESCRIPTORS).flatMap(
      ([vendor, { builtInVariant }]) =>
        builtInVariant
          ? [[vendor, builtInVariant.vendor, builtInVariant.destDir]]
          : [],
    );
    expect(builtIn).toEqual([
      ["qwen", "qwen", ".qwen/agents"],
      ["copilot", "copilot", ".github/agents"],
    ]);
  });

  it("uses the unified antigravity subagent spawn instruction and preserves pi --vendor", () => {
    expect(vendorDescriptor("antigravity").subagents).toBe(
      "Same-vendor native dispatch via `invoke_subagent` tool (with `define_subagent` when needed) when using the session's model; `oma agent spawn ... --vendor antigravity --model-id <model>` (over `agy acp`) when pinning a model or dispatching cross-vendor",
    );
    expect(vendorDescriptor("pi").subagents).toContain("--vendor pi");
  });

  it.each(["nonexistent", "toString", "__proto__"])(
    "gives %s the defaults",
    (vendor) => {
      expect(vendorDescriptor(vendor)).toEqual({});
    },
  );

  it("keeps the order in which AGENTS.md lists its hosts", () => {
    expect(
      Object.entries(VENDOR_DESCRIPTORS)
        .filter(([, { subagents }]) => subagents)
        .map(([vendor]) => vendor),
    ).toEqual([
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

describe("readingTools", () => {
  it("has the tools that oma-code marks as reading only", () => {
    const offers = readFileSync(
      new URL("../../../crates/oma-code/src/offers.rs", import.meta.url),
      "utf8",
    );
    const operations = [...offers.matchAll(/operation: "(\w+)"/g)];
    expect(readingTools("oma-code")).toEqual(
      operations.map(([, name]) => `code_${name}`),
    );
    // One mark stands for all of them.
    const marks = [...offers.matchAll(/"readOnlyHint": (\w+)/g)];
    expect(new Set(marks.map(([, mark]) => mark))).toEqual(new Set(["true"]));
  });

  it.each(["gortex", "serena", "toString"])("has none of %s", (server) => {
    expect(readingTools(server)).toEqual([]);
  });
});
