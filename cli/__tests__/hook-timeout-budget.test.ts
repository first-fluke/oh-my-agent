/**
 * Locks the Stop budget chain so a goal gate is always stopped — and recorded
 * — by the hook itself, never killed silently by the vendor (fail-open, no
 * trace, possibly an orphaned test runner):
 *
 *   gate (GATE_TIMEOUT_MS) < persistent-mode handler timeout < vendor timeout
 *
 * Also pins the seconds→ms conversion: the old `> 30 ⇒ already ms` rule turned
 * any 31–999 s budget into a few dozen milliseconds.
 */

import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { GATE_TIMEOUT_MS } from "../../.agents/hooks/core/persistent-mode.ts";
import {
  INVARIANT_BUDGET_MS,
  MINIMAX_INVARIANT_BUDGET_MS,
} from "../../.agents/hooks/core/scm-guard.ts";
import { toMs } from "../commands/hook/dispatch.js";
import { withDiagnosticFeedbackHookEvents } from "../platform/hooks-composer/diagnostic-feedback.js";
import { standaloneHookSources } from "../platform/hooks-composer/standalone-wrapper.js";
import type { HookVariant } from "../platform/hooks-composer/variant-types.js";
import {
  chainTimeoutSeconds,
  OMA_HOOK_STARTUP_MARGIN_S,
} from "../platform/hooks-composer.js";
import { MINIMAX_MAX_TIMEOUT_S } from "../vendors/minimax/hooks.js";

const VARIANTS_DIR = join(__dirname, "../../.agents/hooks/variants");

interface Entry {
  hook: string;
  timeout: number;
}

interface Variant {
  vendor: string;
  homeOnly?: boolean;
  events: Record<string, Entry | Entry[]>;
}

const schema = JSON.parse(
  readFileSync(join(VARIANTS_DIR, "hook-variant.schema.json"), "utf-8"),
);
const TIMEOUT_SCHEMA = schema.$defs.hookEvent.properties.timeout;

const variants: Variant[] = readdirSync(VARIANTS_DIR)
  .filter((f) => f.endsWith(".json") && !f.endsWith(".schema.json"))
  .map((f) => JSON.parse(readFileSync(join(VARIANTS_DIR, f), "utf-8")));

const entriesOf = (raw: Entry | Entry[]): Entry[] =>
  Array.isArray(raw) ? raw : [raw];

/** True when the variant registers a Stop event under any casing. */
function hasStopEvent(variant: Variant): boolean {
  return Object.keys(variant.events).some(
    (event) => event.toLowerCase() === "stop",
  );
}

/**
 * mcode clamps a handler timeout at 10 s (runtime clamp + settings
 * validation), so the >25 s gate budget can never be granted there: the
 * minimax variant wires a Stop chain without persistent-mode on purpose.
 */
const PERSISTENT_MODE_EXEMPT = new Set(["minimax"]);

/** The event chain (and its name) that runs persistent-mode, if any. */
function stopChain(variant: Variant): Entry[] | null {
  for (const raw of Object.values(variant.events)) {
    const chain = entriesOf(raw);
    if (chain.some((e) => e.hook === "persistent-mode.ts")) return chain;
  }
  return null;
}

const gatedVariants = variants.filter(
  (v) => !PERSISTENT_MODE_EXEMPT.has(v.vendor),
);
const exemptVariants = variants.filter((v) =>
  PERSISTENT_MODE_EXEMPT.has(v.vendor),
);

/** The timeout the vendor grants the Stop entry that runs persistent-mode. */
function vendorSecondsOf(variant: Variant): number {
  const chain = stopChain(variant) ?? [];
  const handler = chain.find((e) => e.hook === "persistent-mode.ts");
  // agy registers each handler as its own hook (timeout = the handler's);
  // every other vendor runs the chain in one `oma hook run` entry.
  return variant.homeOnly && variant.vendor === "antigravity"
    ? (handler?.timeout ?? 0)
    : chainTimeoutSeconds(chain);
}

describe("hook timeout budget chain", () => {
  it("covers every vendor variant", () => {
    expect(variants.length).toBeGreaterThanOrEqual(9);
    expect(exemptVariants.map((v) => v.vendor)).toEqual([
      ...PERSISTENT_MODE_EXEMPT,
    ]);
  });

  it.each(exemptVariants)(
    "keeps a Stop chain without the gate handler for exempt $vendor",
    (variant) => {
      // Still a Stop chain — it just cannot host the gate handler.
      expect(hasStopEvent(variant), variant.vendor).toBe(true);
      expect(stopChain(variant), variant.vendor).toBeNull();
    },
  );

  it.each(gatedVariants)(
    "runs persistent-mode in the $vendor Stop chain",
    (variant) => {
      expect(stopChain(variant), variant.vendor).not.toBeNull();
    },
  );

  it("keeps every variant timeout inside the schema's integer-seconds range", () => {
    const entries = variants.flatMap((variant) =>
      Object.entries(variant.events).flatMap(([event, raw]) =>
        entriesOf(raw).map((entry) => ({
          where: `${variant.vendor}.${event}.${entry.hook}`,
          timeout: entry.timeout,
        })),
      ),
    );
    expect(entries.length).toBeGreaterThan(0);
    const outOfRange = entries.filter(
      ({ timeout }) =>
        !Number.isInteger(timeout) ||
        timeout < TIMEOUT_SCHEMA.minimum ||
        timeout > TIMEOUT_SCHEMA.maximum,
    );
    expect(outOfRange).toEqual([]);
  });

  it.each(gatedVariants)(
    "gives the gate less time than the $vendor persistent-mode handler",
    (variant) => {
      const handler = stopChain(variant)?.find(
        (e) => e.hook === "persistent-mode.ts",
      );
      expect(toMs(handler?.timeout ?? 0), variant.vendor).toBeGreaterThan(
        GATE_TIMEOUT_MS,
      );
    },
  );

  it.each(gatedVariants)(
    "gives $vendor more time than the gate it runs",
    (variant) => {
      expect(vendorSecondsOf(variant) * 1000, variant.vendor).toBeGreaterThan(
        GATE_TIMEOUT_MS,
      );
    },
  );

  // antigravity's per-handler budget is the handler's own timeout, so only
  // the vendors that run the whole chain in one entry must exceed it.
  it.each(gatedVariants.filter((v) => v.vendor !== "antigravity"))(
    "gives $vendor more time than the whole Stop chain it runs",
    (variant) => {
      const handler = stopChain(variant)?.find(
        (e) => e.hook === "persistent-mode.ts",
      );
      expect(vendorSecondsOf(variant), variant.vendor).toBeGreaterThan(
        handler?.timeout ?? 0,
      );
    },
  );

  it("runs persistent-mode with the handler budget in the pi and opencode bridges", () => {
    const claudeHandler = stopChain(
      variants.find((v) => v.vendor === "claude") as Variant,
    )?.find((e) => e.hook === "persistent-mode.ts");
    for (const bridge of ["pi/index.ts", "opencode/oma.ts"]) {
      const source = readFileSync(join(VARIANTS_DIR, bridge), "utf-8");
      const declared = source.match(
        /const PERSISTENT_MODE_TIMEOUT_MS = ([\d_]+);/,
      )?.[1];
      expect(declared, bridge).toBeDefined();
      const budgetMs = Number(declared?.replaceAll("_", ""));
      expect(budgetMs, bridge).toBeGreaterThan(GATE_TIMEOUT_MS);
      expect(budgetMs, bridge).toBeGreaterThanOrEqual(
        toMs(claudeHandler?.timeout ?? 0),
      );
      // The persistent-mode spawn must actually use it.
      expect(source, bridge).toMatch(
        /"persistent-mode\.ts",[\s\S]{0,200}?PERSISTENT_MODE_TIMEOUT_MS/,
      );
    }
  });
});

describe("merge invariant budget", () => {
  // A hook the host kills is a non-blocking error: the merge would run
  // unchecked, so every host has to outwait the whole evaluation.
  const guarded = variants.flatMap((variant) => {
    const { events } = withDiagnosticFeedbackHookEvents(
      variant as unknown as HookVariant,
    );
    return Object.values(events)
      .map((raw) => entriesOf(raw as Entry | Entry[]))
      .filter((chain) => chain.some((e) => e.hook === "scm-guard.ts"))
      .map((chain) => ({ vendor: variant.vendor, chain }));
  });

  it.each(guarded)("fits the hook timeout of $vendor", ({ vendor, chain }) => {
    const granted =
      vendor === "antigravity"
        ? (chain.find((e) => e.hook === "scm-guard.ts")?.timeout ?? 0)
        : vendor === "minimax"
          ? MINIMAX_MAX_TIMEOUT_S
          : chainTimeoutSeconds(chain);
    const budget =
      vendor === "minimax" ? MINIMAX_INVARIANT_BUDGET_MS : INVARIANT_BUDGET_MS;
    const margin = vendor === "minimax" ? 3 : OMA_HOOK_STARTUP_MARGIN_S;
    expect(granted).toBeGreaterThanOrEqual(budget / 1000 + margin);
  });

  it("fits the bridges that start the guard themselves", () => {
    for (const bridge of [
      "pi/index.ts",
      "opencode/oma.ts",
      "commandcode/oma.ts",
    ]) {
      const source = readFileSync(join(VARIANTS_DIR, bridge), "utf-8");
      const declared = source.match(/SCM_GUARD_TIMEOUT_MS = ([\d_]+);/)?.[1];
      expect(Number(declared?.replaceAll("_", "")), bridge).toBeGreaterThan(
        INVARIANT_BUDGET_MS,
      );
      expect(source, bridge).toMatch(
        /"scm-guard\.ts",[\s\S]{0,250}?SCM_GUARD_TIMEOUT_MS/,
      );
    }
    expect(standaloneHookSources("pi").get("scm-guard.ts")).toContain(
      "timeout: 35000",
    );
  });
});

describe("toMs", () => {
  it("reads variant timeouts as seconds", () => {
    expect(toMs(5)).toBe(5_000);
    expect(toMs(30)).toBe(30_000);
  });

  it("no longer turns a 31–999 s budget into milliseconds", () => {
    expect(toMs(31)).toBe(31_000);
    expect(toMs(120)).toBe(120_000);
    expect(toMs(999)).toBe(999_000);
  });

  it("keeps legacy millisecond values (≥ 1000) as-is", () => {
    expect(toMs(5_000)).toBe(5_000);
  });

  it("falls back to the default for invalid values", () => {
    expect(toMs(0)).toBe(5_000);
    expect(toMs(-1)).toBe(5_000);
    expect(toMs(Number.NaN)).toBe(5_000);
  });
});
