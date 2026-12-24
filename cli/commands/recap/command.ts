import type { Command } from "commander";
import { addOutputOptions, runAction } from "../../utils/cli-framework.js";
import { recap } from "./run.js";

export function registerRecap(program: Command): void {
  addOutputOptions(
    program
      .command("recap")
      .description("Recap AI tool conversation history")
      .option(
        "--window <period>",
        "Time window: 1d, 3d, 7d, 2w, 30d (default: 1d)",
      )
      .option("--date <date>", "Specific date (YYYY-MM-DD)")
      .option("--since <date>", "First day of a period (YYYY-MM-DD)")
      .option(
        "--until <date>",
        "Last day of the period, included (YYYY-MM-DD, default: today)",
      )
      .option(
        "--tool <tools>",
        "Filter by tools (comma-separated: grok,claude,codex,qwen,cursor,antigravity)",
      )
      .option("--top <n>", "Show top N projects/topics", Number.parseInt)
      .option("--sort <metric>", "Sort by: count, duration", "count")
      .option("--mermaid", "Output Mermaid gantt chart")
      .option("--graph", "Open interactive graph in browser"),
  ).action(runAction(recap, { supportsJsonOutput: true }));
}
