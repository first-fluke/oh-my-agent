import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { normalizeLineEndings, sha256Hex } from "../utils/hash.js";
import { collectRetiredFiles, renderList } from "./generate-retired-files.js";

const GUIDE = ".agents/skills/oma-demo/resources/guide.md";

// Git exports repository-local variables in hooks. A repository of its own
// must not read the repository of the hook.
const env = Object.fromEntries(
  Object.entries(process.env).filter(([name]) => !name.startsWith("GIT_")),
);

let root: string;

function git(...args: string[]) {
  return execFileSync(
    "git",
    [
      "-c",
      "core.autocrlf=false",
      "-c",
      "commit.gpgsign=false",
      "-c",
      "user.name=test",
      "-c",
      "user.email=test@example.com",
      ...args,
    ],
    { cwd: root, encoding: "utf8", env },
  );
}

function put(path: string, body: string) {
  const file = join(root, path);
  mkdirSync(dirname(file), { recursive: true });
  writeFileSync(file, body);
}

const hash = (text: string) =>
  sha256Hex(normalizeLineEndings(text)).slice(0, 16);

beforeEach(() => {
  root = mkdtempSync(join(tmpdir(), "retired-files-"));
  git("init", "--quiet");
});

afterEach(() => {
  rmSync(root, { recursive: true, force: true });
});

describe("collectRetiredFiles", () => {
  it("lists a path the tree lost, with every content it had", () => {
    put(".agents/skills/oma-demo/SKILL.md", "name: oma-demo\n");
    put(GUIDE, "one\n");
    put(".agents/skills/oma-gone/SKILL.md", "name: oma-gone\n");
    put(".agents/state/keep.json", "{}\n");
    put(".agents/oma-config.json", "{}\n");
    git("add", "-A");
    git("commit", "--quiet", "-m", "first");

    put(GUIDE, "two\n");
    git("add", "-A");
    git("commit", "--quiet", "-m", "second");

    rmSync(join(root, GUIDE));
    rmSync(join(root, ".agents/skills/oma-gone"), { recursive: true });
    rmSync(join(root, ".agents/state"), { recursive: true });
    rmSync(join(root, ".agents/oma-config.json"));
    git("add", "-A");
    git("commit", "--quiet", "-m", "third");

    const list = collectRetiredFiles(root);
    const hashes = [hash("one\n"), hash("two\n")].sort();

    expect(list).toEqual({ [GUIDE]: hashes });
    expect(renderList(list)).toBe(
      `{\n  "${GUIDE}": ["${hashes[0]}", "${hashes[1]}"]\n}\n`,
    );
  });
});
