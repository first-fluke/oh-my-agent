import {
  copyFileSync,
  existsSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  rmSync,
  statSync,
  writeFileSync,
} from "node:fs";
import { dirname, join, relative, resolve, sep } from "node:path";

// Literal file paths in Markdown links, inline code, and prose. A path cannot
// start inside a URL or another path; anchors and surrounding punctuation stay
// outside the match.
const FILE_PATH =
  /(?<![\w./:\\-])(?:\.{1,2}\/)*(?:[\w.-]+\/)*[\w.-]+\.[a-zA-Z0-9]+(?![\w./-])/g;
const SHARED_BRACE_PATH =
  /(?<![\w./:\\-])((?:\.agents\/skills\/)?_shared\/(?:[\w.-]+\/)*)\{([\w.-]+(?:,[\w.-]+)+)\}(\.[a-zA-Z0-9]+)(?![\w./-])/g;

/**
 * Place the shared documents and rules that a skill names inside its bundle, or
 * in a package-level tree. Rules go to `rules/` of that tree.
 */
export function bundleSharedResources(
  repoRoot: string,
  sourceDir: string,
  outDir: string,
  excludedNames: ReadonlySet<string>,
  sharedOutDir?: string,
  resolveShorthand = false,
): void {
  const sharedDir = resolve(repoRoot, ".agents/skills/_shared");
  const rulesDir = resolve(repoRoot, ".agents/rules");
  const bundledDir = join(outDir, "references", "_shared");
  const destinationDir = sharedOutDir ?? bundledDir;
  const copied = new Set<string>();
  rmSync(bundledDir, { recursive: true, force: true });

  /** Where a shared document or rule goes, or undefined for any other file. */
  function placeOf(target: string): string | undefined {
    for (const [source, folder] of [
      [sharedDir, ""],
      [rulesDir, "rules"],
    ] as const) {
      const path = relative(source, target);
      if (path !== "" && path !== ".." && !path.startsWith(`..${sep}`)) {
        return join(folder, path);
      }
    }
    return undefined;
  }

  function rewrite(
    content: string,
    sourceFile: string,
    destFile: string,
  ): string {
    const rewritePath = (literal: string): string => {
      const target = /^\.agents\/(?:skills\/_shared|rules)\//.test(literal)
        ? resolve(repoRoot, literal)
        : resolveShorthand && literal.startsWith("_shared/")
          ? resolve(sharedDir, literal.slice("_shared/".length))
          : resolve(dirname(sourceFile), literal);
      const place = placeOf(target);
      if (
        place === undefined ||
        place.split(sep).some((part) => excludedNames.has(part)) ||
        !existsSync(target) ||
        !statSync(target).isFile()
      ) {
        return literal;
      }

      const bundledFile = join(destinationDir, place);
      if (!copied.has(target)) {
        copied.add(target);
        mkdirSync(dirname(bundledFile), { recursive: true });
        if (target.endsWith(".md")) {
          writeFileSync(
            bundledFile,
            rewrite(readFileSync(target, "utf-8"), target, bundledFile),
          );
        } else {
          copyFileSync(target, bundledFile);
        }
      }
      return relative(dirname(destFile), bundledFile).split(sep).join("/");
    };
    // Prose sometimes groups dependencies as `_shared/core/{a,b}.md`.
    // Expand them so every member is copied and receives a resolvable path.
    const expanded = resolveShorthand
      ? content.replace(
          SHARED_BRACE_PATH,
          (literal, prefix: string, names: string, extension: string) => {
            const paths = names
              .split(",")
              .map((name) => `${prefix}${name}${extension}`);
            const rewritten = paths.map(rewritePath);
            return rewritten.every((path, index) => path !== paths[index])
              ? rewritten.join(", ")
              : literal;
          },
        )
      : content;
    return expanded.replace(FILE_PATH, rewritePath);
  }

  function visit(dir: string): void {
    for (const entry of readdirSync(dir, { withFileTypes: true })) {
      const destFile = join(dir, entry.name);
      if (destFile === bundledDir) continue;
      if (entry.isDirectory()) {
        visit(destFile);
      } else if (entry.isFile() && entry.name.endsWith(".md")) {
        const skillPath = relative(outDir, destFile);
        // Overflow content originated in SKILL.md, so its source-relative
        // references still resolve from the original entry file.
        const sourceFile = join(
          sourceDir,
          skillPath === join("references", "overflow.md")
            ? "SKILL.md"
            : skillPath,
        );
        const content = readFileSync(destFile, "utf-8");
        const rewritten = rewrite(content, sourceFile, destFile);
        if (rewritten !== content) writeFileSync(destFile, rewritten);
      }
    }
  }

  visit(outDir);
}
