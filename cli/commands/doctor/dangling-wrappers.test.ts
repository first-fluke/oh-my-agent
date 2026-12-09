import {
  mkdirSync,
  mkdtempSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
  findDanglingVendorWrappers,
  removeDanglingVendorWrappers,
} from "../../platform/skills-installer/dangling-wrappers.js";
import { formatDanglingWrappers } from "./dangling-wrappers.js";

const roots: string[] = [];

afterEach(() => {
  for (const root of roots.splice(0))
    rmSync(root, { recursive: true, force: true });
});

// Strip ANSI colour so the assertions read the text a user sees.
const plain = (text: string | undefined): string =>
  // biome-ignore lint/suspicious/noControlCharactersInRegex: ANSI escape
  (text ?? "").replace(/\u001b\[[0-9;]*m/g, "");

/** A project whose unselected `.kiro` folder still links a retired workflow. */
function projectWithLeftover(count = 1): string {
  const root = mkdtempSync(join(tmpdir(), "oma-doctor-dangling-"));
  roots.push(root);
  mkdirSync(join(root, ".agents", "workflows"), { recursive: true });
  writeFileSync(
    join(root, ".agents", "oma-config.yaml"),
    "vendors: [cursor]\n",
  );
  for (let index = 0; index < count; index++) {
    const dir = join(root, ".kiro", "skills", `retired-${index}`);
    mkdirSync(dir, { recursive: true });
    symlinkSync(
      `../../../.agents/workflows/retired-${index}.md`,
      join(dir, "SKILL.md"),
      "file",
    );
  }
  return root;
}

describe("doctor dangling wrapper note", () => {
  it("is silent when nothing is dangling", () => {
    expect(formatDanglingWrappers([])).toBeUndefined();
  });

  it("names each leftover wrapper, its missing target, and the command that removes it", () => {
    const root = projectWithLeftover();

    const note = plain(
      formatDanglingWrappers(findDanglingVendorWrappers(root)),
    );

    expect(note).toContain(
      ".kiro/skills/retired-0/SKILL.md → .agents/workflows/retired-0.md",
    );
    expect(note).toContain("Run oma link to remove them.");
  });

  it("summarizes a long list instead of printing every wrapper", () => {
    const wrappers = findDanglingVendorWrappers(projectWithLeftover(12));

    const note = plain(formatDanglingWrappers(wrappers));

    expect(wrappers).toHaveLength(12);
    expect(note).toContain("12 oma wrapper(s)");
    expect(note).toContain("… and 2 more");
  });

  it("reports nothing once the named command's pass has run", () => {
    const root = projectWithLeftover();

    removeDanglingVendorWrappers(root);

    expect(
      formatDanglingWrappers(findDanglingVendorWrappers(root)),
    ).toBeUndefined();
  });
});
