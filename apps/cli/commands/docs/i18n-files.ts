import { existsSync, readdirSync } from "node:fs";
import { join, posix, relative } from "node:path";
import { globToMdFiles } from "../../io/doc-refs/extract/file-walker.js";
import { listGitIgnoredPaths } from "../../io/gitignore.js";
import { DocsI18nSchema } from "../../platform/agent-config/schemas.js";
import type { DocsI18nConfig } from "../../platform/agent-config/types.js";
import { loadOmaConfig } from "../../utils/config.js";
import { toPosixPath } from "../../utils/fs-utils.js";

/** Docs and their translations. Every path is repo-relative and POSIX. */
export interface TranslatedDocs {
  /** Folder or file with the source docs. */
  source: string;
  /** The same folder or file in another language; `{lang}` is the language. */
  pattern: string;
  /** Source docs relative to `source`; `""` when `source` is one file. */
  docs: string[];
  /** `pattern` for each language, with the docs that are there. */
  translations: { lang: string; path: string; docs: string[] }[];
}

/** `docs.i18n` in oma-config.yaml, or else a Docusaurus site in `web/`. */
function readLayout(repoRoot: string): DocsI18nConfig {
  const configured = loadOmaConfig(repoRoot)?.docs?.i18n;
  if (configured !== undefined) {
    const parsed = DocsI18nSchema.safeParse(configured);
    if (parsed.success) return parsed.data;
    throw new Error(
      "docs.i18n in oma-config.yaml needs `locales` (languages of the " +
        "translations) and `paths` (source folder or file: the same with {lang}).",
    );
  }
  const site =
    !existsSync(join(repoRoot, "web/docs")) &&
    existsSync(join(repoRoot, "apps/web/docs"))
      ? "apps/web"
      : "web";
  const root = join(repoRoot, site, "i18n");
  const locales = existsSync(root)
    ? readdirSync(root, { withFileTypes: true })
        .filter((entry) => entry.isDirectory())
        .map((entry) => entry.name)
        .sort()
    : [];
  return {
    locales,
    paths: {
      [`${site}/docs`]: `${site}/i18n/{lang}/docusaurus-plugin-content-docs/current`,
    },
  };
}

const clean = (path: string): string =>
  posix.normalize(toPosixPath(path)).replace(/\/$/, "");

/** Markdown files at `path`, relative to it. */
function docsAt(
  repoRoot: string,
  path: string,
  ignored = new Set<string>(),
): string[] {
  const root = join(repoRoot, path);
  if (!existsSync(root)) return [];
  return globToMdFiles(repoRoot, path, ignored)
    .map((file) => toPosixPath(relative(root, file)))
    .sort();
}

export function findTranslatedDocs(repoRoot: string): TranslatedDocs[] {
  const { locales, paths } = readLayout(repoRoot);
  const sets = Object.entries(paths).map(([from, pattern]) => {
    const source = clean(from);
    const translations = locales
      .map((lang) => ({
        lang,
        path: clean(pattern.replaceAll("{lang}", lang)),
      }))
      .filter(({ path }) => path !== source)
      .map((entry) => ({ ...entry, docs: docsAt(repoRoot, entry.path) }));
    return { source, pattern, translations };
  });
  // `docs/ko/guide.md` lies in `docs`, but it is no source doc.
  const translated = new Set(
    sets.flatMap(({ translations }) =>
      translations.flatMap(({ path, docs }) =>
        docs.map((doc) => posix.join(path, doc)),
      ),
    ),
  );
  const ignored = listGitIgnoredPaths(repoRoot);
  return sets.map((set) => ({
    ...set,
    docs: docsAt(repoRoot, set.source, ignored).filter(
      (doc) => !translated.has(posix.join(set.source, doc)),
    ),
  }));
}

/** Reported in place of a clean result when a check had no file to look at. */
export function nothingFound(
  verb: "compared" | "checked",
  sets: TranslatedDocs[],
): Error {
  const places = sets.map(({ source, pattern, translations }) => {
    const langs = translations.map(({ lang }) => lang).join(", ") || "none";
    return `${source} -> ${pattern} (languages: ${langs})`;
  });
  return new Error(
    `Nothing ${verb}. Looked for docs and translations in ${places.join("; ")}. ` +
      "If they are elsewhere, set docs.i18n in .agents/oma-config.yaml.",
  );
}
