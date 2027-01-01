import { homedir } from "node:os";
import { dirname, join, sep } from "node:path";
import { describe, expect, it } from "vitest";
import { displayPath, tildePath } from "./display-path.js";

describe("paths in messages", () => {
  const home = homedir();
  const elsewhere = join(dirname(home), "elsewhere", "claude config");

  it("shortens HOME, and gives any other folder in full", () => {
    expect(tildePath(join(home, ".claude", "hooks"))).toBe(
      ["~", ".claude", "hooks"].join(sep),
    );
    expect(tildePath(home)).toBe(home);
    expect(tildePath(elsewhere)).toBe(elsewhere);
    // The same start is not the same folder.
    expect(tildePath(`${home}-2${sep}a`)).toBe(`${home}-2${sep}a`);
  });

  it("names the installation root first", () => {
    const root = join(home, ".oma");
    expect(displayPath(root, root)).toBe("<root>");
    expect(displayPath(join(root, ".agents"), root)).toBe(
      ["<root>", ".agents"].join(sep),
    );
    expect(displayPath(join(home, ".codex"), root)).toBe(
      ["~", ".codex"].join(sep),
    );
    expect(displayPath(elsewhere, root)).toBe(elsewhere);
  });
});
