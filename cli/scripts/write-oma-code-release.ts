import { createHash } from "node:crypto";
import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import type { OmaCodeRelease } from "../io/oma-code-install.js";
import { sha256Hex } from "../utils/hash.js";

// Lets the CLI and the hooks use a published release of oma-code. It writes
// .agents/hooks/core/oma-code.json, for code-tool-release.yml:
//
//   bun cli/scripts/write-oma-code-release.ts <version> <folder of programs>
//
// The compilers come from crates/check/tools.json, the list that people edit.
// The workflow asks each program its known questions with them, so a release
// of oma-code and its compilers belong together, and only change together.

const RELEASES =
  "https://github.com/first-fluke/oh-my-agent/releases/download/oma-code-v";

/** An address, and the hash as its registry gives it: npm sha512, PyPI sha256. */
interface Pin {
  url: string;
  sha256?: string;
  sha512?: string;
}

export interface Compilers {
  versions: { tsrs: string; ty: string };
  platforms: Record<string, { tsrs: Pin; ty: Pin }>;
}

/** Fetch a file from the address that users get it from, and look at it. */
async function checked({ url, sha256, sha512 }: Pin) {
  const answer = await fetch(url);
  if (!answer.ok) throw new Error(`${url}: HTTP ${answer.status}`);
  const bytes = Buffer.from(await answer.arrayBuffer());
  const found = sha256Hex(bytes);
  const isRight = sha256
    ? sha256 === found
    : sha512 === createHash("sha512").update(bytes).digest("base64");
  if (!isRight) throw new Error(`${url} is not the file that was tried`);
  return { url, sha256: found };
}

/**
 * A release for the platforms whose program lies in the folder. A program for
 * Linux also runs without glibc, where only its compilers are other ones.
 */
export async function describeRelease(
  version: string,
  programs: string,
  compilers: Compilers,
  releases = RELEASES,
): Promise<OmaCodeRelease> {
  const builds = readdirSync(programs)
    .sort()
    .flatMap((file) => {
      const name = file.replace(/^oma-code-|\.exe$/g, "");
      const found = Object.entries(compilers.platforms).filter(
        ([platform]) => platform === name || platform === `${name}-musl`,
      );
      if (found.length === 0) throw new Error(`no compilers for ${file}`);
      return found.map(([platform, pins]) => ({ file, platform, pins }));
    });
  const platforms = builds.map(async ({ file, platform, pins }) => {
    const program = {
      url: `${releases}${version}/${file}`,
      sha256: sha256Hex(readFileSync(join(programs, file))),
    };
    const [own, tsrs, ty] = await Promise.all([
      checked(program),
      checked(pins.tsrs),
      checked(pins.ty),
    ]);
    return [platform, { "oma-code": own, tsrs, ty }] as const;
  });
  return {
    versions: { "oma-code": version, ...compilers.versions },
    platforms: Object.fromEntries(await Promise.all(platforms)),
  };
}

if (resolve(process.argv[1] ?? "") === fileURLToPath(import.meta.url)) {
  const [version, programs] = process.argv.slice(2);
  if (!version || !programs) throw new Error("say which version, and where");
  const root = join(import.meta.dirname, "..", "..");
  const compilers = join(root, "crates", "check", "tools.json");
  const release = await describeRelease(
    version,
    programs,
    JSON.parse(readFileSync(compilers, "utf8")),
  );
  writeFileSync(
    join(root, ".agents", "hooks", "core", "oma-code.json"),
    `${JSON.stringify(release, null, 2)}\n`,
  );
}
