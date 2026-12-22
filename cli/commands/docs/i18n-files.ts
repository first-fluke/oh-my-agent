import { existsSync, readdirSync } from "node:fs";
import { join, relative } from "node:path";
import { toPosixPath } from "../../utils/fs-utils.js";

export const DOCS_DIR = "web/docs";
const I18N_DIR = "web/i18n";

/** Repo-relative folder with the translations of one locale. */
export const localeDocsDir = (lang: string): string =>
  `${I18N_DIR}/${lang}/docusaurus-plugin-content-docs/current`;

/** Markdown files under `root`, relative to it. */
export function findMarkdownFiles(root: string): string[] {
  if (!existsSync(root)) return [];
  return readdirSync(root, { recursive: true, withFileTypes: true })
    .filter((entry) => entry.isFile() && entry.name.endsWith(".md"))
    .map((e) => toPosixPath(relative(root, join(e.parentPath, e.name))))
    .sort();
}

export function findLocales(repoRoot: string): string[] {
  const root = join(repoRoot, I18N_DIR);
  if (!existsSync(root)) return [];
  return readdirSync(root, { withFileTypes: true })
    .filter((entry) => entry.isDirectory())
    .map((entry) => entry.name)
    .sort();
}
