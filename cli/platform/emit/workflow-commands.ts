// The short command a plugin offers for each workflow. The workflow file resolves
// its references against the project's `.agents/`, so the command reads it there.
import { readFileSync } from "node:fs";
import { join } from "node:path";
import {
  parseFrontmatter,
  serializeFrontmatter,
} from "../../utils/frontmatter.js";
import {
  inspectWorkflowAvailability,
  resolveWorkflowSource,
} from "../skills-installer/workflow-dependencies.js";
import { getInstalledWorkflowNames } from "../skills-installer/workflow-links.js";
import { writePackageFile } from "./files.js";
import { descriptionOf } from "./native-manifest.js";

/** Says that OMA wrote the file. */
const GENERATED_MARKER = "<!-- oma:generated -->";

export interface WorkflowCommand {
  name: string;
  description: string;
  /** Only the user starts the workflow: its description stays out of context. */
  manual: boolean;
  /** Repo-relative path to the workflow definition (defaults to `.agents/skills/<name>/SKILL.md`). */
  path?: string;
}

/** The command's text; `whenMissing` says what to do before the project has the file. */
export function buildWorkflowCommand(
  { name, description, manual, path }: WorkflowCommand,
  whenMissing: string,
): string {
  const ref = path ?? `.agents/skills/${name}/SKILL.md`;
  return serializeFrontmatter(
    {
      description,
      ...(manual ? { "disable-model-invocation": true } : {}),
    },
    `${GENERATED_MARKER}\n\nRead and follow \`${ref}\` step by step. ${whenMissing}\n`,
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
  return getInstalledWorkflowNames(repoRoot)
    .filter((name) => {
      const state = inspectWorkflowAvailability(repoRoot, name);
      return (
        state.available &&
        (!skills || state.required.every((skill) => skills.includes(skill)))
      );
    })
    .map((name) => {
      const source = resolveWorkflowSource(repoRoot, name);
      const filePath =
        source?.file ?? join(repoRoot, ".agents", "skills", name, "SKILL.md");
      const { frontmatter } = parseFrontmatter(readFileSync(filePath, "utf-8"));
      const command: WorkflowCommand = {
        name,
        description: descriptionOf(frontmatter) || `Workflow: ${name}`,
        manual: frontmatter["disable-model-invocation"] === true,
        path:
          source?.kind === "legacy-file"
            ? `.agents/workflows/${name}.md`
            : `.agents/skills/${name}/SKILL.md`,
      };
      writePackageFile(join(dir, `${name}.md`), render(command));
      return name;
    });
}
