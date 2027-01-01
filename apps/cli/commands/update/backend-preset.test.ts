import {
  appendFileSync,
  cpSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { afterEach, describe, expect, it } from "vitest";
import { installSkill } from "../../platform/skills-installer/ssot-install.js";
import {
  presetFileChecksum,
  refreshBackendPreset,
  SHIPPED_PRESET_FILES,
} from "./backend-preset.js";

const repoRoot = fileURLToPath(new URL("../../../..", import.meta.url));
const VARIANTS = ".agents/skills/oma-backend/variants";
const tempRoots: string[] = [];

function tempDir(prefix: string): string {
  const dir = mkdtempSync(join(tmpdir(), prefix));
  tempRoots.push(dir);
  return dir;
}

afterEach(() => {
  for (const root of tempRoots) rmSync(root, { recursive: true, force: true });
  tempRoots.length = 0;
});

/** A project with today's node preset, and a release with newer files. */
function setup() {
  const cwd = tempDir("oma-update-preset-");
  installSkill(repoRoot, "oma-backend", cwd, "node");
  const stack = join(cwd, ".agents/skills/oma-backend/stack");

  const release = tempDir("oma-release-");
  const variant = join(release, VARIANTS, "node");
  cpSync(join(repoRoot, VARIANTS, "node"), variant, { recursive: true });
  for (const name of ["snippets.md", "tech-stack.md"]) {
    appendFileSync(join(variant, name), "\nNewer release\n");
  }

  const read = (dir: string, name: string) =>
    readFileSync(join(dir, name), "utf-8");
  return {
    stack,
    refresh: () => refreshBackendPreset(cwd, release),
    installed: (name: string) => read(stack, name),
    released: (name: string) => read(variant, name),
  };
}

describe("refreshBackendPreset", () => {
  it("replaces a file that was never edited", () => {
    const { refresh, installed, released } = setup();

    refresh();

    expect(installed("snippets.md")).toBe(released("snippets.md"));
    expect(installed("tech-stack.md")).toBe(released("tech-stack.md"));
  });

  it("replaces an unedited file that was checked out with CRLF", () => {
    const { stack, refresh, installed, released } = setup();
    writeFileSync(
      join(stack, "snippets.md"),
      installed("snippets.md").replaceAll("\n", "\r\n"),
    );

    refresh();

    expect(installed("snippets.md")).toBe(released("snippets.md"));
  });

  it("keeps a file that the user edited", () => {
    const { stack, refresh, installed, released } = setup();
    appendFileSync(join(stack, "snippets.md"), "\nOur own pattern\n");
    const edited = installed("snippets.md");

    refresh();

    expect(installed("snippets.md")).toBe(edited);
    expect(installed("tech-stack.md")).toBe(released("tech-stack.md"));
  });

  it.each([
    ["a preset of another framework", "framework: nestjs", "framework: hono"],
    ["a stack detected from the project", "source: preset", "source: detected"],
  ])("keeps the files of %s", (_label, line, other) => {
    const { stack, refresh, installed } = setup();
    const manifest = installed("stack.yaml");
    expect(manifest).toContain(line);
    writeFileSync(join(stack, "stack.yaml"), manifest.replace(line, other));
    const before = installed("snippets.md");

    refresh();

    expect(installed("snippets.md")).toBe(before);
  });
});

// Projects hold the version of the day they were installed. A version that is
// missing here counts as edited, and `oma update` would never replace it.
describe("SHIPPED_PRESET_FILES", () => {
  const current = readdirSync(join(repoRoot, VARIANTS), { withFileTypes: true })
    .filter((entry) => entry.isDirectory())
    .flatMap(({ name: language }) =>
      readdirSync(join(repoRoot, VARIANTS, language))
        .filter((name) => name !== "stack.yaml")
        .map((name) => [language, name] as const),
    );

  it.each(current)("lists today's %s %s", (language, name) => {
    expect(SHIPPED_PRESET_FILES[language]?.[name]).toContain(
      presetFileChecksum(join(repoRoot, VARIANTS, language, name)),
    );
  });
});
