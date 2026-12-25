import type { Command } from "commander";
import {
  addOutputOptions,
  resolveJsonMode,
  runAction,
} from "../../utils/cli-framework.js";
import { integerOption } from "../../utils/option-parsers.js";
import { runSkillsAudit } from "./audit.js";
import type { SkillsEvalOptions } from "./eval/types.js";
import { runSkillsEval } from "./eval.js";
import { runSkillsLint } from "./lint.js";

export function registerSkillsCommand(program: Command): void {
  const skills = program
    .command("skills")
    .description("Inspect and audit installed skills");

  addOutputOptions(
    skills
      .command("audit")
      .description(
        "Check frontmatter description similarity between installed skills",
      ),
    "Output as JSON for CI/CD",
  ).action(
    runAction(
      (options) => {
        runSkillsAudit(resolveJsonMode(options));
      },
      { supportsJsonOutput: true },
    ),
  );

  addOutputOptions(
    skills
      .command("lint")
      .description(
        "Detect per-skill authoring smells (frontmatter, structure, broken refs)",
      )
      .option("--skill <id>", "Lint a single skill"),
    "Output as JSON for CI/CD",
  ).action(
    runAction(
      (options) => {
        runSkillsLint(resolveJsonMode(options), options as { skill?: string });
      },
      { supportsJsonOutput: true },
    ),
  );

  addOutputOptions(
    skills
      .command("eval")
      .description(
        "Measure per-skill utility lift (treatment vs baseline on held-out tasks)",
      )
      .option("--skill <id>", "Skill or workflow to evaluate")
      .option("--mock", "Replay recorded rollouts (default; deterministic)")
      .option(
        "--live",
        "Live agent dispatch — runs every task with and without the skill",
      )
      .option(
        "--against <path>",
        "Also run another SKILL.md, or a folder with one, and compare the texts (only with --live)",
      )
      .option(
        "--record",
        "Write captured rollouts to _rollouts/ for later --mock replay (only with --live)",
      )
      .option(
        "--yes",
        "Skip the cost-preview confirmation prompt (only with --live)",
      )
      .option("--task-dir <path>", "Override task fixture directory")
      .option("--max-tasks <n>", "Cap number of tasks evaluated", integerOption)
      .option(
        "--trials <n>",
        "Repeat every arm n times with alternating order (only with --live; 1-10)",
        integerOption,
      )
      .option(
        "--require-coverage",
        "Exit non-zero when task coverage is insufficient",
      )
      .option(
        "--neg-transfer",
        "Sample same-domain neighbor tasks to detect negative transfer (off by default)",
      )
      .option(
        "--routing",
        "Measure activation: which installed skill the model would load per task (live measures, mock replays)",
      ),
    "Output as JSON for CI/CD",
  ).action(
    runAction(
      async (options) => {
        await runSkillsEval(
          resolveJsonMode(options),
          options as SkillsEvalOptions,
        );
      },
      { supportsJsonOutput: true },
    ),
  );
}
