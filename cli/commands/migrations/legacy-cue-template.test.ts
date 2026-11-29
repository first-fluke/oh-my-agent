import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import {
  isShippedCueTemplate,
  normalizeSharedConfigText,
  SHIPPED_CUE_TEMPLATE_HASHES,
  SHIPPED_CUE_TEMPLATE_MASKED_HASHES,
} from "./legacy-cue-template.js";

// `.agents/oma-config.cue` as shipped by b5a5598a — the last template that
// pinned `timezone: "Asia/Seoul"` and that older `oma update` runs copied into
// YAML-only projects. Migration 039 recognizes it (and every other shipped
// version) as an unmodified template and removes it without a CUE evaluation.
const SHIPPED_TEMPLATE = readFileSync(
  new URL("./__fixtures__/oma-config.b5a5598a.cue", import.meta.url),
  "utf-8",
);
const USER_YAML = {
  language: "ko",
  model_preset: "auto",
  timezone: "Europe/Berlin",
};

describe("isShippedCueTemplate", () => {
  it("recognizes the fixture template beside a user YAML", () => {
    expect(isShippedCueTemplate(SHIPPED_TEMPLATE, USER_YAML)).toBe(true);
  });

  it("recognizes the fixture template without any YAML", () => {
    expect(isShippedCueTemplate(SHIPPED_TEMPLATE, null)).toBe(true);
  });

  it("treats line-ending and trailing-whitespace noise as the template", () => {
    const noisy = `${SHIPPED_TEMPLATE.replace(/\n/g, "  \r\n")}\r\n\r\n`;
    expect(isShippedCueTemplate(noisy, USER_YAML)).toBe(true);
  });

  it("recognizes a template whose installer-patched values match the YAML", () => {
    // `oma install` patches language/model_preset in both files at once.
    const patched = SHIPPED_TEMPLATE.replace(
      /^(\tlanguage:\s*)"en"$/m,
      '$1"ko"',
    );
    expect(patched).not.toBe(SHIPPED_TEMPLATE);
    expect(isShippedCueTemplate(patched, USER_YAML)).toBe(true);
  });

  it("keeps an installer-patched value that differs from the YAML", () => {
    const patched = SHIPPED_TEMPLATE.replace(
      /^(\tlanguage:\s*)"en"$/m,
      '$1"ja"',
    );
    expect(isShippedCueTemplate(patched, USER_YAML)).toBe(false);
  });

  it("never treats a CUE file the user edited as a template", () => {
    const edited = SHIPPED_TEMPLATE.replace(
      'timezone:          "Asia/Seoul"',
      'timezone:          "Europe/Berlin"',
    );
    expect(edited).not.toBe(SHIPPED_TEMPLATE);
    expect(isShippedCueTemplate(edited, USER_YAML)).toBe(false);
  });
});

describe("shipped CUE template hashes", () => {
  it("recognise the fixture template and hold one masked hash per version", () => {
    const hash = createHash("sha256")
      .update(normalizeSharedConfigText(SHIPPED_TEMPLATE))
      .digest("hex");
    expect(SHIPPED_CUE_TEMPLATE_HASHES.has(hash)).toBe(true);
    expect(SHIPPED_CUE_TEMPLATE_MASKED_HASHES.size).toBe(
      SHIPPED_CUE_TEMPLATE_HASHES.size,
    );
    for (const value of [
      ...SHIPPED_CUE_TEMPLATE_HASHES,
      ...SHIPPED_CUE_TEMPLATE_MASKED_HASHES,
    ])
      expect(value).toMatch(/^[0-9a-f]{64}$/);
  });
});
