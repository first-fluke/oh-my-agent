import { existsSync } from "node:fs";
import { resolve } from "node:path";
import type { Command } from "commander";
import { detectStack, type StackDetection } from "../../io/stack-detect.js";
import {
  addOutputOptions,
  printResult,
  runAction,
} from "../../utils/cli-framework.js";
import { resolveProjectRoot } from "../../utils/fs-utils.js";

function render(detection: StackDetection): string {
  const out: string[] = [];
  for (const domain of ["backend", "frontend", "mobile"] as const) {
    for (const part of detection[domain])
      out.push(
        `${domain}  ${part.path}  ${[part.language, part.framework].filter(Boolean).join("/")}  -> ${part.skill}  (${part.from.join(", ")})`,
      );
  }
  for (const { path, reason } of detection.unsure)
    out.push(`unsure  ${path}  ${reason}`);
  return out.length > 0 ? out.join("\n") : "No manifest found.";
}

export function registerStack(program: Command): void {
  const stack = program
    .command("stack")
    .description("Read which languages and frameworks a project uses");
  addOutputOptions(
    stack
      .command("detect [dir]")
      .description(
        "List the backend, frontend and mobile parts of a project from its manifests; reads only",
      ),
  ).action(
    runAction(
      (dir: string | undefined, options) => {
        const root = dir ? resolve(dir) : resolveProjectRoot(process.cwd());
        if (!existsSync(root)) throw new Error(`Folder not found: ${root}`);
        const detection = detectStack(root);
        printResult(options, detection, render);
      },
      { supportsJsonOutput: true },
    ),
  );
}
