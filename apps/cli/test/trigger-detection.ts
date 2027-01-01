import {
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import * as keywordDetector from "../../../.agents/hooks/core/keyword-detector.js";

/**
 * One labeled prompt. `expected` is the workflow it should activate, or null
 * when it must not activate any.
 */
export interface TriggerCorpusEntry {
  prompt: string;
  lang: string;
  expected: string | null;
  note?: string;
}

export const loadTriggerCorpus = (): TriggerCorpusEntry[] =>
  JSON.parse(
    readFileSync(
      new URL(
        "../commands/verify/fixtures/triggers-corpus.json",
        import.meta.url,
      ),
      "utf-8",
    ),
  );

/**
 * Run the detector the hooks use. Each prompt gets its own project folder and
 * all of them a scratch state home, so no session reaches the real profile.
 */
export async function detectAll(
  entries: TriggerCorpusEntry[],
): Promise<{ entry: TriggerCorpusEntry; detected: string | null }[]> {
  const root = mkdtempSync(join(tmpdir(), "oma-triggers-"));
  const previousStateHome = process.env.OMA_STATE_HOME;
  process.env.OMA_STATE_HOME = join(root, "state");
  try {
    const outcomes = [];
    for (const [index, entry] of entries.entries()) {
      const cwd = join(root, String(index));
      mkdirSync(join(cwd, ".agents"), { recursive: true });
      writeFileSync(
        join(cwd, ".agents", "oma-config.yaml"),
        `language: ${entry.lang}\n`,
      );
      const result = await keywordDetector.run(
        { kind: "prompt", prompt: entry.prompt, cwd },
        { vendor: "claude", cwd, sid: "trigger-test" },
      );
      const tag =
        result?.type === "context"
          ? /\[OMA WORKFLOW: ([A-Z0-9_-]+)\]/.exec(result.additionalContext)
          : null;
      outcomes.push({ entry, detected: tag?.[1]?.toLowerCase() ?? null });
    }
    return outcomes;
  } finally {
    if (previousStateHome === undefined) delete process.env.OMA_STATE_HOME;
    else process.env.OMA_STATE_HOME = previousStateHome;
    rmSync(root, { recursive: true, force: true });
  }
}
