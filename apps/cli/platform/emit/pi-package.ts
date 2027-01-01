import { rmSync } from "node:fs";
import { join } from "node:path";
import { emitAgentSkills, skillReport } from "./agent-skills.js";
import { writeJson } from "./files.js";
import { npmManifestFields } from "./package-metadata.js";

/** Emit a dependency-free Pi skill package; this does not publish or install it. */
export function emitPiPackage(repoRoot: string, outDir: string) {
  // Replace the emitter-owned skill tree so removed source skills do not linger.
  rmSync(join(outDir, "skills"), { recursive: true, force: true });
  // The host installs the package whole: shared references live once at
  // `skills/_shared/` rather than being bundled into every skill.
  const skills = emitAgentSkills(repoRoot, join(outDir, "skills"), {
    sharedResources: "package",
  });
  const manifestPath = writeJson(join(outDir, "package.json"), {
    name: "oh-my-agent-pi",
    ...npmManifestFields(repoRoot, "oh-my-agent skills for Pi"),
    keywords: ["pi-package", "agent-skills", "oh-my-agent"],
    files: ["skills"],
    pi: { skills: ["./skills"], extensions: [], prompts: [], themes: [] },
  });
  return { outDir, manifestPath, ...skillReport(skills) };
}
