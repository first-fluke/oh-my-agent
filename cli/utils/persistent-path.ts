import { realpathSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, join, resolve } from "node:path";

/** Resolve aliases even when the final file (or several parents) is missing. */
export function canonicalPath(value: string): string {
  const absolute = resolve(value);
  try {
    return realpathSync(absolute);
  } catch {
    const parent = dirname(absolute);
    return parent === absolute
      ? absolute
      : join(canonicalPath(parent), basename(absolute));
  }
}

function normalized(value: string): string {
  const slash = value.replace(/\\/g, "/").replace(/\/$/, "");
  return process.platform === "win32" ? slash.toLowerCase() : slash;
}

function within(value: string, root: string): boolean {
  return value === root || value.startsWith(`${root}/`);
}

/** Paths suitable for this process may still be unsafe to persist for later. */
export function isTransientPath(value: string): boolean {
  const roots = [
    "/tmp",
    "/private/tmp",
    "/var/tmp",
    "/private/var/tmp",
    tmpdir(),
  ];
  const tempRoots = roots.flatMap((root) => [
    normalized(resolve(root)),
    normalized(canonicalPath(root)),
  ]);
  return [resolve(value), canonicalPath(value)].some((candidate) => {
    const path = normalized(candidate);
    return (
      tempRoots.some((root) => within(path, root)) ||
      /(?:^|\/)(?:_npx|\.bunx(?:-[^/]+)?)(?:\/|$)/.test(path) ||
      /(?:^|\/)bunx(?:-[^/]+)?(?:\/|$)/.test(path) ||
      /(?:^|\/)(?:pnpm|pnpm-cache|\.pnpm-store)(?:\/[^/]+)*\/dlx(?:\/|$)/.test(
        path,
      )
    );
  });
}
