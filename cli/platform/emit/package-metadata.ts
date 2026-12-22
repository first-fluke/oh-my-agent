import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";

/** Root `package.json` fields the emitted packages inherit. */
interface RootPackage {
  name?: string;
  description?: string;
  version?: string;
  homepage?: string;
  license?: string;
  keywords?: string[];
  repository?: unknown;
  author?: { name?: string; email?: string; url?: string } | string;
}

/** Read the workspace root manifest; `{}` when the repo has none. */
export function readRootPackage(repoRoot: string): RootPackage {
  const path = join(repoRoot, "package.json");
  return existsSync(path)
    ? (JSON.parse(readFileSync(path, "utf-8")) as RootPackage)
    : {};
}

export const REPOSITORY_URL = "https://github.com/first-fluke/oh-my-agent";
export const HOMEPAGE_URL = "https://firstfluke.com/oh-my-agent";

const DEFAULT_KEYWORDS = ["multi-agent", "orchestrator", "skills", "workflows"];

/**
 * Normalized metadata for the plugin manifests. The workspace package.json
 * carries no description, so each host passes its own listing copy.
 */
export function readPackageMetadata(
  repoRoot: string,
  // The Cursor manifest's sentence, shared by the native-manifest hosts.
  defaultDescription = "Portable, vendor-agnostic agent harness for project-specific skills, workflows, and agent teams aligned with your codebase, conventions, and engineering standards.",
) {
  const pkg = readRootPackage(repoRoot);
  const author =
    typeof pkg.author === "string" ? { name: pkg.author } : pkg.author;
  // "pi-package" is Pi's discovery marker on the workspace root, not a tag.
  const keywords = (pkg.keywords ?? []).filter((k) => k !== "pi-package");
  return {
    description: pkg.description ?? defaultDescription,
    version: pkg.version ?? "0.0.0",
    homepage: pkg.homepage ?? HOMEPAGE_URL,
    license: pkg.license ?? "MIT",
    keywords: keywords.length > 0 ? keywords : DEFAULT_KEYWORDS,
    author: {
      name: author?.name ?? "First Fluke",
      ...(author?.email ? { email: author.email } : {}),
      ...(author?.url ? { url: author.url } : {}),
    },
  };
}

/**
 * Manifest fields shared by every emitted npm package: the release version
 * (release-please bumps it alongside the root), license, homepage and
 * repository. `author` is carried over when the root declares one.
 */
export function npmManifestFields(
  repoRoot: string,
  defaultDescription: string,
): Record<string, unknown> {
  const pkg = readRootPackage(repoRoot);
  return {
    version: pkg.version ?? "0.0.0",
    description: pkg.description ?? defaultDescription,
    ...(pkg.author ? { author: pkg.author } : {}),
    license: pkg.license ?? "MIT",
    ...(pkg.homepage ? { homepage: pkg.homepage } : {}),
    ...(pkg.repository ? { repository: pkg.repository } : {}),
  };
}
