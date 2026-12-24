/**
 * Reference-pattern constants and pure text extractors for oma-docs extract.
 *
 * Design: docs/plans/designs/008-oma-docs.md § Extractor
 */

// ---------------------------------------------------------------------------
// Constants
// ---------------------------------------------------------------------------

const KNOWN_CLI_BINARIES = new Set([
  "oma",
  "bun",
  "pnpm",
  "npm",
  "git",
  "node",
]);

// ---------------------------------------------------------------------------
// Path detection helpers
// ---------------------------------------------------------------------------

const KNOWN_EXT_RE =
  /\.(?:ts|js|mjs|cjs|tsx|jsx|json|yaml|yml|toml|md|sh|py|rs|go|java|kt|swift|dart|tf|env|lock|gitignore|npmrc|nvmrc|tool-versions|editorconfig|prettierrc|eslintrc|babelrc|html|css|scss|sass|svg|png|jpg|gif|webp|woff|woff2|ttf|eot)$/;

const FILE_PATH_RE = new RegExp(`^\\.{0,2}/|^[\\w-]+/|${KNOWN_EXT_RE.source}`);

export function looksLikeFilePath(str: string): boolean {
  if (
    !str ||
    str.includes(" ") ||
    str.startsWith("http://") ||
    str.startsWith("https://") ||
    // Home-relative paths (`~/.gemini/settings.json`) point outside the
    // repo and can never be verified against the working tree.
    str.startsWith("~") ||
    // Slash-prefixed tokens (`/plan`, `/work`, `/orchestrate`) are workflow
    // names in OMA prose, not absolute file paths. Excluding them eliminates
    // the largest class of v1 false positives (~1,500 in the source repo).
    /^\/[a-z][\w-]*$/i.test(str) ||
    // Template-placeholder paths like `plan-{sessionId}.json`,
    // `progress-{agent}.md`, or `data/<id>/INFO.md` are documentation
    // patterns, not real files.
    /\{[^}]+\}|<[^>]+>/.test(str) ||
    // Glob patterns (`*.ts`, `src/**/*.tsx`, `file?.md`) describe sets of
    // files, not a single verifiable path.
    /[*?[\]]/.test(str) ||
    // Trailing-slash refs (`stack/`, `resources/`, `examples/`) are
    // directory references in prose, not file paths. v1 has no notion of
    // directory existence, so excluding them avoids false positives.
    str.endsWith("/")
  ) {
    return false;
  }
  return FILE_PATH_RE.test(str);
}

/**
 * Stricter path test for inline-code spans. A backtick span is a claim that
 * a file exists only when it is unambiguously path-like: an explicit
 * relative prefix (`./`, `../`), or a directory component AND a known file
 * extension. This excludes package specifiers (`shadcn/ui`), bare-filename
 * prose mentions (`DESIGN.md`), branch names, and timezone identifiers,
 * which dominated v1 false positives (~5,300 in the source repo).
 *
 * Markdown link/image targets keep the looser `looksLikeFilePath` check —
 * a link is always an explicit reference, never a prose mention.
 */
export function looksLikeInlineFileRef(str: string): boolean {
  if (!looksLikeFilePath(str)) return false;
  if (str.startsWith("./") || str.startsWith("../")) return true;
  return str.includes("/") && KNOWN_EXT_RE.test(str);
}

// ---------------------------------------------------------------------------
// Script pattern extraction
// ---------------------------------------------------------------------------

// Only explicit `<pm> run <script>` forms assert a package.json script.
// Bare-binary forms (`pnpm install`, `pnpm deepsec`) invoke builtins or
// external bins and must not be resolved against local package.json.
const SCRIPT_RE = /(?:bun|npm|pnpm)\s+run\s+([a-zA-Z][a-zA-Z0-9:_-]*)/g;

/** Script names in an inline command that starts with a known binary. */
export function extractScripts(text: string): string[] {
  const binary = text.trim().split(/\s+/)[0] ?? "";
  if (!KNOWN_CLI_BINARIES.has(binary)) return [];
  return [...text.matchAll(SCRIPT_RE)]
    .map((match) => match[1] ?? "")
    .filter((name) => !KNOWN_CLI_BINARIES.has(name));
}

// ---------------------------------------------------------------------------
// URL extraction
// ---------------------------------------------------------------------------

export function extractUrls(text: string): string[] {
  const found = new Set<string>();
  const urlRe = /https?:\/\/[^\s)>\]"'`]+/g;
  let m = urlRe.exec(text);
  while (m !== null) {
    // Strip anchors for storage
    const url = m[0].replace(/#[^#]*$/, "");
    found.add(url);
    m = urlRe.exec(text);
  }
  return [...found];
}
