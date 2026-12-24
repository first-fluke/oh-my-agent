// The short command a plugin offers for each workflow. The workflow file resolves
// its references against the project's `.agents/`, so the command reads it there.
import { readFileSync } from "node:fs";
import { join } from "node:path";
import {
  parseFrontmatter,
  serializeFrontmatter,
} from "../../utils/frontmatter.js";
import { inspectWorkflowAvailability } from "../skills-installer/workflow-dependencies.js";
import { listMarkdownFiles, writePackageFile } from "./files.js";
import { descriptionOf } from "./native-manifest.js";

const WORKFLOWS_DIR = ".agents/workflows";

/** Marker shared with the project-level `.github/prompts` wrappers. */
const GENERATED_MARKER = "<!-- oma:generated -->";

export interface WorkflowCommand {
  name: string;
  description: string;
  /** Only the user starts the workflow: its description stays out of context. */
  manual: boolean;
}

/** The command's text; `whenMissing` says what to do before the project has the file. */
export function buildWorkflowCommand(
  { name, description, manual }: WorkflowCommand,
  whenMissing: string,
): string {
  return serializeFrontmatter(
    {
      description,
      ...(manual ? { "disable-model-invocation": true } : {}),
    },
    `${GENERATED_MARKER}\n\nRead and follow \`.agents/workflows/${name}.md\` step by step. ${whenMissing}\n`,
  );
}

/**
 * Write one command per workflow into `dir` and return their names. With
 * `skills`, a package leaves out the workflows its selection cannot run.
 */
export function writeWorkflowCommands(
  repoRoot: string,
  dir: string,
  render: (command: WorkflowCommand) => string,
  skills?: readonly string[],
): string[] {
  const workflowsDir = join(repoRoot, WORKFLOWS_DIR);
  return listMarkdownFiles(workflowsDir)
    .map((file) => file.slice(0, -".md".length))
    .filter((name) => {
      const state = inspectWorkflowAvailability(repoRoot, name);
      return (
        state.available &&
        (!skills || state.required.every((skill) => skills.includes(skill)))
      );
    })
    .map((name) => {
      const { frontmatter } = parseFrontmatter(
        readFileSync(join(workflowsDir, `${name}.md`), "utf-8"),
      );
      const command: WorkflowCommand = {
        name,
        description: descriptionOf(frontmatter) || `Workflow: ${name}`,
        manual: frontmatter["disable-model-invocation"] === true,
      };
      writePackageFile(join(dir, `${name}.md`), render(command));
      return name;
    });
}
