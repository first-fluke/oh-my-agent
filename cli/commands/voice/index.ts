import path from "node:path";
import type { Command } from "commander";
import { runAction } from "../../utils/cli-framework.js";
import { runSay } from "./say.js";
import { runTranscribe } from "./transcribe.js";

/** A path as the user would type it: relative inside the current folder. */
function shown(file: string): string {
  const relative = path.relative(process.cwd(), file);
  return relative.startsWith("..") || path.isAbsolute(relative)
    ? file
    : relative;
}

export function registerVoiceCommand(program: Command): void {
  const voice = program
    .command("voice")
    .description("Speech over a local Voicebox or VoiceStudio app");

  voice
    .command("say <text...>")
    .description("Write the text as speech to a WAV file; plays nothing")
    .option(
      "--profile <name>",
      "Voicebox profile name or id, or VoiceStudio voice id (default: voice.asset_profile)",
    )
    .option(
      "--output-file <file>",
      "WAV file to write (default: a new folder under voice.output_dir)",
    )
    .option(
      "--language <code>",
      "Voicebox: language of the text (default: the profile's)",
    )
    .option("--engine <engine>", "Voicebox: engine in place of the profile's")
    .option("--force", "replace the output file when it exists")
    .option(
      "--no-manifest",
      "write the audio alone, for a clip that is thrown away (needs --output-file)",
    )
    .action(
      runAction(async (text: string[], opts: Record<string, unknown>) => {
        const result = await runSay({
          text: text.join(" "),
          profile: opts.profile as string | undefined,
          outputFile: opts.outputFile as string | undefined,
          language: opts.language as string | undefined,
          engine: opts.engine as string | undefined,
          force: Boolean(opts.force),
          manifest: opts.manifest !== false,
        });
        if (result.ignored.length > 0) {
          console.warn(
            `${result.backend} takes no ${result.ignored.join(" or ")}: the voice decides.`,
          );
        }
        console.log(
          `Saved ${shown(result.outputFile)} (${result.backend}, voice ${result.voice}, ${result.durationSec} s)`,
        );
        if (result.manifestFile) {
          console.log(`Manifest: ${shown(result.manifestFile)}`);
        }
      }),
    );

  voice
    .command("transcribe <file>")
    .description("Write what is said in an audio file to a Markdown file")
    .option(
      "--output-file <file>",
      "file to write (default: a new folder under voice.output_dir/transcripts)",
    )
    .option("--language <code>", "language spoken in the file")
    .option(
      "--model <size>",
      "Whisper size (default: the one set in the backend)",
    )
    .option("--force", "replace the output file when it exists")
    .action(
      runAction(async (file: string, opts: Record<string, unknown>) => {
        const result = await runTranscribe({
          file,
          outputFile: opts.outputFile as string | undefined,
          language: opts.language as string | undefined,
          model: opts.model as string | undefined,
          force: Boolean(opts.force),
        });
        const length =
          result.durationSec === undefined
            ? ""
            : `, ${Math.round(result.durationSec)} s of audio`;
        console.log(
          `Saved ${shown(result.outputFile)} (${result.backend}${length})`,
        );
        console.log(`Manifest: ${shown(result.manifestFile)}`);
      }),
    );
}
