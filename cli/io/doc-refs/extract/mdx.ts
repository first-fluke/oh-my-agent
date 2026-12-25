/**
 * What a `.mdx` page holds beside Markdown. The checks of `oma docs` read such
 * a page as Markdown, where an import or a component makes no reference; only
 * comments and `import`/`export` lines must not be taken for prose.
 */

const MODULE_LINE =
  /^(?:import|export)\s+(?:[^\n]*?\sfrom\s+['"]|['"]|\{|default\b|const\b|let\b|function\b)[^\n]*$/gm;
const COMMENT = /\{\s*\/\*[\s\S]*?\*\/\s*\}/g;

export const isMdx = (file: string): boolean => file.endsWith(".mdx");

/** Blank out both, so that line numbers stay those of the file. */
export function stripMdxSyntax(content: string): string {
  return content
    .replace(COMMENT, (comment) => comment.replace(/[^\n]/g, ""))
    .replace(MODULE_LINE, "");
}
