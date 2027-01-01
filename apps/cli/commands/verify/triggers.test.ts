import { mkdtempSync, readdirSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { detectAll, loadTriggerCorpus } from "../../test/trigger-detection.js";

const MAX_FALSE_FIRE_PCT = 10;
const MAX_MISSED_FIRE_PCT = 20;

describe("keyword detector trigger accuracy", () => {
  it("stays within the false-fire and missed-fire limits on the corpus", async () => {
    const outcomes = await detectAll(loadTriggerCorpus());
    const share = (positive: boolean) => {
      const group = outcomes.filter(
        ({ entry }) => (entry.expected !== null) === positive,
      );
      expect(group.length).toBeGreaterThan(0);
      const wrong = group.filter(
        ({ entry, detected }) => detected !== entry.expected,
      );
      return {
        pct: (wrong.length / group.length) * 100,
        prompts: wrong
          .map(
            ({ entry, detected }) =>
              `[${entry.lang}] "${entry.prompt}": expected ${entry.expected}, got ${detected}`,
          )
          .join("\n"),
      };
    };

    const falseFires = share(false);
    expect(falseFires.pct, falseFires.prompts).toBeLessThanOrEqual(
      MAX_FALSE_FIRE_PCT,
    );
    const missedFires = share(true);
    expect(missedFires.pct, missedFires.prompts).toBeLessThanOrEqual(
      MAX_MISSED_FIRE_PCT,
    );
  }, 60_000);

  it.each([
    ["Kick off ultrawork on this refactor.", "en", "ultrawork"],
    ["그냥 안녕하세요, 오늘 날씨 어때요?", "ko", null],
  ])("detects %s as %s: %s", async (prompt, lang, expected) => {
    const [outcome] = await detectAll([{ prompt, lang, expected }]);
    expect(outcome?.detected).toBe(expected);
  });

  it("keeps sessions out of the caller's state home and restores it", async () => {
    const previous = process.env.OMA_STATE_HOME;
    const callerHome = mkdtempSync(join(tmpdir(), "oma-caller-home-"));
    process.env.OMA_STATE_HOME = callerHome;
    try {
      const prompt = "Kick off ultrawork on this refactor.";
      const [outcome] = await detectAll([
        { prompt, lang: "en", expected: "ultrawork" },
      ]);
      expect(outcome?.detected).toBe("ultrawork");
      expect(process.env.OMA_STATE_HOME).toBe(callerHome);
      expect(readdirSync(callerHome)).toEqual([]);
    } finally {
      if (previous === undefined) delete process.env.OMA_STATE_HOME;
      else process.env.OMA_STATE_HOME = previous;
      rmSync(callerHome, { recursive: true, force: true });
    }
  });
});
