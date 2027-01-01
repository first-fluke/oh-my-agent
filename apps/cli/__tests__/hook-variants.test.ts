import { mkdtempSync, readdirSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import {
  type HookVariant,
  installHooksFromVariant,
} from "../platform/hooks-composer.js";
import { isHookVendor } from "../platform/skills-installer.js";
import type { VendorType } from "../types/index.js";

const REPO_ROOT = join(__dirname, "../../..");

const VARIANTS_DIR = join(__dirname, "../../../.agents/hooks/variants");
const SCHEMA_PATH = join(VARIANTS_DIR, "hook-variant.schema.json");

/** All known vendors from CLI VendorType. */
const KNOWN_VENDORS: VendorType[] = [
  "antigravity",
  "claude",
  "codex",
  "commandcode",
  "copilot",
  "cursor",
  "grok",
  "kimi",
  "kiro",
  "minimax",
  "qoder",
  "qwen",
];

function loadVariant(vendor: string) {
  return JSON.parse(
    readFileSync(join(VARIANTS_DIR, `${vendor}.json`), "utf-8"),
  );
}

function loadSchema() {
  return JSON.parse(readFileSync(SCHEMA_PATH, "utf-8"));
}

const HOME_ONLY_VENDORS = KNOWN_VENDORS.filter(
  (vendor) => loadVariant(vendor).homeOnly,
);
const PROJECT_VENDORS = KNOWN_VENDORS.filter(
  (vendor) => !loadVariant(vendor).homeOnly,
);

describe("hook variant files", () => {
  it("every VendorType has a matching variant JSON", () => {
    const files = readdirSync(VARIANTS_DIR).filter(
      (f) => f.endsWith(".json") && !f.endsWith(".schema.json"),
    );
    const vendors = files.map((f) => f.replace(".json", ""));

    const missing = KNOWN_VENDORS.filter((v) => !vendors.includes(v));
    expect(missing, "vendors without a variant JSON").toEqual([]);
  });

  it("schema vendor enum matches VendorType", () => {
    const schema = loadSchema();
    const schemaVendors: string[] = schema.properties.vendor.enum;

    expect(schemaVendors.sort()).toEqual([...KNOWN_VENDORS].sort());
  });

  it.each(KNOWN_VENDORS)("%s variant has required fields", (vendor) => {
    const v = loadVariant(vendor);
    expect(v.vendor).toBe(vendor);
    expect(v.settingsFile).toBeTruthy();
    expect(v.runtime).toBeTruthy();
    expect(Object.keys(v.events).length).toBeGreaterThan(0);
  });

  it("finds both home-only and project-hook variants", () => {
    expect(HOME_ONLY_VENDORS).toEqual(["antigravity", "kimi"]);
    expect(PROJECT_VENDORS.length).toBeGreaterThan(0);
  });

  // homeOnly vendors (agy, kimi) have no project hook dir of their own —
  // hookDir points at the SSOT core dir their workspace hooks.json runs.
  it.each(HOME_ONLY_VENDORS)(
    "home-only %s variant points hookDir at the core dir",
    (vendor) => {
      expect(loadVariant(vendor).hookDir).toBe(".agents/hooks/core");
    },
  );

  it.each(PROJECT_VENDORS)("%s variant has a project hook dir", (vendor) => {
    expect(loadVariant(vendor).hookDir).toMatch(/^\.\w+(?:\/[\w-]+)?\/hooks$/);
  });

  it("every vendor with a hook variant is registered in HOOK_VENDORS", () => {
    const unregistered = KNOWN_VENDORS.filter((v) => !isHookVendor(v));
    expect(
      unregistered,
      "vendors with a hook variant JSON but missing from HOOK_VENDORS in skills-installer.ts",
    ).toEqual([]);
  });

  // Regression: July 2026 CLI audit against installed Grok / Qwen binaries.
  // The PreToolUse matcher is a real tool-name gate — a wrong value makes the
  // test-filter hook dead on the native hooks path.
  // PreToolUse is now a chain (scm-guard → test-filter); every entry must
  // carry the vendor's real shell tool matcher.
  const preToolMatchers = (v: {
    events: Record<string, { matcher?: string } | Array<{ matcher?: string }>>;
  }): Array<string | undefined> => {
    const e = v.events.PreToolUse;
    const entries = e === undefined ? [] : Array.isArray(e) ? e : [e];
    return entries.map((entry) => entry.matcher);
  };

  it("grok PreToolUse matchers are the Bash alias (real tool: run_terminal_command)", () => {
    // Grok CLI 0.2.93's shell tool is `run_terminal_command`, not
    // `run_terminal_cmd`; the `Bash` alias is doc-guaranteed to match both.
    const matchers = preToolMatchers(loadVariant("grok"));
    expect(matchers.length).toBeGreaterThan(0);
    expect(matchers.filter((m) => m !== "Bash")).toEqual([]);
  });

  it("qwen PreToolUse matchers are run_shell_command (real Qwen shell tool)", () => {
    // Qwen Code 0.12.6's shell tool is `run_shell_command`; `Bash` is a
    // subagent-type enum there and never matches a PreToolUse tool name.
    const matchers = preToolMatchers(loadVariant("qwen"));
    expect(matchers.length).toBeGreaterThan(0);
    expect(matchers.filter((m) => m !== "run_shell_command")).toEqual([]);
  });

  it.each(KNOWN_VENDORS)(
    "each %s event references a file that exists in core/",
    (vendor) => {
      const coreDir = join(__dirname, "../../../.agents/hooks/core");
      const coreFiles = readdirSync(coreDir);
      const v = loadVariant(vendor);
      const references = (
        Object.entries(v.events) as [
          string,
          { hook: string } | { hook: string }[],
        ][]
      ).flatMap(([event, rawConfig]) =>
        (Array.isArray(rawConfig) ? rawConfig : [rawConfig]).map(
          (config) => `${event}: ${config.hook}`,
        ),
      );
      if (v.statusLine) references.push(`statusLine: ${v.statusLine.hook}`);

      expect(references.length).toBeGreaterThan(0);
      const missing = references.filter(
        (ref) => !coreFiles.includes(ref.slice(ref.indexOf(": ") + 2)),
      );
      expect(missing, `${vendor} references missing core files`).toEqual([]);
    },
  );
});

// Regression: Qwen Code 0.25.x controls hooks with the top-level
// `disableAllHooks` setting and no longer reads `hooksConfig`. The qwen
// variant must not emit that dead key.
describe("qwen hook variant install output", () => {
  it("does not write a dead hooksConfig key into .qwen/settings.json", () => {
    const targetDir = mkdtempSync(join(tmpdir(), "oma-qwen-hooks-"));
    try {
      const variant = loadVariant("qwen") as HookVariant;
      installHooksFromVariant(REPO_ROOT, targetDir, variant);

      const settings = JSON.parse(
        readFileSync(join(targetDir, ".qwen", "settings.json"), "utf-8"),
      );
      expect(settings.hooksConfig).toBeUndefined();
      expect(settings.ui?.statusLine).toMatchObject({
        type: "command",
        respectUserColors: true,
        hideContextIndicator: true,
      });
      expect(settings.statusLine).toBeUndefined();
    } finally {
      rmSync(targetDir, { recursive: true, force: true });
    }
  });
});
