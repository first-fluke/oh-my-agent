import { execFileSync } from "node:child_process";
import {
  mkdirSync,
  mkdtempSync,
  readdirSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { delimiter, join } from "node:path";
import { pathToFileURL } from "node:url";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { findHotspots, formatHotspots } from "./hotspots.js";

// Reports the number in a file as its complexity, in two functions. Like the
// real one, it ends with 1 for a long function unless it writes CSV.
const FAKE_LIZARD = `#!/usr/bin/env node
const [format, ...files] = process.argv.slice(2);
if (format !== "--csv") process.exit(1);
for (const file of files) {
  const complexity = Number(require("node:fs").readFileSync(file, "utf8"));
  if (!complexity) {
    console.error("lizard failed");
    process.exit(2);
  }
  const quoted = file.replaceAll('"', '""');
  for (const part of [complexity - 1, 1])
    console.log(\`9,\${part},9,0,9,"f@1-9@\${quoted}","\${quoted}","f","f ( ""a"" )",1,9\`);
}
`;

// POSIX-only: a `#!` script made executable, and file names that NTFS refuses.
describe("oma code hotspots", { skip: process.platform === "win32" }, () => {
  let base: string;
  let repo: string;
  const git = (...args: string[]) =>
    execFileSync(
      "git",
      [
        ...["-c", "user.name=OMA", "-c", "user.email=oma@example.invalid"],
        ...["-c", "core.hooksPath=/dev/null", "-c", "commit.gpgsign=false"],
        ...args,
      ],
      { cwd: repo, stdio: "ignore" },
    );
  const commit = (files: Record<string, string>) => {
    for (const [name, content] of Object.entries(files))
      writeFileSync(join(repo, name), content);
    git("add", "--all");
    git("commit", "-m", "change");
  };

  beforeEach(() => {
    base = mkdtempSync(join(tmpdir(), "oma-hotspots-"));
    repo = join(base, "repo");
    const bin = join(base, "bin");
    mkdirSync(join(repo, "lib"), { recursive: true });
    mkdirSync(bin);
    writeFileSync(join(bin, "lizard"), FAKE_LIZARD, { mode: 0o755 });
    vi.stubEnv("PATH", `${bin}${delimiter}${process.env.PATH}`);
    git("init", "--quiet", "-b", "main");
  });
  afterEach(() => {
    vi.unstubAllEnvs();
    rmSync(base, { recursive: true, force: true });
  });

  it("ranks code by changes times complexity", async () => {
    commit({
      "CHANGELOG.md": "900",
      "often.ts": "1",
      "lib/complex.ts": "40",
      "gone.ts": "90",
    });
    commit({ "CHANGELOG.md": "901", "often.ts": "2" });
    commit({ "CHANGELOG.md": "902", "often.ts": "3" });
    git("rm", "gone.ts");
    git("commit", "-m", "remove");

    const complex = { score: 40, changes: 1, complexity: 40 };
    expect(await findHotspots(repo, 30)).toEqual([
      { file: "lib/complex.ts", ...complex },
      { file: "often.ts", score: 9, changes: 3, complexity: 3 },
    ]);
    expect(await findHotspots(repo, 1)).toHaveLength(1);
    expect(await findHotspots(join(repo, "lib"), 30)).toEqual([
      { file: "complex.ts", ...complex },
    ]);
  });

  it("never runs a file name, and measures nothing outside the project", async () => {
    const file = '$(touch UNEXPECTED_COMMAND) "space"\nand-tab\t.ts';
    writeFileSync(join(base, "outside.ts"), "7");
    symlinkSync("../outside.ts", join(repo, "link.ts"));
    commit({ [file]: "7" });

    const hotspots = await findHotspots(repo, 30);

    expect(hotspots).toEqual([{ file, score: 7, changes: 1, complexity: 7 }]);
    expect(formatHotspots(hotspots).split("\n")).toHaveLength(2);
    expect(
      readdirSync(base, { recursive: true }).filter((name) =>
        String(name).endsWith("UNEXPECTED_COMMAND"),
      ),
    ).toEqual([]);
  });

  // Git compares old contents when it looks for renames. A partial clone does
  // not have them, and downloads one after the other.
  it("needs no old file contents", async () => {
    commit({ "old.ts": "4\n\n\n\n" });
    git("rm", "--quiet", "old.ts");
    commit({ "new.ts": "4\n\n\n" });
    git("config", "uploadpack.allowFilter", "true");
    const partial = join(base, "partial");
    const source = pathToFileURL(repo).href;
    git("clone", "--quiet", "--filter=blob:none", source, partial);
    rmSync(repo, { recursive: true });

    expect(await findHotspots(partial, 30)).toEqual([
      { file: "new.ts", score: 4, changes: 1, complexity: 4 },
    ]);
  });

  it("says what is missing or went wrong", async () => {
    commit({ "broken.ts": "no number" });
    await expect(findHotspots(repo, 30)).rejects.toThrow("lizard failed");
    await expect(findHotspots(repo, Number.NaN)).rejects.toThrow("--limit");
    vi.stubEnv("PATH", join(repo, "lib"));
    await expect(findHotspots(repo, 30)).rejects.toThrow(
      "uv tool install lizard",
    );
  });
});

describe("formatHotspots", () => {
  it("prints one line for each file, numbers below their names", () => {
    expect(
      formatHotspots([
        { file: "a.ts", score: 123456, changes: 66, complexity: 184 },
        { file: "b\n\u001b[2J.ts", score: 8, changes: 1, complexity: 8 },
      ]),
    ).toBe(
      [
        " score  changes  complexity  file",
        "123456       66         184  a.ts",
        "     8        1           8  b\\x0a\\x1b[2J.ts",
      ].join("\n"),
    );
    expect(formatHotspots([])).toContain("No code");
  });
});
