import type { Command } from "commander";
import color from "picocolors";
import { runDoctor } from "./doctor.js";
import { runEdit } from "./edit.js";
import { runGenerate } from "./generate.js";
import { runListVendors } from "./list-vendors.js";

// Collector for the -r/--reference option. Commander invokes this once per
// -r occurrence; by returning a new array each time we accumulate values
// without the greedy variadic syntax (which would consume the positional
// <prompt...>). The collector also splits comma-separated values, matching
// the normalizer in generate.ts.
function collectReference(value: string, previous: string[] = []): string[] {
  const parts = value
    .split(",")
    .map((s) => s.trim())
    .filter(Boolean);
  return [...previous, ...parts];
}

export function registerImageCommand(program: Command): void {
  const image = program
    .command("image")
    .description(
      "Generate images with the AI vendor you are signed in to, or compare several",
    )
    .alias("img");

  image
    .command("generate <prompt...>")
    .description(
      "Generate images via codex (your ChatGPT plan), antigravity (`agy` CLI, free with Gemini Code Assist sign-in), or pollinations (API key, paid from its pollen balance)",
    )
    .option(
      "--vendor <name>",
      "Vendor: auto (the first that works) | codex | antigravity | pollinations | all (compare). Default: image.default_vendor, or auto",
    )
    .option(
      "--size <size>",
      "Image size: WxH (each multiple of 16, between 16 and 3840, aspect 1:3..3:1) or auto. Examples: 512x512, 1024x1024, 1536x1024",
    )
    .option("--quality <level>", "Quality: low | medium | high | auto")
    .option("-n, --count <n>", "Number of images (1..5)")
    .option("--out <dir>", "Output directory")
    .option("--allow-external-out", "Allow --out paths outside $PWD")
    .option("--model <name>", "Model of the pollinations vendor")
    .option("--timeout <seconds>", "Per-image timeout")
    .option(
      "-r, --reference <path>",
      "Reference image path; repeatable (-r a.png -r b.png) or comma-separated. `oma image doctor` shows how many each vendor takes.",
      collectReference,
      [] as string[],
    )
    .option("-y, --yes", "Skip cost confirmation")
    .option(
      "--no-prompt-in-manifest",
      "Store SHA256 of prompt instead of raw text",
    )
    .option("--dry-run", "Print plan and cost estimate; do not execute")
    .option("--format <format>", "CLI output format: text | json", "text")
    .action(
      async (
        promptWords: string[],
        opts: Record<string, unknown>,
      ): Promise<void> => {
        try {
          const exitCode = await runGenerate({
            prompt: promptWords.join(" "),
            opts,
          });
          process.exitCode = exitCode;
        } catch (err) {
          console.error(color.red((err as Error).message));
          process.exitCode = 1;
        }
      },
    );

  image
    .command("edit <picture> <change...>")
    .description(
      "Change one thing in a picture with codex or antigravity; the original stays as it is",
    )
    .option(
      "--vendor <name>",
      "Vendor: auto (the first that is ready) | codex | antigravity. Default: image.default_vendor, or auto",
    )
    .option("--out <dir>", "Output directory")
    .option("--allow-external-out", "Allow --output-dir paths outside $PWD")
    .option("--timeout <seconds>", "Timeout")
    .option("-y, --yes", "Skip cost confirmation")
    .option(
      "--no-prompt-in-manifest",
      "Store SHA256 of the instruction instead of raw text",
    )
    .option("--dry-run", "Print plan and cost estimate; do not execute")
    .option("--format <format>", "CLI output format: text | json", "text")
    .action(
      async (
        picture: string,
        changeWords: string[],
        opts: Record<string, unknown>,
      ): Promise<void> => {
        try {
          process.exitCode = await runEdit({
            picture,
            instruction: changeWords.join(" "),
            opts,
          });
        } catch (err) {
          console.error(color.red((err as Error).message));
          process.exitCode = 1;
        }
      },
    );

  image
    .command("doctor")
    .description(
      "Show per vendor whether it is ready, what it can do and what a picture costs",
    )
    .option("--format <format>", "Output format: text | json", "text")
    .action(async (opts: Record<string, unknown>): Promise<void> => {
      try {
        const exitCode = await runDoctor({ opts });
        process.exitCode = exitCode;
      } catch (err) {
        console.error(color.red((err as Error).message));
        process.exitCode = 1;
      }
    });

  image
    .command("list-vendors")
    .description("List registered vendors and supported models")
    .option("--format <format>", "Output format: text | json", "text")
    .action(async (opts: Record<string, unknown>): Promise<void> => {
      try {
        await runListVendors({ opts });
      } catch (err) {
        console.error(color.red((err as Error).message));
        process.exitCode = 1;
      }
    });
}
