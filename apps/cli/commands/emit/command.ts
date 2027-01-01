import { isAbsolute, join } from "node:path";
import type { Command } from "commander";
import {
  addOutputOptions,
  resolveJsonMode,
  runAction,
} from "../../utils/cli-framework.js";
import { resolveProjectRoot } from "../../utils/fs-utils.js";
import { EMIT_TARGETS, renderText, runEmit } from "./targets.js";

export function registerEmitCommand(program: Command): void {
  addOutputOptions(
    program
      .command("emit")
      .description(
        "Emit standards-conformant artifacts from the .agents/ SSOT " +
          "(Agent Skills spec, Agent Plugins package, Claude Code plugin " +
          "marketplace, Pi package, Antigravity/Grok/ZCode/Kimi plugin " +
          "manifests, AGENTS.md, apps/cli/AGENTS.md)",
      )
      .option(
        "--target <target>",
        `Emit target: ${EMIT_TARGETS.join(" | ")}`,
        "all",
      )
      .option(
        "--out <dir>",
        "Output base directory; artifacts are written to their repo-relative " +
          "paths under it (generated/, .claude-plugin/, antigravity-plugin/, " +
          ".grok-plugin/, .zcode-plugin/, .kimi-plugin/, and the Agent " +
          "Plugins package at the base root). Default: repo root.",
        ".",
      ),
  ).action(
    runAction(
      async (options) => {
        const target = options.target as string;
        if (!EMIT_TARGETS.includes(target)) {
          throw new Error(
            `Invalid --target "${target}". Expected one of ${EMIT_TARGETS.join(", ")}`,
          );
        }

        const repoRoot = resolveProjectRoot();
        const requestedOut = options.out as string;
        const outDir = isAbsolute(requestedOut)
          ? requestedOut
          : join(repoRoot, requestedOut);
        const report = runEmit({ target, repoRoot, outDir });
        console.log(
          resolveJsonMode(options)
            ? JSON.stringify(report, null, 2)
            : renderText(report),
        );
      },
      { supportsJsonOutput: true },
    ),
  );
}
