import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import type { OmaCodeRelease } from "../io/oma-code-install.js";
import { sha256Hex } from "../utils/hash.js";

// Lets the CLI and the hooks use a published release of oma-code. It writes
// .agents/hooks/core/oma-code.json, for code-tool-release.yml:
//
//   bun cli/scripts/write-oma-code-release.ts <version> <folder of programs>

const RELEASES =
  "https://github.com/first-fluke/oh-my-agent/releases/download/oma-code-v";

/** Fetch a program from the address that users get it from, and look at it. */
async function published(url: string, tried: string) {
  const answer = await fetch(url);
  if (!answer.ok) throw new Error(`${url}: HTTP ${answer.status}`);
  const sha256 = sha256Hex(Buffer.from(await answer.arrayBuffer()));
  if (sha256 !== sha256Hex(readFileSync(tried)))
    throw new Error(`${url} is not the file that was tried`);
  return { "oma-code": { url, sha256 } };
}

/**
 * A release for the platforms whose program lies in the folder. A program for
 * Linux runs without glibc, too.
 */
export async function describeRelease(
  version: string,
  programs: string,
  releases = RELEASES,
): Promise<OmaCodeRelease> {
  const platforms = readdirSync(programs)
    .sort()
    .map(async (file) => {
      const url = `${releases}${version}/${file}`;
      const program = await published(url, join(programs, file));
      const name = file.replace(/^oma-code-|\.exe$/g, "");
      const names = name.startsWith("linux-") ? [name, `${name}-musl`] : [name];
      return names.map((platform) => [platform, program] as const);
    });
  return {
    versions: { "oma-code": version },
    platforms: Object.fromEntries((await Promise.all(platforms)).flat()),
  };
}

if (resolve(process.argv[1] ?? "") === fileURLToPath(import.meta.url)) {
  const [version, programs] = process.argv.slice(2);
  if (!version || !programs) throw new Error("say which version, and where");
  const root = join(import.meta.dirname, "..", "..");
  writeFileSync(
    join(root, ".agents", "hooks", "core", "oma-code.json"),
    `${JSON.stringify(await describeRelease(version, programs), null, 2)}\n`,
  );
}
