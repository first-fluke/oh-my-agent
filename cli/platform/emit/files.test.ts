import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { copyIfPresent } from "./files.js";

describe("copyIfPresent", () => {
  let root: string;

  afterEach(() => {
    if (root) rmSync(root, { recursive: true, force: true });
  });

  it("leaves the caches of a skill's Python scripts out of a package", () => {
    root = mkdtempSync(join(tmpdir(), "oma-emit-files-"));
    const scripts = join(root, "source", "scripts");
    mkdirSync(join(scripts, "__pycache__"), { recursive: true });
    writeFileSync(join(scripts, "run.py"), "print(1)\n");
    writeFileSync(join(scripts, "__pycache__", "run.cpython-312.pyc"), "");

    copyIfPresent(join(root, "source"), join(root, "package"));

    const copied = join(root, "package", "scripts");
    expect(existsSync(join(copied, "run.py"))).toBe(true);
    expect(existsSync(join(copied, "__pycache__"))).toBe(false);
  });
});
