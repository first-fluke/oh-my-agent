import { existsSync, globSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { parse as parseYaml } from "yaml";
import { z } from "zod";

const OutputSchema = z.object({
  name: z.string().min(1),
  artifact: z.string().min(1),
  required: z.boolean().catch(false),
});
export type DeclaredOutput = z.infer<typeof OutputSchema>;

/** Entries of the first YAML block with an `outputs:` list in a SKILL.md. */
export function parseExpectedOutputs(skillBody: string): DeclaredOutput[] {
  for (const [, block = ""] of skillBody.matchAll(
    /^```ya?ml\s*$(.*?)^```\s*$/gms,
  )) {
    try {
      const outputs: unknown = parseYaml(block)?.outputs;
      if (Array.isArray(outputs))
        return outputs.flatMap(
          (entry) => OutputSchema.safeParse(entry).data ?? [],
        );
    } catch {
      // Not every example is complete YAML.
    }
  }
  return [];
}

export function checkClosure(workspace: string, agentType: string) {
  const file = join(workspace, `.agents/skills/oma-${agentType}/SKILL.md`);
  const declared = existsSync(file)
    ? parseExpectedOutputs(readFileSync(file, "utf-8"))
    : [];
  return {
    hasStructuredOutputs: declared.length > 0,
    declared,
    missingRequired: declared.filter(
      ({ required, artifact }) =>
        required && globSync(artifact, { cwd: workspace }).length === 0,
    ),
  };
}
